//! Binaire de MALOREAN_VOX : assemble les adaptateurs et l'interface, puis lance l'application.
//!
//! Cinq fils : le fil principal fait tourner AppKit (panneau d'écoute, icône et menu, fenêtres des Réglages et de
//! l'accueil) ; le fil de la dictée fait tourner le cas d'usage `Dictate` ; le fil du raccourci fait tourner
//! `WatchShortcut`, qui reconnaît le raccourci en vigueur, attend le geste du contrôle « Raccourci » et met en route
//! l'écoute du clavier quand l'accueil le demande ; le fil de l'accueil fait tourner `Welcome`, lancé avant les autres
//! (ouverture au lancement, suivi des autorisations) ; le fil du lancement à l'ouverture de session fait tourner
//! `SwitchLaunchAtLogin`. Le raccourci et le menu posent leurs demandes dans la même file, lue par le seul fil de la
//! dictée ; une demande de dictée refusée et « Ouvrir l'accueil » des Réglages posent l'ouverture dans la file de
//! l'accueil. L'écrivain passe par le `vox-clavier` de l'écoute du clavier ; la saisie sécurisée est lue par un
//! `vox-clavier secure-input` court. Aucune règle ici.

use application::adjust_settings::{AdjustSettings, SettingsPorts};
use application::dictate::{Dictate, DictationPorts};
use application::dictation_requests::DictationRequests;
use application::launch_at_login::{LaunchAtLoginRequests, SwitchLaunchAtLogin};
use application::shortcut_requests::ShortcutRequests;
use application::watch_shortcut::{ShortcutChoice, WatchShortcut};
use application::welcome::{Welcome, WelcomePorts};
use application::welcome_requests::{WelcomeFeedback, WelcomeRequests};
use infrastructure::engine::swift_languages::SwiftLanguageCatalog;
use infrastructure::engine::swift_microphones::SwiftMicrophoneCatalog;
use infrastructure::engine::swift_transcriber::SwiftTranscriber;
use infrastructure::keyboard::swift_keyboard::SwiftKeyboard;
use infrastructure::keyboard::swift_secure_input::SwiftSecureInput;
use infrastructure::keyboard::swift_system_shortcuts::SwiftSystemShortcutCatalog;
use infrastructure::settings_file::JsonSettingsFile;
use infrastructure::system_clock::SystemClock;
use macos::application::{accessory_application, interface_language, preferred_languages};
use macos::beep_player::SystemBeepPlayer;
use macos::display::{AppKitDisplay, AppKitSettingsDisplay, AppKitWelcomeDisplay};
#[cfg(not(feature = "couture-audio"))]
use macos::launch_at_login::SystemLaunchAtLogin;
use macos::permissions::{SystemPermissionRequester, SystemPermissions};
use macos::settings_window::SettingsInputs;
use macos::system_settings::WorkspaceSystemSettings;
use macos::texts::Texts;
use objc2::MainThreadMarker;
use std::sync::Arc;
use std::thread;

/// Le moteur de dictée : `vox-moteur` du paquet.
#[cfg(not(feature = "couture-audio"))]
fn transcriber() -> SwiftTranscriber {
    SwiftTranscriber::vox_moteur()
}

/// Le moteur de dictée de l'application d'essai : un autre programme du paquet si `MALOREAN_VOX_MOTEUR` le nomme, et
/// le fichier audio de `MALOREAN_VOX_FICHIER_AUDIO` à la place du micro s'il est donné.
#[cfg(feature = "couture-audio")]
fn transcriber() -> SwiftTranscriber {
    let engine = match std::env::var_os("MALOREAN_VOX_MOTEUR") {
        Some(name) => {
            let name = name.to_string_lossy().into_owned();
            let program =
                infrastructure::programs::installed_program(&name, std::path::Path::new(&name));
            SwiftTranscriber::with_program(program, Vec::<std::ffi::OsString>::new())
        }
        None => SwiftTranscriber::vox_moteur(),
    };
    match std::env::var_os("MALOREAN_VOX_FICHIER_AUDIO") {
        Some(file) => engine.with_audio_file(file),
        None => engine,
    }
}

