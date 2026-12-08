//! Banc d'essai du cas d'usage `Welcome` : l'accueil, sa file d'entrée et ses faux ports ; les réglages réels chargés
//! d'un faux Mac ; la dictée réelle (`Dictate`) et ses faux, dont l'affichage pose une demande d'ouverture dans la
//! file de l'accueil comme l'adaptateur réel ; la file du raccourci, dont le banc répond lui-même aux demandes de mise
//! en route de l'écoute du clavier (ou qu'un test confie à une surveillance du raccourci réelle). Chaque geste passe
//! par les files, puis le banc les vide dans l'ordre.

use crate::fakes::{
    DictationPermissions, FakePermissionRequester, FakePermissions, FakeSystemSettingsOpener,
    FakeWelcomeDisplay, LONGEST_WAIT, permissions,
};
use crate::faux_dictee::{
    FakeBeeps, FakeClock, FakeDisplay, FakeEngine, FakeSecureInput, FakeWriter,
};
use crate::faux_reglages::Mac;
use application::adjust_settings::AdjustSettings;
use application::dictate::{Dictate, DictationPorts};
use application::dictation_requests::{DictationInput, DictationRequests};
use application::ports::{DictationDisplay, DictationToggle, KeyboardUnavailable};
use application::shortcut_requests::{ShortcutInput, ShortcutRequests};
use application::welcome::{LaunchReport, Welcome, WelcomePorts};
use application::welcome_requests::{WelcomeInput, WelcomeRequests};
use domain::dictation::{IconState, MicLevel, PanelView};
use domain::permission::{AccessibilityState, PermissionState, Permissions};
use domain::shortcut::DictationShortcut;
use domain::welcome::{PermissionsSection, WelcomeButton, WelcomeView};
use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::mpsc::Receiver;

/// Micro jamais demandé, accessibilité non accordée : première installation.
pub(crate) const NOTHING_GRANTED: Permissions =
    permissions(PermissionState::NeverAsked, AccessibilityState::NotGranted);

/// Micro accordé, accessibilité non accordée.
pub(crate) const MICROPHONE_ONLY: Permissions =
    permissions(PermissionState::Granted, AccessibilityState::NotGranted);

/// Les deux autorisations accordées.
pub(crate) const ALL_GRANTED: Permissions =
    permissions(PermissionState::Granted, AccessibilityState::Granted);

/// Le raccourci de dictée écrit `text` comme dans le fichier des réglages.
pub(crate) fn shortcut(text: &str) -> DictationShortcut {
    DictationShortcut::from_stored(text).expect(text)
}

/// Affichage de la dictée : note chaque appel, et pose une demande d'ouverture dans la file de l'accueil à chaque
/// `open_welcome`, comme l'adaptateur réel.
#[derive(Debug)]
struct OpeningDisplay {
    inner: FakeDisplay,
    welcome: WelcomeRequests,
}

impl DictationDisplay for OpeningDisplay {
    fn show_panel(&self, view: PanelView) {
        self.inner.show_panel(view);
    }

    fn show_level(&self, level: MicLevel) {
        self.inner.show_level(level);
    }

    fn show_icon(&self, state: IconState) {
        self.inner.show_icon(state);
    }

    fn open_welcome(&self) {
        self.inner.open_welcome();
        self.welcome.open();
    }

    fn open_settings(&self) {
        self.inner.open_settings();
    }

    fn quit_application(&self) {
        self.inner.quit_application();
    }
}

/// Le Mac du test avant le lancement : autorisations, faux du système, fichier des réglages.
#[derive(Debug, Clone)]
pub(crate) struct Bench {
    pub(crate) permissions: FakePermissions,
    pub(crate) requester: FakePermissionRequester,
    pub(crate) opener: FakeSystemSettingsOpener,
    pub(crate) display: FakeWelcomeDisplay,
    pub(crate) clock: FakeClock,
    pub(crate) mac: Mac,
    /// Réponses aux demandes de mise en route de l'écoute du clavier, dans l'ordre ; ensuite, toujours `Ok`.
    pub(crate) keyboard_outcomes: VecDeque<Result<(), KeyboardUnavailable>>,
}

impl Bench {
    /// Aucun fichier des réglages, autorisations `current`, horloge à 0.
    pub(crate) fn new(current: Permissions) -> Self {
        Self::on(Mac::without_file(), current)
    }

    /// Les réglages de `mac`, autorisations `current`, horloge à 0.
    pub(crate) fn on(mac: Mac, current: Permissions) -> Self {
        let permissions = FakePermissions::new(current);
        Self {
            requester: FakePermissionRequester::new(permissions.clone()),
            permissions,
            opener: FakeSystemSettingsOpener::default(),
            display: FakeWelcomeDisplay::default(),
            clock: FakeClock::default(),
            mac,
            keyboard_outcomes: VecDeque::new(),
        }
    }

