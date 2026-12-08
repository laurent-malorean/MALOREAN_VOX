//! Les opérations d'une même application (un seul processus) sur le même dossier des réglages attendent leur tour,
//! dans l'ordre d'arrivée : elles ne se font jamais échouer entre elles, même quand leur attente cumulée dépasse le
//! délai de 1 s donné au verrou d'une autre instance. Seule une opération qui garde son tour sans finir fait échouer
//! celles qui attendent, après une attente bornée.
//!
//! Le temps est l'objet de ces tests : chaque opération garde le verrou un temps choisi, compté par le test, qui
//! vérifie pendant ce temps qu'aucune autre opération ne prend le verrou, puis la libère.

use crate::support::{TestDir, names_in, settings_bytes, settings_json, write_settings};
use application::ports::{Clock, SettingsFileError, SettingsStore};
use domain::settings::{Beeps, Settings};
use infrastructure::settings_file::{
    FileSteps, JsonSettingsFile, SETTINGS_FILE_NAME, SystemFileSteps,
};
use infrastructure::system_clock::SystemClock;
use std::io;
use std::path::Path;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::Duration;

/// Durée maximale d'une attente entre le test et une opération.
const RENDEZVOUS_LIMIT: Duration = Duration::from_secs(10);

/// Temps pendant lequel chaque opération garde le verrou : moins que le délai de 1 s du verrou d'une autre instance.
const HOLD: Duration = Duration::from_millis(400);

/// Nombre d'opérations simultanées : à `HOLD` chacune, la dernière attend son tour 2,4 s, plus que le délai de 1 s
/// d'une autre instance et plus que `TURN_STALL_LIMIT` : l'attente dure tant que les tours avancent.
const OPERATIONS: usize = 7;

/// Attente au-delà de laquelle une opération qui garde son tour sans finir fait échouer celles qui attendent.
const TURN_STALL_LIMIT: Duration = Duration::from_secs(2);

/// Ce qu'une opération dit au test.
enum Event {
    /// L'opération `.0` tient le verrou et attend que le test la libère.
    Holding(usize),
    /// L'opération `.0` est finie, avec son résultat.
    Finished(usize, Result<(), SettingsFileError>),
}

/// Les opérations réelles ; la mise en place d'un enregistrement (sous le verrou) dit au test qu'elle tient le verrou
/// et attend qu'il la libère.
struct HeldByTheTest {
    index: usize,
    events: Sender<Event>,
    release: Receiver<()>,
}

impl FileSteps for HeldByTheTest {
    fn create_dir_all(&mut self, dir: &Path) -> io::Result<()> {
        SystemFileSteps.create_dir_all(dir)
    }

    fn write_file(&mut self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        SystemFileSteps.write_file(path, bytes)
    }

    fn rename(&mut self, from: &Path, to: &Path) -> io::Result<()> {
        self.events
            .send(Event::Holding(self.index))
            .expect("le test écoute les opérations");
        self.release
            .recv_timeout(RENDEZVOUS_LIMIT)
            .expect("le test libère l'opération");
        SystemFileSteps.rename(from, to)
    }

    fn link(&mut self, from: &Path, to: &Path) -> io::Result<()> {
        SystemFileSteps.link(from, to)
    }

    fn remove_file(&mut self, path: &Path) -> io::Result<()> {
        SystemFileSteps.remove_file(path)
    }

    fn sync_dir(&mut self, dir: &Path) -> io::Result<()> {
        SystemFileSteps.sync_dir(dir)
    }
}

fn beeps(choice: Beeps) -> Settings {
    Settings {
        beeps: choice,
        ..Settings::default()
    }
}

/// Lance l'enregistrement `index` dans son propre fil ; rend de quoi le libérer quand il tient le verrou.
fn save_held_by_the_test(dir: &Path, index: usize, events: &Sender<Event>) -> Sender<()> {
    let (release, released) = mpsc::channel();
    let mut file = JsonSettingsFile::in_dir(dir).with_steps(HeldByTheTest {
        index,
        events: events.clone(),
        release: released,
    });
    let finished = events.clone();
    let choice = if index.is_multiple_of(2) {
        Beeps::On
    } else {
        Beeps::Off
    };
    thread::spawn(move || {
        let saved = file.write(&beeps(choice));
        finished
            .send(Event::Finished(index, saved))
            .expect("le test écoute les opérations");
    });
    release
}

