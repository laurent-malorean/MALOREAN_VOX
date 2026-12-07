//! `SwiftSecureInput` avec un faux `vox-clavier secure-input` en `/bin/sh` : état lu, ou illisible.

use application::ports::{Clock, SecureInputState};
use domain::writing::SecureInput;
use infrastructure::keyboard::swift_secure_input::{SECURE_INPUT_TIMEOUT, SwiftSecureInput};
use infrastructure::system_clock::SystemClock;
use std::path::PathBuf;
use std::time::Duration;

fn shell(script: &str) -> SwiftSecureInput {
    SwiftSecureInput::with_program("/bin/sh", ["-c", script])
}

// @rule ecriture.refusee-en-saisie-securisee
#[test]
fn an_active_secure_input_is_read_as_active() {
    let state = shell(r#"echo '{"type":"secure-input","active":true}'"#).read();
    assert_eq!(state, SecureInput::Active);
}

// @rule ecriture.refusee-en-saisie-securisee
#[test]
fn an_inactive_secure_input_is_read_as_inactive() {
    let state = shell(r#"echo '{"type":"secure-input","active":false}'"#).read();
    assert_eq!(state, SecureInput::Inactive);
}

#[test]
fn the_reader_is_the_secure_input_port_of_the_dictation() {
    let port: Box<dyn SecureInputState + Send> =
        Box::new(shell(r#"echo '{"type":"secure-input","active":true}'"#));

    assert_eq!(port.read(), SecureInput::Active);
}

#[test]
fn only_the_first_line_counts() {
    let state = shell(
        r#"echo '{"type":"secure-input","active":true}'; echo '{"type":"secure-input","active":false}'"#,
    )
    .read();
    assert_eq!(state, SecureInput::Active);
}

// @rule ecriture.refusee-en-saisie-securisee
#[test]
fn an_illegible_reply_is_unreadable() {
    for script in [
        "echo 'actif'",
        r#"echo '{"type":"secure-input","active":"true"}'"#,
        r#"echo '["secure-input",true]'"#,
        "exit 0",
        r#"exit 3"#,
    ] {
        assert_eq!(shell(script).read(), SecureInput::Unreadable, "{script}");
    }
}

// @rule ecriture.refusee-en-saisie-securisee
#[test]
fn a_missing_program_is_unreadable() {
    let state = SwiftSecureInput::with_program("/nonexistent/vox-clavier", ["secure-input"]).read();
    assert_eq!(state, SecureInput::Unreadable);
}

fn scratch(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("swift-secure-input");
    std::fs::create_dir_all(&dir).expect("dossier de travail");
    let path = dir.join(name);
    std::fs::remove_file(&path).ok();
    path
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

// @rule ecriture.refusee-en-saisie-securisee
#[test]
fn a_silent_program_is_killed_after_one_second_and_unreadable() {
    assert_eq!(SECURE_INPUT_TIMEOUT, Duration::from_secs(1));
    let pid_file = scratch("silent.pid");
    let clock = SystemClock::new();
    let before = clock.now();
    let state = shell(&format!(
        "echo $$ > '{}'; exec sleep 30",
        pid_file.display()
    ))
    .read();
    let elapsed = clock.now().since(before);
    assert_eq!(state, SecureInput::Unreadable);
    assert!(elapsed >= SECURE_INPUT_TIMEOUT, "{elapsed:?}");
    assert!(elapsed < Duration::from_secs(3), "{elapsed:?}");
    let pid = std::fs::read_to_string(&pid_file).expect("le programme a écrit son numéro");
    let pid = pid.trim();
    assert!(!pid.is_empty(), "numéro du programme écrit");
    assert!(
        !process_exists(pid),
        "le programme {pid} a été tué avant que `read` ne rende la main"
    );
}

/// Le vrai `vox-clavier secure-input` répond selon le contrat, sans autorisation : il n'installe pas l'écoute du
/// clavier. L'état lui-même (actif ou non) dépend du Mac ; il est prouvé au niveau 3.
#[test]
fn the_real_vox_clavier_answers_the_secure_input_state_by_the_contract() {
    let output = std::process::Command::new(env!("VOX_CLAVIER"))
        .arg("secure-input")
        .stdin(std::process::Stdio::null())
        .output()
        .expect("vox-clavier lancé");
    assert!(output.status.success(), "{:?}", output.status);
    let text = String::from_utf8(output.stdout).expect("sortie UTF-8");
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 1, "une ligne, puis fin : {text:?}");
    assert!(
        lines[0] == r#"{"active":false,"type":"secure-input"}"#
            || lines[0] == r#"{"active":true,"type":"secure-input"}"#,
        "{text:?}"
    );
    assert_ne!(
        SwiftSecureInput::vox_clavier().read(),
        SecureInput::Unreadable
    );
}
