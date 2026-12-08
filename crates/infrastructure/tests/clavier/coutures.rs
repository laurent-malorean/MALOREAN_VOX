//! Les coutures de test de `vox-clavier` (`--test-frontmost-from`, `--test-secure-input-from`), sans Mac autorisé :
//! une valeur bien formée est lue avant la commande, une valeur mal formée fait quitter (code 2) sans rien écrire.
//! Qu'elles ne fassent que restreindre la frappe est prouvé au niveau 3 (`tests/mac/destination.rs`).

use std::process::{Command, Output, Stdio};

fn vox_clavier(args: &[&str]) -> Output {
    Command::new(env!("VOX_CLAVIER"))
        .args(args)
        .stdin(Stdio::null())
        .output()
        .expect("vox-clavier lancé")
}

// @rule ecriture.jamais-hors-de-la-destination
// @rule ecriture.refusee-en-saisie-securisee
#[test]
fn well_formed_test_readings_are_read_before_the_command() {
    for args in [
        &["--test-frontmost-from", "0:other", "secure-input"][..],
        &["--test-frontmost-from", "3:unreadable", "secure-input"],
        &["--test-secure-input-from", "1:active", "secure-input"],
        &[
            "--test-secure-input-from",
            "3:unreadable",
            "--test-frontmost-from",
            "3:other",
            "secure-input",
        ],
    ] {
        let output = vox_clavier(args);
        assert!(
            output.status.success(),
            "arguments {args:?} : {:?}",
            output.status
        );
        let text = String::from_utf8(output.stdout).expect("sortie UTF-8");
        assert!(
            text.ends_with("\"type\":\"secure-input\"}\n"),
            "{args:?} : {text:?}"
        );
    }
}

// @rule ecriture.jamais-hors-de-la-destination
// @rule ecriture.refusee-en-saisie-securisee
#[test]
fn an_illegible_test_reading_stops_vox_clavier_before_listening() {
    for args in [
        &["--test-frontmost-from"][..],
        &["--test-frontmost-from", "3"],
        &["--test-frontmost-from", "3:active"],
        &["--test-frontmost-from", "-1:other"],
        &["--test-frontmost-from", "x:other"],
        &["--test-frontmost-from", "1:other:2"],
        &["--test-secure-input-from", "2:other"],
        &["--test-secure-input-from", ":active"],
        &[
            "--test-secure-input-from",
            "1:active",
            "--test-secure-input-from",
            "2:active",
        ],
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
