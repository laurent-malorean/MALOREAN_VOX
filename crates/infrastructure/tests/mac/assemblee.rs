//! Appui des tests de niveau 3 : la dictée assemblée comme dans l'application (`WatchShortcut` → `DictationRequests`
//! → `Dictate`), avec la vraie écoute du clavier (`vox-clavier`). Le moteur de dictée est un faux programme `/bin/sh`
//! qui suit le contrat de `vox-moteur` ; l'affichage est un faux qui transmet au test chaque vue du panneau d'écoute
//! et chaque état de l'icône. L'écrivain et la saisie sécurisée sont choisis par le test : réels, ou faux.

use crate::support::{ChannelToggle, SignalingKeyboard, run_listening};
use application::adjust_settings::{AdjustSettings, SettingsPorts};
use application::dictate::{Dictate, DictationPorts};
use application::dictation_requests::DictationRequests;
use application::launch_at_login::LaunchAtLoginRequests;
use application::ports::{
    BeepPlayer, BeepUnavailable, CatalogUnavailable, DictationDisplay, DictationLanguageCatalog,
    DictationToggle, LaunchAtLoginView, MicrophoneCatalog, PermissionsSource, SecureInputState,
    SettingsControl, SettingsDisplay, SettingsView, ShortcutControlView, SystemShortcutCatalog,
    TextWriter,
};
use application::shortcut_requests::ShortcutRequests;
use application::watch_shortcut::{ShortcutChoice, WatchShortcut};
use application::welcome_requests::WelcomeRequests;
use domain::dictation::{Beep, IconState, MicLevel, PanelView};
use domain::permission::{AccessibilityState, PermissionState, Permissions};
use domain::settings::{DictationLanguage, Microphone, TranscribableLanguage};
use domain::shortcut::SystemShortcut;
use domain::welcome::PermissionsSection;
use infrastructure::engine::swift_transcriber::SwiftTranscriber;
use infrastructure::keyboard::swift_keyboard::SwiftKeyboard;
use infrastructure::settings_file::JsonSettingsFile;
use infrastructure::system_clock::SystemClock;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;
use std::time::Duration;

/// Un fichier des réglages absent, dans un dossier de `tmp/` du projet propre à ce processus (jamais celui de
/// l'utilisateur) : les réglages par défaut s'appliquent.
fn no_settings_file() -> JsonSettingsFile {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tmp/tests-assemblee")
        .join(format!("reglages-{}", std::process::id()));
    assert!(
        !dir.exists(),
        "dossier des réglages déjà présent : {}",
        dir.display()
    );
    JsonSettingsFile::in_dir(dir)
}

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

/// Faux moteur de dictée qui fixe `first` à sa première écoute, puis `next` à chacune des suivantes (un fichier
/// témoin propre au test, dans le dossier temporaire des tests, garde la trace de la première).
pub(crate) fn engine_fixing_in_turn(first: &str, next: &str) -> SwiftTranscriber {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let marker = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("moteur-premiere-ecoute-{}-{n}", std::process::id()));
    std::fs::remove_file(&marker).ok();
    let fixed = |text: &str| {
        serde_json::json!({"type": "fixed", "text": text})
            .to_string()
            .replace('\'', r"'\''")
    };
    let script = format!(
        r#"[ "$0" = listen ] || exit 2; if [ -e '{marker}' ]; then m='{next}'; else : > '{marker}'; m='{first}'; fi; printf '%s\n' '{{"type":"listening"}}' "$m"; read order; printf '%s\n' '{{"type":"ended"}}'"#,
        marker = marker.display(),
        next = fixed(next),
        first = fixed(first),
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
    fn connected(&self) -> Vec<Microphone> {
        Vec::new()
    }
}

/// Langue de la voix de test (`say -v Thomas`) : seule langue de dictée du test, et langue préférée du Mac du test.
const FRENCH: &str = "fr-FR";

/// Catalogue des langues de dictée du test : le français seul.
struct FrenchOnly;

