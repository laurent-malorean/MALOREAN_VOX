//! Deux instances de l'application sur le même dossier des réglages : chaque opération sur le disque (lecture et
//! reprise, mise de côté, enregistrement, nettoyage) se fait entière, l'une après l'autre, sous le verrou du dossier
//! des réglages ; aucune ne supprime ce qu'une autre vient d'enregistrer. Une instance est un `JsonSettingsFile` sur
//! le même dossier ; le test s'intercale entre deux étapes de la première pour lancer la seconde au pire moment.

use crate::support::{
    LAUNCH_TIME, Mac, TestDir, names_in, set_aside_names, settings_bytes, settings_json,
    write_settings,
};
use application::adjust_settings::FileAccess;
use application::ports::{SettingsControl, SettingsFileError, SettingsStore};
use domain::settings::{Beeps, SetAsideName, Settings, SettingsFileFate, SettingsRead};
use infrastructure::settings_file::{
    FileSteps, JsonSettingsFile, SETTINGS_FILE_NAME, SystemFileSteps,
};
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, SystemTime};

/// Durée maximale d'une attente entre le test et une autre instance.
const RENDEZVOUS_LIMIT: Duration = Duration::from_secs(10);

const FIRST_NAME: &str = "reglages.illisible-20261207-140305";
const UNREADABLE: &[u8] = b"{pas du json";

/// Ce que fait le test au moment choisi, une fois.
type Action = Box<dyn FnOnce() + Send>;

/// Les opérations réelles, avec trois moments où le test s'intercale : juste après le lien d'une mise de côté, juste
/// avant le retrait d'un fichier dont le nom commence par un début donné, juste après l'écriture d'un temporaire.
#[derive(Default)]
struct Interleaved {
    after_link: Option<Action>,
    before_removing: Option<(&'static str, Action)>,
    after_write: Option<Sender<()>>,
}

impl Interleaved {
    fn after_link(action: impl FnOnce() + Send + 'static) -> Self {
        Self {
            after_link: Some(Box::new(action)),
            ..Self::default()
        }
    }

    fn before_removing(prefix: &'static str, action: impl FnOnce() + Send + 'static) -> Self {
        Self {
            before_removing: Some((prefix, Box::new(action))),
            ..Self::default()
        }
    }

    fn signalling_after_write(written: Sender<()>) -> Self {
        Self {
            after_write: Some(written),
            ..Self::default()
        }
    }
}

impl FileSteps for Interleaved {
    fn create_dir_all(&mut self, dir: &Path) -> io::Result<()> {
        SystemFileSteps.create_dir_all(dir)
    }

    fn write_file(&mut self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        SystemFileSteps.write_file(path, bytes)?;
        if let Some(written) = self.after_write.take() {
            written.send(()).expect("le test attend l'écriture");
        }
        Ok(())
    }

    fn rename(&mut self, from: &Path, to: &Path) -> io::Result<()> {
        SystemFileSteps.rename(from, to)
    }

    fn link(&mut self, from: &Path, to: &Path) -> io::Result<()> {
        SystemFileSteps.link(from, to)?;
        if let Some(action) = self.after_link.take() {
            action();
        }
        Ok(())
    }

    fn remove_file(&mut self, path: &Path) -> io::Result<()> {
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned());
        if let Some((prefix, _)) = &self.before_removing
            && name.is_some_and(|name| name.starts_with(prefix))
            && let Some((_, action)) = self.before_removing.take()
        {
            action();
        }
        SystemFileSteps.remove_file(path)
    }

    fn sync_dir(&mut self, dir: &Path) -> io::Result<()> {
        SystemFileSteps.sync_dir(dir)
    }
}

fn beeps_on() -> Settings {
    Settings {
        beeps: Beeps::On,
        ..Settings::default()
    }
}

/// Le fil d'un enregistrement lancé par le test au moment choisi.
type Started = Arc<Mutex<Option<JoinHandle<Result<(), SettingsFileError>>>>>;

