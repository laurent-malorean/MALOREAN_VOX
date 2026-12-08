//! Faux ports du cas d'usage `AdjustSettings` : chacun garde ce qu'il a reçu, sous un verrou partagé avec le test.
//! Un « lancement » du test construit un `AdjustSettings` neuf sur le même faux fichier : c'est une relance.

use application::adjust_settings::{AdjustSettings, LoadReport, SettingsPorts};
use application::launch_at_login::LaunchAtLoginRequests;
use application::ports::{
    CatalogUnavailable, Clock, DictationLanguageCatalog, LaunchAtLoginView, MicrophoneCatalog,
    Moment, SettingsControl, SettingsDisplay, SettingsFileError, SettingsStore, SettingsView,
    ShortcutControlView, SystemShortcutCatalog,
};
use application::welcome_requests::{WelcomeFeedback, WelcomeRequests};
use domain::settings::{
    DictationLanguage, LocalDateTime, Microphone, MicrophoneId, SetAsideName, Settings,
    SettingsRead, StoredFields, StoredValue, TranscribableLanguage,
};
use domain::shortcut::SystemShortcut;
use domain::welcome::PermissionsSection;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Attente maximale d'une lecture retenue du faux catalogue des langues : au-delà, le test échoue.
const MAX_HOLD: Duration = Duration::from_secs(5);

/// Une valeur partagée entre un faux et le test.
#[derive(Debug, Default)]
pub(crate) struct Shared<T>(Arc<Mutex<T>>);

impl<T> Clone for Shared<T> {
    fn clone(&self) -> Self {
        Self(Arc::clone(&self.0))
    }
}

impl<T> Shared<T> {
    pub(crate) fn with<R>(&self, change: impl FnOnce(&mut T) -> R) -> R {
        change(&mut self.0.lock().expect("verrou d'un faux"))
    }
}

/// Le contenu du faux fichier des réglages et ce qu'il a subi.
#[derive(Debug)]
pub(crate) struct FileState {
    /// Ce que rend la lecture : le contenu du fichier.
    pub(crate) content: SettingsRead,
    /// Le fichier (ou son dossier) est en lecture seule : toute écriture est refusée.
    pub(crate) read_only: bool,
    /// La mise de côté est refusée.
    pub(crate) set_aside_refused: bool,
    /// Écritures réussies.
    pub(crate) writes: usize,
    /// Écritures tentées, réussies ou non.
    pub(crate) write_attempts: usize,
    /// Heures des mises de côté demandées.
    pub(crate) set_asides: Vec<LocalDateTime>,
}

/// Faux fichier des réglages, en mémoire ; l'écriture peut être refusée.
#[derive(Debug, Clone)]
pub(crate) struct FakeSettingsStore {
    pub(crate) state: Shared<FileState>,
}

impl FakeSettingsStore {
    pub(crate) fn with_content(content: SettingsRead) -> Self {
        Self {
            state: Shared(Arc::new(Mutex::new(FileState {
                content,
                read_only: false,
                set_aside_refused: false,
                writes: 0,
                write_attempts: 0,
                set_asides: Vec::new(),
            }))),
        }
    }

    pub(crate) fn readable(fields: StoredFields) -> Self {
        Self::with_content(SettingsRead::Readable(fields))
    }

    pub(crate) fn read_only(self) -> Self {
        self.state.with(|file| file.read_only = true);
        self
    }

    pub(crate) fn content(&self) -> SettingsRead {
        self.state.with(|file| file.content.clone())
    }

    pub(crate) fn writes(&self) -> usize {
        self.state.with(|file| file.writes)
    }

    pub(crate) fn write_attempts(&self) -> usize {
        self.state.with(|file| file.write_attempts)
    }

    pub(crate) fn set_asides(&self) -> Vec<LocalDateTime> {
        self.state.with(|file| file.set_asides.clone())
    }
}

impl SettingsStore for FakeSettingsStore {
    fn read(&mut self) -> SettingsRead {
        self.content()
    }

    fn set_aside(&mut self, at: LocalDateTime) -> Result<SetAsideName, SettingsFileError> {
        self.state.with(|file| {
            file.set_asides.push(at);
            if file.set_aside_refused {
                return Err(SettingsFileError);
            }
            file.content = SettingsRead::Missing;
            Ok(SetAsideName::new(at, 1))
        })
    }

    fn write(&mut self, settings: &Settings) -> Result<(), SettingsFileError> {
        self.state.with(|file| {
            file.write_attempts += 1;
            if file.read_only {
                return Err(SettingsFileError);
            }
            file.writes += 1;
            file.content = SettingsRead::Readable(settings.stored_fields());
            Ok(())
        })
    }
}

/// Fausse horloge : seule l'heure locale sert aux réglages.
#[derive(Debug, Clone, Copy)]
pub(crate) struct FakeClock {
    pub(crate) local: Option<LocalDateTime>,
}

impl Clock for FakeClock {
    fn now(&self) -> Moment {
        panic!("les réglages ne lisent jamais l'heure monotone")
    }

    fn wait(&self, _duration: Duration) {
        panic!("les réglages n'attendent jamais")
    }

