//! Niveau 2 : cas d'usage `WatchShortcut` (reconnaître le raccourci de dictée), avec une fausse écoute du clavier,
//! une fausse horloge et un faux port de la dictée ; choix du raccourci de dictée dans les Réglages, avec le cas
//! d'usage `AdjustSettings` réel et les faux de ses tests (fichier, catalogues, affichage des Réglages).
// Code de test d'un bout à l'autre : `unwrap`, `expect` et `panic` y sont permis comme dans un test (clippy.toml).
#![cfg(test)]

mod choisir;
mod fakes;
mod mise_en_route;
#[path = "../regler/fakes.rs"]
// exception: dead_code — faux des tests des réglages, repris tels quels : ces tests n'en emploient qu'une partie — revoir: 2027-03-01
#[expect(
    dead_code,
    reason = "faux partagés avec les tests des réglages : seule une partie sert au choix du raccourci"
)]
mod reglages;
mod script;

use application::ports::{Clock, KeyboardSignal};
use application::shortcut_requests::{ListeningDone, ShortcutRequests};
use application::watch_shortcut::{ShortcutChoice, WatchEnded, WatchShortcut};
use domain::keyboard::{
    Key, KeyAction, KeyTime, KeyboardEvent, Modifier, PressedModifiers, Side, SidedModifier,
};
use fakes::{FakeClock, FakeKeyboard, FakeToggle, Session};

const CMD_RIGHT: SidedModifier = SidedModifier {
    modifier: Modifier::Command,
    side: Side::Right,
};

pub(crate) fn cmd_right(action: KeyAction, at_ms: u64) -> KeyboardSignal {
    let modifiers = if action == KeyAction::Release {
        PressedModifiers::NONE
    } else {
        PressedModifiers::NONE.with(CMD_RIGHT)
    };
    KeyboardSignal::Event(KeyboardEvent {
        key: Key::Modifier(CMD_RIGHT),
        action,
        modifiers,
        at: KeyTime::from_nanos(at_ms * 1_000_000),
    })
}

/// Réponse attendue d'une demande de mise en route : l'écoute du clavier tourne.
pub(crate) fn started() -> ListeningDone {
    Box::new(|outcome| assert_eq!(outcome, Ok(()), "écoute du clavier mise en route"))
}

/// La surveillance du raccourci par défaut, reliée aux Réglages sans fichier : le même chemin que l'application.
pub(crate) fn watching<K: application::ports::KeyboardEvents>(
    keyboard: K,
    toggle: FakeToggle,
    clock: FakeClock,
) -> WatchShortcut<K, FakeToggle, FakeClock> {
    let mac = reglages::Mac::without_file();
    let (settings, _) = mac.launch();
    let (requests, inputs) = ShortcutRequests::channel();
    let choice = ShortcutChoice {
        settings,
        system_shortcuts: Box::new(mac.system_shortcuts.clone()),
        display: Box::new(mac.display.clone()),
        requests,
        inputs,
    };
    WatchShortcut::choosing(choice, keyboard, toggle, clock)
}

/// La surveillance du raccourci par défaut, écoute du clavier mise en route d'abord, jusqu'à l'abandon.
fn watch(sessions: Vec<Session>) -> (WatchEnded, FakeToggle, FakeKeyboard, FakeClock) {
    let clock = FakeClock::default();
    let keyboard = FakeKeyboard::new(sessions, clock.clone());
    let toggle = FakeToggle::default();
    let watch = watching(keyboard.clone(), toggle.clone(), clock.clone());
    watch.requests().start_listening(started());
    let ended = watch.run();
    (ended, toggle, keyboard, clock)
}

// @spec raccourci.tapoter.relances-limitees
#[test]
fn a_keyboard_listening_that_stops_at_once_is_restarted_three_times_one_second_apart() {
    let (ended, toggle, keyboard, clock) = watch(vec![]);
    assert_eq!(ended, WatchEnded::GaveUp { restarts: 3 });
    assert_eq!(keyboard.started_at_ms(), vec![0, 1_000, 2_000, 3_000]);
    assert_eq!(clock.waits_ms(), vec![1_000, 1_000, 1_000]);
    assert_eq!(toggle.count(), 0);
}

#[test]
fn restarts_older_than_sixty_seconds_no_longer_count() {
    let long = || Session::Runs {
        signals: vec![KeyboardSignal::Stopped],
        lasts_ms: 61_000,
    };
    let (ended, _, keyboard, _) = watch(vec![long(), long(), long(), long()]);
    assert_eq!(ended, WatchEnded::GaveUp { restarts: 3 });
    assert_eq!(
        keyboard.started_at_ms(),
        vec![0, 62_000, 124_000, 186_000, 248_000, 249_000, 250_000]
    );
}

