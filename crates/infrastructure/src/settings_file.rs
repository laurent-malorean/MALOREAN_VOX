//! `JsonSettingsFile`, adaptateur du port du fichier des réglages : `settings.json` (UTF-8, un objet JSON) dans
//! `~/Library/Application Support/MALOREAN_VOX`. Il ne fait qu'exécuter : la syntaxe du fichier est classée par la
//! fonction pure `parse_settings`, et ce qu'il advient d'un fichier illisible est décidé par le domaine
//! (`LoadedSettings::from_read`) et le cas d'usage (`AdjustSettings`).
//!
//! - Lecture : au plus `SETTINGS_FILE_MAX_BYTES` octets et un de plus, jamais tout un fichier trop gros ; les champs
//!   inconnus lus au lancement sont gardés tels quels pour chaque réécriture.
//! - Écriture entière : un fichier temporaire `.settings.json.<pid>-<n>.tmp` propre à cette écriture (jamais partagé
//!   avec une autre instance), créé en exclusif et en 0600 dans le même dossier, synchronisé, renommé sur
//!   `settings.json`, puis le dossier est synchronisé ; un arrêt brutal laisse l'ancien fichier ou le nouveau, jamais
//!   un fichier à moitié écrit. Un lien symbolique à la place de `settings.json` est remplacé, jamais suivi en
//!   écriture ; un lien au nom du temporaire fait échouer la création exclusive.
//! - Mise de côté : lien dur puis retrait vers `reglages.illisible-AAAAMMJJ-HHMMSS[-n]` : le lien échoue si le nom
//!   existe (rien n'est écrasé, même si un autre programme le prend entre-temps) et le nom suivant est tenté. Un arrêt
//!   entre le lien et le retrait est terminé à la lecture suivante.
//!   La synchronisation du dossier est un effet accessoire : son échec après un renommage réussi n'est pas une erreur.
//! - Volume sans liens durs : décision prise (08/12/2026), aucun code de reprise par copie. Les réglages vivent dans le
//!   dossier Application Support de l'utilisateur, toujours sur APFS, qui les accepte ; sur un autre volume, le lien
//!   échoue, la mise de côté rend une erreur explicite et aucune donnée n'est perdue.
//! - Au lancement : les temporaires laissés par un arrêt brutal et vieux de plus de `STALE_TEMPORARY_AGE` sont
//!   retirés ; un temporaire récent est peut-être en cours d'écriture par une autre instance.
//!
//! Les opérations qui changent le disque passent par `FileSteps`, que les tests remplacent pour simuler un arrêt
//! brutal après chacune.
//!
//! Concurrence entre instances (décision du 08/12/2026, constat : la mise de côté « lien, puis retrait de
//! `settings.json` » et sa reprise « même inode, puis retrait » supprimaient les réglages qu'une autre instance venait
//! de mettre en place entre les deux) : un verrou exclusif entre processus, `flock` sur le dossier des réglages lui-même
//! (`File::lock`, sans dépendance ni `unsafe` ; le système le rend à la fermeture, donc à la mort du processus). Il
//! couvre toute la séquence de chaque opération : lecture, reprise d'une mise de côté arrêtée et nettoyage des
//! temporaires ; mise de côté (fichier relu sous le verrou : un fichier absent ou redevenu lisible n'est jamais mis de
//! côté) ; mise en place d'un enregistrement (renommage du temporaire sur `settings.json`). Le temporaire, de nom
//! unique, s'écrit avant le verrou (deux enregistrements peuvent écrire leur temporaire en même temps, puis se mettent
//! en place l'un après l'autre) ; la synchronisation du dossier se fait après. Le verrou n'est tenu que le temps d'une
//! opération, jamais pendant l'attente de l'utilisateur ; s'il n'est pas obtenu en `LOCK_ATTEMPTS` essais espacés de
//! `LOCK_PAUSE` (1 s au total), l'opération échoue avec l'erreur existante sans rien modifier. Le dossier plutôt qu'un fichier
//! de verrou dédié : aucun fichier de plus à créer, ce qui reste possible dans un dossier en lecture seule, où les
//! réglages se lisent toujours. Un autre programme qui écrit `settings.json` sans ce verrou n'est pas couvert ; une
//! seule instance de l'application n'est pas imposée (hors périmètre).
//!
//! Attente dans un même processus (décision du 08/12/2026, constat : sous charge, huit fils qui enregistrent en
//! rafale faisaient échouer l'un d'eux, perdant 200 essais de suite contre les autres fils, sans aucune autre
//! instance) : avant le verrou entre processus, chaque opération prend son tour sur le dossier des réglages dans ce
//! processus (`Turn`, un par dossier, reconnu par son appareil et son numéro), dans l'ordre d'arrivée. Le délai de
//! 1 s ne compte donc que l'attente d'une autre instance : les opérations d'un même processus ne se font jamais
//! échouer entre elles, quel que soit leur nombre. L'attente d'un tour est bornée par ses progrès : elle échoue
//! seulement si un même tour est gardé `TURN_STALL_PAUSES` tranches de `TURN_PAUSE` (2 s) sans être rendu, l'erreur
//! existante, sans rien modifier.

