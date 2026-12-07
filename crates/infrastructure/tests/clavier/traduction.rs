//! Traduction d'un message de `vox-clavier` en événement du clavier du domaine.

use domain::keyboard::Modifiers;
use domain::keyboard::{
    FunctionKey, Key, KeyAction, KeyCharacter, KeyTime, KeyboardEvent, Modifier, NamedKey,
    PressedModifiers, Side, SidedModifier,
};
use domain::shortcut::{
    CombinationKey, DEFAULT_SHORTCUT, DictationShortcut, Recognition, ShortcutDetector,
};
use infrastructure::keyboard::contract::KeyMessage;
use infrastructure::keyboard::translate::{event_of, key_of};

fn message(line: &str) -> KeyMessage {
    serde_json::from_str(line).expect("message valide")
}

fn event(line: &str) -> KeyboardEvent {
    event_of(&message(line)).expect("événement")
}

fn key_line(action: &str, code: u8, character: &str, flags: &str, time_ms: u64) -> String {
    format!(
        r#"{{"type":"key","action":"{action}","code":{code},"character":{character},"flags":[{flags}],"time_ns":{}}}"#,
        time_ms * 1_000_000
    )
}

fn toggles(shortcut: DictationShortcut, lines: &[String]) -> usize {
    let mut detector = ShortcutDetector::new(shortcut);
    lines
        .iter()
        .filter(|l| detector.on_event(&event(l)) == Recognition::Toggle)
        .count()
}

const CMD_RIGHT: SidedModifier = SidedModifier {
    modifier: Modifier::Command,
    side: Side::Right,
};

