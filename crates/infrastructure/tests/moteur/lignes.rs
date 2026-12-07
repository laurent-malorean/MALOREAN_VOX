//! Lecture des lignes de `vox-moteur` : une ligne illisible ou inattendue est ignorée, la lecture continue, et la fin
//! du flux est dite une fois. Les deux critères passent les lignes lues au cas d'usage `Dictate`.

use crate::contrat::ILLEGIBLE;
use crate::support::{BONJOUR, Rig};
use domain::dictation::{EngineEvent, EngineSignal, IconState, MicLevel, PanelView};
use infrastructure::engine::reader::read_engine;
use std::io::Cursor;
use std::sync::{Arc, Mutex};

const FIXED_MERCI: &str = r#"{"type":"fixed","text":"Merci."}"#;
const LISTENING: &str = r#"{"type":"listening"}"#;
const ENDED: &str = r#"{"type":"ended"}"#;
/// Longueur maximale d'une ligne lisible, en octets (plan technique, « Contrats »).
const MAX_LINE_BYTES: usize = 64 * 1_024;

/// Ce que `read_engine` transmet pour ce flux d'octets, dans l'ordre.
fn signals_of_bytes(bytes: Vec<u8>) -> Vec<EngineSignal> {
    let received = Arc::new(Mutex::new(Vec::new()));
    let sink_received = Arc::clone(&received);
    read_engine(
        Cursor::new(bytes),
        Box::new(move |signal| sink_received.lock().expect("verrou").push(signal)),
    );
    received.lock().expect("verrou").clone()
}

/// Ce que `read_engine` transmet pour ces lignes, chacune suivie d'une fin de ligne.
fn signals_of(lines: &[&str]) -> Vec<EngineSignal> {
    let text: String = lines.iter().map(|line| format!("{line}\n")).collect();
    signals_of_bytes(text.into_bytes())
}

fn event(event: EngineEvent) -> EngineSignal {
    EngineSignal::Event(event)
}

#[test]
fn events_are_passed_on_in_order_then_the_end_of_the_stream_once() {
    assert_eq!(
        signals_of(&[LISTENING, FIXED_MERCI, ENDED]),
        vec![
            event(EngineEvent::Listening),
            event(EngineEvent::Fixed("Merci.".to_owned())),
            event(EngineEvent::Ended),
            EngineSignal::Closed,
        ]
    );
}

#[test]
fn an_empty_stream_is_closed_at_once() {
    assert_eq!(signals_of_bytes(Vec::new()), vec![EngineSignal::Closed]);
}

#[test]
fn a_last_line_without_line_end_is_read() {
    assert_eq!(
        signals_of_bytes(ENDED.as_bytes().to_vec()),
        vec![event(EngineEvent::Ended), EngineSignal::Closed]
    );
}

#[test]
fn each_illegible_line_alone_gives_no_event() {
    for line in ILLEGIBLE {
        assert_eq!(
            signals_of(&[line]),
            vec![EngineSignal::Closed],
            "ligne : {line:?}"
        );
    }
}

#[test]
fn a_line_that_is_not_utf8_is_ignored() {
    let mut bytes = b"{\"type\":\"fixed\",\"text\":\"\xff\xfe\"}\n".to_vec();
    bytes.extend_from_slice(format!("{FIXED_MERCI}\n").as_bytes());
    assert_eq!(
        signals_of_bytes(bytes),
        vec![
            event(EngineEvent::Fixed("Merci.".to_owned())),
            EngineSignal::Closed
        ]
    );
}

#[test]
fn a_huge_line_is_skipped_and_the_following_line_is_read() {
    let huge = format!(
        r#"{{"type":"fixed","text":"{}"}}"#,
        "x".repeat(4 * 1_024 * 1_024)
    );
    assert_eq!(
        signals_of(&[&huge, FIXED_MERCI, &huge]),
        vec![
            event(EngineEvent::Fixed("Merci.".to_owned())),
            EngineSignal::Closed
        ]
    );
}