use application::ports::{SettingsFileError, SettingsStore};
use domain::settings::{
    LocalDateTime, Microphone, MicrophoneId, SETTINGS_FILE_MAX_BYTES, SETTINGS_SET_ASIDE_ATTEMPTS,
    SetAsideName, Settings, SettingsRead, StoredFields, StoredValue,
};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, VecDeque};
use std::fmt;
use std::fs::{self, File, TryLockError};
use std::io::{self, Read, Write};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

/// Nom du fichier des réglages.
pub const SETTINGS_FILE_NAME: &str = "settings.json";

/// Début et fin des noms des fichiers temporaires de l'écriture, dans le même dossier : `<début><pid>-<n><fin>`.
const TEMPORARY_PREFIX: &str = ".settings.json.";
const TEMPORARY_SUFFIX: &str = ".tmp";

/// Nom fixe du fichier temporaire des versions précédentes, nettoyé au lancement.
const LEGACY_TEMPORARY_FILE_NAME: &str = ".settings.json.tmp";

/// Nombre de noms de fichier temporaire tentés avant d'abandonner une écriture.
const TEMPORARY_NAME_ATTEMPTS: u32 = 16;

/// Âge à partir duquel un fichier temporaire est un reste d'arrêt brutal et non l'écriture d'une autre instance.
const STALE_TEMPORARY_AGE: Duration = Duration::from_secs(60);

/// Essais de prise du verrou du dossier des réglages, espacés de `LOCK_PAUSE` : 1 s d'attente au plus.
const LOCK_ATTEMPTS: u32 = 200;
const LOCK_PAUSE: Duration = Duration::from_millis(5);

/// Attente d'un tour dans ce processus, par tranches de `TURN_PAUSE` : une opération qui garde son tour pendant
/// `TURN_STALL_PAUSES` tranches pleines (2 s : le délai du verrou d'une autre instance, 1 s, plus 1 s pour l'opération
/// elle-même) sans le rendre fait échouer celles qui l'attendent.
const TURN_PAUSE: Duration = Duration::from_millis(10);
const TURN_STALL_PAUSES: u32 = 200;

/// Un dossier des réglages, par son appareil et son numéro : deux chemins du même dossier ont le même tour.
type DirKey = (u64, u64);

/// Les tours d'un dossier des réglages dans ce processus : celui qui tient le tour, ceux qui l'attendent, dans
/// l'ordre d'arrivée, et le nombre de tours rendus (les progrès que voient ceux qui attendent).
#[derive(Debug, Default)]
struct DirTurns {
    holder: Option<u64>,
    waiting: VecDeque<u64>,
    handed_back: u64,
}

/// Les tours des opérations de ce processus, par dossier des réglages ; une entrée par dossier déjà servi, gardée
/// (un seul dossier dans l'application).
static TURNS: Mutex<BTreeMap<DirKey, DirTurns>> = Mutex::new(BTreeMap::new());

/// Réveille ceux qui attendent un tour quand un tour change.
static TURN_CHANGED: Condvar = Condvar::new();

/// Numéro des tours de ce processus.
static TURN_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Début du nom d'un fichier mis de côté.
const SET_ASIDE_PREFIX: &str = "reglages.illisible-";

/// Droits du fichier des réglages : lecture et écriture par son propriétaire seulement.
const SETTINGS_FILE_MODE: u32 = 0o600;