impl DictationLanguageCatalog for FrenchOnly {
    fn transcribable(&self) -> Vec<TranscribableLanguage> {
        vec![TranscribableLanguage {
            language: DictationLanguage(FRENCH.to_owned()),
            name: "Français (France)".to_owned(),
        }]
    }
}

/// Aucun raccourci de macOS lu : le test garde « ⌘ droite ».
struct NoSystemShortcut;

impl SystemShortcutCatalog for NoSystemShortcut {
    fn read(&self) -> Result<Vec<SystemShortcut>, CatalogUnavailable> {
        Err(CatalogUnavailable)
    }
}

/// Aucune fenêtre des Réglages dans ce test.
struct NoSettingsWindow;

impl SettingsDisplay for NoSettingsWindow {
    fn show_settings(&self, _view: SettingsView) {}
    fn show_shortcut_control(&self, _view: ShortcutControlView) {}
    fn show_save_failed(&self, _control: SettingsControl) {}
    fn show_saved(&self, _control: SettingsControl) {}
    fn show_launch_at_login(&self, _view: LaunchAtLoginView) {}
    fn show_permissions(&self, _section: PermissionsSection) {}
}

/// Port de la dictée du raccourci : transmet la bascule à la file de la dictée et la signale au test.
struct ToggleBoth(DictationRequests, ChannelToggle);

impl DictationToggle for ToggleBoth {
    fn toggle(&self) {
        self.0.toggle();
        self.1.toggle();
    }
}

/// Le choix du raccourci sans catalogue de macOS ni fenêtre des Réglages : le raccourci en vigueur des `settings`.
fn no_choice(settings: Arc<AdjustSettings>) -> ShortcutChoice {
    let (requests, inputs) = ShortcutRequests::channel();
    ShortcutChoice {
        settings,
        system_shortcuts: Box::new(NoSystemShortcut),
        display: Box::new(NoSettingsWindow),
        requests,
        inputs,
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
        Self::start_with(SwiftKeyboard::vox_clavier(), engine, writer, secure_input)
    }

    /// Comme `start`, avec l'écoute du clavier `keyboard` (par exemple `vox-clavier` lancé avec ses coutures de test).
    pub(crate) fn start_with(
        keyboard: SwiftKeyboard,
        engine: SwiftTranscriber,
        writer: impl FnOnce(&SwiftKeyboard) -> Box<dyn TextWriter + Send>,
        secure_input: Box<dyn SecureInputState + Send>,
    ) -> (Self, u32) {
        let (sender, shown) = channel();
        let (requests, inputs) = DictationRequests::channel();
        let (settings, _) = AdjustSettings::load(
            SettingsPorts {
                store: Box::new(no_settings_file()),
                clock: Box::new(SystemClock::new()),
                languages: Box::new(FrenchOnly),
                microphones: Box::new(NoMicrophone),
                system_shortcuts: Box::new(NoSystemShortcut),
                display: Box::new(NoSettingsWindow),
                launch_at_login: LaunchAtLoginRequests::channel().0,
                welcome: WelcomeRequests::channel().0.feedback(),
            },
            vec![FRENCH.to_owned()],
        );
        let ports = DictationPorts {
            transcriber: Box::new(engine),
            writer: writer(&keyboard),
            secure_input,
            beeps: Box::new(Silent),
            display: Box::new(RecordingDisplay(sender)),
            permissions: Box::new(Granted),
            settings: Arc::clone(&settings),
            clock: Box::new(SystemClock::new()),
        };
        let dictate = Dictate::new(ports, requests.feedback());
        thread::spawn(move || dictate.run(inputs));
        let (started, keyboard_started) = channel();
        let (toggle, toggles) = ChannelToggle::new();
        let keyboard = SignalingKeyboard::new(keyboard, started);
        let shortcut_requests = requests.clone();
        let choice = no_choice(Arc::clone(&settings));
        thread::spawn(move || {
            run_listening(WatchShortcut::choosing(
                choice,
                keyboard,
                ToggleBoth(shortcut_requests, toggle),
                SystemClock::new(),
            ))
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