#[test]
fn a_line_of_exactly_the_limit_is_read_and_one_byte_more_is_not() {
    let text_of_length = |length: usize| {
        let empty = r#"{"type":"fixed","text":""}"#;
        format!(
            r#"{{"type":"fixed","text":"{}"}}"#,
            "é".repeat((length - empty.len()) / 2) + &"a".repeat((length - empty.len()) % 2)
        )
    };
    let limit = text_of_length(MAX_LINE_BYTES);
    assert_eq!(limit.len(), MAX_LINE_BYTES);
    assert_eq!(
        signals_of(&[&limit]).len(),
        2,
        "64 Kio : lue, puis la fin du flux"
    );
    let over = text_of_length(MAX_LINE_BYTES + 1);
    assert_eq!(over.len(), MAX_LINE_BYTES + 1);
    assert_eq!(
        signals_of(&[&over]),
        vec![EngineSignal::Closed],
        "un octet de plus : ignorée"
    );
}

/// Passe au cas d'usage les signaux lus avant la fin du flux ; rend la fin du flux, qui arrive plus tard (le
/// programme ne ferme sa sortie qu'après l'ordre d'arrêt).
fn pass_to_dictate(rig: &mut Rig, lines: &[&str]) -> EngineSignal {
    let mut signals = signals_of(lines);
    let end = signals.pop().expect("la fin du flux");
    assert_eq!(end, EngineSignal::Closed);
    for signal in signals {
        rig.engine.send(signal);
    }
    rig.pump();
    end
}

/// La dictée est en écoute et aucun message n'a été montré.
fn still_listening_without_notice(rig: &Rig) {
    assert_eq!(rig.display.panel(), PanelView::Listening);
    assert!(
        !rig.display
            .panels()
            .iter()
            .any(|view| matches!(view, PanelView::Notice(_))),
        "aucun message : {:?}",
        rig.display.panels()
    );
    assert_eq!(rig.display.icon(), IconState::Dictating);
}

/// L'utilisateur arrête la dictée, puis le programme ferme sa sortie.
fn stop_then_close(rig: &mut Rig, end: EngineSignal) {
    rig.tap();
    rig.writer.finish();
    rig.engine.send(end);
    rig.pump();
}

// @spec dictee.arret-du-moteur.ligne-illisible
#[test]
fn an_illegible_line_is_ignored_and_the_dictation_goes_on() {
    let mut rig = Rig::new();
    rig.listening_with(BONJOUR);

    let end = pass_to_dictate(&mut rig, &[r#"{"type": "#, FIXED_MERCI]);

    still_listening_without_notice(&rig);
    stop_then_close(&mut rig, end);
    assert_eq!(rig.writer.texts(), vec!["Bonjour. Merci. ".to_owned()]);
    assert_eq!(rig.display.panel(), PanelView::Hidden);
}

// @spec dictee.arret-du-moteur.lignes-inattendues
#[test]
fn unexpected_lines_are_ignored_like_illegible_lines() {
    let mut rig = Rig::new();
    rig.listening_with(BONJOUR);
    rig.sends(EngineEvent::Level(MicLevel::new(0.4)));
    let levels_before = rig.display.levels();
    assert_eq!(levels_before, vec![0.4]);

    let end = pass_to_dictate(
        &mut rig,
        &[
            "",
            r#"{"type":"bidule"}"#,
            r#"{"type":"fixed","text":42}"#,
            r#"{"type":"level","value":"fort"}"#,
            r#"{"type":"provisional"}"#,
            FIXED_MERCI,
        ],
    );

    still_listening_without_notice(&rig);
    assert_eq!(
        rig.display.levels(),
        levels_before,
        "niveau du micro inchangé"
    );
    stop_then_close(&mut rig, end);
    assert_eq!(rig.writer.texts(), vec!["Bonjour. Merci. ".to_owned()]);
}