/// Numéro des fichiers temporaires de ce processus.
static TEMPORARY_COUNTER: AtomicU64 = AtomicU64::new(0);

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
    /// Crée `path` en exclusif (jamais un fichier ou un lien déjà là, suivi ou non), en 0600, y écrit `bytes` et
    /// attend qu'ils soient sur le disque.
    ///
    /// # Errors
    /// `AlreadyExists` si `path` existe ; sinon l'erreur du système si le fichier ne peut pas être écrit.
    fn write_file(&mut self, path: &Path, bytes: &[u8]) -> io::Result<()>;
    /// Renomme `from` en `to`, d'un seul coup ; `to`, s'il existe, est remplacé.
    ///
    /// # Errors
    /// L'erreur du système si le renommage est refusé.
    fn rename(&mut self, from: &Path, to: &Path) -> io::Result<()>;
    /// Donne à `from` un second nom `to`, d'un seul coup ; rien n'est remplacé.
    ///
    /// # Errors
    /// `AlreadyExists` si `to` existe ; sinon l'erreur du système si le lien est refusé.
    fn link(&mut self, from: &Path, to: &Path) -> io::Result<()>;
    /// Retire le fichier `path`.
    ///
    /// # Errors
    /// L'erreur du système si le fichier ne peut pas être retiré.
    fn remove_file(&mut self, path: &Path) -> io::Result<()>;
    /// Attend que le contenu du dossier `dir` (les noms) soit sur le disque.
    ///
    /// # Errors
    /// L'erreur du système si le dossier ne peut pas être synchronisé.
    fn sync_dir(&mut self, dir: &Path) -> io::Result<()>;
}

/// Les opérations du système de fichiers de macOS.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemFileSteps;

impl FileSteps for SystemFileSteps {
    fn create_dir_all(&mut self, dir: &Path) -> io::Result<()> {
        fs::create_dir_all(dir)
    }

    fn write_file(&mut self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        let mut file = File::options()
            .write(true)
            .create_new(true)
            .mode(SETTINGS_FILE_MODE)
            .open(path)?;
        file.write_all(bytes)?;
        file.sync_all()
    }

    fn rename(&mut self, from: &Path, to: &Path) -> io::Result<()> {
        fs::rename(from, to)
    }

    fn link(&mut self, from: &Path, to: &Path) -> io::Result<()> {
        fs::hard_link(from, to)
    }

    fn remove_file(&mut self, path: &Path) -> io::Result<()> {
        fs::remove_file(path)
    }

    fn sync_dir(&mut self, dir: &Path) -> io::Result<()> {
        File::open(dir)?.sync_all()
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

    /// Écrit `bytes` dans un fichier temporaire neuf de `dir` ; rend son chemin. Un nom déjà pris (reste d'un
    /// processus de même numéro) fait passer au nom suivant, jusqu'à `TEMPORARY_NAME_ATTEMPTS`.
    fn write_temporary(&mut self, dir: &Path, bytes: &[u8]) -> io::Result<PathBuf> {
        for _ in 0..TEMPORARY_NAME_ATTEMPTS {
            let number = TEMPORARY_COUNTER.fetch_add(1, Ordering::Relaxed);
            let temporary = dir.join(format!(
                "{TEMPORARY_PREFIX}{}-{number}{TEMPORARY_SUFFIX}",
                std::process::id()
            ));
            match self.steps.write_file(&temporary, bytes) {
                Ok(()) => return Ok(temporary),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                Err(error) => {
                    self.discard(&temporary);
                    return Err(error);
                }
            }
        }
        Err(io::ErrorKind::AlreadyExists.into())
    }

    /// Retire le temporaire `temporary` d'une écriture qui échoue. Si le retrait échoue aussi, le fichier reste et le
    /// nettoyage du lancement suivant le retire : l'erreur de l'écriture est celle qui compte.
    fn discard(&mut self, temporary: &Path) {
        drop(self.steps.remove_file(temporary));
    }
}

impl SettingsStore for JsonSettingsFile {
    fn read(&mut self) -> SettingsRead {
        self.unknown = Map::new();
        let Some(path) = self.path() else {
            return SettingsRead::Inaccessible;
        };
        let Some(dir) = path.parent() else {
            return SettingsRead::Inaccessible;
        };
        let _lock = match lock_settings_dir(dir) {
            Ok(lock) => lock,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return SettingsRead::Missing,
            Err(_) => return SettingsRead::Inaccessible,
        };
        finish_interrupted_set_aside(self.steps.as_mut(), &path, dir);
        remove_stale_temporaries(self.steps.as_mut(), dir);
        let file = match File::open(&path) {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return SettingsRead::Missing,
            Err(_) => return SettingsRead::Inaccessible,
        };
        let Ok(bytes) = read_bounded(file) else {
            return SettingsRead::Inaccessible;
        };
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
        let _lock = lock_settings_dir(dir).map_err(|_| SettingsFileError)?;
        // Relu sous le verrou : une autre instance a pu le mettre de côté, ou le remplacer par des réglages lisibles.
        let still_unreadable = File::open(&settings)
            .and_then(read_bounded)
            .is_ok_and(|bytes| parse_object(&bytes).is_none());
        if !still_unreadable {
            return Err(SettingsFileError);
        }
        for attempt in 1..=SETTINGS_SET_ASIDE_ATTEMPTS {
            let name = SetAsideName::new(at, attempt);
            match self.steps.link(&settings, &dir.join(name.as_str())) {
                Ok(()) => {
                    self.steps
                        .remove_file(&settings)
                        .map_err(|_| SettingsFileError)?;
                    return Ok(name);
                }
                // Le nom est pris, peut-être à l'instant par un autre programme : jamais écrasé, nom suivant.
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                Err(_) => return Err(SettingsFileError),
            }
        }
        Err(SettingsFileError)
    }

