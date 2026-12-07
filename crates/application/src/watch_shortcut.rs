//! Cas d'usage `WatchShortcut` : reconnaître le raccourci de dictée dans les événements du clavier de tout le Mac, et
//! envoyer une demande de bascule au port de la dictée pour chaque reconnaissance ; dans les Réglages, attendre un
//! geste du contrôle « Raccourci » et en faire le raccourci de dictée.
//!
//! Une seule file d'entrée (`ShortcutInput`) : les événements du clavier, transmis par un fil court à chaque
//! démarrage de l'écoute, et les demandes du contrôle « Raccourci » y arrivent dans l'ordre, et ce seul fil les
//! traite.

use crate::adjust_settings::AdjustSettings;
use crate::ports::{
    Clock, DictationToggle, KeyboardEvents, KeyboardSignal, KeyboardUnavailable, Moment,
    SettingsDisplay, SystemShortcutCatalog,
};
use crate::ports::{ShortcutControlState, ShortcutControlView, ShortcutNotice};
use crate::shortcut_requests::{ListeningDone, ShortcutInput, ShortcutRequests};
use domain::keyboard::{KeyTime, KeyboardEvent};
use domain::shortcut::{
    CaptureStep, DEFAULT_SHORTCUT, DictationShortcut, Recognition, ShortcutCapture,
    ShortcutDetector, ShortcutRefusal, SystemShortcut, is_taken_by_macos,
};
use std::collections::VecDeque;
use std::fmt;
use std::sync::Arc;
use std::sync::mpsc::Receiver;
use std::thread;
use std::time::Duration;

/// Attente avant de relancer l'écoute du clavier arrêtée.
pub const RESTART_DELAY: Duration = Duration::from_secs(1);
/// Relances permises dans la fenêtre glissante `RESTART_WINDOW`.
pub const MAX_RESTARTS_PER_WINDOW: usize = 3;
/// Fenêtre glissante des relances.
pub const RESTART_WINDOW: Duration = Duration::from_secs(60);

/// Fin de la surveillance du raccourci de dictée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WatchEnded {
    /// L'écoute du clavier s'est arrêtée trop souvent : elle n'est plus relancée.
    GaveUp {
        /// Relances dans la fenêtre au moment d'abandonner.
        restarts: usize,
    },
    /// La file du raccourci est fermée : plus personne ne peut rien demander.
    Closed,
}

/// L'état de l'écoute du clavier, tenu par `WatchShortcut`, son seul propriétaire.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ListeningState {
    /// Arrêtée : jamais mise en route, ou mise en route ratée.
    Off,
    /// En route, relancée après chaque arrêt.
    On,
    /// Abandonnée après trop de relances.
    GaveUp,
}

/// Ce qu'il faut pour choisir le raccourci de dictée dans les Réglages.
pub struct ShortcutChoice {
    /// Les réglages : raccourci en vigueur au départ, enregistrement du raccourci choisi.
    pub settings: Arc<AdjustSettings>,
    /// Catalogue des raccourcis de macOS, lu au début de chaque attente d'un geste.
    pub system_shortcuts: Box<dyn SystemShortcutCatalog + Send>,
    /// Affichage des Réglages : état du contrôle « Raccourci ».
    pub display: Box<dyn SettingsDisplay + Send>,
    /// L'envoyeur de la file du raccourci (pour les événements du clavier).
    pub requests: ShortcutRequests,
    /// La file du raccourci.
    pub inputs: Receiver<ShortcutInput>,
}

impl fmt::Debug for ShortcutChoice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ShortcutChoice").finish_non_exhaustive()
    }
}

struct Choosing {
    settings: Arc<AdjustSettings>,
    system_shortcuts: Box<dyn SystemShortcutCatalog + Send>,
    display: Box<dyn SettingsDisplay + Send>,
}

/// Ce que fait la surveillance des événements du clavier.
#[derive(Debug)]
enum WatchMode {
    /// Elle reconnaît le raccourci de dictée.
    Watching,
    /// Le contrôle « Raccourci » attend un geste : aucun événement ne va au détecteur du raccourci, la dictée ne
    /// bascule pas. `taken` : les raccourcis de macOS lus au début de l'attente.
    Capturing {
        capture: ShortcutCapture,
        taken: Vec<SystemShortcut>,
    },
}

