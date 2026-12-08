//! Lecture des lignes de `vox-clavier` : une ligne illisible est ignorée, la lecture continue.

use application::ports::KeyboardSignal;
use domain::shortcut::{DEFAULT_SHORTCUT, Recognition, ShortcutDetector};
use infrastructure::keyboard::link::KeyboardLink;
use infrastructure::keyboard::reader::{read_signals, wait_ready};
use std::io::{BufRead, Cursor};
use std::sync::mpsc::{Sender, channel};
use std::thread;
use std::time::Duration;

/// Durée maximale d'une lecture qui doit finir : bien plus que la lecture de quelques lignes en mémoire.
const READING_ENDS_WITHIN: Duration = Duration::from_secs(2);

const PRESS_CMD_RIGHT: &str = r#"{"type":"key","action":"down","code":54,"character":null,"flags":["cmd-right"],"time_ns":1000000000}"#;
const RELEASE_CMD_RIGHT: &str =
    r#"{"type":"key","action":"up","code":54,"character":null,"flags":[],"time_ns":1100000000}"#;

/// Lit les signaux d'un lancement relié à aucun écrivain.
fn read_unlinked(input: impl BufRead, sender: &Sender<KeyboardSignal>) {
    let link = KeyboardLink::default();
    let generation = link.attach(std::io::sink(), crate::support::no_ending());
    read_signals(input, sender, &link, generation);
}