    fn write(&mut self, settings: &Settings) -> Result<(), SettingsFileError> {
        let bytes = self.contents(settings)?;
        let dir = self.dir.as_ref().ok_or(SettingsFileError)?;
        let dir = dir.clone();
        self.write_whole(&dir, &bytes)
            .map_err(|_| SettingsFileError)
    }
}

impl JsonSettingsFile {
    /// Les étapes d'une écriture entière : dossier, temporaire neuf, renommage sur le fichier, dossier synchronisé.
    fn write_whole(&mut self, dir: &Path, bytes: &[u8]) -> io::Result<()> {
        self.steps.create_dir_all(dir)?;
        let temporary = self.write_temporary(dir, bytes)?;
        let placed = lock_settings_dir(dir).and_then(|lock| {
            self.steps
                .rename(&temporary, &dir.join(SETTINGS_FILE_NAME))
                .map(|()| drop(lock))
        });
        if let Err(error) = placed {
            self.discard(&temporary);
            return Err(error);
        }
        // Le nouveau fichier est en place : l'enregistrement est réussi. La synchronisation du dossier ne fait que
        // hâter sa durabilité (effet accessoire) ; son échec ne se rend pas comme un échec de l'enregistrement.
        drop(self.steps.sync_dir(dir));
        Ok(())
    }
}

/// Le verrou du dossier des réglages, tenu jusqu'à sa fin : d'abord le verrou entre processus (fichier fermé), puis
/// le tour dans ce processus.
#[derive(Debug)]
struct SettingsDirLock {
    _between_processes: File,
    _turn: Turn,
}

/// Prend le verrou exclusif du dossier des réglages `dir`, rendu à sa fin (ou à la mort du processus). D'abord le tour
/// dans ce processus, dans l'ordre d'arrivée (voir `Turn::take`) ; puis le verrou entre processus : tenu par une autre
/// instance, il est réessayé `LOCK_ATTEMPTS` fois, espacées de `LOCK_PAUSE`.
///
/// # Errors
/// `NotFound` sans dossier, `WouldBlock` si le tour ou le verrou reste tenu, sinon l'erreur du système.
fn lock_settings_dir(dir: &Path) -> io::Result<SettingsDirLock> {
    let lock = File::open(dir)?;
    let metadata = lock.metadata()?;
    let turn = Turn::take((metadata.dev(), metadata.ino()))?;
    for _ in 0..LOCK_ATTEMPTS {
        match lock.try_lock() {
            Ok(()) => {
                return Ok(SettingsDirLock {
                    _between_processes: lock,
                    _turn: turn,
                });
            }
            Err(TryLockError::WouldBlock) => thread::sleep(LOCK_PAUSE),
            Err(TryLockError::Error(error)) => return Err(error),
        }
    }
    Err(io::ErrorKind::WouldBlock.into())
}

/// Le tour d'une opération sur un dossier des réglages dans ce processus, rendu à sa fin.
#[derive(Debug)]
struct Turn {
    dir: DirKey,
    number: u64,
}

impl Turn {
    /// Attend le tour du dossier `dir`, après ceux arrivés avant. L'attente n'a pas de durée totale fixe : elle dure
    /// tant que des tours sont rendus ; si un même tour est gardé `TURN_STALL_PAUSES` tranches pleines de `TURN_PAUSE`,
    /// elle s'arrête. Un réveil sans changement de tour ne compte pas : l'attente n'est jamais plus courte.
    ///
    /// # Errors
    /// `WouldBlock` si un même tour est gardé `TURN_STALL_PAUSES` tranches de `TURN_PAUSE`.
    fn take(dir: DirKey) -> io::Result<Self> {
        let number = TURN_COUNTER.fetch_add(1, Ordering::Relaxed);
        let mut turns = all_turns();
        let arrived = turns.entry(dir).or_default();
        arrived.waiting.push_back(number);
        let mut handed_back_seen = arrived.handed_back;
        let mut stalled = 0;
        loop {
            let dir_turns = turns.entry(dir).or_default();
            if dir_turns.holder.is_none() && dir_turns.waiting.front() == Some(&number) {
                dir_turns.waiting.pop_front();
                dir_turns.holder = Some(number);
                return Ok(Self { dir, number });
            }
            if dir_turns.handed_back != handed_back_seen {
                handed_back_seen = dir_turns.handed_back;
                stalled = 0;
            }
            if stalled >= TURN_STALL_PAUSES {
                dir_turns.waiting.retain(|&waiting| waiting != number);
                TURN_CHANGED.notify_all();
                return Err(io::ErrorKind::WouldBlock.into());
            }
            let (woken, wait) = TURN_CHANGED
                .wait_timeout(turns, TURN_PAUSE)
                .unwrap_or_else(PoisonError::into_inner);
            turns = woken;
            if wait.timed_out() {
                stalled += 1;
            }
        }
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        let mut turns = all_turns();
        if let Some(dir_turns) = turns.get_mut(&self.dir)
            && dir_turns.holder == Some(self.number)
        {
            dir_turns.holder = None;
            dir_turns.handed_back += 1;
        }
        TURN_CHANGED.notify_all();
    }
}

/// Les tours de ce processus. Aucune opération ne panique en les tenant ; un empoisonnement venu d'ailleurs laisse
/// donc des tours cohérents, repris tels quels.
fn all_turns() -> MutexGuard<'static, BTreeMap<DirKey, DirTurns>> {
    TURNS.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Au plus `SETTINGS_FILE_MAX_BYTES` octets de `file` et un de plus, jamais tout un fichier trop gros.
fn read_bounded(file: File) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    file.take(SETTINGS_FILE_MAX_BYTES + 1)
        .read_to_end(&mut bytes)?;
    Ok(bytes)
}