/// Surveille le raccourci de dictée.
pub struct WatchShortcut<K, T, C> {
    shortcut: DictationShortcut,
    detector: ShortcutDetector,
    mode: WatchMode,
    listening: ListeningState,
    keyboard: K,
    toggle: T,
    clock: C,
    requests: ShortcutRequests,
    inputs: Receiver<ShortcutInput>,
    choosing: Option<Choosing>,
}

impl<K, T, C> fmt::Debug for WatchShortcut<K, T, C> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WatchShortcut")
            .field("shortcut", &self.shortcut)
            .field("mode", &self.mode)
            .finish_non_exhaustive()
    }
}

impl<K: KeyboardEvents, T: DictationToggle, C: Clock> WatchShortcut<K, T, C> {
    /// Surveille `shortcut` dans l'écoute du clavier `keyboard`, sans Réglages : aucun geste n'est attendu.
    #[must_use]
    pub fn new(shortcut: DictationShortcut, keyboard: K, toggle: T, clock: C) -> Self {
        let (requests, inputs) = ShortcutRequests::channel();
        Self {
            shortcut,
            detector: ShortcutDetector::new(shortcut),
            mode: WatchMode::Watching,
            listening: ListeningState::Off,
            keyboard,
            toggle,
            clock,
            requests,
            inputs,
            choosing: None,
        }
    }

    /// Surveille le raccourci en vigueur des réglages de `choice`, et le change par le contrôle « Raccourci ».
    #[must_use]
    pub fn choosing(choice: ShortcutChoice, keyboard: K, toggle: T, clock: C) -> Self {
        let ShortcutChoice {
            settings,
            system_shortcuts,
            display,
            requests,
            inputs,
        } = choice;
        let shortcut = settings.effective_shortcut();
        Self {
            shortcut,
            detector: ShortcutDetector::new(shortcut),
            mode: WatchMode::Watching,
            listening: ListeningState::Off,
            keyboard,
            toggle,
            clock,
            requests,
            inputs,
            choosing: Some(Choosing {
                settings,
                system_shortcuts,
                display,
            }),
        }
    }

    /// L'envoyeur de la file du raccourci.
    #[must_use]
    pub fn requests(&self) -> ShortcutRequests {
        self.requests.clone()
    }

    /// Surveille jusqu'à l'abandon. L'écoute du clavier n'est mise en route que sur `ShortcutInput::StartListening` ;
    /// les demandes du contrôle « Raccourci » sont servies avec ou sans elle. Une fois mise en route, chaque arrêt de
    /// l'écoute du clavier (ou échec de sa relance) oublie la pression en cours et la relance après `RESTART_DELAY`, au
    /// plus `MAX_RESTARTS_PER_WINDOW` fois par `RESTART_WINDOW`.
    pub fn run(mut self) -> WatchEnded {
        let mut restarts: VecDeque<Moment> = VecDeque::new();
        while let Ok(input) = self.inputs.recv() {
            match input {
                ShortcutInput::StartListening(done) => self.start_listening(done),
                ShortcutInput::Keyboard(KeyboardSignal::Event(event)) => self.on_event(&event),
                ShortcutInput::Keyboard(KeyboardSignal::Stopped) => {
                    if let Some(ended) = self.restart(&mut restarts) {
                        return ended;
                    }
                }
                ShortcutInput::BeginCapture { since } => self.begin_capture(since),
                ShortcutInput::CancelCapture => self.cancel_capture(),
                ShortcutInput::RestoreDefault => self.accept(DEFAULT_SHORTCUT),
            }
        }
        WatchEnded::Closed
    }

    /// Met en route l'écoute du clavier si elle est arrêtée ; en route ou abandonnée, ne fait rien.
    fn start_listening(&mut self, done: ListeningDone) {
        let outcome = match self.listening {
            ListeningState::Off => self.start_keyboard(),
            ListeningState::On | ListeningState::GaveUp => Ok(()),
        };
        done(outcome);
    }

    /// Démarre l'écoute du clavier et recopie ses signaux dans la file du raccourci par un fil court.
    fn start_keyboard(&mut self) -> Result<(), KeyboardUnavailable> {
        let signals = self.keyboard.start()?;
        self.listening = ListeningState::On;
        let requests = self.requests.clone();
        thread::spawn(move || forward(&signals, &requests));
        Ok(())
    }

