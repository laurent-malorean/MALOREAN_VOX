//! Le raccourci de dictée dans le fichier des réglages (`to_stored`, `from_stored`) et la règle
//! `raccourci.pas-celui-de-macos` (`is_taken_by_macos`, `effective_dictation_shortcut`).

use crate::common::{
    CMD_RIGHT, CONTROL_RIGHT, OPTION_LEFT, SHIFT_LEFT, character, f, function, named, tap,
};
use domain::keyboard::{Key, Modifier, Modifiers, NamedKey};
use domain::shortcut::{
    DEFAULT_SHORTCUT, DictationShortcut, SystemShortcut, effective_dictation_shortcut,
    is_taken_by_macos,
};

const ALL_FOUR: [Modifier; 4] = [
    Modifier::Control,
    Modifier::Option,
    Modifier::Shift,
    Modifier::Command,
];

#[test]
fn each_form_is_written_as_the_contract_says() {
    assert_eq!(DEFAULT_SHORTCUT.to_stored(), "Cmd droite");
    assert_eq!(tap(OPTION_LEFT).to_stored(), "Option gauche");
    assert_eq!(tap(CONTROL_RIGHT).to_stored(), "Ctrl droite");
    assert_eq!(tap(SHIFT_LEFT).to_stored(), "Shift gauche");
    assert_eq!(function(5, &[]).to_stored(), "F5");
    assert_eq!(
        function(5, &[Modifier::Shift, Modifier::Option]).to_stored(),
        "Option+Shift+F5"
    );
    assert_eq!(
        function(5, &ALL_FOUR).to_stored(),
        "Ctrl+Option+Shift+Cmd+F5"
    );
    assert_eq!(
        character('d', &[Modifier::Shift, Modifier::Control]).to_stored(),
        "Ctrl+Shift+D"
    );
    assert_eq!(character(',', &[Modifier::Command]).to_stored(), "Cmd+,");
    assert_eq!(
        named(NamedKey::Return, &[Modifier::Control]).to_stored(),
        "Ctrl+Return"
    );
    assert_eq!(
        named(NamedKey::Delete, &[Modifier::Control]).to_stored(),
        "Ctrl+Delete"
    );
    assert_eq!(
        named(NamedKey::Space, &[Modifier::Command]).to_stored(),
        "Cmd+Space"
    );
    for (key, name) in [
        (NamedKey::Tab, "Tab"),
        (NamedKey::Escape, "Escape"),
        (NamedKey::LeftArrow, "Left"),
        (NamedKey::RightArrow, "Right"),
        (NamedKey::UpArrow, "Up"),
        (NamedKey::DownArrow, "Down"),
    ] {
        assert_eq!(
            named(key, &[Modifier::Command]).to_stored(),
            format!("Cmd+{name}")
        );
    }
}

#[test]
fn each_written_form_is_read_back() {
    assert_eq!(
        DictationShortcut::from_stored("Cmd droite"),
        Some(DEFAULT_SHORTCUT)
    );
    assert_eq!(
        DictationShortcut::from_stored("Option gauche"),
        Some(tap(OPTION_LEFT))
    );
    assert_eq!(DictationShortcut::from_stored("F5"), Some(function(5, &[])));
    assert_eq!(
        DictationShortcut::from_stored("Ctrl+Shift+D"),
        Some(character('d', &[Modifier::Control, Modifier::Shift]))
    );
    assert_eq!(
        DictationShortcut::from_stored("Cmd+,"),
        Some(character(',', &[Modifier::Command]))
    );
    assert_eq!(
        DictationShortcut::from_stored("Ctrl+Delete"),
        Some(named(NamedKey::Delete, &[Modifier::Control]))
    );
    assert_eq!(
        DictationShortcut::from_stored("Cmd+Space"),
        Some(named(NamedKey::Space, &[Modifier::Command]))
    );
    assert_eq!(
        DictationShortcut::from_stored("Ctrl+Option+Shift+Cmd+F5"),
        Some(function(5, &ALL_FOUR))
    );
}

#[test]
fn modifiers_are_read_in_any_order() {
    assert_eq!(
        DictationShortcut::from_stored("Cmd+Shift+Option+Ctrl+F5"),
        Some(function(5, &ALL_FOUR))
    );
    assert_eq!(
        DictationShortcut::from_stored("Shift+Ctrl+d"),
        Some(character('d', &[Modifier::Control, Modifier::Shift]))
    );
}

#[test]
fn the_plus_key_is_read_after_its_modifiers() {
    let command_plus = character('+', &[Modifier::Command]);

    assert_eq!(command_plus.to_stored(), "Cmd++");
    assert_eq!(DictationShortcut::from_stored("Cmd++"), Some(command_plus));
}