#[test]
fn a_keyboard_listening_that_cannot_restart_counts_as_a_stop() {
    let stops_at_once = Session::Runs {
        signals: vec![KeyboardSignal::Stopped],
        lasts_ms: 0,
    };
    let (ended, _, keyboard, _) = watch(vec![
        stops_at_once,
        Session::Unavailable,
        Session::Unavailable,
    ]);
    assert_eq!(ended, WatchEnded::GaveUp { restarts: 3 });
    assert_eq!(keyboard.started_at_ms(), vec![0, 1_000, 2_000, 3_000]);
}

#[test]
fn a_channel_closed_without_stop_counts_as_a_stop() {
    let tap = vec![
        cmd_right(KeyAction::Press, 1_000),
        cmd_right(KeyAction::Release, 1_100),
    ];
    let (ended, toggle, keyboard, _) = watch(vec![Session::Runs {
        signals: tap,
        lasts_ms: 0,
    }]);
    assert_eq!(ended, WatchEnded::GaveUp { restarts: 3 });
    assert_eq!(keyboard.started_at_ms().len(), 4);
    assert_eq!(toggle.count(), 1);
}

// @spec raccourci.tapoter.ecoute-relancee
#[test]
fn a_press_seen_before_a_restart_is_forgotten() {
    let first = vec![cmd_right(KeyAction::Press, 1_000), KeyboardSignal::Stopped];
    let second = vec![
        cmd_right(KeyAction::Release, 1_400),
        cmd_right(KeyAction::Press, 1_700),
        cmd_right(KeyAction::Release, 1_800),
        KeyboardSignal::Stopped,
    ];
    let (_, toggle, _, _) = watch(vec![
        Session::Runs {
            signals: first,
            lasts_ms: 0,
        },
        Session::Runs {
            signals: second,
            lasts_ms: 0,
        },
    ]);
    assert_eq!(toggle.count(), 1);
}

// @spec raccourci.tapoter.deux-tapotements
#[test]
fn two_taps_send_two_toggle_requests() {
    let taps = vec![
        cmd_right(KeyAction::Press, 1_000),
        cmd_right(KeyAction::Release, 1_100),
        cmd_right(KeyAction::Press, 1_300),
        cmd_right(KeyAction::Release, 1_400),
        KeyboardSignal::Stopped,
    ];
    let (_, toggle, _, _) = watch(vec![Session::Runs {
        signals: taps,
        lasts_ms: 0,
    }]);
    assert_eq!(toggle.count(), 2);
}

#[test]
fn signals_after_a_stop_are_ignored() {
    let signals = vec![
        KeyboardSignal::Stopped,
        cmd_right(KeyAction::Press, 1_000),
        cmd_right(KeyAction::Release, 1_100),
    ];
    let (_, toggle, _, _) = watch(vec![Session::Runs {
        signals,
        lasts_ms: 0,
    }]);
    assert_eq!(toggle.count(), 0);
}

#[test]
fn a_restart_exactly_sixty_seconds_old_no_longer_counts() {
    let now = || Session::Runs {
        signals: vec![KeyboardSignal::Stopped],
        lasts_ms: 0,
    };
    let lasts_58_s = Session::Runs {
        signals: vec![KeyboardSignal::Stopped],
        lasts_ms: 58_000,
    };
    let (ended, _, keyboard, _) = watch(vec![now(), now(), now(), lasts_58_s]);
    assert_eq!(ended, WatchEnded::GaveUp { restarts: 3 });
    assert_eq!(
        keyboard.started_at_ms(),
        vec![0, 1_000, 2_000, 3_000, 62_000, 63_000, 64_000]
    );
}

/// La fausse écoute avance la fausse horloge de la durée de la session avant de livrer ses signaux : ils sont reçus
/// après ce délai, ou tous au même instant.
// @spec raccourci.tapoter.reception-tardive
#[test]
fn a_tap_received_700_ms_after_its_press_still_toggles() {
    let tap = vec![
        cmd_right(KeyAction::Press, 1_000),
        cmd_right(KeyAction::Release, 1_100),
        KeyboardSignal::Stopped,
    ];
    let (_, toggle, _, clock) = watch(vec![Session::Runs {
        signals: tap,
        lasts_ms: 700,
    }]);
    assert_eq!(toggle.count(), 1);
    assert!(
        clock.now().as_millis() >= 700,
        "réception décalée de 700 ms"
    );
}

// @spec raccourci.tapoter.reception-groupee
#[test]
fn a_600_ms_press_received_at_once_does_nothing_but_the_next_tap_toggles() {
    let press = vec![
        cmd_right(KeyAction::Press, 1_000),
        cmd_right(KeyAction::Release, 1_600),
        cmd_right(KeyAction::Press, 1_700),
        cmd_right(KeyAction::Release, 1_800),
        KeyboardSignal::Stopped,
    ];
    let (_, toggle, _, _) = watch(vec![Session::Runs {
        signals: press,
        lasts_ms: 0,
    }]);
    assert_eq!(toggle.count(), 1, "seul le tapotement de 100 ms bascule");
}