    /// Les `failures` premières mises en route de l'écoute du clavier échouent.
    pub(crate) fn keyboard_failing(mut self, failures: usize) -> Self {
        self.keyboard_outcomes = (0..failures).map(|_| Err(KeyboardUnavailable)).collect();
        self
    }

    /// L'application se lance : réglages chargés, dictée prête, accueil lancé ; les files sont vidées.
    pub(crate) fn launch(&self) -> Rig {
        let mut mac = self.mac.clone();
        let (requests, inputs) = WelcomeRequests::channel();
        let (dictation_requests, dictation_inputs) = DictationRequests::channel();
        mac.welcome = requests.feedback();
        let (settings, _) = mac.launch();
        let engine = FakeEngine::new(self.clock.clone());
        let writer = FakeWriter::default();
        let dictation_display = FakeDisplay::default();
        let dictate = Dictate::new(
            DictationPorts {
                transcriber: Box::new(engine.clone()),
                writer: Box::new(writer.clone()),
                secure_input: Box::new(FakeSecureInput::default()),
                beeps: Box::new(FakeBeeps::default()),
                display: Box::new(OpeningDisplay {
                    inner: dictation_display.clone(),
                    welcome: requests.clone(),
                }),
                permissions: Box::new(DictationPermissions(self.permissions.clone())),
                settings: Arc::clone(&settings),
                clock: Box::new(self.clock.clone()),
            },
            dictation_requests.feedback(),
        );
        let (shortcut, shortcut_inputs) = ShortcutRequests::channel();
        let ports = WelcomePorts {
            permissions: Box::new(self.permissions.clone()),
            requester: Box::new(self.requester.clone()),
            opener: Box::new(self.opener.clone()),
            display: Box::new(self.display.clone()),
            clock: Box::new(self.clock.clone()),
            settings: Arc::clone(&settings),
            shortcut: shortcut.clone(),
        };
        let (welcome, report) = Welcome::launch(ports, requests.feedback());
        let mut rig = Rig {
            welcome,
            report,
            requests,
            inputs,
            settings,
            dictate,
            dictation_requests,
            dictation_inputs,
            dictation_display,
            engine,
            writer,
            shortcut,
            shortcut_inputs: Some(shortcut_inputs),
            keyboard_outcomes: self.keyboard_outcomes.clone(),
            keyboard_starts_ms: Vec::new(),
            bench: self.clone(),
        };
        rig.pump();
        rig
    }
}

/// L'accueil prêt à tourner sur son propre fil, sa file, ses demandes, la file du raccourci et les faux.
#[derive(Debug)]
pub(crate) struct ThreadParts {
    pub(crate) welcome: Welcome,
    pub(crate) inputs: Receiver<WelcomeInput>,
    pub(crate) requests: WelcomeRequests,
    pub(crate) shortcut_inputs: Receiver<ShortcutInput>,
    pub(crate) bench: Bench,
}

/// L'application lancée.
#[derive(Debug)]
pub(crate) struct Rig {
    pub(crate) welcome: Welcome,
    pub(crate) report: LaunchReport,
    pub(crate) requests: WelcomeRequests,
    pub(crate) inputs: Receiver<WelcomeInput>,
    pub(crate) settings: Arc<AdjustSettings>,
    pub(crate) dictate: Dictate,
    pub(crate) dictation_requests: DictationRequests,
    pub(crate) dictation_inputs: Receiver<DictationInput>,
    pub(crate) dictation_display: FakeDisplay,
    pub(crate) engine: FakeEngine,
    pub(crate) writer: FakeWriter,
    pub(crate) shortcut: ShortcutRequests,
    /// La file du raccourci, lue par le banc ; aucune une fois confiée à une surveillance du raccourci réelle.
    shortcut_inputs: Option<Receiver<ShortcutInput>>,
    keyboard_outcomes: VecDeque<Result<(), KeyboardUnavailable>>,
    /// Heures (horloge de test) des demandes de mise en route de l'écoute du clavier reçues par le banc.
    pub(crate) keyboard_starts_ms: Vec<u64>,
    pub(crate) bench: Bench,
}

