//! Binaire de MALOREAN_VOX : assemble les adaptateurs et l'interface, puis lance l'application.
//!
//! Quatre fils : le fil principal fait tourner AppKit (panneau d'écoute, icône et menu, fenêtre des Réglages) ; le fil
//! de la dictée fait tourner le cas d'usage `Dictate` ; le fil du raccourci fait tourner `WatchShortcut`, qui reconnaît
//! le raccourci en vigueur et attend le geste du contrôle « Raccourci » ; le fil du lancement à l'ouverture de session
//! fait tourner `SwitchLaunchAtLogin`. Le raccourci et le menu posent leurs demandes dans la même file, lue par le seul
//! fil de la dictée. L'écrivain passe par le `vox-clavier` de l'écoute du clavier ; la saisie sécurisée est lue par un
//! `vox-clavier secure-input` court. Aucune règle ici.

use application::adjust_settings::{AdjustSettings, SettingsPorts};
use application::dictate::{Dictate, DictationPorts};
use application::dictation_requests::DictationRequests;
use application::launch_at_login::{LaunchAtLoginRequests, SwitchLaunchAtLogin};
use application::shortcut_requests::ShortcutRequests;
use application::watch_shortcut::{ShortcutChoice, WatchShortcut};
use application::welcome_requests::WelcomeRequests;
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
use macos::display::{AppKitDisplay, AppKitSettingsDisplay};
#[cfg(not(feature = "couture-audio"))]
use macos::launch_at_login::SystemLaunchAtLogin;
use macos::permissions::SystemPermissions;
use macos::settings_window::SettingsInputs;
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
/// session ; rend les réglages et ce qu'il faut au fil du raccourci pour choisir le raccourci de dictée.
fn settings(
    mtm: MainThreadMarker,
    texts: Texts,
    display: &AppKitSettingsDisplay,
    requests: &DictationRequests,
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
            // Provisoire, jusqu'à l'étape 8 du changement `accueil` (assemblage) : pas encore de fil de l'accueil.
            welcome: WelcomeRequests::channel().0.feedback(),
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
    let settings_display = AppKitSettingsDisplay::new(mtm);
    let display = AppKitDisplay::new(mtm, &texts, requests.clone(), settings_display.clone());
    let keyboard = SwiftKeyboard::vox_clavier();
    let (settings, shortcut_choice) = settings(mtm, texts, &settings_display, &requests);
    let ports = DictationPorts {
        transcriber: Box::new(transcriber()),
        writer: Box::new(keyboard.text_writer()),
        secure_input: Box::new(SwiftSecureInput::vox_clavier()),
        beeps: Box::new(SystemBeepPlayer::default()),
        display: Box::new(display),
        permissions: Box::new(SystemPermissions),
        settings,
        clock: Box::new(SystemClock::new()),
    };
    let dictate = Dictate::new(ports, requests.feedback());
    thread::spawn(move || dictate.run(inputs));
    let watch = WatchShortcut::choosing(shortcut_choice, keyboard, requests, SystemClock::new());
    // Provisoire, jusqu'à l'étape 8 du changement `accueil` (assemblage) : pas encore de fil de l'accueil, qui seul
    // décide de la mise en route ; l'écoute du clavier est mise en route une fois au lancement, et une mise en route
    // ratée n'est pas refaite (l'accueil la refera à chaque interrogation du suivi des autorisations).
    watch
        .requests()
        .start_listening(Box::new(|_outcome_awaited_by_the_welcome| {}));
    thread::spawn(move || watch.run());
    application.run();
    Ok(())
}
