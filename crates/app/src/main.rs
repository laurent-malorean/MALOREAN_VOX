//! Binaire de MALOREAN_VOX : assemble les adaptateurs et l'interface, puis lance l'application.
//!
//! Trois fils : le fil principal fait tourner AppKit (panneau d'écoute, icône et menu) ; le fil de la dictée fait
//! tourner le cas d'usage `Dictate` ; le fil du raccourci fait tourner `WatchShortcut`. Le raccourci et le menu posent
//! leurs demandes dans la même file, lue par le seul fil de la dictée. L'écrivain passe par le `vox-clavier` de
//! l'écoute du clavier ; la saisie sécurisée est lue par un `vox-clavier secure-input` court. Aucune règle ici.

use application::adjust_settings::{AdjustSettings, SettingsPorts};
use application::dictate::{Dictate, DictationPorts};
use application::dictation_requests::DictationRequests;
use application::launch_at_login::LaunchAtLoginRequests;
use application::ports::{
    CatalogUnavailable, DictationLanguageCatalog, LaunchAtLoginView, SettingsControl,
    SettingsDisplay, SettingsView, ShortcutControlView, SystemShortcutCatalog,
};
use application::watch_shortcut::WatchShortcut;
use application::welcome_requests::WelcomeRequests;
use domain::settings::{DictationLanguage, TranscribableLanguage};
use domain::shortcut::{DEFAULT_SHORTCUT, SystemShortcut};
use infrastructure::default_settings::DefaultSettings;
use infrastructure::engine::swift_microphones::SwiftMicrophoneCatalog;
use infrastructure::engine::swift_transcriber::SwiftTranscriber;
use infrastructure::keyboard::swift_keyboard::SwiftKeyboard;
use infrastructure::keyboard::swift_secure_input::SwiftSecureInput;
use infrastructure::system_clock::SystemClock;
use macos::application::{accessory_application, interface_language, preferred_languages};
use macos::beep_player::SystemBeepPlayer;
use macos::display::AppKitDisplay;
use macos::permissions::SystemPermissions;
use macos::texts::Texts;
use objc2::MainThreadMarker;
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

/// Provisoire, jusqu'à l'étape 9 du changement `reglages` (`SwiftLanguageCatalog`, `vox-moteur languages`) : les
/// langues préférées du Mac tiennent lieu de langues que macOS sait transcrire, comme le faisait `vox-moteur` sans
/// langue donnée.
struct PreferredLanguagesAsTranscribable(Vec<String>);

impl DictationLanguageCatalog for PreferredLanguagesAsTranscribable {
    fn transcribable(&self) -> Vec<TranscribableLanguage> {
        self.0
            .iter()
            .map(|id| TranscribableLanguage {
                language: DictationLanguage(id.clone()),
                name: id.clone(),
            })
            .collect()
    }
}

/// Provisoire, jusqu'à l'étape 9 du changement `reglages` (`vox-clavier system-shortcuts`) : catalogue des raccourcis
/// de macOS non lu, rien n'est refusé pour cette raison.
struct SystemShortcutsNotRead;

impl SystemShortcutCatalog for SystemShortcutsNotRead {
    fn read(&self) -> Result<Vec<SystemShortcut>, CatalogUnavailable> {
        Err(CatalogUnavailable)
    }
}

/// Provisoire, jusqu'à l'étape 10 du changement `reglages` (`AppKitSettingsDisplay`) : la fenêtre des Réglages
/// n'existe pas encore, il n'y a rien à montrer.
struct SettingsWindowNotBuilt;

impl SettingsDisplay for SettingsWindowNotBuilt {
    fn show_settings(&self, _view: SettingsView) {}
    fn show_shortcut_control(&self, _view: ShortcutControlView) {}
    fn show_save_failed(&self, _control: SettingsControl) {}
    fn show_saved(&self, _control: SettingsControl) {}
    fn show_launch_at_login(&self, _view: LaunchAtLoginView) {}
}

/// L'application n'a pas pu démarrer : la raison est écrite en sortie d'erreur.
struct Startup(&'static str);

impl std::fmt::Debug for Startup {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}

fn main() -> Result<(), Startup> {
    let mtm = MainThreadMarker::new().ok_or(Startup("à lancer sur le fil principal"))?;
    let application = accessory_application(mtm);
    let texts = Texts::new(interface_language())
        .map_err(|_| Startup("catalogue des textes de l'interface illisible"))?;
    let (requests, inputs) = DictationRequests::channel();
    let display = AppKitDisplay::new(mtm, &texts, requests.clone());
    let keyboard = SwiftKeyboard::vox_clavier();
    let preferred = preferred_languages();
    // Provisoire, jusqu'à l'étape 11 du changement `reglages` (assemblage) : pas encore de fichier des réglages, de
    // fenêtre des Réglages ni de fil du lancement à l'ouverture de session.
    let (settings, _) = AdjustSettings::load(
        SettingsPorts {
            store: Box::new(DefaultSettings),
            clock: Box::new(SystemClock::new()),
            languages: Box::new(PreferredLanguagesAsTranscribable(preferred.clone())),
            microphones: Box::new(SwiftMicrophoneCatalog::vox_moteur()),
            system_shortcuts: Box::new(SystemShortcutsNotRead),
            display: Box::new(SettingsWindowNotBuilt),
            launch_at_login: LaunchAtLoginRequests::channel().0,
            dictation: requests.feedback(),
            // Provisoire, jusqu'à l'étape 8 du changement `accueil` (assemblage) : pas encore de fil de l'accueil.
            welcome: WelcomeRequests::channel().0.feedback(),
        },
        preferred,
    );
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
    let watch = WatchShortcut::new(DEFAULT_SHORTCUT, keyboard, requests, SystemClock::new());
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
