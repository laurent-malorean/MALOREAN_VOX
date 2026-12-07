//! Appui des tests de niveau 3 : la dictée assemblée comme dans l'application (`WatchShortcut` → `DictationRequests`
//! → `Dictate`), avec la vraie écoute du clavier (`vox-clavier`). Le moteur de dictée est un faux programme `/bin/sh`
//! qui suit le contrat de `vox-moteur` ; l'affichage est un faux qui transmet au test chaque vue du panneau d'écoute
//! et chaque état de l'icône. L'écrivain et la saisie sécurisée sont choisis par le test : réels, ou faux.

use crate::support::{ChannelToggle, SignalingKeyboard};
use application::dictate::{Dictate, DictationPorts};
use application::dictation_requests::DictationRequests;
use application::ports::{
    BeepPlayer, BeepUnavailable, DictationDisplay, DictationToggle, MicrophoneCatalog,
    PermissionsSource, SecureInputState, TextWriter,
};
use application::watch_shortcut::WatchShortcut;
use domain::dictation::{Beep, IconState, MicLevel, PanelView};
use domain::permission::{AccessibilityState, PermissionState, Permissions};
use domain::settings::MicrophoneId;
use domain::shortcut::DEFAULT_SHORTCUT;
use infrastructure::default_settings::DefaultSettings;
use infrastructure::engine::swift_transcriber::SwiftTranscriber;
use infrastructure::keyboard::swift_keyboard::SwiftKeyboard;
use infrastructure::system_clock::SystemClock;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;
use std::time::Duration;

/// Attente maximale d'un changement montré après une demande.
pub(crate) const ON_SCREEN: Duration = Duration::from_secs(5);
/// Attente maximale de la fin d'une écriture (délai de l'écriture du cas d'usage).
pub(crate) const WRITING_LIMIT: Duration = Duration::from_secs(30);

/// Faux moteur de dictée : écoute, fixe `fixed`, puis attend l'ordre d'arrêt et finit.
pub(crate) fn engine_fixing(fixed: &str) -> SwiftTranscriber {
    let message = serde_json::json!({"type": "fixed", "text": fixed}).to_string();
    let script = format!(
        r#"[ "$0" = listen ] || exit 2; printf '%s\n' '{{"type":"listening"}}' '{}'; read order; printf '%s\n' '{{"type":"ended"}}'"#,
        message.replace('\'', r"'\''")
    );
    SwiftTranscriber::with_program("/bin/sh", ["-c".to_owned(), script])
}

/// Ce que l'affichage a montré.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Shown {
    Panel(PanelView),
    Icon(IconState),
}

/// Affichage qui transmet chaque vue du panneau d'écoute et chaque état de l'icône au test.
struct RecordingDisplay(Sender<Shown>);

impl DictationDisplay for RecordingDisplay {
    fn show_panel(&self, view: PanelView) {
        self.0.send(Shown::Panel(view)).ok();
    }
    fn show_level(&self, _level: MicLevel) {}
    fn show_icon(&self, state: IconState) {
        self.0.send(Shown::Icon(state)).ok();
    }
    fn open_welcome(&self) {}
    fn open_settings(&self) {}
    fn quit_application(&self) {}
}

struct Silent;

impl BeepPlayer for Silent {
    fn play(&self, _beep: Beep) -> Result<(), BeepUnavailable> {
        Ok(())
    }
}

struct Granted;

impl PermissionsSource for Granted {
    fn current(&self) -> Permissions {
        Permissions {
            microphone: PermissionState::Granted,
            accessibility: AccessibilityState::Granted,
        }
    }
}

struct NoMicrophone;

impl MicrophoneCatalog for NoMicrophone {
    fn connected(&self) -> Vec<MicrophoneId> {
        Vec::new()
    }
}

/// Port de la dictée du raccourci : transmet la bascule à la file de la dictée et la signale au test.
struct ToggleBoth(DictationRequests, ChannelToggle);

impl DictationToggle for ToggleBoth {
    fn toggle(&self) {
        self.0.toggle();
        self.1.toggle();
    }
}

/// La dictée assemblée en cours.
pub(crate) struct Assembled {
    /// Les demandes, comme celles du menu de l'icône.
    pub(crate) requests: DictationRequests,
    /// Ce que l'affichage montre.
    pub(crate) shown: Receiver<Shown>,
    /// Chaque bascule demandée par le raccourci de dictée.
    pub(crate) toggles: Receiver<()>,
    /// L'identifiant de `vox-clavier` à chacun de ses démarrages.
    pub(crate) keyboard_started: Receiver<u32>,
}

impl Assembled {
    /// Assemble la dictée : le moteur `engine`, l'écrivain rendu par `writer` (qui peut prendre celui de l'écoute du
    /// clavier), la saisie sécurisée `secure_input`. Rend la main une fois l'écoute du clavier démarrée.
    pub(crate) fn start(
        engine: SwiftTranscriber,
        writer: impl FnOnce(&SwiftKeyboard) -> Box<dyn TextWriter + Send>,
        secure_input: Box<dyn SecureInputState + Send>,
    ) -> (Self, u32) {
        let keyboard = SwiftKeyboard::vox_clavier();
        let (sender, shown) = channel();
        let (requests, inputs) = DictationRequests::channel();
        let ports = DictationPorts {
            transcriber: Box::new(engine),
            writer: writer(&keyboard),
            secure_input,
            beeps: Box::new(Silent),
            display: Box::new(RecordingDisplay(sender)),
            permissions: Box::new(Granted),
            settings: Box::new(DefaultSettings),
            microphones: Box::new(NoMicrophone),
            clock: Box::new(SystemClock::new()),
        };
        let dictate = Dictate::new(ports, requests.feedback());
        thread::spawn(move || dictate.run(inputs));
        let (started, keyboard_started) = channel();
        let (toggle, toggles) = ChannelToggle::new();
        let keyboard = SignalingKeyboard::new(keyboard, started);
        let shortcut_requests = requests.clone();
        thread::spawn(move || {
            WatchShortcut::new(
                DEFAULT_SHORTCUT,
                keyboard,
                ToggleBoth(shortcut_requests, toggle),
                SystemClock::new(),
            )
            .run()
        });
        let first = keyboard_started
            .recv_timeout(Duration::from_secs(10))
            .expect("écoute du clavier démarrée");
        (
            Self {
                requests,
                shown,
                toggles,
                keyboard_started,
            },
            first,
        )
    }

    /// Attend `wanted` parmi ce que l'affichage montre ; rend ce qui a été montré avant lui.
    pub(crate) fn wait_for(&self, wanted: &Shown, timeout: Duration) -> Vec<Shown> {
        let mut before = Vec::new();
        loop {
            let shown = self
                .shown
                .recv_timeout(timeout)
                .unwrap_or_else(|_| panic!("{wanted:?} attendu après {before:?}"));
            if shown == *wanted {
                return before;
            }
            before.push(shown);
        }
    }

    /// Demande le démarrage (menu de l'icône) et attend l'écoute.
    pub(crate) fn start_listening(&self) {
        self.requests.start();
        self.wait_for(&Shown::Panel(PanelView::Listening), ON_SCREEN);
    }

    /// Demande l'arrêt (menu de l'icône) et attend la fin de l'écriture (icône au repos) ; rend ce qui a été montré
    /// entre les deux.
    pub(crate) fn stop_and_wait_idle(&self) -> Vec<Shown> {
        self.requests.stop();
        self.wait_for(&Shown::Icon(IconState::Idle), WRITING_LIMIT)
    }
}
