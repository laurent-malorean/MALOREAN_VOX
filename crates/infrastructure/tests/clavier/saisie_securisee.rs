//! `SwiftSecureInput` avec un faux `vox-clavier secure-input` en `/bin/sh` : état lu, ou illisible.

use application::ports::Clock;
use domain::writing::SecureInput;
use infrastructure::keyboard::swift_secure_input::{SECURE_INPUT_TIMEOUT, SwiftSecureInput};
use infrastructure::system_clock::SystemClock;
use std::path::PathBuf;
use std::time::Duration;

fn shell(script: &str) -> SwiftSecureInput {
    SwiftSecureInput::with_program("/bin/sh", ["-c", script])
}

#[test]
fn an_active_secure_input_is_read_as_active() {
    let state = shell(r#"echo '{"type":"secure-input","active":true}'"#).read();
    assert_eq!(state, SecureInput::Active);
}

#[test]
fn an_inactive_secure_input_is_read_as_inactive() {
    let state = shell(r#"echo '{"type":"secure-input","active":false}'"#).read();
    assert_eq!(state, SecureInput::Inactive);
}

#[test]
fn only_the_first_line_counts() {
    let state = shell(
        r#"echo '{"type":"secure-input","active":true}'; echo '{"type":"secure-input","active":false}'"#,
    )
    .read();
    assert_eq!(state, SecureInput::Active);
}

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