/// Le résultat d'une opération faite par le test au moment choisi.
type Outcome = Arc<Mutex<Option<Result<(), SettingsFileError>>>>;

/// L'enregistrement des bips activés par une seconde instance, fait sur-le-champ dans le fil de la première.
fn save_beeps_on_now(dir: &Path, outcome: &Outcome) -> impl FnOnce() + Send + 'static {
    let dir = dir.to_path_buf();
    let outcome = Arc::clone(outcome);
    move || {
        let saved = JsonSettingsFile::in_dir(&dir).write(&beeps_on());
        *outcome.lock().expect("verrou du résultat") = Some(saved);
    }
}

/// L'enregistrement des bips activés par une seconde instance, dans son propre fil : l'action rend la main dès que
/// la seconde a écrit son fichier temporaire, prête à le mettre en place. Le fil est rendu par `started`.
fn save_beeps_on_beside(dir: &Path, started: &Started) -> impl FnOnce() + Send + 'static {
    let dir = dir.to_path_buf();
    let started = Arc::clone(started);
    move || {
        let (written, wait_written) = mpsc::channel();
        let mut second =
            JsonSettingsFile::in_dir(&dir).with_steps(Interleaved::signalling_after_write(written));
        let save = thread::spawn(move || second.write(&beeps_on()));
        wait_written
            .recv_timeout(RENDEZVOUS_LIMIT)
            .expect("la seconde instance a écrit son fichier temporaire");
        *started.lock().expect("verrou du fil") = Some(save);
    }
}

fn taken<T>(slot: &Arc<Mutex<Option<T>>>) -> T {
    slot.lock()
        .expect("verrou du résultat")
        .take()
        .expect("le test s'est intercalé")
}

/// Les fichiers temporaires d'enregistrement de `dir`.
fn temporaries(dir: &Path) -> Vec<String> {
    names_in(dir)
        .into_iter()
        .filter(|name| name.starts_with(".settings.json.") && name.ends_with(".tmp"))
        .collect()
}

/// Laisse une mise de côté arrêtée entre le lien et le retrait : `{pas du json` sous `settings.json` et `FIRST_NAME`.
fn interrupted_set_aside(dir: &Path) {
    write_settings(dir, UNREADABLE);
    fs::hard_link(dir.join(SETTINGS_FILE_NAME), dir.join(FIRST_NAME)).expect("lien dur");
}

// @spec reglages.appliquer.ecriture-pendant-la-mise-de-cote
// Passe aussi sans verrou : la seconde instance rend la main avant son renommage et la première retire `settings.json`
// d'abord. Il prouve le bon résultat avec le verrou (les deux réussissent) ; le défaut est prouvé par la variante sans
// attente, `a_save_that_cannot_wait_for_the_end_of_a_set_aside_fails_and_changes_nothing`.
#[test]
fn a_save_by_another_instance_during_a_set_aside_is_never_removed() {
    let test = TestDir::new("concurrence-mise-de-cote");
    let dir = test.created_settings_dir();
    write_settings(&dir, UNREADABLE);
    let started = Arc::new(Mutex::new(None));
    let mut first = JsonSettingsFile::in_dir(&dir).with_steps(Interleaved::after_link(
        save_beeps_on_beside(&dir, &started),
    ));
    assert_eq!(first.read(), SettingsRead::Unreadable);

    let named = first.set_aside(LAUNCH_TIME);
    let saved = taken(&started).join().expect("fil terminé");

    assert_eq!(named, Ok(SetAsideName::new(LAUNCH_TIME, 1)));
    assert_eq!(saved, Ok(()));
    assert!(
        dir.join(SETTINGS_FILE_NAME).exists(),
        "les réglages enregistrés par la seconde instance ont été supprimés"
    );
    assert_eq!(settings_json(&dir)["beeps"], serde_json::Value::Bool(true));
    assert_eq!(set_aside_names(&dir), vec![FIRST_NAME]);
    assert_eq!(
        fs::read(dir.join(FIRST_NAME)).expect("mis de côté"),
        UNREADABLE
    );
    assert_eq!(temporaries(&dir), Vec::<String>::new());
}