    fn local_now(&self) -> Option<LocalDateTime> {
        self.local
    }
}

/// Faux catalogue des langues de dictée, modifiable pendant le test ; compte ses lectures ; la prochaine lecture peut
/// être retenue jusqu'à ce que le test la libère (catalogue lent).
#[derive(Debug, Clone, Default)]
pub(crate) struct FakeLanguageCatalog {
    pub(crate) languages: Shared<Vec<TranscribableLanguage>>,
    reads: Shared<usize>,
    hold: Shared<Option<Receiver<()>>>,
}

impl FakeLanguageCatalog {
    pub(crate) fn knowing(ids: &[&str]) -> Self {
        let catalog = Self::default();
        catalog.set(ids);
        catalog
    }

    pub(crate) fn set(&self, ids: &[&str]) {
        let languages = ids.iter().map(|id| transcribable(id)).collect();
        self.languages.with(|known| *known = languages);
    }

    /// La prochaine lecture ne répond que lorsque le test envoie sur l'envoyeur rendu.
    pub(crate) fn held(&self) -> Sender<()> {
        let (release, held) = channel();
        self.hold.with(|hold| *hold = Some(held));
        release
    }

    /// Nombre de lectures du catalogue.
    pub(crate) fn reads(&self) -> usize {
        self.reads.with(|reads| *reads)
    }
}

impl DictationLanguageCatalog for FakeLanguageCatalog {
    fn transcribable(&self) -> Vec<TranscribableLanguage> {
        if let Some(held) = self.hold.with(Option::take) {
            held.recv_timeout(MAX_HOLD)
                .expect("le test libère la lecture du catalogue des langues");
        }
        self.reads.with(|reads| *reads += 1);
        self.languages.with(|known| known.clone())
    }
}

/// Une langue du faux catalogue, avec son nom dans sa propre langue.
pub(crate) fn transcribable(id: &str) -> TranscribableLanguage {
    let name = match id {
        "fr-FR" => "Français (France)",
        "de-DE" => "Deutsch (Deutschland)",
        "en-US" => "English (United States)",
        "it-IT" => "Italiano (Italia)",
        "is-IS" => "Íslenska (Ísland)",
        "cs-CZ" => "Čeština (Česko)",
        other => panic!("langue absente du faux catalogue : {other}"),
    };
    TranscribableLanguage {
        language: language(id),
        name: name.to_owned(),
    }
}

pub(crate) fn language(id: &str) -> DictationLanguage {
    DictationLanguage(id.to_owned())
}

/// Faux catalogue des micros, modifiable pendant le test (micro branché, débranché) ; compte ses lectures.
#[derive(Debug, Clone, Default)]
pub(crate) struct FakeMicrophoneCatalog {
    pub(crate) connected: Shared<Vec<Microphone>>,
    asked: Shared<usize>,
}

impl FakeMicrophoneCatalog {
    pub(crate) fn connect(&self, microphones: &[Microphone]) {
        self.connected
            .with(|connected| *connected = microphones.to_vec());
    }

    /// Nombre de lectures du catalogue.
    pub(crate) fn asked(&self) -> usize {
        self.asked.with(|asked| *asked)
    }
}

impl MicrophoneCatalog for FakeMicrophoneCatalog {
    fn connected(&self) -> Vec<Microphone> {
        self.asked.with(|asked| *asked += 1);
        self.connected.with(|connected| connected.clone())
    }
}

pub(crate) fn microphone(id: &str, name: &str) -> Microphone {
    Microphone {
        id: MicrophoneId(id.to_owned()),
        name: name.to_owned(),
    }
}

/// Faux catalogue des raccourcis de macOS : une liste, ou un catalogue illisible.
#[derive(Debug, Clone)]
pub(crate) struct FakeSystemShortcuts(pub(crate) Result<Vec<SystemShortcut>, CatalogUnavailable>);

impl SystemShortcutCatalog for FakeSystemShortcuts {
    fn read(&self) -> Result<Vec<SystemShortcut>, CatalogUnavailable> {
        self.0.clone()
    }
}

/// Un appel reçu par le faux affichage des Réglages.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Shown {
    Settings(SettingsView),
    ShortcutControl(ShortcutControlView),
    SaveFailed(SettingsControl),
    Saved(SettingsControl),
    LaunchAtLogin(LaunchAtLoginView),
    Permissions(PermissionsSection),
}

/// Faux affichage des Réglages : relève chaque appel, dans l'ordre.
#[derive(Debug, Clone, Default)]
pub(crate) struct FakeSettingsDisplay {
    pub(crate) shown: Shared<Vec<Shown>>,
}

impl FakeSettingsDisplay {
    pub(crate) fn shown(&self) -> Vec<Shown> {
        self.shown.with(|shown| shown.clone())
    }

    pub(crate) fn clear(&self) {
        self.shown.with(Vec::clear);
    }

    /// Les sections « Autorisations » montrées, dans l'ordre.
    pub(crate) fn sections(&self) -> Vec<PermissionsSection> {
        self.shown()
            .into_iter()
            .filter_map(|shown| match shown {
                Shown::Permissions(section) => Some(section),
                _ => None,
            })
            .collect()
    }

