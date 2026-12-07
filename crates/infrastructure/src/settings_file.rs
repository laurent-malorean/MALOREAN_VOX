//! `JsonSettingsFile`, adaptateur du port du fichier des réglages : `settings.json` (UTF-8, un objet JSON) dans
//! `~/Library/Application Support/MALOREAN_VOX`. Il ne fait qu'exécuter : la syntaxe du fichier est classée par la
//! fonction pure `parse_settings`, et ce qu'il advient d'un fichier illisible est décidé par le domaine
//! (`LoadedSettings::from_read`) et le cas d'usage (`AdjustSettings`).
//!
//! - Lecture : au plus `SETTINGS_FILE_MAX_BYTES` octets et un de plus, jamais tout un fichier trop gros ; les champs
//!   inconnus lus au lancement sont gardés tels quels pour chaque réécriture.
//! - Écriture entière : fichier `.settings.json.tmp` dans le même dossier, puis renommage sur `settings.json` ; un
//!   arrêt brutal laisse l'ancien fichier ou le nouveau, jamais un fichier à moitié écrit.
//! - Mise de côté : renommage vers `reglages.illisible-AAAAMMJJ-HHMMSS[-n]`, seulement sous un nom libre.
//!
//! Les opérations qui changent le disque passent par `FileSteps`, que les tests remplacent pour simuler un arrêt
//! brutal après chacune.

use application::ports::{SettingsFileError, SettingsStore};
use domain::settings::{
    LocalDateTime, Microphone, MicrophoneId, SETTINGS_FILE_MAX_BYTES, SETTINGS_SET_ASIDE_ATTEMPTS,
    SetAsideName, Settings, SettingsRead, StoredFields, StoredValue,
};
use serde_json::{Map, Value};
use std::fmt;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

/// Nom du fichier des réglages.
pub const SETTINGS_FILE_NAME: &str = "settings.json";

/// Nom du fichier temporaire de l'écriture, dans le même dossier.
const TEMPORARY_FILE_NAME: &str = ".settings.json.tmp";

/// Dossier des réglages, sous le dossier de l'utilisateur.
const SETTINGS_DIR_UNDER_HOME: &str = "Library/Application Support/MALOREAN_VOX";

/// Noms des champs connus du fichier.
const BEEPS: &str = "beeps";
const DICTATION_LANGUAGE: &str = "dictation_language";
const MICROPHONE: &str = "microphone";
const DICTATION_SHORTCUT: &str = "dictation_shortcut";
const ACCESSIBILITY_GRANTED_BEFORE: &str = "accessibility_granted_before";
const KNOWN_FIELDS: [&str; 5] = [
    BEEPS,
    DICTATION_LANGUAGE,
    MICROPHONE,
    DICTATION_SHORTCUT,
    ACCESSIBILITY_GRANTED_BEFORE,
];

/// Les opérations qui changent le disque, une par étape de l'écriture et de la mise de côté.
pub trait FileSteps {
    /// Crée `dir` et ses parents s'ils manquent.
    ///
    /// # Errors
    /// L'erreur du système si le dossier ne peut pas être créé.
    fn create_dir_all(&mut self, dir: &Path) -> io::Result<()>;
    /// Écrit `bytes` dans `path`, remplacé s'il existe, et attend qu'ils soient sur le disque.
    ///
    /// # Errors
    /// L'erreur du système si le fichier ne peut pas être écrit.
    fn write_file(&mut self, path: &Path, bytes: &[u8]) -> io::Result<()>;
    /// Renomme `from` en `to`, d'un seul coup.
    ///
    /// # Errors
    /// L'erreur du système si le renommage est refusé.
    fn rename(&mut self, from: &Path, to: &Path) -> io::Result<()>;
}

/// Les opérations du système de fichiers de macOS.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemFileSteps;

impl FileSteps for SystemFileSteps {
    fn create_dir_all(&mut self, dir: &Path) -> io::Result<()> {
        fs::create_dir_all(dir)
    }

    fn write_file(&mut self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        let mut file = File::create(path)?;
        file.write_all(bytes)?;
        file.sync_all()
    }

    fn rename(&mut self, from: &Path, to: &Path) -> io::Result<()> {
        fs::rename(from, to)
    }
}