// @spec reglages.appliquer.ecriture-pendant-la-mise-de-cote
#[test]
fn a_save_that_cannot_wait_for_the_end_of_a_set_aside_fails_and_changes_nothing() {
    let test = TestDir::new("concurrence-mise-de-cote-sans-attente");
    let dir = test.created_settings_dir();
    write_settings(&dir, UNREADABLE);
    let outcome = Outcome::default();
    let mut first = JsonSettingsFile::in_dir(&dir)
        .with_steps(Interleaved::after_link(save_beeps_on_now(&dir, &outcome)));
    assert_eq!(first.read(), SettingsRead::Unreadable);

    let named = first.set_aside(LAUNCH_TIME);
    let saved = taken(&outcome);

    assert!(
        saved.is_err() || dir.join(SETTINGS_FILE_NAME).exists(),
        "l'enregistrement de la seconde instance a réussi, puis ses réglages ont été supprimés"
    );
    assert_eq!(saved, Err(SettingsFileError));
    assert_eq!(named, Ok(SetAsideName::new(LAUNCH_TIME, 1)));
    assert_eq!(names_in(&dir), vec![FIRST_NAME]);
    assert_eq!(
        fs::read(dir.join(FIRST_NAME)).expect("mis de côté"),
        UNREADABLE
    );
}

// @spec reglages.appliquer.ecriture-pendant-la-reprise
// Passe aussi sans verrou, pour la même raison que pendant la mise de côté ; le défaut est prouvé par la variante sans
// attente, `a_save_that_cannot_wait_for_the_end_of_the_resumed_set_aside_fails_and_changes_nothing`.
#[test]
fn a_save_by_another_instance_during_the_resumed_set_aside_is_never_removed() {
    let test = TestDir::new("concurrence-reprise");
    let dir = test.created_settings_dir();
    interrupted_set_aside(&dir);
    let started = Arc::new(Mutex::new(None));
    let mut first = JsonSettingsFile::in_dir(&dir).with_steps(Interleaved::before_removing(
        SETTINGS_FILE_NAME,
        save_beeps_on_beside(&dir, &started),
    ));

    let read = first.read();
    let saved = taken(&started).join().expect("fil terminé");

    assert_eq!(read, SettingsRead::Missing);
    assert_eq!(saved, Ok(()));
    assert!(
        dir.join(SETTINGS_FILE_NAME).exists(),
        "les réglages enregistrés par la seconde instance ont été supprimés"
    );
    assert_eq!(settings_json(&dir)["beeps"], serde_json::Value::Bool(true));
    assert_eq!(set_aside_names(&dir), vec![FIRST_NAME]);
    assert_eq!(
        fs::read(dir.join(FIRST_NAME)).expect("mis de côté"),
        UNREADABLE
    );
    assert_eq!(temporaries(&dir), Vec::<String>::new());
}

// @spec reglages.appliquer.ecriture-pendant-la-reprise
#[test]
fn a_save_that_cannot_wait_for_the_end_of_the_resumed_set_aside_fails_and_changes_nothing() {
    let test = TestDir::new("concurrence-reprise-sans-attente");
    let dir = test.created_settings_dir();
    interrupted_set_aside(&dir);
    let outcome = Outcome::default();
    let mut first = JsonSettingsFile::in_dir(&dir).with_steps(Interleaved::before_removing(
        SETTINGS_FILE_NAME,
        save_beeps_on_now(&dir, &outcome),
    ));

    let read = first.read();
    let saved = taken(&outcome);

    assert!(
        saved.is_err() || dir.join(SETTINGS_FILE_NAME).exists(),
        "l'enregistrement de la seconde instance a réussi, puis ses réglages ont été supprimés"
    );
    assert_eq!(saved, Err(SettingsFileError));
    assert_eq!(read, SettingsRead::Missing);
    assert_eq!(names_in(&dir), vec![FIRST_NAME]);
    assert_eq!(
        fs::read(dir.join(FIRST_NAME)).expect("mis de côté"),
        UNREADABLE
    );
}

