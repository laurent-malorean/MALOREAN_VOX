//! Écriture sûre du fichier des réglages : un fichier temporaire propre à chaque écriture (jamais partagé avec une
//! autre instance), créé en exclusif et en 0600, un lien symbolique jamais suivi en écriture, une mise de côté qui
//! n'écrase jamais, un nettoyage des temporaires laissés par un arrêt brutal.

use crate::support::{
    LAUNCH_TIME, Mac, StopAfter, TestDir, mode_of, names_in, set_aside_names, settings_bytes,
    settings_json, write_settings,
};
use application::ports::SettingsStore;
use domain::settings::{Beeps, SetAsideName, Settings};
use infrastructure::settings_file::{
    FileSteps, JsonSettingsFile, SETTINGS_FILE_NAME, SystemFileSteps,
};
use std::fs;
use std::io;
use std::os::unix::fs::{MetadataExt, symlink};
use std::path::Path;
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, SystemTime};

/// Durée maximale d'une attente entre deux fils du test.
const RENDEZVOUS_LIMIT: Duration = Duration::from_secs(10);

/// Points où un test s'intercale dans les opérations réelles du disque.
trait Hooks: Send {
    /// Avant l'écriture du fichier `path` ; une erreur remplace l'écriture.
    fn before_write(&mut self, _path: &Path) -> io::Result<()> {
        Ok(())
    }
    /// Après l'écriture du fichier `path`.
    fn after_write(&mut self, _path: &Path) {}
    /// Juste avant qu'un fichier prenne le nom `target`.
    fn before_place(&mut self, _target: &Path) {}
    /// Avant la synchronisation d'un dossier ; une erreur remplace la synchronisation.
    fn before_sync_dir(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Les opérations réelles, avec les points d'intercalage de `H`.
struct Hooked<H>(H);

impl<H: Hooks> FileSteps for Hooked<H> {
    fn create_dir_all(&mut self, dir: &Path) -> io::Result<()> {
        SystemFileSteps.create_dir_all(dir)
    }

    fn write_file(&mut self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        self.0.before_write(path)?;
        SystemFileSteps.write_file(path, bytes)?;
        self.0.after_write(path);
        Ok(())
    }

    fn rename(&mut self, from: &Path, to: &Path) -> io::Result<()> {
        self.0.before_place(to);
        SystemFileSteps.rename(from, to)
    }

    fn link(&mut self, from: &Path, to: &Path) -> io::Result<()> {
        self.0.before_place(to);
        SystemFileSteps.link(from, to)
    }

    fn remove_file(&mut self, path: &Path) -> io::Result<()> {
        SystemFileSteps.remove_file(path)
    }

    fn sync_dir(&mut self, dir: &Path) -> io::Result<()> {
        self.0.before_sync_dir()?;
        SystemFileSteps.sync_dir(dir)
    }
}

/// Deux fils qui s'attendent, au plus `RENDEZVOUS_LIMIT`.
#[derive(Debug, Clone, Default)]
struct Rendezvous(Arc<(Mutex<usize>, Condvar)>);

impl Rendezvous {
    fn meet(&self, others: usize) {
        let (count, signal) = &*self.0;
        let mut arrived = count.lock().expect("verrou du rendez-vous");
        *arrived += 1;
        signal.notify_all();
        let (_arrived, result) = signal
            .wait_timeout_while(arrived, RENDEZVOUS_LIMIT, |arrived| *arrived <= others)
            .expect("verrou du rendez-vous");
        assert!(!result.timed_out(), "l'autre fil n'est jamais arrivé");
    }
}

/// Chaque écriture attend que l'autre ait écrit son fichier temporaire avant de continuer.
struct WaitForTheOther(Rendezvous);

impl Hooks for WaitForTheOther {
    fn after_write(&mut self, _path: &Path) {
        self.0.meet(1);
    }
}

fn beeps(beeps: Beeps) -> Settings {
    Settings {
        beeps,
        ..Settings::default()
    }
}

/// Les fichiers temporaires d'écriture de `dir` (ancien nom fixe compris).
fn temporaries(dir: &Path) -> Vec<String> {
    names_in(dir)
        .into_iter()
        .filter(|name| name.starts_with(".settings.json.") && name.ends_with(".tmp"))
        .collect()
}

/// Date le fichier `path` de novembre 2023, bien plus vieux que tout temporaire en cours d'écriture.
fn make_old(path: &Path) {
    let yesterday = SystemTime::UNIX_EPOCH + Duration::from_secs(1_700_000_000);
    fs::File::options()
        .write(true)
        .open(path)
        .expect("fichier ouvert")
        .set_modified(yesterday)
        .expect("date changée");
}

/// Date d'il y a un jour tous les fichiers temporaires d'écriture de `dir`.
pub(crate) fn make_stale_temporaries(dir: &Path) {
    for name in temporaries(dir) {
        make_old(&dir.join(name));
    }
}

// @spec reglages.appliquer.enregistrements-simultanes
#[test]
fn two_saves_at_the_same_time_each_have_their_own_temporary_file() {
    let test = TestDir::new("temporaire-deux-ecritures");
    let dir = test.created_settings_dir();
    let meeting = Rendezvous::default();
    let saves: Vec<_> = [Beeps::On, Beeps::Off]
        .into_iter()
        .map(|choice| {
            let mut file =
                JsonSettingsFile::in_dir(&dir).with_steps(Hooked(WaitForTheOther(meeting.clone())));
            thread::spawn(move || file.write(&beeps(choice)))
        })
        .collect();

    for save in saves {
        assert!(save.join().expect("fil terminé").is_ok());
    }

    assert_eq!(names_in(&dir), vec![SETTINGS_FILE_NAME]);
    let written = settings_json(&dir);
    assert!(written["beeps"].is_boolean(), "{written}");
}

// @spec reglages.appliquer.enregistrements-simultanes
#[test]
fn many_saves_from_many_threads_always_leave_a_whole_file_and_no_temporary_file() {
    let test = TestDir::new("temporaire-rafale");
    let dir = test.created_settings_dir();
    let saves: Vec<_> = (0..8)
        .map(|index| {
            let mut file = JsonSettingsFile::in_dir(&dir);
            thread::spawn(move || {
                (0..25).all(|round| {
                    let choice = if (index + round) % 2 == 0 {
                        Beeps::On
                    } else {
                        Beeps::Off
                    };
                    file.write(&beeps(choice)).is_ok()
                })
            })
        })
        .collect();

    for save in saves {
        assert!(save.join().expect("fil terminé"), "une écriture a échoué");
    }

    assert_eq!(names_in(&dir), vec![SETTINGS_FILE_NAME]);
    assert!(settings_json(&dir)["beeps"].is_boolean());
}

/// Refuse la première écriture : le nom du fichier temporaire est déjà pris.
struct NameTaken {
    refused: Vec<std::path::PathBuf>,
    always: bool,
}

impl Hooks for NameTaken {
    fn before_write(&mut self, path: &Path) -> io::Result<()> {
        if self.always || self.refused.is_empty() {
            self.refused.push(path.to_path_buf());
            return Err(io::ErrorKind::AlreadyExists.into());
        }
        Ok(())
    }
}

// @spec reglages.appliquer.enregistrements-simultanes
#[test]
fn a_taken_temporary_name_is_skipped_for_the_next_one() {
    let test = TestDir::new("temporaire-nom-pris");
    let dir = test.created_settings_dir();
    let mut file = JsonSettingsFile::in_dir(&dir).with_steps(Hooked(NameTaken {
        refused: Vec::new(),
        always: false,
    }));

    assert!(file.write(&beeps(Beeps::On)).is_ok());

    assert_eq!(names_in(&dir), vec![SETTINGS_FILE_NAME]);
    assert_eq!(settings_json(&dir)["beeps"], serde_json::Value::Bool(true));
}

// @spec reglages.appliquer.enregistrements-simultanes
#[test]
fn temporary_names_taken_every_time_end_in_a_failed_save_that_changes_nothing() {
    let test = TestDir::new("temporaire-tous-pris");
    let dir = test.created_settings_dir();
    write_settings(&dir, br#"{"beeps": false}"#);
    let mut file = JsonSettingsFile::in_dir(&dir).with_steps(Hooked(NameTaken {
        refused: Vec::new(),
        always: true,
    }));

    assert!(file.write(&beeps(Beeps::On)).is_err());

    assert_eq!(settings_bytes(&dir), br#"{"beeps": false}"#);
    assert_eq!(names_in(&dir), vec![SETTINGS_FILE_NAME]);
}

// @spec reglages.appliquer.restes-d-un-arret-retires
#[test]
fn a_crashed_save_leaves_a_temporary_file_named_for_its_own_write_only() {
    let test = TestDir::new("temporaire-noms-uniques");
    let dir = test.created_settings_dir();
    for _ in 0..2 {
        let mut file = JsonSettingsFile::in_dir(&dir).with_steps(StopAfter::new(2));
        assert!(file.write(&beeps(Beeps::On)).is_err());
    }

    let left = temporaries(&dir);

    assert_eq!(left.len(), 2, "{left:?}");
    for name in &left {
        let middle = name
            .strip_prefix(".settings.json.")
            .and_then(|rest| rest.strip_suffix(".tmp"))
            .expect("nom au motif .settings.json.<unique>.tmp");
        assert!(middle.contains(&std::process::id().to_string()), "{name}");
    }
}

// @spec reglages.appliquer.fichier-prive
#[test]
fn the_written_file_is_readable_and_writable_by_its_owner_only() {
    let test = TestDir::new("temporaire-droits");
    let dir = test.created_settings_dir();
    write_settings(&dir, br#"{"beeps": false}"#);
    crate::support::set_mode(&dir.join(SETTINGS_FILE_NAME), 0o644);

    JsonSettingsFile::in_dir(&dir)
        .write(&beeps(Beeps::On))
        .expect("écrit");

    assert_eq!(mode_of(&dir.join(SETTINGS_FILE_NAME)), 0o600);
    assert_eq!(settings_json(&dir)["beeps"], serde_json::Value::Bool(true));
}

// @spec reglages.appliquer.fichier-prive
#[test]
fn a_new_file_is_created_exclusively_and_never_replaces_an_existing_one() {
    let test = TestDir::new("temporaire-exclusif");
    let dir = test.created_settings_dir();
    let outside = dir.join("autre-fichier");
    fs::write(&outside, b"a ne pas toucher").expect("fichier");
    let link = dir.join("lien");
    symlink(&outside, &link).expect("lien");

    let through_the_link = SystemFileSteps.write_file(&link, b"intrus");
    let on_the_file = SystemFileSteps.write_file(&outside, b"intrus");

    assert_eq!(
        through_the_link.expect_err("refusé").kind(),
        io::ErrorKind::AlreadyExists
    );
    assert_eq!(
        on_the_file.expect_err("refusé").kind(),
        io::ErrorKind::AlreadyExists
    );
    assert_eq!(
        fs::read(&outside).expect("lu"),
        b"a ne pas toucher".as_slice()
    );
    assert!(fs::symlink_metadata(&link).expect("lien").is_symlink());
}

// @spec reglages.appliquer.lien-symbolique-remplace
#[test]
fn a_symlink_at_the_old_temporary_name_is_never_written_through() {
    let test = TestDir::new("temporaire-lien-ancien-nom");
    let dir = test.created_settings_dir();
    let outside = test.root().join("hors-du-dossier");
    fs::write(&outside, b"a ne pas toucher").expect("fichier");
    symlink(&outside, dir.join(".settings.json.tmp")).expect("lien");

    JsonSettingsFile::in_dir(&dir)
        .write(&beeps(Beeps::On))
        .expect("écrit");

    assert_eq!(
        fs::read(&outside).expect("lu"),
        b"a ne pas toucher".as_slice()
    );
    assert_eq!(settings_json(&dir)["beeps"], serde_json::Value::Bool(true));
}

// @spec reglages.appliquer.lien-symbolique-remplace
#[test]
fn a_symlink_in_place_of_the_settings_file_is_replaced_not_written_through() {
    let test = TestDir::new("temporaire-lien-reglages");
    let dir = test.created_settings_dir();
    let outside = test.root().join("hors-du-dossier");
    fs::write(&outside, br#"{"beeps": false}"#).expect("fichier");
    symlink(&outside, dir.join(SETTINGS_FILE_NAME)).expect("lien");

    JsonSettingsFile::in_dir(&dir)
        .write(&beeps(Beeps::On))
        .expect("écrit");

    assert_eq!(
        fs::read(&outside).expect("lu"),
        br#"{"beeps": false}"#.as_slice()
    );
    let written = dir.join(SETTINGS_FILE_NAME);
    assert!(
        !fs::symlink_metadata(&written)
            .expect("fichier")
            .is_symlink()
    );
    assert_eq!(settings_json(&dir)["beeps"], serde_json::Value::Bool(true));
}

// @spec reglages.appliquer.restes-d-un-arret-retires
#[test]
fn old_temporary_files_are_removed_at_launch_and_nothing_else() {
    let test = TestDir::new("temporaire-nettoyage");
    let dir = test.created_settings_dir();
    write_settings(&dir, br#"{"beeps": true}"#);
    let stale = [
        ".settings.json.tmp",
        ".settings.json.4242-1.tmp",
        ".settings.json.4242-2.tmp",
    ];
    for name in stale {
        fs::write(dir.join(name), b"{moitie").expect("temporaire");
        make_old(&dir.join(name));
    }
    let kept = [
        ".settings.json.4242-4.tmp.bak",
        ".settings.json.bak",
        "autre.tmp",
        "settings.json.4242-1.tmp",
    ];
    for name in kept {
        fs::write(dir.join(name), b"a garder").expect("fichier");
        make_old(&dir.join(name));
    }

    let (settings, _) = Mac::new(&dir).launch();

    assert_eq!(settings.beeps(), Beeps::On);
    let mut expected: Vec<&str> = kept.to_vec();
    expected.push(SETTINGS_FILE_NAME);
    expected.sort_unstable();
    assert_eq!(names_in(&dir), expected);
}

// @spec reglages.appliquer.restes-d-un-arret-retires
#[test]
fn a_recent_temporary_file_is_left_to_the_instance_that_is_writing_it() {
    let test = TestDir::new("temporaire-recent");
    let dir = test.created_settings_dir();
    write_settings(&dir, br#"{"beeps": true}"#);
    fs::write(dir.join(".settings.json.4242-1.tmp"), b"{en cours").expect("temporaire");

    let _ = Mac::new(&dir).launch();

    assert_eq!(
        temporaries(&dir),
        vec![".settings.json.4242-1.tmp".to_owned()]
    );
}

/// Un autre programme prend le nom de la mise de côté juste avant le renommage.
struct TakesTheNameFirst {
    planted: bool,
}

impl Hooks for TakesTheNameFirst {
    fn before_place(&mut self, target: &Path) {
        let is_set_aside = target
            .file_name()
            .is_some_and(|name| name.to_string_lossy().starts_with("reglages.illisible-"));
        if is_set_aside && !self.planted {
            self.planted = true;
            fs::write(target, b"{sauvegarde d'une autre instance").expect("nom pris");
        }
    }
}

// @spec reglages.lire-un-fichier-illisible.meme-seconde
#[test]
fn a_set_aside_name_taken_just_before_the_rename_is_never_overwritten() {
    let test = TestDir::new("mise-de-cote-course");
    let dir = test.created_settings_dir();
    write_settings(&dir, b"{pas du json");
    let mut file =
        JsonSettingsFile::in_dir(&dir).with_steps(Hooked(TakesTheNameFirst { planted: false }));

    let named = file.set_aside(LAUNCH_TIME).expect("mis de côté");

    assert_eq!(named, SetAsideName::new(LAUNCH_TIME, 2));
    assert_eq!(
        fs::read(dir.join(SetAsideName::new(LAUNCH_TIME, 1).as_str())).expect("première"),
        b"{sauvegarde d'une autre instance"
    );
    assert_eq!(
        fs::read(dir.join(named.as_str())).expect("deuxième"),
        b"{pas du json"
    );
    assert!(!dir.join(SETTINGS_FILE_NAME).exists());
    assert_eq!(set_aside_names(&dir).len(), 2);
}

// @spec reglages.lire-un-fichier-illisible.arret-brutal-pendant-la-mise-de-cote
#[test]
fn a_crash_between_the_two_halves_of_the_set_aside_is_completed_at_the_next_launch() {
    let test = TestDir::new("mise-de-cote-moitie");
    let dir = test.created_settings_dir();
    write_settings(&dir, b"{pas du json");
    let mac = Mac::new(&dir);
    let _crashed = mac.launch_with(JsonSettingsFile::in_dir(&dir).with_steps(StopAfter::new(1)));
    let settings = dir.join(SETTINGS_FILE_NAME);
    let aside = dir.join("reglages.illisible-20261207-140305");
    assert_eq!(fs::read(&aside).expect("mis de côté"), b"{pas du json");
    assert_eq!(
        fs::metadata(&settings).expect("encore là").ino(),
        fs::metadata(&aside).expect("mis de côté").ino(),
        "le même contenu sous deux noms, jamais deux copies"
    );

    let (relaunched, _) = mac.at(crate::support::NEXT_DAY).launch();

    assert_eq!(relaunched.beeps(), Beeps::Off);
    assert!(!settings.exists());
    assert_eq!(
        set_aside_names(&dir),
        vec!["reglages.illisible-20261207-140305"]
    );
    assert_eq!(fs::read(&aside).expect("intact"), b"{pas du json");
}

// @spec reglages.appliquer.lien-symbolique-remplace
#[test]
fn an_unreadable_file_reached_through_a_symlink_is_set_aside_and_never_written_through() {
    let test = TestDir::new("mise-de-cote-lien");
    let dir = test.created_settings_dir();
    let outside = test.root().join("hors-du-dossier");
    fs::write(&outside, b"{pas du json").expect("fichier");
    symlink(&outside, dir.join(SETTINGS_FILE_NAME)).expect("lien");

    let (settings, report) = Mac::new(&dir).launch();
    settings.set_beeps(Beeps::On);

    assert_eq!(report.file, domain::settings::SettingsFileFate::SetAside);
    assert_eq!(fs::read(&outside).expect("lu"), b"{pas du json");
    assert_eq!(set_aside_names(&dir).len(), 1);
    assert_eq!(settings_json(&dir)["beeps"], serde_json::Value::Bool(true));
}

/// La synchronisation du dossier échoue toujours.
struct SyncFails;

impl Hooks for SyncFails {
    fn before_sync_dir(&mut self) -> io::Result<()> {
        Err(io::Error::other("synchronisation du dossier refusée"))
    }
}

// @spec reglages.appliquer.dossier-non-synchronise
#[test]
fn a_failed_directory_sync_after_the_rename_is_still_a_successful_save() {
    let test = TestDir::new("dossier-non-synchronise");
    let dir = test.created_settings_dir();
    write_settings(&dir, br#"{"beeps": false}"#);
    let mac = Mac::new(&dir);
    let (settings, _) =
        mac.launch_with(JsonSettingsFile::in_dir(&dir).with_steps(Hooked(SyncFails)));

    settings.set_beeps(Beeps::On);

    assert!(mac.display.save_failed().is_empty());
    assert_eq!(settings_json(&dir)["beeps"], serde_json::Value::Bool(true));
    assert_eq!(names_in(&dir), vec![SETTINGS_FILE_NAME]);
}