#[test]
fn a_message_becomes_a_keyboard_event() {
    assert_eq!(
        event(&key_line("down", 54, "null", r#""cmd-right""#, 1_000)),
        KeyboardEvent {
            key: Key::Modifier(CMD_RIGHT),
            action: KeyAction::Press,
            modifiers: PressedModifiers::NONE.with(CMD_RIGHT),
            at: KeyTime::from_nanos(1_000_000_000),
        }
    );
    assert_eq!(
        event(&key_line("up", 2, r#""d""#, "", 0)).action,
        KeyAction::Release
    );
    assert_eq!(
        event(&key_line("repeat", 2, r#""d""#, "", 0)).action,
        KeyAction::Repeat
    );
    assert_eq!(event_of(&message(r#"{"type":"ready"}"#)), None);
}

// @spec raccourci.tapoter.verrouillage-majuscules
#[test]
fn caps_lock_flag_is_not_a_modifier_of_a_tap() {
    let with_caps = [
        key_line("down", 54, "null", r#""cmd-right","caps-lock""#, 1_000),
        key_line("up", 54, "null", r#""caps-lock""#, 1_100),
    ];
    let without = [
        key_line("down", 54, "null", r#""cmd-right""#, 1_000),
        key_line("up", 54, "null", "", 1_100),
    ];
    assert_eq!(event(&with_caps[0]), event(&without[0]));
    assert_eq!(toggles(DEFAULT_SHORTCUT, &with_caps), 1);
}

// @spec raccourci.reconnaitre-exactement.verrouillage-majuscules
#[test]
fn caps_lock_flag_is_not_shift_in_a_combination() {
    let control_d = DictationShortcut::Combination {
        key: CombinationKey::Character(KeyCharacter::new('d')),
        modifiers: Modifiers::NONE.with(Modifier::Control),
    };
    let lines = [key_line(
        "down",
        2,
        r#""d""#,
        r#""control-left","caps-lock""#,
        1_000,
    )];
    assert_eq!(toggles(control_d, &lines), 1);
}

// @spec raccourci.reconnaitre-exactement.touche-de-fonction-avec-fn
#[test]
fn fn_flag_is_not_a_modifier_of_a_function_key() {
    let f5 = DictationShortcut::FunctionKey {
        key: FunctionKey::new(5).expect("F5"),
        modifiers: Modifiers::NONE,
    };
    let lines = [key_line("down", 96, "null", r#""fn""#, 1_000)];
    assert_eq!(toggles(f5, &lines), 1);
}

#[test]
fn every_flag_names_its_sided_modifier() {
    let flags = [
        ("cmd-left", Modifier::Command, Side::Left),
        ("cmd-right", Modifier::Command, Side::Right),
        ("option-left", Modifier::Option, Side::Left),
        ("option-right", Modifier::Option, Side::Right),
        ("control-left", Modifier::Control, Side::Left),
        ("control-right", Modifier::Control, Side::Right),
        ("shift-left", Modifier::Shift, Side::Left),
        ("shift-right", Modifier::Shift, Side::Right),
    ];
    for (flag, modifier, side) in flags {
        let got = event(&key_line("down", 2, r#""d""#, &format!(r#""{flag}""#), 0)).modifiers;
        assert_eq!(
            got,
            PressedModifiers::NONE.with(SidedModifier { modifier, side }),
            "{flag}"
        );
    }
}

#[test]
fn modifier_codes_give_their_sided_modifier() {
    let codes = [
        (55, Modifier::Command, Side::Left),
        (54, Modifier::Command, Side::Right),
        (58, Modifier::Option, Side::Left),
        (61, Modifier::Option, Side::Right),
        (59, Modifier::Control, Side::Left),
        (62, Modifier::Control, Side::Right),
        (56, Modifier::Shift, Side::Left),
        (60, Modifier::Shift, Side::Right),
    ];
    for (code, modifier, side) in codes {
        assert_eq!(
            key_of(code, None),
            Key::Modifier(SidedModifier { modifier, side }),
            "code {code}"
        );
    }
}

#[test]
fn function_key_codes_give_f1_to_f19() {
    let codes = [
        122, 120, 99, 118, 96, 97, 98, 100, 101, 109, 103, 111, 105, 107, 113, 106, 64, 79, 80,
    ];
    for (i, code) in codes.into_iter().enumerate() {
        let number = u8::try_from(i + 1).expect("1 à 19");
        assert_eq!(
            key_of(code, None),
            Key::Function(FunctionKey::new(number).expect("F")),
            "code {code}"
        );
    }
}

#[test]
fn named_key_codes_win_over_their_character() {
    let codes = [
        (36, NamedKey::Return),
        (76, NamedKey::Return),
        (48, NamedKey::Tab),
        (49, NamedKey::Space),
        (53, NamedKey::Escape),
        (51, NamedKey::Delete),
        (117, NamedKey::Delete),
        (123, NamedKey::LeftArrow),
        (124, NamedKey::RightArrow),
        (125, NamedKey::DownArrow),
        (126, NamedKey::UpArrow),
    ];
    for (code, named) in codes {
        assert_eq!(key_of(code, Some('\r')), Key::Named(named), "code {code}");
    }
}

#[test]
fn other_codes_give_their_character_or_nothing() {
    assert_eq!(key_of(2, Some('D')), Key::Character(KeyCharacter::new('d')));
    assert_eq!(
        key_of(43, Some(',')),
        Key::Character(KeyCharacter::new(','))
    );
    assert_eq!(key_of(57, None), Key::Unknown);
    assert_eq!(key_of(10, Some('\u{F700}')), Key::Unknown);
    assert_eq!(key_of(10, Some('\u{1b}')), Key::Unknown);
}

/// Une touche dont le caractère est inutilisable (plusieurs caractères, code hors du contrat) reste une autre touche :
/// pressée pendant un tapotement, elle l'annule.
// @rule tapotement.limite
#[test]
fn a_key_with_an_unusable_character_still_cancels_a_tap() {
    for other in [
        key_line("down", 2, r#""ab""#, r#""cmd-right""#, 1_030),
        key_line("down", 200, "null", r#""cmd-right""#, 1_030),
    ] {
        assert_eq!(event(&other).key, Key::Unknown, "{other}");
        let lines = [
            key_line("down", 54, "null", r#""cmd-right""#, 1_000),
            other.clone(),
            key_line("up", 54, "null", "", 1_100),
        ];
        assert_eq!(toggles(DEFAULT_SHORTCUT, &lines), 0, "{other}");
    }
}