// @spec reglages.appliquer.mises-de-cote-simultanees
#[test]
fn two_set_asides_of_the_same_file_keep_its_content_once() {
    let test = TestDir::new("concurrence-deux-mises-de-cote");
    let dir = test.created_settings_dir();
    write_settings(&dir, UNREADABLE);
    let mut second = JsonSettingsFile::in_dir(&dir);
    assert_eq!(second.read(), SettingsRead::Unreadable);
    let outcome = Arc::new(Mutex::new(None));
    let second_outcome = Arc::clone(&outcome);
    let mut first = JsonSettingsFile::in_dir(&dir).with_steps(Interleaved::after_link(move || {
        *second_outcome.lock().expect("verrou du résultat") = Some(second.set_aside(LAUNCH_TIME));
    }));
    assert_eq!(first.read(), SettingsRead::Unreadable);

    let named = first.set_aside(LAUNCH_TIME);
    let second_named = taken(&outcome);

    assert_eq!(
        set_aside_names(&dir),
        vec![FIRST_NAME],
        "mis de côté une seule fois"
    );
    assert_eq!(named, Ok(SetAsideName::new(LAUNCH_TIME, 1)));
    assert_eq!(second_named, Err(SettingsFileError));
    assert_eq!(names_in(&dir), vec![FIRST_NAME]);
    assert_eq!(
        fs::read(dir.join(FIRST_NAME)).expect("mis de côté"),
        UNREADABLE
    );
}

// @spec reglages.appliquer.mises-de-cote-simultanees
#[test]
fn a_file_made_readable_between_the_read_and_the_set_aside_is_not_set_aside() {
    let test = TestDir::new("concurrence-devenu-lisible");
    let dir = test.created_settings_dir();
    write_settings(&dir, UNREADABLE);
    let mut first = JsonSettingsFile::in_dir(&dir);
    assert_eq!(first.read(), SettingsRead::Unreadable);
    JsonSettingsFile::in_dir(&dir)
        .write(&beeps_on())
        .expect("la seconde instance enregistre");
    let written = settings_bytes(&dir);

    let named = first.set_aside(LAUNCH_TIME);

    assert_eq!(
        set_aside_names(&dir),
        Vec::<String>::new(),
        "réglages lisibles mis de côté"
    );
    assert_eq!(named, Err(SettingsFileError));
    assert_eq!(settings_bytes(&dir), written);
    assert_eq!(names_in(&dir), vec![SETTINGS_FILE_NAME]);
}

