//! `SwiftMicrophoneCatalog` avec un faux programme `/bin/sh` (plan technique, étape 6) : réponse lue, et liste vide
//! (micro de macOS) pour un programme absent, une réponse illisible ou un programme muet.

use application::ports::MicrophoneCatalog;
use domain::settings::MicrophoneId;
use infrastructure::engine::contract::parse_microphones;
use infrastructure::engine::swift_microphones::SwiftMicrophoneCatalog;
use std::time::Duration;

/// Catalogue par `sh -c script` : `$0` vaut `microphones`.
fn shell(script: &str) -> SwiftMicrophoneCatalog {
    SwiftMicrophoneCatalog::with_program("/bin/sh", ["-c", script])
        .with_timeout(Duration::from_millis(500))
}

fn ids(names: &[&str]) -> Vec<MicrophoneId> {
    names
        .iter()
        .map(|n| MicrophoneId((*n).to_owned()))
        .collect()
}

#[test]
fn the_connected_microphones_are_read_from_the_reply() {
    let catalog = shell(concat!(
        r#"[ "$0" = microphones ] || exit 3; "#,
        r#"echo '{"microphones":[{"id":"BuiltInMicrophoneDevice","name":"Micro MacBook"},"#,
        r#"{"id":"micro-usb-1","name":"Micro USB"}]}'"#,
    ));
    assert_eq!(
        catalog.connected(),
        ids(&["BuiltInMicrophoneDevice", "micro-usb-1"])
    );
}

#[test]
fn no_microphone_connected_is_an_empty_list() {
    assert_eq!(shell(r#"echo '{"microphones":[]}'"#).connected(), ids(&[]));
}

#[test]
fn a_missing_program_gives_an_empty_list() {
    let catalog =
        SwiftMicrophoneCatalog::with_program("/nonexistent/vox-moteur", Vec::<String>::new());
    assert_eq!(catalog.connected(), ids(&[]));
}

#[test]
fn an_illegible_reply_gives_an_empty_list() {
    for reply in [
        "pas du JSON",
        r#"{"microphones":"micro-usb-1"}"#,
        r#"{"microphones":[{"name":"Micro USB"}]}"#,
        r#"[{"microphones":[]}]"#,
    ] {
        let catalog = shell(&format!("echo '{reply}'"));
        assert_eq!(catalog.connected(), ids(&[]), "réponse : {reply}");
    }
}

#[test]
fn a_program_that_never_answers_gives_an_empty_list_and_is_stopped() {
    // Le programme muet est arrêté à l'échéance : `connected` rend la main malgré `sleep 30`.
    assert_eq!(shell("exec sleep 30").connected(), ids(&[]));
}

#[test]
fn the_reply_contract_reads_ids_and_tolerates_unknown_fields() {
    assert_eq!(
        parse_microphones(br#"{"microphones":[{"id":"a","name":"A","transport":"usb"}],"v":1}"#),
        Some(ids(&["a"]))
    );
    assert_eq!(
        parse_microphones(br#"{"microphones":[{"id":"a"}]}"#),
        Some(ids(&["a"])),
        "le nom ne sert pas à la dictée"
    );
    assert_eq!(parse_microphones(b"{}"), None);
}
