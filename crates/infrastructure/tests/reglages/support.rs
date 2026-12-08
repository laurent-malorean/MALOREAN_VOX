//! Le Mac du test : un dossier des réglages neuf dans `tmp/` du projet (jamais le dossier de l'utilisateur), de faux
//! catalogues, un faux affichage des Réglages et une heure locale fixée. Chaque `launch` est un lancement de
//! l'application : un `AdjustSettings` réel sur un `JsonSettingsFile` neuf, dans le même dossier.

use application::adjust_settings::{AdjustSettings, LoadReport, SettingsPorts};
use application::launch_at_login::LaunchAtLoginRequests;
use application::ports::{
    CatalogUnavailable, Clock, DictationLanguageCatalog, LaunchAtLoginView, MicrophoneCatalog,
    Moment, SettingsControl, SettingsDisplay, SettingsView, ShortcutControlView,
    SystemShortcutCatalog,
};
use application::welcome_requests::WelcomeRequests;
use domain::settings::{
    DictationLanguage, LocalDateTime, Microphone, MicrophoneId, TranscribableLanguage,
};
use domain::shortcut::SystemShortcut;
use domain::welcome::PermissionsSection;
use infrastructure::settings_file::{
    FileSteps, JsonSettingsFile, SETTINGS_FILE_NAME, SystemFileSteps,
};
use std::fs;
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Heure du premier lancement des tests : 07/12/2026 14:03:05.
pub(crate) const LAUNCH_TIME: LocalDateTime = LocalDateTime {
    year: 2026,
    month: 12,
    day: 7,
    hour: 14,
    minute: 3,
    second: 5,
};

/// Heure du lancement suivant : 08/12/2026 09:15:00.
pub(crate) const NEXT_DAY: LocalDateTime = LocalDateTime {
    year: 2026,
    month: 12,
    day: 8,
    hour: 9,
    minute: 15,
    second: 0,
};

/// Un dossier neuf dans `tmp/tests-reglages/` du projet, retiré à la fin du test (droits rendus d'abord).
#[derive(Debug)]
pub(crate) struct TestDir {
    root: PathBuf,
}

impl TestDir {
    pub(crate) fn new(name: &str) -> Self {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tmp/tests-reglages")
            .join(format!("{name}-{}", std::process::id()));
        if root.exists() {
            give_rights_back(&root).expect("droits de l'ancien dossier rendus");
            fs::remove_dir_all(&root).expect("ancien dossier retiré");
        }
        fs::create_dir_all(&root).expect("dossier du test");
        Self { root }
    }

    /// Le dossier des réglages (`…/MALOREAN_VOX`), pas encore créé.
    pub(crate) fn settings_dir(&self) -> PathBuf {
        self.root.join("MALOREAN_VOX")
    }

    /// Le dossier des réglages, créé.
    pub(crate) fn created_settings_dir(&self) -> PathBuf {
        let dir = self.settings_dir();
        fs::create_dir_all(&dir).expect("dossier des réglages");
        dir
    }

    pub(crate) fn root(&self) -> &Path {
        &self.root
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let cleaned = give_rights_back(&self.root).and_then(|()| fs::remove_dir_all(&self.root));
        // Un test déjà en échec garde son propre message ; sinon, un dossier qui ne part pas fait échouer le test.
        if !std::thread::panicking() {
            cleaned.expect("dossier du test retiré");
        }
    }
}

/// Rend la lecture, l'écriture et le parcours à `path` et à tout ce qu'il contient.
fn give_rights_back(path: &Path) -> io::Result<()> {
    let mode = if path.is_dir() { 0o755 } else { 0o644 };
    fs::set_permissions(path, fs::Permissions::from_mode(mode))?;
    if path.is_dir() {
        for entry in fs::read_dir(path)? {
            give_rights_back(&entry?.path())?;
        }
    }
    Ok(())
}

/// Met `path` en mode `mode` (droits Unix).
pub(crate) fn set_mode(path: &Path, mode: u32) {
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).expect("droits changés");
}

/// Le mode Unix de `path`.
pub(crate) fn mode_of(path: &Path) -> u32 {
    fs::metadata(path)
        .expect("fichier présent")
        .permissions()
        .mode()
        & 0o777
}