// @spec reglages.appliquer.nettoyages-simultanes
// Passe aussi sans verrou : deux nettoyages simultanés ne perdaient rien (un retrait déjà fait échoue sans effet). Il
// garde le comportement avec le verrou : la seconde lecture attend la première au lieu d'échouer, et lit les réglages.
#[test]
fn two_instances_cleaning_the_same_old_temporaries_both_read_the_settings() {
    let test = TestDir::new("concurrence-nettoyage");
    let dir = test.created_settings_dir();
    JsonSettingsFile::in_dir(&dir)
        .write(&beeps_on())
        .expect("réglages écrits");
    let written = settings_bytes(&dir);
    let old = SystemTime::UNIX_EPOCH + Duration::from_secs(1_700_000_000);
    for name in [".settings.json.1-1.tmp", ".settings.json.2-1.tmp"] {
        File::create(dir.join(name))
            .and_then(|file| file.set_modified(old))
            .expect("vieux temporaire");
    }
    let started = Arc::new(Mutex::new(None));
    let beside = Arc::clone(&started);
    let second_dir = dir.clone();
    let mut first = JsonSettingsFile::in_dir(&dir).with_steps(Interleaved::before_removing(
        ".settings.json.",
        move || {
            let mut second = JsonSettingsFile::in_dir(&second_dir);
            *beside.lock().expect("verrou du fil") = Some(thread::spawn(move || second.read()));
        },
    ));

    let first_read = first.read();
    let second_read = taken(&started).join().expect("fil terminé");

    for read in [first_read, second_read] {
        let SettingsRead::Readable(fields) = read else {
            panic!("réglages non lus : {read:?}");
        };
        assert_eq!(
            fields.beeps,
            Some(domain::settings::StoredValue::Bool(true))
        );
    }
    assert_eq!(names_in(&dir), vec![SETTINGS_FILE_NAME]);
    assert_eq!(settings_bytes(&dir), written);
}

/// Dans le processus fils, le dossier dont il tient le verrou ; absente dans le processus du test.
const CHILD_LOCKS: &str = "VOX_TEST_FILS_TIENT_LE_VERROU";
/// Le test relancé dans le processus fils, par son nom complet.
const KILLED_PROCESS_TEST: &str = "concurrence::the_lock_of_a_killed_process_is_given_back";
/// Ce que le fils écrit une fois le verrou pris.
const LOCK_TAKEN: &str = "verrou-pris";

/// Le rôle du processus fils : prend le verrou de `dir` avec `File::lock` (comme l'application), le dit, puis attend
/// d'être tué (son entrée n'est jamais fermée par le test).
fn hold_the_lock_until_killed(dir: &Path) {
    let lock = File::open(dir).expect("dossier ouvert");
    lock.lock().expect("verrou pris");
    writeln!(io::stdout(), "{LOCK_TAKEN}").expect("sortie du fils");
    io::stdout().flush().expect("sortie du fils");
    let mut never = Vec::new();
    io::stdin().read_to_end(&mut never).expect("entrée du fils");
    panic!("le fils devait être tué avant la fin de son entrée");
}