/// Termine une mise de côté arrêtée entre le lien et le retrait : si `settings` est le même fichier qu'un fichier
/// mis de côté de `dir`, il est retiré (son contenu est gardé sous l'autre nom). Sans effet si l'un ne peut pas être
/// lu ou retiré : la lecture suit son cours et la mise de côté se refait au besoin.
fn finish_interrupted_set_aside(steps: &mut dyn FileSteps, settings: &Path, dir: &Path) {
    let Ok(metadata) = fs::symlink_metadata(settings) else {
        return;
    };
    if !metadata.is_file() || metadata.nlink() < 2 {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let kept_aside = entries.flatten().any(|entry| {
        entry
            .file_name()
            .to_string_lossy()
            .starts_with(SET_ASIDE_PREFIX)
            && fs::symlink_metadata(entry.path()).is_ok_and(|other| {
                other.is_file() && other.ino() == metadata.ino() && other.dev() == metadata.dev()
            })
    });
    if kept_aside {
        drop(steps.remove_file(settings));
    }
}

/// Retire de `dir` les fichiers temporaires d'écriture (motif `.settings.json.<unique>.tmp` et ancien nom fixe) vieux
/// de plus de `STALE_TEMPORARY_AGE`. Un lien est retiré lui-même, jamais suivi. Un fichier qui ne peut pas être retiré
/// reste : le lancement suivant réessaie.
fn remove_stale_temporaries(steps: &mut dyn FileSteps, dir: &Path) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        if !is_temporary_name(&entry.file_name().to_string_lossy()) {
            continue;
        }
        let stale = fs::symlink_metadata(entry.path())
            .and_then(|metadata| metadata.modified())
            .is_ok_and(|modified| {
                modified
                    .elapsed()
                    .is_ok_and(|age| age > STALE_TEMPORARY_AGE)
            });
        if stale {
            drop(steps.remove_file(&entry.path()));
        }
    }
}

/// Si `name` est celui d'un fichier temporaire d'écriture.
fn is_temporary_name(name: &str) -> bool {
    name == LEGACY_TEMPORARY_FILE_NAME
        || name
            .strip_prefix(TEMPORARY_PREFIX)
            .and_then(|rest| rest.strip_suffix(TEMPORARY_SUFFIX))
            .is_some_and(|unique| !unique.is_empty())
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