#[test]
fn a_malformed_or_refused_text_is_not_a_shortcut() {
    for text in [
        "",
        "Shift+A",
        "A",
        "F13",
        "Cmd+F19",
        "Return",
        "Delete",
        ",",
        "+",
        "Cmd+",
        "Cmd+Cmd+D",
        "Ctrl+Shift+Ctrl+D",
        "Hyper+D",
        "cmd+D",
        "Cmd+Dd",
        "Cmd+F0",
        "Cmd+F20",
        "Cmd droite+D",
        "Cmd milieu",
        "Fn droite",
        "Cmd  droite",
        "Cmd droite ",
        "Ctrl+Cmd droite",
    ] {
        assert_eq!(DictationShortcut::from_stored(text), None, "{text:?}");
    }
}

fn spotlight(enabled: bool) -> SystemShortcut {
    SystemShortcut {
        key: Key::Named(NamedKey::Space),
        modifiers: Modifiers::NONE.with(Modifier::Command),
        enabled,
    }
}

// @rule raccourci.pas-celui-de-macos
#[test]
fn a_shortcut_active_in_macos_is_taken() {
    let command_space = named(NamedKey::Space, &[Modifier::Command]);

    assert!(is_taken_by_macos(&command_space, &[spotlight(true)]));
}

// @rule raccourci.pas-celui-de-macos
#[test]
fn a_shortcut_disabled_in_macos_or_absent_from_its_catalog_is_not_taken() {
    let command_space = named(NamedKey::Space, &[Modifier::Command]);

    assert!(!is_taken_by_macos(&command_space, &[spotlight(false)]));
    assert!(!is_taken_by_macos(&command_space, &[]));
    assert!(!is_taken_by_macos(
        &character('d', &[Modifier::Control, Modifier::Shift]),
        &[spotlight(true)]
    ));
}

// @rule raccourci.pas-celui-de-macos
#[test]
fn other_modifiers_or_another_key_are_not_taken() {
    let shift_command_space = named(NamedKey::Space, &[Modifier::Shift, Modifier::Command]);
    let command_f5 = function(5, &[Modifier::Command]);
    let f5_in_macos = SystemShortcut {
        key: f(5),
        modifiers: Modifiers::NONE,
        enabled: true,
    };

    assert!(!is_taken_by_macos(&shift_command_space, &[spotlight(true)]));
    assert!(!is_taken_by_macos(&command_f5, &[f5_in_macos]));
    assert!(is_taken_by_macos(
        &function(5, &[]),
        &[spotlight(true), f5_in_macos]
    ));
}

#[test]
fn a_character_taken_by_macos_is_compared_whatever_its_case() {
    let control_d_in_macos = SystemShortcut {
        key: crate::common::letter('D'),
        modifiers: Modifiers::NONE.with(Modifier::Control),
        enabled: true,
    };

    assert!(is_taken_by_macos(
        &character('d', &[Modifier::Control]),
        &[control_d_in_macos]
    ));
}

// @rule raccourci.pas-celui-de-macos
#[test]
fn the_effective_shortcut_is_the_choice_unless_macos_takes_it() {
    let command_space = named(NamedKey::Space, &[Modifier::Command]);
    let f5 = function(5, &[]);

    assert_eq!(effective_dictation_shortcut(None, &[]), DEFAULT_SHORTCUT);
    assert_eq!(
        effective_dictation_shortcut(Some(&f5), &[spotlight(true)]),
        f5
    );
    assert_eq!(
        effective_dictation_shortcut(Some(&command_space), &[spotlight(true)]),
        DEFAULT_SHORTCUT
    );
    assert_eq!(
        effective_dictation_shortcut(Some(&command_space), &[spotlight(false)]),
        command_space
    );
}

#[test]
fn a_tap_is_never_taken_by_macos() {
    let right_command_in_macos = SystemShortcut {
        key: Key::Modifier(CMD_RIGHT),
        modifiers: Modifiers::NONE,
        enabled: true,
    };

    assert!(!is_taken_by_macos(
        &DEFAULT_SHORTCUT,
        &[right_command_in_macos]
    ));
}

#[test]
fn a_character_whose_capital_is_another_key_is_written_as_it_is() {
    // « ı » (i sans point) a pour capitale « I », qui se relit « i » : une autre touche.
    let command_dotless_i = character('ı', &[Modifier::Command]);

    assert_eq!(command_dotless_i.to_stored(), "Cmd+ı");
    assert_eq!(
        DictationShortcut::from_stored("Cmd+ı"),
        Some(command_dotless_i)
    );
}