/// Le fichier des réglages dans un dossier ; sans dossier (aucun dossier de l'utilisateur), il ne peut être ni lu
/// ni écrit.
pub struct JsonSettingsFile {
    dir: Option<PathBuf>,
    /// Les champs inconnus lus au lancement, réécrits tels quels.
    unknown: Map<String, Value>,
    steps: Box<dyn FileSteps + Send>,
}

impl fmt::Debug for JsonSettingsFile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("JsonSettingsFile")
            .field("dir", &self.dir)
            .finish_non_exhaustive()
    }
}

impl JsonSettingsFile {
    /// Le fichier des réglages de l'utilisateur : `~/Library/Application Support/MALOREAN_VOX/settings.json`.
    #[must_use]
    pub fn user() -> Self {
        Self::under_home(std::env::var_os("HOME").map(PathBuf::from).as_deref())
    }

    /// Le fichier des réglages sous le dossier de l'utilisateur `home` ; aucun : il ne peut être ni lu ni écrit.
    #[must_use]
    pub fn under_home(home: Option<&Path>) -> Self {
        Self {
            dir: home.map(|home| home.join(SETTINGS_DIR_UNDER_HOME)),
            unknown: Map::new(),
            steps: Box::new(SystemFileSteps),
        }
    }

    /// Le fichier des réglages du dossier `dir`.
    #[must_use]
    pub fn in_dir(dir: impl Into<PathBuf>) -> Self {
        Self {
            dir: Some(dir.into()),
            unknown: Map::new(),
            steps: Box::new(SystemFileSteps),
        }
    }

    /// Le même fichier, dont l'écriture et la mise de côté passent par `steps`.
    #[must_use]
    pub fn with_steps(mut self, steps: impl FileSteps + Send + 'static) -> Self {
        self.steps = Box::new(steps);
        self
    }

    /// Le chemin du fichier des réglages ; aucun sans dossier.
    #[must_use]
    pub fn path(&self) -> Option<PathBuf> {
        self.dir.as_ref().map(|dir| dir.join(SETTINGS_FILE_NAME))
    }

    /// Le contenu entier à écrire pour `settings` : les champs inconnus lus au lancement, puis les réglages.
    fn contents(&self, settings: &Settings) -> Result<Vec<u8>, SettingsFileError> {
        let mut object = self.unknown.clone();
        let StoredFields {
            beeps,
            dictation_language,
            microphone,
            dictation_shortcut,
            accessibility_granted_before,
        } = settings.stored_fields();
        for (name, value) in [
            (BEEPS, beeps),
            (DICTATION_LANGUAGE, dictation_language),
            (MICROPHONE, microphone),
            (DICTATION_SHORTCUT, dictation_shortcut),
            (ACCESSIBILITY_GRANTED_BEFORE, accessibility_granted_before),
        ] {
            if let Some(value) = value.and_then(json_of) {
                object.insert(name.to_owned(), value);
            }
        }
        let mut bytes =
            serde_json::to_vec_pretty(&Value::Object(object)).map_err(|_| SettingsFileError)?;
        bytes.push(b'\n');
        Ok(bytes)
    }
}

impl SettingsStore for JsonSettingsFile {
    fn read(&mut self) -> SettingsRead {
        self.unknown = Map::new();
        let Some(path) = self.path() else {
            return SettingsRead::Inaccessible;
        };
        let file = match File::open(&path) {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return SettingsRead::Missing,
            Err(_) => return SettingsRead::Inaccessible,
        };
        let mut bytes = Vec::new();
        if file
            .take(SETTINGS_FILE_MAX_BYTES + 1)
            .read_to_end(&mut bytes)
            .is_err()
        {
            return SettingsRead::Inaccessible;
        }
        match parse_object(&bytes) {
            Some(mut object) => {
                let fields = stored_fields(&object);
                object.retain(|name, _| !KNOWN_FIELDS.contains(&name.as_str()));
                self.unknown = object;
                SettingsRead::Readable(fields)
            }
            None => SettingsRead::Unreadable,
        }
    }

