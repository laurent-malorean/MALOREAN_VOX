//! Faux ports des Réglages pour les tests de la fenêtre : le cas d'usage `AdjustSettings` est réel, branché sur un
//! faux fichier en mémoire (écriture refusable), de faux catalogues et l'affichage réel `AppKitSettingsDisplay` ; le
//! lancement à l'ouverture de session passe par le vrai `SwitchLaunchAtLogin`, sur un faux service de macOS.

use crate::support::french;
use application::adjust_settings::{AdjustSettings, SettingsPorts};
use application::dictation_requests::{DictationInput, DictationRequests};
use application::launch_at_login::{LaunchAtLoginRequests, SwitchLaunchAtLogin};
use application::ports::{
    CatalogUnavailable, Clock, DictationLanguageCatalog, LaunchAtLoginRefused,
    LaunchAtLoginService, MicrophoneCatalog, Moment, SettingsFileError, SettingsStore,
    SystemShortcutCatalog,
};
use application::shortcut_requests::{ShortcutInput, ShortcutRequests};
use application::welcome_requests::WelcomeRequests;
use domain::settings::{
    DictationLanguage, LocalDateTime, LoginItemStatus, Microphone, MicrophoneId, SetAsideName,
    Settings, SettingsRead, TranscribableLanguage,
};
use domain::shortcut::SystemShortcut;
use macos::display::AppKitSettingsDisplay;
use macos::settings_window::{SettingsInputs, SettingsWindow};
use macos::texts::Texts;
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

/// Une valeur partagée entre un faux et le test.
pub(crate) type Shared<T> = Arc<Mutex<T>>;

/// Lit une valeur partagée.
pub(crate) fn read<T: Clone>(shared: &Shared<T>) -> T {
    shared.lock().expect("verrou d'un faux").clone()
}

/// Faux fichier des réglages : absent au lancement ; chaque écriture réussie est gardée.
#[derive(Debug, Clone)]
struct Store {
    written: Shared<Vec<Settings>>,
    refused: bool,
}

impl SettingsStore for Store {
    fn read(&mut self) -> SettingsRead {
        SettingsRead::Missing
    }

    fn set_aside(&mut self, _at: LocalDateTime) -> Result<SetAsideName, SettingsFileError> {
        Err(SettingsFileError)
    }

    fn write(&mut self, settings: &Settings) -> Result<(), SettingsFileError> {
        if self.refused {
            return Err(SettingsFileError);
        }
        self.written
            .lock()
            .expect("verrou du faux fichier")
            .push(settings.clone());
        Ok(())
    }
}

#[derive(Debug)]
struct StillClock;

impl Clock for StillClock {
    fn now(&self) -> Moment {
        Moment::from_millis(0)
    }

    fn wait(&self, _duration: Duration) {}

    fn local_now(&self) -> Option<LocalDateTime> {
        None
    }
}

#[derive(Debug)]
struct Languages;

/// Les langues du faux catalogue, dans l'ordre de macOS (pas alphabétique).
pub(crate) fn transcribable() -> Vec<TranscribableLanguage> {
    [
        ("fr-FR", "Français (France)"),
        ("en-US", "English (United States)"),
        ("de-DE", "Deutsch (Deutschland)"),
    ]
    .into_iter()
    .map(|(id, name)| TranscribableLanguage {
        language: DictationLanguage(id.to_owned()),
        name: name.to_owned(),
    })
    .collect()
}

impl DictationLanguageCatalog for Languages {
    fn transcribable(&self) -> Vec<TranscribableLanguage> {
        transcribable()
    }
}

#[derive(Debug)]
struct Microphones(Shared<Vec<Microphone>>);

impl MicrophoneCatalog for Microphones {
    fn connected(&self) -> Vec<Microphone> {
        read(&self.0)
    }
}

#[derive(Debug)]
struct NoSystemShortcut;

impl SystemShortcutCatalog for NoSystemShortcut {
    fn read(&self) -> Result<Vec<SystemShortcut>, CatalogUnavailable> {
        Ok(Vec::new())
    }
}

/// Faux service de lancement à l'ouverture de session : accepte tout et relève chaque appel.
#[derive(Debug)]
struct LoginItems {
    calls: Shared<Vec<&'static str>>,
    registered: Shared<bool>,
}

