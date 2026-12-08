//! Arrêter une dictée (`dictee.arreter`, `dictee.arreter-au-silence.arret-simultane`).

use crate::fakes::FakeClock;
use crate::support::{BONJOUR, BONJOUR_WRITTEN, Rig};
use application::ports::{DictationToggle, KeyboardEvents, KeyboardSignal, KeyboardUnavailable};
use application::shortcut_requests::ShortcutRequests;
use application::watch_shortcut::{ShortcutChoice, WatchShortcut};
use domain::dictation::{Beep, EngineEvent, IconState, PanelView};
use domain::keyboard::{
    Key, KeyAction, KeyTime, KeyboardEvent, Modifier, NamedKey, PressedModifiers, Side,
    SidedModifier,
};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, channel};

// @spec dictee.arreter.raccourci
#[test]
fn the_dictation_shortcut_writes_the_fixed_text_and_hides_the_panel() {
    let mut rig = Rig::new();
    rig.listening_with(BONJOUR);

    rig.tap();

    assert_eq!(rig.display.panel(), PanelView::Hidden, "dès le tapotement");
    assert!(rig.writer.texts().is_empty(), "rien avant « fin »");
    rig.sends(EngineEvent::Ended);

    assert_eq!(rig.writer.texts(), vec![BONJOUR_WRITTEN]);
}

// @spec dictee.arreter.menu
#[test]
fn stop_from_the_menu_writes_the_fixed_text() {
    let mut rig = Rig::new();
    rig.listening_with(BONJOUR);

    rig.menu_stop();

    assert!(rig.writer.texts().is_empty(), "rien avant « fin »");
    rig.sends(EngineEvent::Ended);

    assert_eq!(rig.writer.texts(), vec![BONJOUR_WRITTEN]);
}

// @spec dictee.arreter.provisoire-efface
#[test]
fn an_erased_provisional_text_writes_nothing() {
    let mut rig = Rig::new();
    rig.listening();
    rig.sends(EngineEvent::Provisional("bonjour".to_owned()));
    rig.sends(EngineEvent::Provisional(String::new()));

    rig.tap_and_end();

    assert!(rig.writer.texts().is_empty());
    assert_eq!(
        rig.engine.stops_ms(0),
        vec![0],
        "la dictée s'est bien arrêtée"
    );
}

// @spec dictee.arreter.unicode-intact
#[test]
fn the_writer_receives_every_code_point_untouched() {
    let mut rig = Rig::new();
    rig.listening_with("Déjà là : « œuvre » — ok 😀");
    rig.sends(EngineEvent::Provisional("cafe\u{301}".to_owned()));

    rig.tap_and_end();

    let written = rig.writer.texts();
    assert_eq!(written, vec!["Déjà là : « œuvre » — ok 😀 cafe\u{301} "]);
    assert!(written[0].ends_with("e\u{301} "), "accent combinant gardé");
}

// @spec dictee.arreter.pendant-la-preparation
#[test]
fn stopping_during_the_preparation_writes_nothing_and_ends_the_dictation() {
    let mut rig = Rig::new();
    rig.preparing();

    rig.tap();

    assert!(rig.writer.texts().is_empty());
    assert_eq!(rig.engine.stops_ms(0), vec![0]);
    assert_eq!(rig.display.icon(), IconState::Idle);
    assert_eq!(rig.dictate.deadline(), None, "plus de dictée en cours");
}

// @spec dictee.arreter.pendant-la-preparation-sans-message
#[test]
fn stopping_during_the_preparation_shows_no_message() {
    let mut rig = Rig::new();
    rig.preparing();

    rig.tap();

    assert_eq!(
        rig.display.panels(),
        vec![PanelView::Starting, PanelView::Preparing, PanelView::Hidden]
    );
}

/// Écoute du clavier qui livre une seule fois ses événements, puis ne redémarre plus.
#[derive(Debug)]
struct OneSession(Option<Vec<KeyboardSignal>>);

impl KeyboardEvents for OneSession {
    fn start(&mut self) -> Result<Receiver<KeyboardSignal>, KeyboardUnavailable> {
        let signals = self.0.take().ok_or(KeyboardUnavailable)?;
        let (sender, receiver) = channel();
        for signal in signals {
            sender.send(signal).expect("canal ouvert");
        }
        Ok(receiver)
    }
}

fn key(key: Key, action: KeyAction, at_ms: u64, modifiers: PressedModifiers) -> KeyboardSignal {
    KeyboardSignal::Event(KeyboardEvent {
        key,
        action,
        modifiers,
        at: KeyTime::from_nanos(at_ms * 1_000_000),
    })
}