impl Rig {
    /// Vide les files dans l'ordre (raccourci, dictée, accueil) jusqu'à ce qu'elles soient toutes vides. Le banc
    /// répond à chaque demande de mise en route de l'écoute du clavier.
    pub(crate) fn pump(&mut self) {
        loop {
            let mut busy = false;
            let starts: Vec<ShortcutInput> = self
                .shortcut_inputs
                .as_ref()
                .map(|inputs| inputs.try_iter().collect())
                .unwrap_or_default();
            for input in starts {
                busy = true;
                match input {
                    ShortcutInput::StartListening(done) => {
                        self.keyboard_starts_ms.push(self.bench.clock.now_ms());
                        done(self.keyboard_outcomes.pop_front().unwrap_or(Ok(())));
                    }
                    ShortcutInput::CancelCapture => {}
                    other => panic!(
                        "l'accueil ne pose que des mises en route et des fins d'attente : {other:?}"
                    ),
                }
            }
            while let Ok(input) = self.dictation_inputs.try_recv() {
                busy = true;
                self.dictate.handle(input);
            }
            while let Ok(input) = self.inputs.try_recv() {
                busy = true;
                self.welcome.handle(input);
            }
            if !busy {
                return;
            }
        }
    }

    /// Confie la file du raccourci à une surveillance du raccourci réelle : le banc n'y répond plus.
    pub(crate) fn take_shortcut_inputs(&mut self) -> Receiver<ShortcutInput> {
        self.shortcut_inputs
            .take()
            .expect("file du raccourci encore au banc")
    }

    /// Traite les entrées posées par un autre fil jusqu'à ce que l'accueil ait une échéance ; chaque entrée est
    /// attendue au plus `LONGEST_WAIT`.
    pub(crate) fn wait_for_deadline(&mut self) {
        self.pump();
        while self.welcome.deadline().is_none() {
            let input = self
                .inputs
                .recv_timeout(LONGEST_WAIT)
                .expect("une réponse arrive dans la file de l'accueil");
            self.welcome.handle(input);
            self.pump();
        }
    }

    /// L'horloge de test avance jusqu'à `ms`, en passant par chaque échéance de l'accueil, comme le fil de l'accueil.
    pub(crate) fn at_ms(&mut self, ms: u64) {
        while let Some(deadline) = self.welcome.deadline().filter(|due| due.as_millis() <= ms) {
            self.bench.clock.set_ms(deadline.as_millis());
            self.welcome.handle(WelcomeInput::Tick);
            self.pump();
        }
        self.bench.clock.set_ms(ms);
    }

    /// L'horloge de test avance de `ms`.
    pub(crate) fn wait_ms(&mut self, ms: u64) {
        let now = self.bench.clock.now_ms();
        self.at_ms(now + ms);
    }

    /// Un clic sur `button` dans l'accueil.
    pub(crate) fn press(&mut self, button: WelcomeButton) {
        self.requests.press(button);
        self.pump();
    }

    /// L'utilisateur ferme l'accueil.
    pub(crate) fn close(&self) {
        self.bench.display.close();
    }

    /// « Accueil » dans le menu de l'icône.
    pub(crate) fn open_from_menu(&mut self) {
        self.dictation_requests.open_welcome();
        self.pump();
    }

    /// L'utilisateur ouvre les Réglages : la fenêtre demande aux réglages de montrer leur contenu à jour.
    pub(crate) fn open_settings(&mut self) {
        self.settings.opened();
        self.pump();
    }

    /// La dernière section « Autorisations » reçue par les Réglages.
    pub(crate) fn section(&self) -> PermissionsSection {
        *self
            .bench
            .mac
            .display
            .sections()
            .last()
            .expect("les Réglages ont reçu la section")
    }

    /// Les sections « Autorisations » reçues par les Réglages, dans l'ordre.
    pub(crate) fn sections(&self) -> Vec<PermissionsSection> {
        self.bench.mac.display.sections()
    }

    /// L'utilisateur tapote le raccourci de dictée.
    pub(crate) fn tap(&mut self) {
        self.dictation_requests.toggle();
        self.pump();
    }

    /// « Démarrer la dictée » dans le menu de l'icône.
    pub(crate) fn menu_start(&mut self) {
        self.dictation_requests.start();
        self.pump();
    }

    /// Ce que montre l'accueil.
    pub(crate) fn view(&self) -> WelcomeView {
        self.bench.display.view()
    }

    /// L'accueil et ses files, pour le faire tourner sur son propre fil ; tout le reste du banc disparaît (dictée et
    /// son affichage compris), pour que la file de l'accueil se ferme avec la dernière copie rendue de ses demandes.
    pub(crate) fn into_thread_parts(mut self) -> ThreadParts {
        let shortcut_inputs = self.take_shortcut_inputs();
        ThreadParts {
            welcome: self.welcome,
            inputs: self.inputs,
            requests: self.requests,
            shortcut_inputs,
            bench: self.bench,
        }
    }

    /// Lectures de l'état des autorisations.
    pub(crate) fn reads(&self) -> usize {
        self.bench.permissions.reads()
    }
}