/// Relance le binaire de ce test dans un processus fils qui tient le verrou de `dir`, et attend qu'il le tienne.
fn child_holding_the_lock(dir: &Path) -> std::process::Child {
    let mut child = Command::new(std::env::current_exe().expect("binaire du test"))
        .args([
            KILLED_PROCESS_TEST,
            "--exact",
            "--nocapture",
            "--test-threads=1",
        ])
        .env(CHILD_LOCKS, dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("processus fils lancé");
    let stdout = child.stdout.take().expect("sortie du fils");
    let (said, heard) = mpsc::channel();
    thread::spawn(move || {
        // Le fils écrit aussi les lignes de l'outil de test, sur la même ligne que la sienne : seule compte la fin du
        // verrou pris.
        let taken = BufReader::new(stdout)
            .lines()
            .map_while(Result::ok)
            .any(|line| line.trim_end().ends_with(LOCK_TAKEN));
        said.send(taken).expect("le test attend la réponse du fils");
    });
    let taken = heard
        .recv_timeout(RENDEZVOUS_LIMIT)
        .expect("le fils a répondu à temps");
    assert!(taken, "le fils s'est arrêté sans prendre le verrou");
    child
}

// @spec reglages.appliquer.verrou-libere-apres-arret
#[test]
fn the_lock_of_a_killed_process_is_given_back() {
    if let Some(dir) = std::env::var_os(CHILD_LOCKS) {
        hold_the_lock_until_killed(Path::new(&dir));
    }
    let test = TestDir::new("concurrence-fils-tue");
    let dir = test.created_settings_dir();
    write_settings(&dir, b"{\"beeps\": false}\n");
    let mut child = child_holding_the_lock(&dir);

    let while_held = JsonSettingsFile::in_dir(&dir).write(&beeps_on());
    assert_eq!(while_held, Err(SettingsFileError));
    assert_eq!(settings_bytes(&dir), b"{\"beeps\": false}\n");
    assert_eq!(names_in(&dir), vec![SETTINGS_FILE_NAME]);

    child.kill().expect("fils tué");
    child.wait().expect("fin du fils");

    assert_eq!(JsonSettingsFile::in_dir(&dir).write(&beeps_on()), Ok(()));
    assert_eq!(settings_json(&dir)["beeps"], serde_json::Value::Bool(true));
}

// @spec reglages.appliquer.verrou-libere-apres-arret
#[test]
fn a_lock_closed_without_being_given_back_is_free() {
    let test = TestDir::new("concurrence-verrou-ferme");
    let dir = test.created_settings_dir();
    write_settings(&dir, b"{\"beeps\": false}\n");
    let held = File::open(&dir).expect("dossier ouvert");
    held.lock().expect("verrou pris");
    drop(held);

    assert_eq!(JsonSettingsFile::in_dir(&dir).write(&beeps_on()), Ok(()));
    assert_eq!(settings_json(&dir)["beeps"], serde_json::Value::Bool(true));
}

// @spec reglages.appliquer.verrou-non-obtenu
#[test]
fn without_the_lock_a_save_fails_and_changes_nothing() {
    let test = TestDir::new("concurrence-sans-verrou-enregistrer");
    let dir = test.created_settings_dir();
    write_settings(&dir, b"{\"beeps\": false}\n");
    let held = File::open(&dir).expect("dossier ouvert");
    held.lock().expect("verrou pris");

    let saved = JsonSettingsFile::in_dir(&dir).write(&beeps_on());

    assert_eq!(saved, Err(SettingsFileError));
    assert_eq!(settings_bytes(&dir), b"{\"beeps\": false}\n");
    assert_eq!(names_in(&dir), vec![SETTINGS_FILE_NAME]);
}

// @spec reglages.appliquer.verrou-non-obtenu
#[test]
fn without_the_lock_the_launch_uses_the_defaults_and_never_writes() {
    let test = TestDir::new("concurrence-sans-verrou-lire");
    let dir = test.created_settings_dir();
    write_settings(&dir, b"{\"beeps\": true}\n");
    let held = File::open(&dir).expect("dossier ouvert");
    held.lock().expect("verrou pris");
    let mac = Mac::new(&dir);

    let (settings, report) = mac.launch();
    assert_eq!(
        settings.beeps(),
        Beeps::Off,
        "valeur par défaut, pas celle du fichier"
    );
    settings.set_beeps(Beeps::On);

    assert_eq!(report.file, SettingsFileFate::Untouchable);
    assert_eq!(report.access, FileAccess::Blocked);
    assert_eq!(mac.display.save_failed(), vec![SettingsControl::Beeps]);
    assert_eq!(settings_bytes(&dir), b"{\"beeps\": true}\n");
    assert_eq!(names_in(&dir), vec![SETTINGS_FILE_NAME]);
}

// @spec reglages.appliquer.verrou-non-obtenu
#[test]
fn without_the_lock_a_set_aside_fails_and_changes_nothing() {
    let test = TestDir::new("concurrence-sans-verrou-mise-de-cote");
    let dir = test.created_settings_dir();
    write_settings(&dir, UNREADABLE);
    let mut file = JsonSettingsFile::in_dir(&dir);
    assert_eq!(file.read(), SettingsRead::Unreadable);
    let held = File::open(&dir).expect("dossier ouvert");
    held.lock().expect("verrou pris");

    let named = file.set_aside(LAUNCH_TIME);

    assert_eq!(named, Err(SettingsFileError));
    assert_eq!(settings_bytes(&dir), UNREADABLE);
    assert_eq!(names_in(&dir), vec![SETTINGS_FILE_NAME]);
}