impl LaunchAtLoginService for LoginItems {
    fn status(&self) -> LoginItemStatus {
        if read(&self.registered) {
            LoginItemStatus::Registered
        } else {
            LoginItemStatus::NotRegistered
        }
    }

    fn register(&self) -> Result<(), LaunchAtLoginRefused> {
        self.calls.lock().expect("verrou").push("register");
        *self.registered.lock().expect("verrou") = true;
        Ok(())
    }

    fn unregister(&self) -> Result<(), LaunchAtLoginRefused> {
        self.calls.lock().expect("verrou").push("unregister");
        *self.registered.lock().expect("verrou") = false;
        Ok(())
    }
}

/// Un micro du faux catalogue.
pub(crate) fn microphone(id: &str, name: &str) -> Microphone {
    Microphone {
        id: MicrophoneId(id.to_owned()),
        name: name.to_owned(),
    }
}

/// Les Réglages d'un test : la fenêtre (créée à la première ouverture), le cas d'usage réel, et ce que reçoivent
/// les files et les faux.
#[derive(Debug)]
pub(crate) struct Rig {
    pub(crate) display: AppKitSettingsDisplay,
    pub(crate) settings: Arc<AdjustSettings>,
    pub(crate) shortcut: Receiver<ShortcutInput>,
    pub(crate) dictation: Receiver<DictationInput>,
    pub(crate) written: Shared<Vec<Settings>>,
    pub(crate) microphones: Shared<Vec<Microphone>>,
    pub(crate) login_calls: Shared<Vec<&'static str>>,
    /// Garde la file de la dictée ouverte.
    _requests: DictationRequests,
}

impl Rig {
    /// Des Réglages en français, au fichier enregistrable, ou dont chaque écriture est refusée.
    pub(crate) fn new(mtm: MainThreadMarker, refused: bool) -> Self {
        Self::with_texts(mtm, french(), refused)
    }

    /// Des Réglages aux textes `texts`.
    pub(crate) fn with_texts(mtm: MainThreadMarker, texts: Texts, refused: bool) -> Self {
        let display = AppKitSettingsDisplay::new(mtm);
        let written = Shared::default();
        let microphones = Arc::new(Mutex::new(vec![microphone("micro-usb-1", "Micro USB")]));
        let (requests, dictation) = DictationRequests::channel();
        let (launch_at_login, queue) = LaunchAtLoginRequests::channel();
        let (settings, _) = AdjustSettings::load(
            SettingsPorts {
                store: Box::new(Store {
                    written: Arc::clone(&written),
                    refused,
                }),
                clock: Box::new(StillClock),
                languages: Box::new(Languages),
                microphones: Box::new(Microphones(Arc::clone(&microphones))),
                system_shortcuts: Box::new(NoSystemShortcut),
                display: Box::new(display.clone()),
                launch_at_login: launch_at_login.clone(),
                dictation: requests.feedback(),
                // L'accueil n'est pas sous test ici : son lien depuis les Réglages ne mène à aucun fil.
                welcome: WelcomeRequests::channel().0.feedback(),
            },
            vec!["fr-FR".to_owned()],
        );
        let login_calls = Shared::default();
        let service = LoginItems {
            calls: Arc::clone(&login_calls),
            registered: Shared::default(),
        };
        let switch = SwitchLaunchAtLogin::new(Box::new(service), Box::new(display.clone()), queue);
        thread::spawn(move || switch.run());
        let (shortcut_requests, shortcut) = ShortcutRequests::channel();
        display.attach(
            mtm,
            texts,
            SettingsInputs {
                settings: Arc::clone(&settings),
                shortcut: shortcut_requests,
                launch_at_login,
            },
        );
        Self {
            display,
            settings,
            shortcut,
            dictation,
            written,
            microphones,
            login_calls,
            _requests: requests,
        }
    }

    /// Ouvre les Réglages et rend la fenêtre.
    pub(crate) fn open(&self, mtm: MainThreadMarker) -> Retained<SettingsWindow> {
        self.display.open(mtm);
        self.display
            .window(mtm)
            .expect("fenêtre des Réglages créée")
    }

    /// Les entrées reçues par la file du raccourci depuis la dernière lecture.
    pub(crate) fn shortcut_inputs(&self) -> Vec<ShortcutInput> {
        self.shortcut.try_iter().collect()
    }
}
