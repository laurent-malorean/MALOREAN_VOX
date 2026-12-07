//! La marque des frappes simulées, sans Mac autorisé : `vox-clavier` lit l'option `--tag <n>` et refuse une marque
//! illisible, et l'écoute du clavier de l'application la lui donne (`SYNTHETIC_KEY_TAG`). Que la marque arrive
//! jusqu'à l'écoute du clavier et jusqu'à AppKit est prouvé au niveau 3 (`tests/mac/marque.rs`).

use domain::keyboard::SYNTHETIC_KEY_TAG;
use infrastructure::keyboard::swift_keyboard::SwiftKeyboard;
use std::process::{Command, Output, Stdio};

fn vox_clavier(args: &[&str]) -> Output {
    Command::new(env!("VOX_CLAVIER"))
        .args(args)
        .stdin(Stdio::null())
        .output()
        .expect("vox-clavier lancé")
}

#[test]
fn vox_clavier_reads_the_tag_option_before_its_command() {
    let tag = SYNTHETIC_KEY_TAG.to_string();
    let output = vox_clavier(&["--tag", &tag, "secure-input"]);
    assert!(output.status.success(), "{:?}", output.status);
    let text = String::from_utf8(output.stdout).expect("sortie UTF-8");
    assert!(
        text.starts_with(r#"{"active":"#) && text.ends_with("\"type\":\"secure-input\"}\n"),
        "{text:?}"
    );
}

#[test]
fn an_illegible_tag_or_an_unknown_command_stops_vox_clavier_before_listening() {
    for args in [
        &["--tag", "abc"][..],
        &["--tag"],
        &["--tag", "0"],
        &["--marque", "1"],
        &["ecouter"],
    ] {
        let output = vox_clavier(args);
        assert_eq!(output.status.code(), Some(2), "arguments {args:?}");
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            "",
            "rien écrit, pas même « prêt » : {args:?}"
        );
    }
}

#[test]
fn the_keyboard_of_the_application_gives_vox_clavier_the_mark() {
    let debug = format!("{:?}", SwiftKeyboard::vox_clavier());
    assert!(
        debug.contains(&format!(r#"args: ["--tag", "{SYNTHETIC_KEY_TAG}"]"#)),
        "{debug}"
    );
}