/// Fait passer `signals` par la surveillance du raccourci de dictée, reliée à la file de la dictée.
fn watch(rig: &mut Rig, signals: Vec<KeyboardSignal>) {
    let keyboard = OneSession(Some(signals));
    let (requests, inputs) = ShortcutRequests::channel();
    let choice = ShortcutChoice {
        settings: Arc::clone(&rig.settings),
        system_shortcuts: Box::new(rig.mac.system_shortcuts.clone()),
        display: Box::new(rig.mac.display.clone()),
        requests,
        inputs,
    };
    let watch =
        WatchShortcut::choosing(choice, keyboard, rig.requests.clone(), FakeClock::default());
    watch.requests().start_listening(Box::new(|outcome| {
        assert_eq!(outcome, Ok(()), "écoute du clavier mise en route");
    }));
    watch.run();
    rig.pump();
}

// @spec dictee.arreter.echap-n-annule-pas
// @rule dictee.pas-d-annulation
#[test]
fn escape_does_not_cancel_the_dictation() {
    let mut rig = Rig::new();
    rig.listening_with(BONJOUR);
    let escape = Key::Named(NamedKey::Escape);
    let none = PressedModifiers::NONE;

    watch(
        &mut rig,
        vec![
            key(escape, KeyAction::Press, 1_000, none),
            key(escape, KeyAction::Release, 1_080, none),
            KeyboardSignal::Stopped,
        ],
    );

    assert!(rig.engine.stops_ms(0).is_empty(), "la dictée continue");
    assert!(rig.writer.texts().is_empty());
    let cmd_right = SidedModifier {
        modifier: Modifier::Command,
        side: Side::Right,
    };
    watch(
        &mut rig,
        vec![
            key(
                Key::Modifier(cmd_right),
                KeyAction::Press,
                2_000,
                none.with(cmd_right),
            ),
            key(Key::Modifier(cmd_right), KeyAction::Release, 2_100, none),
            KeyboardSignal::Stopped,
        ],
    );
    rig.sends(EngineEvent::Ended);
    assert_eq!(rig.writer.texts(), vec![BONJOUR_WRITTEN]);
}

// @spec dictee.arreter.arret-simultane
#[test]
fn shortcut_and_menu_10_ms_apart_write_once() {
    let mut rig = Rig::new();
    rig.listening_with(BONJOUR);

    rig.requests.toggle();
    rig.clock.set_ms(10);
    rig.requests.stop();
    rig.pump();
    rig.sends(EngineEvent::Ended);

    assert_eq!(rig.writer.texts(), vec![BONJOUR_WRITTEN]);
    assert_eq!(rig.engine.stops_ms(0), vec![10], "un seul ordre d'arrêt");
    assert_eq!(rig.engine.launches(), 1);
}

// @spec dictee.arreter.tapotement-pendant-l-ecriture
#[test]
fn a_tap_during_the_writing_neither_cuts_nor_repeats_it() {
    let mut rig = Rig::new();
    rig.writer.slow();
    let long = "é".repeat(2_000);
    rig.listening_with(&long);
    rig.tap_and_end();

    rig.tap();
    rig.writer.finish();
    rig.pump();

    assert_eq!(rig.writer.texts(), vec![format!("{long} ")]);
}

// @spec dictee.arreter.tapotement-pendant-l-ecriture-ignore
#[test]
fn a_tap_during_the_writing_starts_no_dictation() {
    let mut rig = Rig::new();
    rig.writer.slow();
    rig.listening_with(&"a".repeat(2_000));
    rig.tap_and_end();

    rig.tap();
    rig.writer.finish();
    rig.pump();

    assert_eq!(rig.engine.launches(), 1);
    assert_eq!(rig.display.panel(), PanelView::Hidden);
    assert_eq!(rig.display.icon(), IconState::Idle);
    assert_eq!(rig.dictate.deadline(), None, "aucune dictée en cours");
}

// @spec dictee.arreter.tapotement-pendant-l-ecriture
#[test]
fn a_writing_started_after_the_dictation_queue_is_closed_is_dropped_without_failing() {
    let mut rig = Rig::new();
    rig.writer.slow();
    rig.listening_with("Bonjour.");
    rig.requests.toggle();
    rig.engine
        .send(domain::dictation::EngineSignal::Event(EngineEvent::Ended));
    let Rig {
        mut dictate,
        requests,
        inputs,
        writer,
        ..
    } = rig;
    drop(requests);

    while let Ok(input) = inputs.try_recv() {
        dictate.handle(input);
    }
    writer.finish();

    assert_eq!(writer.texts(), vec!["Bonjour. ".to_owned()]);
}

