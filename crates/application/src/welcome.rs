//! Cas d'usage `Welcome` : applique aux ports ce que décide l'accueil du domaine, pour la fenêtre d'accueil et pour la
//! section « Autorisations » des Réglages. Un seul fil reçoit tout par une
//! seule file (ouverture, ouverture des Réglages, clics, raccourci changé, réponses de la demande d'accès au micro et de la mise en route de
//! l'écoute du clavier, passage du temps) et traite une entrée à la fois.

use crate::adjust_settings::{AdjustSettings, SaveOutcome};
use crate::ports::{
    Clock, Moment, PermissionRequester, PermissionsSource, SystemSettingsOpener,
    SystemSettingsUnavailable, WelcomeDisplay,
};
use crate::shortcut_requests::ShortcutRequests;
use crate::welcome_requests::{WelcomeFeedback, WelcomeInput};
use domain::welcome::{
    ButtonPresses, MicrophoneRequest, PermissionWatch, WatchEffect, WelcomeButton, WelcomeView,
    opens_at_launch, welcome_view,
};
use std::fmt;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvTimeoutError};

/// Les ports dont a besoin l'accueil.
pub struct WelcomePorts {
    /// État des autorisations.
    pub permissions: Box<dyn PermissionsSource + Send>,
    /// Demande d'accès au micro.
    pub requester: Box<dyn PermissionRequester + Send>,
    /// Ouverture des Réglages système.
    pub opener: Box<dyn SystemSettingsOpener + Send>,
    /// Affichage de la fenêtre d'accueil.
    pub display: Box<dyn WelcomeDisplay + Send>,
    /// Horloge.
    pub clock: Box<dyn Clock + Send>,
    /// Réglages : raccourci de dictée en vigueur, « déjà autorisé ».
    pub settings: Arc<AdjustSettings>,
    /// File du raccourci : mise en route de l'écoute du clavier.
    pub shortcut: ShortcutRequests,
}

impl fmt::Debug for WelcomePorts {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WelcomePorts").finish_non_exhaustive()
    }
}

/// L'accueil au lancement : ouvert ou non.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WelcomeAtLaunch {
    /// Une autorisation manque : l'accueil s'est ouvert.
    Opened,
    /// Tout est accordé : l'accueil ne s'est pas ouvert.
    NotOpened,
}

/// Ce qu'a fait le lancement de l'accueil.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LaunchReport {
    /// L'accueil ouvert ou non.
    pub opened: WelcomeAtLaunch,
    /// La mise en route de l'écoute du clavier a été demandée.
    pub keyboard_requested: bool,
}

/// Le cas d'usage de l'accueil.
pub struct Welcome {
    ports: WelcomePorts,
    feedback: WelcomeFeedback,
    watch: PermissionWatch,
    presses: ButtonPresses,
    microphone: MicrophoneRequest,
}

impl fmt::Debug for Welcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Welcome")
            .field("watch", &self.watch)
            .field("microphone", &self.microphone)
            .finish_non_exhaustive()
    }
}

impl Welcome {
    /// Lance l'accueil : une lecture des autorisations, puis, dans l'ordre, « déjà autorisé » retenu et l'écoute du
    /// clavier mise en route si l'accessibilité est accordée, puis l'accueil ouvert si une autorisation manque (règle
    /// `autorisation.requise-pour-dicter`). Rien d'autre : ni demande d'accès au micro, ni page des Réglages système.
    /// `feedback` ramène dans la file les réponses de la demande d'accès au micro et de la mise en route.
    #[must_use]
    pub fn launch(ports: WelcomePorts, feedback: WelcomeFeedback) -> (Self, LaunchReport) {
        let now = ports.clock.now();
        let permissions = ports.permissions.current();
        let (watch, effects) = PermissionWatch::at_launch(permissions, now);
        let welcome = Self {
            ports,
            feedback,
            watch,
            presses: ButtonPresses::default(),
            microphone: MicrophoneRequest::default(),
        };
        let keyboard_requested = effects.contains(&WatchEffect::StartKeyboard);
        welcome.apply(&effects);
        welcome.show_section();
        let opened = if opens_at_launch(&permissions) {
            welcome.ports.display.open(welcome.view());
            WelcomeAtLaunch::Opened
        } else {
            WelcomeAtLaunch::NotOpened
        };
        (
            welcome,
            LaunchReport {
                opened,
                keyboard_requested,
            },
        )
    }