/// Écrit le fichier des réglages de `dir`.
pub(crate) fn write_settings(dir: &Path, bytes: &[u8]) {
    fs::write(dir.join(SETTINGS_FILE_NAME), bytes).expect("fichier des réglages écrit");
}

/// Le contenu du fichier des réglages de `dir`.
pub(crate) fn settings_bytes(dir: &Path) -> Vec<u8> {
    fs::read(dir.join(SETTINGS_FILE_NAME)).expect("fichier des réglages présent")
}

/// Le fichier des réglages de `dir`, lu comme un objet JSON.
pub(crate) fn settings_json(dir: &Path) -> serde_json::Value {
    serde_json::from_slice(&settings_bytes(dir)).expect("fichier des réglages en JSON")
}

/// Les noms des fichiers de `dir`, triés.
pub(crate) fn names_in(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .expect("dossier lisible")
        .map(|entry| {
            entry
                .expect("entrée du dossier")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    names
}

/// Les noms des fichiers mis de côté dans `dir`.
pub(crate) fn set_aside_names(dir: &Path) -> Vec<String> {
    names_in(dir)
        .into_iter()
        .filter(|name| name.starts_with("reglages.illisible-"))
        .collect()
}

/// Fausse horloge : seule l'heure locale sert aux réglages.
#[derive(Debug, Clone, Copy)]
struct FixedLocalTime(Option<LocalDateTime>);

impl Clock for FixedLocalTime {
    fn now(&self) -> Moment {
        panic!("les réglages ne lisent jamais l'heure monotone")
    }

    fn wait(&self, _duration: Duration) {
        panic!("les réglages n'attendent jamais")
    }

    fn local_now(&self) -> Option<LocalDateTime> {
        self.0
    }
}

/// Faux catalogue des langues de dictée, modifiable entre deux lancements.
#[derive(Debug, Clone, Default)]
pub(crate) struct Languages(Arc<Mutex<Vec<String>>>);

impl Languages {
    pub(crate) fn set(&self, ids: &[&str]) {
        *self.0.lock().expect("verrou du faux catalogue") =
            ids.iter().map(|id| (*id).to_owned()).collect();
    }
}

impl DictationLanguageCatalog for Languages {
    fn transcribable(&self) -> Vec<TranscribableLanguage> {
        self.0
            .lock()
            .expect("verrou du faux catalogue")
            .iter()
            .map(|id| TranscribableLanguage {
                language: DictationLanguage(id.clone()),
                name: id.clone(),
            })
            .collect()
    }
}

/// Faux catalogue des micros branchés.
#[derive(Debug, Clone, Default)]
pub(crate) struct Microphones(Vec<Microphone>);

impl MicrophoneCatalog for Microphones {
    fn connected(&self) -> Vec<Microphone> {
        self.0.clone()
    }
}

/// Faux catalogue des raccourcis de macOS : aucun.
#[derive(Debug, Clone, Copy)]
struct NoSystemShortcut;

impl SystemShortcutCatalog for NoSystemShortcut {
    fn read(&self) -> Result<Vec<SystemShortcut>, CatalogUnavailable> {
        Ok(Vec::new())
    }
}

/// Faux affichage des Réglages : relève les messages d'enregistrement.
#[derive(Debug, Clone, Default)]
pub(crate) struct Display(Arc<Mutex<Vec<SettingsControl>>>);

impl Display {
    /// Les contrôles sous lesquels « Impossible d'enregistrer les réglages. » a été montré, dans l'ordre.
    pub(crate) fn save_failed(&self) -> Vec<SettingsControl> {
        self.0.lock().expect("verrou du faux affichage").clone()
    }
}

impl SettingsDisplay for Display {
    fn show_settings(&self, _view: SettingsView) {}

    fn show_shortcut_control(&self, _view: ShortcutControlView) {}

    fn show_save_failed(&self, control: SettingsControl) {
        self.0
            .lock()
            .expect("verrou du faux affichage")
            .push(control);
    }

    fn show_saved(&self, _control: SettingsControl) {}

    fn show_launch_at_login(&self, _view: LaunchAtLoginView) {}

    fn show_permissions(&self, _section: PermissionsSection) {}
}

/// Le Mac du test : en `fr-FR`, il sait transcrire `fr-FR`, `de-DE` et `en-US`, sans micro, à l'heure `LAUNCH_TIME`.
#[derive(Debug, Clone)]
pub(crate) struct Mac {
    pub(crate) dir: PathBuf,
    pub(crate) languages: Languages,
    pub(crate) microphones: Microphones,
    pub(crate) display: Display,
    pub(crate) local: Option<LocalDateTime>,
}

impl Mac {
    pub(crate) fn new(dir: &Path) -> Self {
        let languages = Languages::default();
        languages.set(&["fr-FR", "de-DE", "en-US"]);
        Self {
            dir: dir.to_path_buf(),
            languages,
            microphones: Microphones::default(),
            display: Display::default(),
            local: Some(LAUNCH_TIME),
        }
    }

    pub(crate) fn at(mut self, local: LocalDateTime) -> Self {
        self.local = Some(local);
        self
    }

    pub(crate) fn plugging(mut self, microphones: &[Microphone]) -> Self {
        self.microphones = Microphones(microphones.to_vec());
        self
    }

    /// Lance l'application sur le fichier des réglages réel de ce Mac.
    pub(crate) fn launch(&self) -> (Arc<AdjustSettings>, LoadReport) {
        self.launch_with(JsonSettingsFile::in_dir(&self.dir))
    }

    /// Lance l'application sur `file`.
    pub(crate) fn launch_with(&self, file: JsonSettingsFile) -> (Arc<AdjustSettings>, LoadReport) {
        let ports = SettingsPorts {
            store: Box::new(file),
            clock: Box::new(FixedLocalTime(self.local)),
            languages: Box::new(self.languages.clone()),
            microphones: Box::new(self.microphones.clone()),
            system_shortcuts: Box::new(NoSystemShortcut),
            display: Box::new(self.display.clone()),
            launch_at_login: LaunchAtLoginRequests::channel().0,
            welcome: WelcomeRequests::channel().0.feedback(),
        };
        AdjustSettings::load(ports, vec!["fr-FR".to_owned()])
    }
}

pub(crate) fn microphone(id: &str, name: &str) -> Microphone {
    Microphone {
        id: MicrophoneId(id.to_owned()),
        name: name.to_owned(),
    }
}

pub(crate) fn language(id: &str) -> DictationLanguage {
    DictationLanguage(id.to_owned())
}

/// Les opérations réelles, qui s'arrêtent net après `limit` opérations faites : arrêt brutal simulé, sans processus
/// tué. L'opération en cours à l'arrêt n'a aucun effet, sauf l'écriture d'un fichier, qui n'en laisse que la première
/// moitié ; plus rien ne se fait ensuite.
#[derive(Debug)]
pub(crate) struct StopAfter {
    limit: usize,
    done: usize,
}

impl StopAfter {
    pub(crate) const fn new(limit: usize) -> Self {
        Self { limit, done: 0 }
    }

    fn step(
        &mut self,
        partial: impl FnOnce(),
        run: impl FnOnce() -> io::Result<()>,
    ) -> io::Result<()> {
        if self.done >= self.limit {
            if self.done == self.limit {
                partial();
            }
            self.done = self.limit + 1;
            return Err(io::Error::other("arrêt brutal simulé"));
        }
        run()?;
        self.done += 1;
        Ok(())
    }
}

impl FileSteps for StopAfter {
    fn create_dir_all(&mut self, dir: &Path) -> io::Result<()> {
        self.step(|| {}, || SystemFileSteps.create_dir_all(dir))
    }

    fn write_file(&mut self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        let half = &bytes[..bytes.len() / 2];
        self.step(
            || fs::write(path, half).expect("moitié du fichier écrite"),
            || SystemFileSteps.write_file(path, bytes),
        )
    }

    fn rename(&mut self, from: &Path, to: &Path) -> io::Result<()> {
        self.step(|| {}, || SystemFileSteps.rename(from, to))
    }

    fn link(&mut self, from: &Path, to: &Path) -> io::Result<()> {
        self.step(|| {}, || SystemFileSteps.link(from, to))
    }

    fn remove_file(&mut self, path: &Path) -> io::Result<()> {
        self.step(|| {}, || SystemFileSteps.remove_file(path))
    }

    fn sync_dir(&mut self, dir: &Path) -> io::Result<()> {
        self.step(|| {}, || SystemFileSteps.sync_dir(dir))
    }
}