/// Chaque champ d'un message valide, remplacé tour à tour par une valeur du mauvais type.
fn lines_with_a_wrong_field() -> Vec<String> {
    let wrong_values: [(&str, &[&str]); 5] = [
        ("action", &["1", "null", r#""pressed""#]),
        ("code", &[r#""54""#, "null", "-1", "256", "1.5"]),
        ("character", &["7", "[]", "{}"]),
        ("flags", &[r#""cmd-right""#, "null", r#"["hyper"]"#, "[3]"]),
        ("time_ns", &[r#""1000""#, "null", "-1", "1.5"]),
    ];
    let mut lines = Vec::new();
    for (field, values) in wrong_values {
        for value in values {
            let mut message: serde_json::Map<String, serde_json::Value> =
                serde_json::from_str(PRESS_CMD_RIGHT).expect("message valide");
            message.insert(
                field.to_owned(),
                serde_json::from_str(value).expect("valeur JSON"),
            );
            lines.push(serde_json::Value::Object(message).to_string());
        }
    }
    lines
}

fn illegible_lines() -> Vec<String> {
    let mut lines: Vec<String> = [
        "",
        r#"{"type":"key","action":"down","code":54"#,
        "ceci n'est pas du JSON",
        r#"{"type":"hello"}"#,
        r#"{"type":"key","action":"down","code":54,"flags":["cmd-right"]}"#,
        r#"{"action":"down","code":54,"character":null,"flags":["cmd-right"],"time_ns":1}"#,
        r#"["key","down",54,null,["cmd-right"],1]"#,
        r#"["key",{"action":"down","code":54,"character":null,"flags":["cmd-right"],"time_ns":1}]"#,
    ]
    .iter()
    .map(|l| (*l).to_owned())
    .collect();
    lines.push(format!(
        r#"{{"type":"key","action":"down","code":54,"character":"{}","flags":[],"time_ns":1}}"#,
        "x".repeat(1_100)
    ));
    lines.extend(lines_with_a_wrong_field());
    lines
}

fn signals_of(text: &str) -> Vec<KeyboardSignal> {
    let (sender, receiver) = channel();
    read_unlinked(Cursor::new(text.as_bytes().to_vec()), &sender);
    drop(sender);
    receiver.into_iter().collect()
}

// @spec raccourci.tapoter.message-illisible
#[test]
fn illegible_lines_are_ignored_and_the_following_tap_toggles_once() {
    let illegible = illegible_lines();
    assert!(
        illegible.len() >= 25,
        "toutes les lignes abîmées sont essayées"
    );
    let text = format!(
        "{}\n{PRESS_CMD_RIGHT}\n{RELEASE_CMD_RIGHT}\n",
        illegible.join("\n")
    );
    let signals = signals_of(&text);
    assert_eq!(
        signals.len(),
        3,
        "deux événements puis l'arrêt : {signals:?}"
    );
    assert_eq!(signals.last(), Some(&KeyboardSignal::Stopped));
    let mut detector = ShortcutDetector::new(DEFAULT_SHORTCUT);
    let toggles = signals
        .iter()
        .filter(|s| matches!(s, KeyboardSignal::Event(e) if detector.on_event(e) == Recognition::Toggle))
        .count();
    assert_eq!(toggles, 1);
}

#[test]
fn each_illegible_line_alone_gives_no_event() {
    for line in illegible_lines() {
        assert_eq!(
            signals_of(&format!("{line}\n")),
            vec![KeyboardSignal::Stopped],
            "ligne : {line}"
        );
    }
}

#[test]
fn a_line_that_is_not_utf8_is_ignored() {
    let mut bytes = vec![0xff, 0xfe, b'\n'];
    bytes.extend_from_slice(PRESS_CMD_RIGHT.as_bytes());
    let (sender, receiver) = channel();
    read_unlinked(Cursor::new(bytes), &sender);
    drop(sender);
    let signals: Vec<_> = receiver.into_iter().collect();
    assert_eq!(signals.len(), 2, "{signals:?}");
}

#[test]
fn ready_is_awaited_before_the_events() {
    let text = format!("bruit\n{{\"type\":\"ready\"}}\n{PRESS_CMD_RIGHT}\n");
    let mut input = Cursor::new(text.into_bytes());
    assert!(wait_ready(&mut input));
    let (sender, receiver) = channel();
    read_unlinked(input, &sender);
    drop(sender);
    assert_eq!(receiver.into_iter().count(), 2);
}

#[test]
fn ready_written_as_a_list_is_not_ready() {
    let mut input = Cursor::new(b"[\"ready\"]\n".to_vec());
    assert!(!wait_ready(&mut input));
}

#[test]
fn an_end_before_ready_is_not_ready() {
    let mut input = Cursor::new(format!("{PRESS_CMD_RIGHT}\n").into_bytes());
    assert!(!wait_ready(&mut input));
}

#[test]
fn the_wait_for_ready_ends_at_the_end_of_the_lines_after_an_illegible_line() {
    let (result, outcome) = channel();
    thread::spawn(move || {
        let mut input = Cursor::new(b"bruit\n".to_vec());
        result.send(wait_ready(&mut input)).ok();
    });
    assert_eq!(
        outcome.recv_timeout(READING_ENDS_WITHIN),
        Ok(false),
        "la fin des lignes finit l'attente de « prêt »"
    );
}

#[test]
fn the_reading_of_signals_ends_at_the_end_of_the_lines_after_an_illegible_line() {
    let (sender, receiver) = channel();
    thread::spawn(move || read_unlinked(Cursor::new(b"bruit\n".to_vec()), &sender));
    assert_eq!(
        receiver.recv_timeout(READING_ENDS_WITHIN),
        Ok(KeyboardSignal::Stopped),
        "la fin des lignes finit la lecture par `Stopped`"
    );
}

#[test]
fn ready_inside_the_events_is_ignored() {
    let text = format!("{{\"type\":\"ready\"}}\n{PRESS_CMD_RIGHT}\n");
    assert_eq!(signals_of(&text).len(), 2);
}

#[test]
fn reading_stops_when_nobody_listens() {
    let text = format!("{PRESS_CMD_RIGHT}\n{RELEASE_CMD_RIGHT}\n");
    let (sender, receiver) = channel();
    drop(receiver);
    let mut input = Cursor::new(text.into_bytes());
    read_unlinked(&mut input, &sender);
    assert_eq!(
        input.position(),
        PRESS_CMD_RIGHT.len() as u64 + 1,
        "la lecture s'arrête après le premier envoi"
    );
}

#[test]
fn a_huge_line_is_skipped_and_the_following_tap_still_toggles() {
    let huge = "x".repeat(4 * 1_024 * 1_024);
    let text = format!("{huge}\n{PRESS_CMD_RIGHT}\n{RELEASE_CMD_RIGHT}\n{huge}");
    let signals = signals_of(&text);
    assert_eq!(signals.len(), 3, "deux événements puis l'arrêt");
    let mut detector = ShortcutDetector::new(DEFAULT_SHORTCUT);
    let toggles = signals
        .iter()
        .filter(|s| matches!(s, KeyboardSignal::Event(e) if detector.on_event(e) == Recognition::Toggle))
        .count();
    assert_eq!(toggles, 1);
}

#[test]
fn a_line_of_exactly_the_limit_is_read_and_one_byte_more_is_not() {
    let padded = |length: usize| {
        let mut line = PRESS_CMD_RIGHT.to_owned();
        line.insert_str(line.len() - 1, &" ".repeat(length - PRESS_CMD_RIGHT.len()));
        assert_eq!(line.len(), length);
        format!("{line}\n")
    };
    assert_eq!(signals_of(&padded(1_024)).len(), 2, "1 024 octets : lue");
    assert_eq!(
        signals_of(&padded(1_025)),
        vec![KeyboardSignal::Stopped],
        "1 025 octets : ignorée"
    );
}

#[test]
fn a_typed_reply_completes_its_writing_and_never_reaches_the_shortcut() {
    let link = KeyboardLink::default();
    let (input, _received) = crate::support::channel_input();
    let generation = link.attach(input, crate::support::no_ending());
    let (writing, writing_outcome) = crate::support::done();
    link.type_text("Bonjour. ", writing);
    let text = format!(
        "{PRESS_CMD_RIGHT}\n{{\"type\":\"typed\",\"id\":1,\"outcome\":\"secure-input\"}}\n{RELEASE_CMD_RIGHT}\n"
    );
    let (sender, receiver) = channel();
    read_signals(Cursor::new(text.into_bytes()), &sender, &link, generation);
    drop(sender);
    let signals: Vec<_> = receiver.into_iter().collect();
    assert_eq!(
        signals.len(),
        3,
        "deux événements puis l'arrêt : {signals:?}"
    );
    assert_eq!(
        crate::support::outcome(&writing_outcome),
        domain::writing::WriteOutcome::SecureInput
    );
}

#[test]
fn the_end_of_the_lines_fails_the_pending_writings_before_stopping() {
    let link = KeyboardLink::default();
    let (input, _received) = crate::support::channel_input();
    let generation = link.attach(input, crate::support::no_ending());
    let (writing, writing_outcome) = crate::support::done();
    link.type_text("Bonjour. ", writing);
    let (sender, receiver) = channel();
    read_signals(Cursor::new(Vec::new()), &sender, &link, generation);
    assert_eq!(
        writing_outcome.try_recv(),
        Ok(domain::writing::WriteOutcome::Failed),
        "l'échec est rendu avant que `read_signals` ne rende la main"
    );
    assert_eq!(receiver.try_recv(), Ok(KeyboardSignal::Stopped));
}

#[test]
fn reading_stopped_because_nobody_listens_fails_the_pending_writings() {
    let link = KeyboardLink::default();
    let (input, _received) = crate::support::channel_input();
    let generation = link.attach(input, crate::support::no_ending());
    let (writing, writing_outcome) = crate::support::done();
    link.type_text("Bonjour. ", writing);
    let (sender, receiver) = channel();
    drop(receiver);
    read_signals(
        Cursor::new(format!("{PRESS_CMD_RIGHT}\n").into_bytes()),
        &sender,
        &link,
        generation,
    );
    assert_eq!(
        writing_outcome.try_recv(),
        Ok(domain::writing::WriteOutcome::Failed)
    );
}

// @spec dictee.arreter-une-ecriture-expiree.reponse-illisible
#[test]
fn illegible_answers_about_a_writing_are_ignored_and_its_right_end_still_counts() {
    let link = KeyboardLink::default();
    let (input, received) = crate::support::channel_input();
    let generation = link.attach(input, crate::support::no_ending());
    let (writing, merci) = crate::support::done();
    link.type_text("Merci. ", writing);
    assert_eq!(
        crate::support::next_line(&received),
        "{\"type\":\"type\",\"id\":1,\"text\":\"Merci. \"}\n"
    );
    let ignored = [
        "ceci n'est pas du JSON",
        r#"{"type":"typed","outcome":"written"}"#,
        r#"{"type":"typed","id":9,"outcome":"failed"}"#,
        r#"{"type":"typed","id":"1","outcome":"failed"}"#,
        r#"{"type":"typed","id":-1,"outcome":"failed"}"#,
        r#"{"type":"typed","id":1.5,"outcome":"failed"}"#,
        r#"{"type":"stopped"}"#,
        r#"{"type":"stopped","id":9}"#,
        r#"{"type":"stopped","id":"1"}"#,
        r#"{"type":"stopped","id":-1}"#,
        r#"{"type":"stopped","id":1.5}"#,
    ];
    let text = format!(
        "{}\n{{\"type\":\"typed\",\"id\":1,\"outcome\":\"written\"}}\n",
        ignored.join("\n")
    );
    let (sender, signals) = channel();

    read_signals(Cursor::new(text.into_bytes()), &sender, &link, generation);

    assert_eq!(
        merci.try_recv(),
        Ok(domain::writing::WriteOutcome::Written),
        "chaque réponse illisible est ignorée, la bonne fin compte"
    );
    assert!(
        crate::support::nothing_sent(&received),
        "aucun ordre d'arrêt n'est envoyé"
    );
    drop(sender);
    assert_eq!(
        signals.into_iter().collect::<Vec<_>>(),
        vec![KeyboardSignal::Stopped],
        "aucun événement, la lecture va jusqu'au bout"
    );
}

// @spec dictee.arreter-une-ecriture-expiree.nouvelle-ecriture-attend
#[test]
fn a_stopped_reply_confirms_the_stop_and_lets_the_waiting_writing_go() {
    let link = KeyboardLink::default();
    let (input, received) = crate::support::channel_input();
    let generation = link.attach(input, crate::support::no_ending());
    let (bonjour, _bonjour_outcome) = crate::support::done();
    link.type_text("Bonjour. ", bonjour);
    crate::support::next_line(&received);
    link.stop_expired(application::ports::Moment::from_millis(30_000));
    assert_eq!(
        crate::support::next_line(&received),
        "{\"type\":\"stop\",\"id\":1}\n"
    );
    let (merci, _merci_outcome) = crate::support::done();
    link.type_text("Merci. ", merci);
    let (sender, signals) = channel();

    read_signals(
        Cursor::new(br#"{"type":"stopped","id":1}"#.to_vec()),
        &sender,
        &link,
        generation,
    );

    assert_eq!(
        crate::support::next_line(&received),
        "{\"type\":\"type\",\"id\":2,\"text\":\"Merci. \"}\n"
    );
    drop(sender);
    assert_eq!(
        signals.into_iter().collect::<Vec<_>>(),
        vec![KeyboardSignal::Stopped],
        "la confirmation n'est jamais un événement du clavier"
    );
}
