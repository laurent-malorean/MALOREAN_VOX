//! `SwiftKeyboard` avec un faux programme `/bin/sh` : lancement, attente de « prêt », lecture, arrêt.

use application::ports::{KeyboardEvents, KeyboardSignal, KeyboardUnavailable};
use infrastructure::keyboard::swift_keyboard::SwiftKeyboard;
use std::path::PathBuf;
use std::sync::mpsc::Receiver;
use std::time::Duration;

const READY: &str = r#"{"type":"ready"}"#;
const PRESS: &str = r#"{"type":"key","action":"down","code":54,"character":null,"flags":["cmd-right"],"time_ns":1}"#;
const RELEASE: &str =
    r#"{"type":"key","action":"up","code":54,"character":null,"flags":[],"time_ns":2}"#;

fn shell(script: &str) -> SwiftKeyboard {
    SwiftKeyboard::with_program("/bin/sh", ["-c", script])
        .with_ready_timeout(Duration::from_millis(500))
}

fn echo(lines: &[&str]) -> String {
    lines
        .iter()
        .map(|l| format!("echo '{l}'"))
        .collect::<Vec<_>>()
        .join("; ")
}

fn all(receiver: &Receiver<KeyboardSignal>) -> Vec<KeyboardSignal> {
    let mut signals = Vec::new();
    while let Ok(signal) = receiver.recv_timeout(Duration::from_secs(5)) {
        let stopped = signal == KeyboardSignal::Stopped;
        signals.push(signal);
        if stopped {
            break;
        }
    }
    signals
}

fn scratch(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("swift-keyboard");
    std::fs::create_dir_all(&dir).expect("dossier de travail");
    let path = dir.join(name);
    std::fs::remove_file(&path).ok();
    path
}

#[test]
fn events_arrive_in_order_then_the_end_of_the_program_stops() {
    let mut keyboard = shell(&echo(&[READY, PRESS, RELEASE]));
    let receiver = keyboard.start().expect("démarre");
    let signals = all(&receiver);
    assert_eq!(signals.len(), 3, "{signals:?}");
    assert!(
        matches!(signals[0], KeyboardSignal::Event(e) if e.action == domain::keyboard::KeyAction::Press)
    );
    assert!(
        matches!(signals[1], KeyboardSignal::Event(e) if e.action == domain::keyboard::KeyAction::Release)
    );
    assert_eq!(signals[2], KeyboardSignal::Stopped);
}

#[test]
fn a_program_that_stops_before_ready_is_unavailable() {
    let mut keyboard = shell(&format!("{}; exit 2", echo(&[PRESS])));
    assert_eq!(keyboard.start().err(), Some(KeyboardUnavailable));
    assert_eq!(keyboard.process_id(), None);
}

#[test]
fn a_missing_program_is_unavailable() {
    let mut keyboard =
        SwiftKeyboard::with_program("/nonexistent/vox-clavier", Vec::<String>::new());
    assert_eq!(keyboard.start().err(), Some(KeyboardUnavailable));
}

/// Vrai si le processus `pid` existe encore (`kill -0`).
fn process_exists(pid: &str) -> bool {
    std::process::Command::new("kill")
        .args(["-0", pid])
        .stderr(std::process::Stdio::null())
        .status()
        .expect("kill lancé")
        .success()
}

#[test]
fn a_program_that_never_gets_ready_is_stopped_and_unavailable() {
    let pid_file = scratch("never-ready.pid");
    let mut keyboard = shell(&format!(
        "echo $$ > '{}'; exec sleep 30",
        pid_file.display()
    ));
    assert_eq!(keyboard.start().err(), Some(KeyboardUnavailable));
    assert_eq!(keyboard.process_id(), None);
    let pid = std::fs::read_to_string(&pid_file).expect("le programme a écrit son numéro");
    let pid = pid.trim();
    assert!(!pid.is_empty(), "numéro du programme écrit");
    assert!(
        !process_exists(pid),
        "le programme {pid} a été arrêté avant que `start` ne rende la main"
    );
}

#[test]
fn dropping_the_keyboard_closes_the_input_and_waits_for_the_program() {
    let marker = scratch("input-closed");
    let mut keyboard = shell(&format!(
        "{}; cat >/dev/null; touch '{}'",
        echo(&[READY]),
        marker.display()
    ));
    let receiver = keyboard.start().expect("démarre");
    drop(keyboard);
    assert!(
        marker.exists(),
        "le programme a vu la fin de son entrée et s'est terminé"
    );
    assert_eq!(all(&receiver), vec![KeyboardSignal::Stopped]);
}

#[test]
fn a_new_start_stops_the_previous_program() {
    let mut keyboard = shell(&format!("{}; cat >/dev/null", echo(&[READY])));
    let first = keyboard.start().expect("démarre");
    let first_id = keyboard.process_id().expect("programme lancé");
    let second = keyboard.start().expect("redémarre");
    assert_ne!(keyboard.process_id(), Some(first_id));
    assert_eq!(all(&first), vec![KeyboardSignal::Stopped]);
    drop(keyboard);
    assert_eq!(all(&second), vec![KeyboardSignal::Stopped]);
}

#[test]
fn a_program_that_ignores_the_end_of_its_input_is_killed_on_drop() {
    let mut keyboard = shell(&format!("{}; exec sleep 30", echo(&[READY])));
    let receiver = keyboard.start().expect("démarre");
    drop(keyboard);
    assert_eq!(all(&receiver), vec![KeyboardSignal::Stopped]);
}