    fn set_aside(&mut self, at: LocalDateTime) -> Result<SetAsideName, SettingsFileError> {
        let dir = self.dir.as_ref().ok_or(SettingsFileError)?;
        let settings = dir.join(SETTINGS_FILE_NAME);
        for attempt in 1..=SETTINGS_SET_ASIDE_ATTEMPTS {
            let name = SetAsideName::new(at, attempt);
            let target = dir.join(name.as_str());
            // Un nom qui ne peut pas être vérifié (dossier sans droit de parcours) ne peut pas non plus recevoir le
            // renommage, qui échoue alors pour la même raison : rien n'est jamais écrasé.
            if fs::symlink_metadata(&target).is_err() {
                self.steps
                    .rename(&settings, &target)
                    .map_err(|_| SettingsFileError)?;
                return Ok(name);
            }
        }
        Err(SettingsFileError)
    }

    fn write(&mut self, settings: &Settings) -> Result<(), SettingsFileError> {
        let bytes = self.contents(settings)?;
        let dir = self.dir.as_ref().ok_or(SettingsFileError)?;
        let temporary = dir.join(TEMPORARY_FILE_NAME);
        self.steps
            .create_dir_all(dir)
            .and_then(|()| self.steps.write_file(&temporary, &bytes))
            .and_then(|()| self.steps.rename(&temporary, &dir.join(SETTINGS_FILE_NAME)))
            .map_err(|_| SettingsFileError)
    }
}

/// Classe le contenu d'un fichier des réglages : lisible (ses champs connus) s'il fait au plus
/// `SETTINGS_FILE_MAX_BYTES` octets d'UTF-8 qui forment un objet JSON ; sinon illisible. Les champs connus sont lus
/// par la forme de leur valeur ; leur sens est décidé par le domaine.
#[must_use]
pub fn parse_settings(bytes: &[u8]) -> SettingsRead {
    parse_object(bytes).map_or(SettingsRead::Unreadable, |object| {
        SettingsRead::Readable(stored_fields(&object))
    })
}

/// L'objet JSON de `bytes`, s'il est lisible.
fn parse_object(bytes: &[u8]) -> Option<Map<String, Value>> {
    if u64::try_from(bytes.len()).map_or(true, |size| size > SETTINGS_FILE_MAX_BYTES) {
        return None;
    }
    let text = std::str::from_utf8(bytes).ok()?;
    match serde_json::from_str(text).ok()? {
        Value::Object(object) => Some(object),
        _ => None,
    }
}

fn stored_fields(object: &Map<String, Value>) -> StoredFields {
    let field = |name: &str| object.get(name).map(stored_value);
    StoredFields {
        beeps: field(BEEPS),
        dictation_language: field(DICTATION_LANGUAGE),
        microphone: field(MICROPHONE),
        dictation_shortcut: field(DICTATION_SHORTCUT),
        accessibility_granted_before: field(ACCESSIBILITY_GRANTED_BEFORE),
    }
}

/// La forme d'une valeur JSON : booléen, texte, micro (objet avec `id` et `name` textes), ou autre.
fn stored_value(value: &Value) -> StoredValue {
    match value {
        Value::Bool(flag) => StoredValue::Bool(*flag),
        Value::String(text) => StoredValue::Text(text.clone()),
        Value::Object(object) => match (object.get("id"), object.get("name")) {
            (Some(Value::String(id)), Some(Value::String(name))) => {
                StoredValue::Microphone(Box::new(Microphone {
                    id: MicrophoneId(id.clone()),
                    name: name.clone(),
                }))
            }
            _ => StoredValue::Other,
        },
        Value::Null | Value::Number(_) | Value::Array(_) => StoredValue::Other,
    }
}

/// La valeur JSON d'un champ à écrire ; aucune pour `Other`, que `Settings::stored_fields` ne rend jamais.
fn json_of(value: StoredValue) -> Option<Value> {
    match value {
        StoredValue::Bool(flag) => Some(Value::Bool(flag)),
        StoredValue::Text(text) => Some(Value::String(text)),
        StoredValue::Microphone(microphone) => {
            let Microphone { id, name } = *microphone;
            let mut object = Map::new();
            object.insert("id".to_owned(), Value::String(id.0));
            object.insert("name".to_owned(), Value::String(name));
            Some(Value::Object(object))
        }
        StoredValue::Other => None,
    }
}
