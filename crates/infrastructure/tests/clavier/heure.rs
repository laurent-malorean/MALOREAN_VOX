//! L'heure des événements du clavier, telle que l'écrit le vrai `vox-clavier` : en nanosecondes depuis le démarrage,
//! sans aucune conversion (`CGEventTimestamp` est déjà en nanosecondes). Sans autorisation : l'événement est fabriqué
//! par `vox-clavier event-time <ns>` et écrit par le chemin même de l'écoute.

use infrastructure::keyboard::contract::KeyMessage;
use std::process::Command;

/// Le message « key » que `vox-clavier event-time <ns>` écrit.
fn key_time_of(nanoseconds: u64) -> u64 {
    let output = Command::new(env!("VOX_CLAVIER"))
        .args(["event-time", &nanoseconds.to_string()])
        .output()
        .expect("vox-clavier lancé");
    assert!(
        output.status.success(),
        "code de sortie : {:?}",
        output.status
    );
    let line = String::from_utf8(output.stdout).expect("sortie en UTF-8");
    match serde_json::from_str::<KeyMessage>(line.trim_end()).expect("message lu") {
        KeyMessage::Key(fields) => fields.time_ns,
        other => panic!("un message « key » attendu : {other:?}"),
    }
}

// @spec raccourci.tapoter.rapide
// @spec raccourci.reconnaitre-exactement.evenements-transmis
#[test]
fn the_time_of_an_event_is_written_in_nanoseconds_as_it_is() {
    // 100 s après le démarrage, comme `NSEvent.keyEvent(timestamp: 100.0).cgEvent.timestamp`.
    assert_eq!(key_time_of(100_000_000_000), 100_000_000_000);
}

// @spec raccourci.tapoter.rapide
#[test]
fn a_tap_of_100_ms_stays_100_ms_apart() {
    let pressed = key_time_of(100_000_000_000);
    let released = key_time_of(100_100_000_000);
    assert_eq!(
        released - pressed,
        100_000_000,
        "écart du tapotement, en ns"
    );
}

#[test]
fn event_time_without_a_time_is_refused() {
    let status = Command::new(env!("VOX_CLAVIER"))
        .arg("event-time")
        .output()
        .expect("vox-clavier lancé")
        .status;
    assert_eq!(status.code(), Some(2));
}