    /// Traite une entrée.
    pub fn handle(&mut self, input: WelcomeInput) {
        let now = self.ports.clock.now();
        match input {
            WelcomeInput::Open => {
                // L'attente d'un geste du contrôle « Raccourci » finit à l'ouverture de l'accueil.
                self.ports.shortcut.cancel_capture();
                self.open(now);
            }
            WelcomeInput::Refresh => self.ports.display.show(self.view()),
            WelcomeInput::SettingsOpened => self.poll(now),
            WelcomeInput::Press(button) => {
                // Un clic sur un bouton de la section met fin à l'attente d'un geste du contrôle « Raccourci ».
                self.ports.shortcut.cancel_capture();
                self.press(button, now);
            }
            WelcomeInput::MicrophoneAnswered(answer) => {
                self.microphone.answered();
                let effects = self.watch.microphone_answered(answer, now);
                self.apply(&effects);
            }
            WelcomeInput::KeyboardOutcome(outcome) => {
                self.watch.keyboard_outcome(outcome.is_ok(), now);
            }
            WelcomeInput::Tick => {
                let effects = self.watch.tick(now);
                self.apply(&effects);
                if self.watch.reads_permissions() {
                    self.poll(now);
                }
            }
        }
    }

    /// La prochaine échéance du suivi des autorisations, s'il y en a une.
    #[must_use]
    pub const fn deadline(&self) -> Option<Moment> {
        self.watch.deadline()
    }

    /// La boucle du fil de l'accueil, après `launch` : attend l'entrée suivante au plus jusqu'à la prochaine
    /// échéance, puis fait passer le temps. Sans échéance, elle attend la prochaine demande. Elle se termine quand la
    /// file se ferme.
    pub fn run(mut self, inputs: Receiver<WelcomeInput>) {
        loop {
            let next = match self.deadline() {
                Some(deadline) => inputs.recv_timeout(deadline.since(self.ports.clock.now())),
                None => inputs.recv().map_err(|_| RecvTimeoutError::Disconnected),
            };
            match next {
                Ok(input) => self.handle(input),
                Err(RecvTimeoutError::Timeout) => self.handle(WelcomeInput::Tick),
                Err(RecvTimeoutError::Disconnected) => return,
            }
        }
    }

    /// Ce que montre l'accueil maintenant : autorisations vues en dernier, « déjà autorisé » et raccourci de dictée en
    /// vigueur lus à cet instant.
    fn view(&self) -> WelcomeView {
        welcome_view(
            &self.watch.permissions(),
            self.ports.settings.accessibility_history(),
            &self.ports.settings.effective_shortcut(),
        )
    }

    /// Montre aux Réglages la section « Autorisations » du moment.
    fn show_section(&self) {
        self.ports.settings.show_permissions(self.view().section());
    }

    /// Une interrogation de macOS.
    fn poll(&mut self, now: Moment) {
        let effects = self.watch.poll(self.ports.permissions.current(), now);
        self.apply(&effects);
    }

    /// Ouvre l'accueil avec la vue du moment : les autorisations sont relues si l'une manquait. La vue montrée à
    /// l'ouverture suffit : aucune mise à jour à part.
    fn open(&mut self, now: Moment) {
        if self.watch.reads_permissions() {
            let effects = self.watch.poll(self.ports.permissions.current(), now);
            let effects: Vec<WatchEffect> = effects
                .into_iter()
                .filter(|effect| *effect != WatchEffect::Show)
                .collect();
            self.apply(&effects);
            // La fenêtre d'accueil montre la vue à l'ouverture ; les Réglages, eux, reçoivent l'état du moment.
            self.show_section();
        }
        self.ports.display.open(self.view());
    }

    /// Un clic : ignoré si la vue du moment n'a plus ce bouton, ou s'il suit de trop près le dernier retenu ; la
    /// demande d'accès au micro n'est faite que si aucune n'attend sa réponse ; une page des Réglages système refusée
    /// par macOS ne change rien (un nouveau clic réessaie).
    fn press(&mut self, button: WelcomeButton, now: Moment) {
        if !self.view().shows(button) || !self.presses.accept(button, now) {
            return;
        }
        match button.page() {
            None => {
                if self.microphone.ask() {
                    let feedback = self.feedback.clone();
                    self.ports.requester.ask_microphone(Box::new(move |answer| {
                        feedback.post(WelcomeInput::MicrophoneAnswered(answer));
                    }));
                }
            }
            Some(page) => match self.ports.opener.open(page) {
                Ok(()) | Err(SystemSettingsUnavailable) => {}
            },
        }
    }

    /// Applique les effets décidés par le suivi, dans l'ordre : l'affichage passe avant l'écriture et la mise en route.
    fn apply(&self, effects: &[WatchEffect]) {
        for effect in effects {
            match effect {
                WatchEffect::Show => {
                    self.ports.display.show(self.view());
                    self.show_section();
                }
                WatchEffect::RememberAccessibility => {
                    // Rien n'est montré quel que soit le résultat (`retenir-fichier-verrouille`).
                    let _outcome: SaveOutcome =
                        self.ports.settings.remember_accessibility_granted();
                }
                WatchEffect::StartKeyboard => {
                    let feedback = self.feedback.clone();
                    self.ports
                        .shortcut
                        .start_listening(Box::new(move |outcome| {
                            feedback.post(WelcomeInput::KeyboardOutcome(outcome));
                        }));
                }
            }
        }
    }
}
