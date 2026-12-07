//! `SwiftTextWriter` par l'écoute du clavier, avec un faux `vox-clavier` en `/bin/sh` : commande reçue telle
//! quelle, réponse rendue, échecs quand le programme manque ou s'arrête, écriture qui ne bloque pas.

use crate::support::{ARRIVAL, done, no_outcome, outcome};
use application::ports::{KeyboardEvents, KeyboardSignal, TextWriter};
use domain::keyboard::KeyAction;
use domain::writing::{TextToWrite, WriteOutcome};
use infrastructure::keyboard::swift_keyboard::SwiftKeyboard;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Receiver;
use std::time::Duration;

const READY: &str = r#"echo '{"type":"ready"}'"#;

fn shell(script: &str) -> SwiftKeyboard {
    SwiftKeyboard::with_program("/bin/sh", ["-c", script])
        .with_ready_timeout(Duration::from_secs(2))
}

fn scratch(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("swift-text-writer");
    std::fs::create_dir_all(&dir).expect("dossier de travail");
    let path = dir.join(name);
    std::fs::remove_file(&path).ok();
    path
}

/// Faux `vox-clavier` : garde chaque commande reçue dans `record`, puis répond `outcome` avec son numéro.
fn replying(record: &Path, outcome: &str) -> String {
    format!(
        r#"{READY}
while IFS= read -r line; do
  printf '%s\n' "$line" >> '{record}'
  id=$(printf '%s' "$line" | sed -E 's/.*"id":([0-9]+).*/\1/')
  echo "{{\"type\":\"typed\",\"id\":$id,\"outcome\":\"{outcome}\"}}"
done"#,
        record = record.display()
    )
}

fn text(recognized: &str) -> TextToWrite {
    TextToWrite::from_recognized(recognized).expect("texte à écrire")
}

/// Texte de 2 000 points de code avec accents, guillemets et émoji (critère `dictee.ecrire.long`).
fn long_text() -> String {
    "Ça « va » 🎉 \"oui\" "
        .chars()
        .cycle()
        .take(2_000)
        .collect()
}

#[test]
fn the_text_reaches_the_program_as_is_and_its_reply_ends_the_writing() {
    let record = scratch("received-long");
    let mut keyboard = shell(&replying(&record, "written"));
    let writer = keyboard.text_writer();
    let _signals = keyboard.start().expect("démarre");
    let long = long_text();
    let (writing, writing_outcome) = done();
    writer.write(text(&long), writing);
    assert_eq!(outcome(&writing_outcome), WriteOutcome::Written);
    let received = std::fs::read_to_string(&record).expect("commande gardée");
    let expected_text = format!("{} ", long.trim_end()).replace('"', "\\\"");
    assert_eq!(
        received,
        format!("{{\"type\":\"type\",\"id\":1,\"text\":\"{expected_text}\"}}\n")
    );
    assert!(no_outcome(&writing_outcome), "une seule réponse");
}

#[test]
fn the_secure_input_reply_of_the_program_is_given_back() {
    let record = scratch("received-secure");
    let mut keyboard = shell(&replying(&record, "secure-input"));
    let writer = keyboard.text_writer();
    let _signals = keyboard.start().expect("démarre");
    let (writing, writing_outcome) = done();
    writer.write(text("Bonjour."), writing);
    assert_eq!(outcome(&writing_outcome), WriteOutcome::SecureInput);
}

#[test]
fn the_writer_is_the_text_writer_port_of_the_dictation() {
    let record = scratch("received-port");
    let mut keyboard = shell(&replying(&record, "written"));
    let port: Box<dyn TextWriter + Send> = Box::new(keyboard.text_writer());
    let _signals = keyboard.start().expect("démarre");
    let (writing, writing_outcome) = done();

    port.write(text("Bonjour."), writing);

    assert_eq!(outcome(&writing_outcome), WriteOutcome::Written);
    assert_eq!(
        std::fs::read_to_string(&record).expect("commande gardée"),
        "{\"type\":\"type\",\"id\":1,\"text\":\"Bonjour. \"}\n"
    );
}

#[test]
fn writing_before_the_program_is_started_fails() {
    let keyboard = shell(READY);
    let (writing, writing_outcome) = done();
    keyboard.text_writer().write(text("Bonjour."), writing);
    assert_eq!(outcome(&writing_outcome), WriteOutcome::Failed);
}

fn until_stopped(signals: &Receiver<KeyboardSignal>) -> Vec<KeyboardSignal> {
    let mut all = Vec::new();
    while let Ok(signal) = signals.recv_timeout(ARRIVAL) {
        all.push(signal);
        if signal == KeyboardSignal::Stopped {
            break;
        }
    }
    all
}

#[test]
fn a_program_that_ends_with_a_pending_writing_fails_it_and_the_next_ones() {
    let mut keyboard = shell(&format!("{READY}; read -r line; exit 0"));
    let writer = keyboard.text_writer();
    let signals = keyboard.start().expect("démarre");
    let (writing, writing_outcome) = done();
    writer.write(text("Bonjour."), writing);
    assert_eq!(outcome(&writing_outcome), WriteOutcome::Failed);
    assert_eq!(until_stopped(&signals), vec![KeyboardSignal::Stopped]);
    let (next, next_outcome) = done();
    writer.write(text("Merci."), next);
    assert_eq!(outcome(&next_outcome), WriteOutcome::Failed);
}

#[test]
fn writing_returns_before_a_program_that_reads_nothing_and_stopping_fails_it() {
    let mut keyboard = shell(&format!("{READY}; exec sleep 30"));
    let writer = keyboard.text_writer();
    let _signals = keyboard.start().expect("démarre");
    let (writing, writing_outcome) = done();
    // Bien plus que ce que garde un tuyau : une écriture qui attendrait le programme ne rendrait jamais la main.
    writer.write(text(&"a".repeat(512 * 1_024)), writing);
    assert!(
        writing_outcome.try_recv().is_err(),
        "rien n'est encore rendu"
    );
    drop(keyboard);
    assert_eq!(outcome(&writing_outcome), WriteOutcome::Failed);
}

#[test]
fn typed_replies_never_reach_the_shortcut() {
    let press = r#"{"type":"key","action":"down","code":54,"character":null,"flags":["cmd-right"],"time_ns":1}"#;
    let release =
        r#"{"type":"key","action":"up","code":54,"character":null,"flags":[],"time_ns":2}"#;
    let typed = r#"{"type":"typed","id":1,"outcome":"written"}"#;
    let mut keyboard = shell(&format!(
        "{READY}; read -r line; echo '{press}'; echo '{typed}'; echo '{release}'"
    ));
    let writer = keyboard.text_writer();
    let signals = keyboard.start().expect("démarre");
    let (writing, writing_outcome) = done();
    writer.write(text("Bonjour."), writing);
    assert_eq!(outcome(&writing_outcome), WriteOutcome::Written);
    let all = until_stopped(&signals);
    assert_eq!(all.len(), 3, "deux événements puis l'arrêt : {all:?}");
    assert!(matches!(all[0], KeyboardSignal::Event(e) if e.action == KeyAction::Press));
    assert!(matches!(all[1], KeyboardSignal::Event(e) if e.action == KeyAction::Release));
}