/// Le fichier des réglages de l'utilisateur.
#[cfg(not(feature = "couture-audio"))]
fn settings_file() -> JsonSettingsFile {
    JsonSettingsFile::user()
}

/// Le fichier des réglages de l'application d'essai : celui du dossier `MALOREAN_VOX_DOSSIER_REGLAGES` s'il est donné
/// (les tests de bout en bout le donnent toujours, pour ne jamais lire ni écrire celui de l'utilisateur).
#[cfg(feature = "couture-audio")]
fn settings_file() -> JsonSettingsFile {
    match std::env::var_os("MALOREAN_VOX_DOSSIER_REGLAGES") {
        Some(dir) => JsonSettingsFile::in_dir(dir),
        None => JsonSettingsFile::user(),
    }
}

/// Le lancement à l'ouverture de session de macOS.
#[cfg(not(feature = "couture-audio"))]
fn launch_at_login_service() -> SystemLaunchAtLogin {
    SystemLaunchAtLogin
}

/// Le lancement à l'ouverture de session de l'application d'essai : en mémoire, jamais auprès de macOS. Un test de
/// bout en bout ne peut ainsi jamais inscrire l'application d'essai à l'ouverture de session du Mac.
#[cfg(feature = "couture-audio")]
fn launch_at_login_service() -> launch_at_login_in_memory::InMemoryLaunchAtLogin {
    launch_at_login_in_memory::InMemoryLaunchAtLogin::default()
}

#[cfg(feature = "couture-audio")]
mod launch_at_login_in_memory {
    use application::ports::{LaunchAtLoginRefused, LaunchAtLoginService};
    use domain::settings::LoginItemStatus;
    use std::sync::{Mutex, PoisonError};

    /// Une inscription à l'ouverture de session gardée en mémoire : non inscrite au lancement.
    #[derive(Debug)]
    pub(crate) struct InMemoryLaunchAtLogin(Mutex<LoginItemStatus>);

    impl Default for InMemoryLaunchAtLogin {
        fn default() -> Self {
            Self(Mutex::new(LoginItemStatus::NotRegistered))
        }
    }

    impl InMemoryLaunchAtLogin {
        fn put(&self, status: LoginItemStatus) {
            *self.0.lock().unwrap_or_else(PoisonError::into_inner) = status;
        }
    }

    impl LaunchAtLoginService for InMemoryLaunchAtLogin {
        fn status(&self) -> LoginItemStatus {
            *self.0.lock().unwrap_or_else(PoisonError::into_inner)
        }

        fn register(&self) -> Result<(), LaunchAtLoginRefused> {
            self.put(LoginItemStatus::Registered);
            Ok(())
        }

        fn unregister(&self) -> Result<(), LaunchAtLoginRefused> {
            self.put(LoginItemStatus::NotRegistered);
            Ok(())
        }
    }
}

