//! `SwiftSystemShortcutCatalog`, catalogue des raccourcis de macOS (plan technique du changement `reglages`, étape 9,
//! contrat de `vox-clavier system-shortcuts`) : réponse lue avec de faux programmes `/bin/sh`, et `CatalogUnavailable`
//! pour un programme absent, une réponse illisible, un échec de lecture dit par le programme ou un programme muet ;
//! le vrai programme, qui lit le catalogue sans autorisation.

use application::ports::{CatalogUnavailable, SystemShortcutCatalog};
use domain::keyboard::{FunctionKey, Key, KeyCharacter, Modifier, Modifiers, NamedKey};
use domain::shortcut::SystemShortcut;
use infrastructure::keyboard::contract::{
    ShortcutFlag, SystemShortcutFields, SystemShortcutsMessage,
};
use infrastructure::keyboard::swift_system_shortcuts::SwiftSystemShortcutCatalog;
use infrastructure::keyboard::translate::parse_system_shortcuts;
use std::time::Duration;

/// Catalogue par `sh -c script` : `$0` vaut `system-shortcuts`.
fn shell(script: &str) -> SwiftSystemShortcutCatalog {
    SwiftSystemShortcutCatalog::with_program("/bin/sh", ["-c", script])
        .with_timeout(Duration::from_millis(500))
}

const fn modifiers(list: &[Modifier]) -> Modifiers {
    let mut set = Modifiers::NONE;
    let mut i = 0;
    while i < list.len() {
        set = set.with(list[i]);
        i += 1;
    }
    set
}

#[test]
fn the_shortcuts_of_macos_are_read_from_the_reply() {
    let catalog = shell(concat!(
        r#"[ "$0" = system-shortcuts ] || exit 3; "#,
        r#"echo '{"type":"system-shortcuts","shortcuts":["#,
        r#"{"code":49,"character":" ","flags":["cmd"],"enabled":true},"#,
        r#"{"code":96,"character":null,"flags":["control","option","shift","cmd"],"enabled":false},"#,
        r#"{"code":0,"character":"q","flags":["control","cmd"],"enabled":true}]}'"#,
    ));
    assert_eq!(
        catalog.read(),
        Ok(vec![
            SystemShortcut {
                key: Key::Named(NamedKey::Space),
                modifiers: modifiers(&[Modifier::Command]),
                enabled: true,
            },
            SystemShortcut {
                key: Key::Function(FunctionKey::new(5).expect("F5")),
                modifiers: modifiers(&[
                    Modifier::Control,
                    Modifier::Option,
                    Modifier::Shift,
                    Modifier::Command
                ]),
                enabled: false,
            },
            SystemShortcut {
                key: Key::Character(KeyCharacter::new('q')),
                modifiers: modifiers(&[Modifier::Control, Modifier::Command]),
                enabled: true,
            },
        ])
    );
}

#[test]
fn a_shortcut_without_a_key_is_left_out() {
    let catalog = shell(concat!(
        r#"echo '{"type":"system-shortcuts","shortcuts":["#,
        r#"{"code":65535,"character":null,"flags":["cmd"],"enabled":true},"#,
        r#"{"code":122,"character":null,"flags":[],"enabled":true}]}'"#,
    ));
    assert_eq!(
        catalog.read(),
        Ok(vec![SystemShortcut {
            key: Key::Function(FunctionKey::new(1).expect("F1")),
            modifiers: Modifiers::NONE,
            enabled: true,
        }])
    );
}

#[test]
fn the_reply_contract_goes_there_and_back_with_accents_and_emoji() {
    let reply = SystemShortcutsMessage::SystemShortcuts {
        shortcuts: Some(vec![
            SystemShortcutFields {
                code: 7,
                character: Some("é".to_owned()),
                flags: vec![ShortcutFlag::Option],
                enabled: true,
            },
            SystemShortcutFields {
                code: 8,
                character: Some("😀".to_owned()),
                flags: vec![ShortcutFlag::Control, ShortcutFlag::Shift],
                enabled: false,
            },
        ]),
        error: None,
    };
    let line = serde_json::to_string(&reply).expect("réponse écrite");
    assert_eq!(
        serde_json::from_str::<SystemShortcutsMessage>(&line).expect("réponse relue"),
        reply
    );
    assert_eq!(
        parse_system_shortcuts(line.as_bytes()),
        Ok(vec![
            SystemShortcut {
                key: Key::Character(KeyCharacter::new('é')),
                modifiers: modifiers(&[Modifier::Option]),
                enabled: true,
            },
            SystemShortcut {
                key: Key::Character(KeyCharacter::new('😀')),
                modifiers: modifiers(&[Modifier::Control, Modifier::Shift]),
                enabled: false,
            }
        ]),
        "accents et émoji lus tels quels"
    );
}

#[test]
fn no_shortcut_is_an_empty_list() {
    assert_eq!(
        shell(r#"echo '{"type":"system-shortcuts","shortcuts":[]}'"#).read(),
        Ok(vec![])
    );
}

#[test]
fn a_reading_failure_said_by_the_program_is_unavailable() {
    assert_eq!(
        shell(r#"echo '{"type":"system-shortcuts","error":true}'"#).read(),
        Err(CatalogUnavailable)
    );
}

#[test]
fn a_missing_program_is_unavailable() {
    let catalog =
        SwiftSystemShortcutCatalog::with_program("/nonexistent/vox-clavier", Vec::<String>::new());
    assert_eq!(catalog.read(), Err(CatalogUnavailable));
}

#[test]
fn an_illegible_reply_is_unavailable() {
    for reply in [
        "pas du JSON",
        r#"{"type":"system-shortcuts"}"#,
        r#"{"type":"key","shortcuts":[]}"#,
        r#"{"type":"system-shortcuts","shortcuts":[{"code":49,"flags":["cmd"]}]}"#,
        r#"{"type":"system-shortcuts","shortcuts":[{"code":49,"character":" ","flags":["cmd-left"],"enabled":true}]}"#,
        r#"{"type":"system-shortcuts","shortcuts":"⌘ Espace"}"#,
    ] {
        let catalog = shell(&format!("echo '{reply}'"));
        assert_eq!(catalog.read(), Err(CatalogUnavailable), "réponse : {reply}");
    }
}

#[test]
fn a_program_that_never_answers_is_unavailable_and_stopped() {
    // Le programme muet est arrêté à l'échéance : `read` rend la main malgré `sleep 30`.
    assert_eq!(shell("exec sleep 30").read(), Err(CatalogUnavailable));
}

/// Le vrai `vox-clavier system-shortcuts` lit le catalogue sans autorisation. Son contenu dépend du Mac : il compte
/// toujours des raccourcis, actifs ou non (Spotlight, captures d'écran, Mission Control…).
#[test]
fn the_real_vox_clavier_reads_the_shortcuts_of_macos() {
    let shortcuts = SwiftSystemShortcutCatalog::vox_clavier()
        .read()
        .expect("catalogue lu");
    assert!(!shortcuts.is_empty(), "des raccourcis de macOS");
    assert!(
        shortcuts.iter().any(|s| s.modifiers != Modifiers::NONE),
        "des raccourcis avec modificateurs : {shortcuts:?}"
    );
}