    /// Le dernier contenu montré des Réglages.
    pub(crate) fn last_settings(&self) -> SettingsView {
        self.shown()
            .into_iter()
            .rev()
            .find_map(|shown| match shown {
                Shown::Settings(view) => Some(view),
                _ => None,
            })
            .expect("les Réglages ont été montrés")
    }
}

impl SettingsDisplay for FakeSettingsDisplay {
    fn show_settings(&self, view: SettingsView) {
        self.shown.with(|shown| shown.push(Shown::Settings(view)));
    }

    fn show_shortcut_control(&self, view: ShortcutControlView) {
        self.shown
            .with(|shown| shown.push(Shown::ShortcutControl(view)));
    }

    fn show_save_failed(&self, control: SettingsControl) {
        self.shown
            .with(|shown| shown.push(Shown::SaveFailed(control)));
    }

    fn show_saved(&self, control: SettingsControl) {
        self.shown.with(|shown| shown.push(Shown::Saved(control)));
    }

    fn show_launch_at_login(&self, view: LaunchAtLoginView) {
        self.shown
            .with(|shown| shown.push(Shown::LaunchAtLogin(view)));
    }

    fn show_permissions(&self, section: PermissionsSection) {
        self.shown
            .with(|shown| shown.push(Shown::Permissions(section)));
    }
}

/// Le Mac du test : le faux fichier, les faux catalogues, le faux affichage, les langues préférées, l'heure locale et
/// les demandes au lancement à l'ouverture de session (par défaut, une file que personne ne lit : les tests des
/// réglages n'en attendent rien), le retour vers la file de la dictée et celui vers la file de l'accueil (par défaut,
/// des files déjà fermées). Chaque `launch` est un lancement de l'application sur ce même Mac.
#[derive(Debug, Clone)]
pub(crate) struct Mac {
    pub(crate) store: FakeSettingsStore,
    pub(crate) languages: FakeLanguageCatalog,
    pub(crate) microphones: FakeMicrophoneCatalog,
    pub(crate) system_shortcuts: FakeSystemShortcuts,
    pub(crate) display: FakeSettingsDisplay,
    pub(crate) preferred: Vec<String>,
    pub(crate) local: Option<LocalDateTime>,
    pub(crate) launch_at_login: LaunchAtLoginRequests,
    pub(crate) welcome: WelcomeFeedback,
}

impl Mac {
    /// Un Mac en `fr-FR` qui sait transcrire `fr-FR`, `de-DE` et `en-US`, sans micro branché, sans raccourci de macOS.
    pub(crate) fn new(store: FakeSettingsStore) -> Self {
        Self {
            store,
            languages: FakeLanguageCatalog::knowing(&["fr-FR", "de-DE", "en-US"]),
            microphones: FakeMicrophoneCatalog::default(),
            system_shortcuts: FakeSystemShortcuts(Ok(Vec::new())),
            display: FakeSettingsDisplay::default(),
            preferred: vec!["fr-FR".to_owned()],
            local: Some(LAUNCH_TIME),
            launch_at_login: LaunchAtLoginRequests::channel().0,
            welcome: WelcomeRequests::channel().0.feedback(),
        }
    }

    pub(crate) fn without_file() -> Self {
        Self::new(FakeSettingsStore::with_content(SettingsRead::Missing))
    }

    pub(crate) fn preferring(mut self, preferred: &[&str]) -> Self {
        self.preferred = preferred.iter().map(|id| (*id).to_owned()).collect();
        self
    }

    pub(crate) fn ports(&self) -> SettingsPorts {
        SettingsPorts {
            store: Box::new(self.store.clone()),
            clock: Box::new(FakeClock { local: self.local }),
            languages: Box::new(self.languages.clone()),
            microphones: Box::new(self.microphones.clone()),
            system_shortcuts: Box::new(self.system_shortcuts.clone()),
            display: Box::new(self.display.clone()),
            launch_at_login: self.launch_at_login.clone(),
            welcome: self.welcome.clone(),
        }
    }

    pub(crate) fn launch(&self) -> (Arc<AdjustSettings>, LoadReport) {
        AdjustSettings::load(self.ports(), self.preferred.clone())
    }

    /// Lance l'application et ouvre les Réglages ; rend ce qui est montré.
    pub(crate) fn open_settings(&self) -> (Arc<AdjustSettings>, SettingsView) {
        let (settings, _) = self.launch();
        settings.opened();
        let view = self.display.last_settings();
        (settings, view)
    }
}

/// Heure de lancement du test : 07/12/2026 14:03:05.
pub(crate) const LAUNCH_TIME: LocalDateTime = LocalDateTime {
    year: 2026,
    month: 12,
    day: 7,
    hour: 14,
    minute: 3,
    second: 5,
};

/// Champs d'un fichier aux bips activés ou désactivés.
pub(crate) fn beeps_field(on: bool) -> StoredFields {
    StoredFields {
        beeps: Some(StoredValue::Bool(on)),
        ..StoredFields::default()
    }
}