/// L'application n'a pas pu démarrer : la raison est écrite en sortie d'erreur.
struct Startup(&'static str);

impl std::fmt::Debug for Startup {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}

/// Les Réglages : charge les réglages, relie la fenêtre des Réglages, lance le fil du lancement à l'ouverture de
/// session ; rend les réglages et ce qu'il faut au fil du raccourci pour choisir le raccourci de dictée. Un raccourci
/// de dictée changé est signalé à l'accueil par `welcome`.
fn settings(
    mtm: MainThreadMarker,
    texts: Texts,
    display: &AppKitSettingsDisplay,
    requests: &DictationRequests,
    welcome: WelcomeFeedback,
) -> (Arc<AdjustSettings>, ShortcutChoice) {
    let (shortcut_requests, shortcut_inputs) = ShortcutRequests::channel();
    let (launch_at_login, launch_at_login_queue) = LaunchAtLoginRequests::channel();
    let (settings, _) = AdjustSettings::load(
        SettingsPorts {
            store: Box::new(settings_file()),
            clock: Box::new(SystemClock::new()),
            languages: Box::new(SwiftLanguageCatalog::vox_moteur()),
            microphones: Box::new(SwiftMicrophoneCatalog::vox_moteur()),
            system_shortcuts: Box::new(SwiftSystemShortcutCatalog::vox_clavier()),
            display: Box::new(display.clone()),
            launch_at_login: launch_at_login.clone(),
            dictation: requests.feedback(),
            welcome,
        },
        preferred_languages(),
    );
    display.attach(
        mtm,
        texts,
        SettingsInputs {
            settings: Arc::clone(&settings),
            shortcut: shortcut_requests.clone(),
            launch_at_login: launch_at_login.clone(),
        },
    );
    let switch_launch_at_login = SwitchLaunchAtLogin::new(
        Box::new(launch_at_login_service()),
        Box::new(display.clone()),
        launch_at_login_queue,
    );
    // Relecture de l'état dit par macOS dès le démarrage : la première ouverture des Réglages montre l'état réel.
    launch_at_login.refresh();
    thread::spawn(move || switch_launch_at_login.run());
    let choice = ShortcutChoice {
        settings: Arc::clone(&settings),
        system_shortcuts: Box::new(SwiftSystemShortcutCatalog::vox_clavier()),
        display: Box::new(display.clone()),
        requests: shortcut_requests,
        inputs: shortcut_inputs,
    };
    (settings, choice)
}

fn main() -> Result<(), Startup> {
    let mtm = MainThreadMarker::new().ok_or(Startup("à lancer sur le fil principal"))?;
    let application = accessory_application(mtm);
    let texts = Texts::new(interface_language())
        .map_err(|_| Startup("catalogue des textes de l'interface illisible"))?;
    let (requests, inputs) = DictationRequests::channel();
    let (welcome_requests, welcome_inputs) = WelcomeRequests::channel();
    let settings_display = AppKitSettingsDisplay::new(mtm);
    let welcome_display = AppKitWelcomeDisplay::new(mtm, &texts, welcome_requests.clone());
    let display = AppKitDisplay::new(
        mtm,
        &texts,
        requests.clone(),
        settings_display.clone(),
        welcome_requests.clone(),
    );
    let keyboard = SwiftKeyboard::vox_clavier();
    let (settings, shortcut_choice) = settings(
        mtm,
        texts,
        &settings_display,
        &requests,
        welcome_requests.feedback(),
    );
    let ports = DictationPorts {
        transcriber: Box::new(transcriber()),
        writer: Box::new(keyboard.text_writer()),
        secure_input: Box::new(SwiftSecureInput::vox_clavier()),
        beeps: Box::new(SystemBeepPlayer::default()),
        display: Box::new(display),
        permissions: Box::new(SystemPermissions),
        settings: Arc::clone(&settings),
        clock: Box::new(SystemClock::new()),
    };
    let dictate = Dictate::new(ports, requests.feedback());
    thread::spawn(move || dictate.run(inputs));
    let watch = WatchShortcut::choosing(shortcut_choice, keyboard, requests, SystemClock::new());
    // L'accueil seul décide de la mise en route de l'écoute du clavier : sa demande attend dans la file du raccourci
    // que le fil du raccourci tourne.
    let (welcome, _launch_report) = Welcome::launch(
        WelcomePorts {
            permissions: Box::new(SystemPermissions),
            requester: Box::new(SystemPermissionRequester),
            opener: Box::new(WorkspaceSystemSettings),
            display: Box::new(welcome_display),
            clock: Box::new(SystemClock::new()),
            settings,
            shortcut: watch.requests(),
        },
        welcome_requests.feedback(),
    );
    thread::spawn(move || welcome.run(welcome_inputs));
    thread::spawn(move || watch.run());
    application.run();
    Ok(())
}