/// Laisse l'opération qui tient le verrou le garder `HOLD` en vérifiant qu'aucune autre ne le prend ; rend les fins
/// vues pendant ce temps.
fn hold_alone(
    clock: &SystemClock,
    events: &Receiver<Event>,
    holder: usize,
) -> Vec<(usize, Result<(), SettingsFileError>)> {
    let start = clock.now();
    let mut finished = Vec::new();
    loop {
        let left = HOLD.saturating_sub(clock.now().since(start));
        match events.recv_timeout(left) {
            Ok(Event::Holding(other)) => {
                panic!("les opérations {holder} et {other} tiennent le verrou en même temps")
            }
            Ok(Event::Finished(index, saved)) => finished.push((index, saved)),
            Err(RecvTimeoutError::Timeout) => return finished,
            Err(RecvTimeoutError::Disconnected) => panic!("les opérations se sont arrêtées"),
        }
    }
}

// @spec reglages.appliquer.attente-dans-l-application
#[test]
fn saves_of_the_same_application_wait_their_turn_beyond_one_second_and_all_succeed() {
    let test = TestDir::new("attente-a-tour-de-role");
    let dir = test.created_settings_dir();
    write_settings(&dir, b"{\"beeps\": false}\n");
    let clock = SystemClock::new();
    let (events, heard) = mpsc::channel();
    let releases: Vec<_> = (0..OPERATIONS)
        .map(|index| save_held_by_the_test(&dir, index, &events))
        .collect();
    drop(events);

    let mut finished = Vec::new();
    let mut last_holder = None;
    while finished.len() < OPERATIONS {
        match heard
            .recv_timeout(RENDEZVOUS_LIMIT)
            .expect("une opération tient le verrou ou finit")
        {
            Event::Holding(holder) => {
                finished.extend(hold_alone(&clock, &heard, holder));
                releases[holder].send(()).expect("opération libérée");
                last_holder = Some(holder);
            }
            Event::Finished(index, saved) => finished.push((index, saved)),
        }
    }

    finished.sort_by_key(|(index, _)| *index);
    let expected: Vec<_> = (0..OPERATIONS).map(|index| (index, Ok(()))).collect();
    assert_eq!(
        finished, expected,
        "une opération a échoué parce qu'une autre de la même application tenait le verrou"
    );
    let last = last_holder.expect("une opération a tenu le verrou");
    assert_eq!(
        settings_json(&dir)["beeps"],
        serde_json::Value::Bool(last.is_multiple_of(2)),
        "le fichier est celui du dernier enregistrement mis en place"
    );
    assert_eq!(names_in(&dir), vec![SETTINGS_FILE_NAME]);
}

// @spec reglages.appliquer.attente-dans-l-application
#[test]
fn a_turn_kept_without_end_makes_the_waiting_save_fail_after_a_bounded_wait_and_change_nothing() {
    let test = TestDir::new("attente-tour-garde");
    let dir = test.created_settings_dir();
    write_settings(&dir, b"{\"beeps\": false}\n");
    let (events, heard) = mpsc::channel();
    let release = save_held_by_the_test(&dir, 0, &events);
    assert!(matches!(
        heard
            .recv_timeout(RENDEZVOUS_LIMIT)
            .expect("le premier tient le verrou"),
        Event::Holding(0)
    ));

    let (waited, waiting) = mpsc::channel();
    let waiting_dir = dir.clone();
    thread::spawn(move || {
        let clock = SystemClock::new();
        let start = clock.now();
        let saved = JsonSettingsFile::in_dir(&waiting_dir).write(&beeps(Beeps::Off));
        waited
            .send((saved, clock.now().since(start)))
            .expect("le test attend le second");
    });
    let (saved, elapsed) = waiting
        .recv_timeout(RENDEZVOUS_LIMIT)
        .expect("l'attente du second est bornée");

    assert_eq!(saved, Err(SettingsFileError));
    assert!(
        elapsed >= TURN_STALL_LIMIT,
        "le second a renoncé après {elapsed:?}, avant {TURN_STALL_LIMIT:?}"
    );
    assert_eq!(settings_bytes(&dir), b"{\"beeps\": false}\n");
    assert_eq!(
        names_in(&dir)
            .into_iter()
            .filter(|name| name.ends_with(".tmp"))
            .count(),
        1,
        "seul le temporaire du premier, qui tient encore le verrou, reste"
    );

    release.send(()).expect("premier libéré");
    assert!(matches!(
        heard
            .recv_timeout(RENDEZVOUS_LIMIT)
            .expect("le premier finit"),
        Event::Finished(0, Ok(()))
    ));
    assert_eq!(settings_json(&dir)["beeps"], serde_json::Value::Bool(true));
    assert_eq!(names_in(&dir), vec![SETTINGS_FILE_NAME]);

    assert_eq!(
        JsonSettingsFile::in_dir(&dir).write(&beeps(Beeps::Off)),
        Ok(()),
        "celui qui a renoncé ne garde pas sa place : le suivant passe"
    );
    assert_eq!(settings_json(&dir)["beeps"], serde_json::Value::Bool(false));
}