    /// L'écoute du clavier s'est arrêtée : relance après `RESTART_DELAY`, un échec de relance valant un arrêt, ou
    /// abandon quand les relances de la fenêtre sont épuisées.
    fn restart(&mut self, restarts: &mut VecDeque<Moment>) -> Option<WatchEnded> {
        loop {
            self.detector.reset();
            let now = self.clock.now();
            restarts.retain(|at| now.since(*at) < RESTART_WINDOW);
            if restarts.len() >= MAX_RESTARTS_PER_WINDOW {
                self.listening = ListeningState::GaveUp;
                return Some(WatchEnded::GaveUp {
                    restarts: restarts.len(),
                });
            }
            self.clock.wait(RESTART_DELAY);
            restarts.push_back(self.clock.now());
            if self.start_keyboard().is_ok() {
                return None;
            }
        }
    }

    fn on_event(&mut self, event: &KeyboardEvent) {
        match &mut self.mode {
            WatchMode::Watching => {
                if self.detector.on_event(event) == Recognition::Toggle {
                    self.toggle.toggle();
                }
            }
            WatchMode::Capturing { capture, taken } => match capture.on_event(event) {
                CaptureStep::Pending => {}
                CaptureStep::Gesture(Err(refusal)) => self.refuse(refusal),
                CaptureStep::Gesture(Ok(shortcut)) if is_taken_by_macos(&shortcut, taken) => {
                    self.refuse(ShortcutRefusal::TakenByMacos);
                }
                CaptureStep::Gesture(Ok(shortcut)) => self.accept(shortcut),
            },
        }
    }

    /// Le contrôle « Raccourci » attend un geste depuis `since` ; un catalogue des raccourcis de macOS illisible ne
    /// prend aucun raccourci.
    fn begin_capture(&mut self, since: KeyTime) {
        let Some(choosing) = &self.choosing else {
            return;
        };
        let taken = choosing.system_shortcuts.read().unwrap_or_default();
        self.mode = WatchMode::Capturing {
            capture: ShortcutCapture::new(since),
            taken,
        };
        self.detector.reset();
        self.show_waiting(None);
    }

    /// Fin de l'attente sans choix : le raccourci ne change pas, le contrôle revient au repos, sans message.
    fn cancel_capture(&mut self) {
        if let (WatchMode::Capturing { .. }, Some(choosing)) = (&self.mode, &self.choosing) {
            choosing.display.show_shortcut_control(ShortcutControlView {
                shortcut: self.shortcut,
                state: ShortcutControlState::Showing,
                notice: None,
            });
            self.mode = WatchMode::Watching;
        }
    }

    fn refuse(&self, refusal: ShortcutRefusal) {
        self.show_waiting(Some(ShortcutNotice::Refused(refusal)));
    }

    fn show_waiting(&self, notice: Option<ShortcutNotice>) {
        if let Some(choosing) = &self.choosing {
            choosing.display.show_shortcut_control(ShortcutControlView {
                shortcut: self.shortcut,
                state: ShortcutControlState::Waiting,
                notice,
            });
        }
    }

    /// `shortcut` devient le raccourci de dictée : il s'applique avant tout événement suivant, l'attente finit, et
    /// les réglages l'enregistrent et le montrent.
    fn accept(&mut self, shortcut: DictationShortcut) {
        let Some(choosing) = &self.choosing else {
            return;
        };
        self.shortcut = shortcut;
        self.detector = ShortcutDetector::new(shortcut);
        self.mode = WatchMode::Watching;
        choosing.settings.shortcut_chosen(shortcut);
    }
}

/// Transmet les signaux d'un démarrage de l'écoute du clavier dans la file du raccourci, jusqu'à l'arrêt ; un canal
/// fermé sans arrêt vaut un arrêt.
fn forward(signals: &Receiver<KeyboardSignal>, requests: &ShortcutRequests) {
    for signal in signals {
        requests.keyboard(signal);
        if signal == KeyboardSignal::Stopped {
            return;
        }
    }
    requests.keyboard(KeyboardSignal::Stopped);
}