// @spec dictee.arreter.menu-pendant-l-ecriture-ignore
#[test]
fn stop_from_the_menu_during_the_writing_is_ignored() {
    let mut rig = Rig::new();
    rig.writer.slow();
    rig.listening_with(&"a".repeat(2_000));
    rig.tap_and_end();

    rig.menu_stop();
    rig.writer.finish();
    rig.pump();

    assert_eq!(rig.writer.texts(), vec![format!("{} ", "a".repeat(2_000))]);
    assert_eq!(rig.engine.launches(), 1);
    assert_eq!(rig.display.icon(), IconState::Idle);
}

// @spec dictee.arreter.evenement-tardif
#[test]
fn events_after_the_stop_are_ignored() {
    let mut rig = Rig::new().with_beeps();
    rig.writer.slow();
    rig.listening_with(BONJOUR);
    rig.tap_and_end();

    rig.engine
        .send(domain::dictation::EngineSignal::Event(EngineEvent::Fixed(
            "Merci.".to_owned(),
        )));
    rig.writer.finish();
    rig.pump();

    assert_eq!(rig.writer.texts(), vec![BONJOUR_WRITTEN]);
    assert!(
        !rig.display
            .panels()
            .iter()
            .any(|view| matches!(view, PanelView::Notice(_))),
        "aucun message"
    );
    assert_eq!(rig.beeps.played(), vec![Beep::Start, Beep::End]);
}

/// Arrête la dictée d'une certaine façon et rend l'heure de l'arrêt, en millisecondes.
type StopAt = fn(&mut Rig) -> u64;

/// Chaque cause d'arrêt : l'ordre d'arrêt part à l'arrêt, la fin forcée 2 s plus tard, pas avant.
// @spec dictee.arreter.moteur-arrete
#[test]
fn whatever_stops_the_dictation_the_engine_is_stopped_then_killed_after_2_s() {
    let causes: [(&str, StopAt); 5] = [
        ("raccourci de dictée", |rig| {
            rig.listening();
            rig.clock.set_ms(5_000);
            rig.tap();
            5_000
        }),
        ("menu de l'icône", |rig| {
            rig.listening();
            rig.clock.set_ms(5_000);
            rig.menu_stop();
            5_000
        }),
        ("silence", |rig| {
            rig.listening();
            rig.at_ms(30_000);
            30_000
        }),
        ("aucun micro", |rig| {
            rig.tap();
            rig.clock.set_ms(1_000);
            rig.sends(EngineEvent::NoMicrophone);
            1_000
        }),
        ("10 s sans événement", |rig| {
            rig.tap();
            rig.at_ms(10_000);
            10_000
        }),
    ];
    for (cause, stop) in causes {
        let mut rig = Rig::new();
        rig.engine.ignores_stop();
        let stopped_at = stop(&mut rig);
        assert_eq!(rig.engine.stops_ms(0), vec![stopped_at], "{cause}");

        rig.at_ms(stopped_at + 1_999);
        assert_eq!(rig.engine.killed_at_ms(0), None, "{cause}");
        rig.at_ms(stopped_at + 2_000);
        assert_eq!(
            rig.engine.killed_at_ms(0),
            Some(stopped_at + 2_000),
            "{cause}"
        );
    }
}

#[test]
fn an_engine_that_stops_by_itself_is_never_killed() {
    let mut rig = Rig::new();
    rig.listening();
    rig.tap();

    rig.at_ms(2_000);

    assert_eq!(rig.engine.stops_ms(0), vec![0]);
    assert_eq!(rig.engine.killed_at_ms(0), None);
    assert_eq!(rig.dictate.deadline(), None);
}

// @spec dictee.arreter-au-silence.arret-simultane
#[test]
fn a_tap_at_the_instant_the_silence_ends_writes_once() {
    let mut rig = Rig::new();
    rig.listening_with(BONJOUR);
    rig.clock.set_ms(30_000);

    rig.tap();
    rig.sends(EngineEvent::Ended);

    assert_eq!(rig.writer.texts(), vec![BONJOUR_WRITTEN]);
    assert_eq!(
        rig.engine.stops_ms(0),
        vec![30_000],
        "un seul ordre d'arrêt"
    );
    assert_eq!(
        rig.engine.launches(),
        1,
        "le tapotement ne démarre pas une autre dictée"
    );
}
