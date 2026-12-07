//! Exigence `raccourci.reconnaitre-exactement` : une combinaison ne bascule qu'avec exactement ses modificateurs.

use crate::common::{
    CMD_LEFT, CONTROL_LEFT, CONTROL_RIGHT, Keyboard, OPTION_LEFT, SHIFT_LEFT, SHIFT_RIGHT, f,
    letter, sided,
};
use crate::ignorer_la_repetition::{control_shift_d, f5_shortcut};
use domain::keyboard::{
    FunctionKey, Key, KeyAction, KeyCharacter, KeyTime, KeyboardEvent, Modifier, Modifiers,
    NamedKey, PressedModifiers, Side,
};
use domain::shortcut::{CombinationKey, DictationShortcut, Recognition, ShortcutDetector};
use proptest::prelude::*;

/// Presse `key` avec les modificateurs donnés (côté gauche), puis relâche tout.
fn press_with(keyboard: &mut Keyboard, modifiers: &[Modifier], key: Key, at_ms: u64) {
    let sided_modifiers: Vec<_> = modifiers.iter().map(|m| sided(*m, Side::Left)).collect();
    for (i, m) in sided_modifiers.iter().enumerate() {
        keyboard.press_modifier(*m, at_ms + i as u64);
    }
    keyboard.press(key, at_ms + 10);
    keyboard.release(key, at_ms + 20);
    for m in sided_modifiers.iter().rev() {
        keyboard.release_modifier(*m, at_ms + 30);
    }
}

// @spec raccourci.reconnaitre-exactement.modificateur-en-trop
#[test]
fn control_shift_command_d_does_nothing() {
    let mut keyboard = Keyboard::new(control_shift_d());
    press_with(
        &mut keyboard,
        &[Modifier::Control, Modifier::Shift, Modifier::Command],
        letter('d'),
        1_000,
    );
    assert_eq!(keyboard.toggles(), 0);
}

// @spec raccourci.reconnaitre-exactement.modificateur-en-moins
#[test]
fn control_d_does_nothing() {
    let mut keyboard = Keyboard::new(control_shift_d());
    press_with(&mut keyboard, &[Modifier::Control], letter('d'), 1_000);
    assert_eq!(keyboard.toggles(), 0);
}

// @spec raccourci.reconnaitre-exactement.tous-les-ensembles
#[test]
fn only_control_shift_among_the_sixteen_sets_toggles() {
    let mut toggled = Vec::new();
    for mask in 0_u8..16 {
        let set: Vec<Modifier> = Modifier::ALL
            .iter()
            .enumerate()
            .filter(|(i, _)| mask & (1 << i) != 0)
            .map(|(_, m)| *m)
            .collect();
        let mut keyboard = Keyboard::new(control_shift_d());
        press_with(&mut keyboard, &set, letter('d'), 1_000);
        if keyboard.toggles() > 0 {
            assert_eq!(keyboard.toggles(), 1);
            toggled.push(set);
        }
    }
    assert_eq!(toggled, vec![vec![Modifier::Control, Modifier::Shift]]);
}

// @spec raccourci.reconnaitre-exactement.cote-indifferent
#[test]
fn right_control_and_left_shift_with_d_toggles() {
    let mut keyboard = Keyboard::new(control_shift_d());
    keyboard.press_modifier(CONTROL_RIGHT, 900);
    keyboard.press_modifier(SHIFT_LEFT, 950);
    assert_eq!(keyboard.press(letter('d'), 1_000), Recognition::Toggle);
    let mut keyboard = Keyboard::new(control_shift_d());
    keyboard.press_modifier(CONTROL_LEFT, 900);
    keyboard.press_modifier(SHIFT_RIGHT, 950);
    assert_eq!(keyboard.press(letter('D'), 1_000), Recognition::Toggle);
}

// @spec raccourci.reconnaitre-exactement.autre-touche
#[test]
fn control_shift_e_does_nothing() {
    let mut keyboard = Keyboard::new(control_shift_d());
    press_with(
        &mut keyboard,
        &[Modifier::Control, Modifier::Shift],
        letter('e'),
        1_000,
    );
    assert_eq!(keyboard.toggles(), 0);
}

// @spec raccourci.reconnaitre-exactement.modificateur-tapote
#[test]
fn tapping_control_then_shift_does_nothing() {
    let mut keyboard = Keyboard::new(control_shift_d());
    keyboard.tap_modifier(CONTROL_LEFT, 1_000, 100);
    keyboard.tap_modifier(SHIFT_LEFT, 1_200, 100);
    assert_eq!(keyboard.toggles(), 0);
}

// @spec raccourci.reconnaitre-exactement.touche-de-fonction-seule
#[test]
fn shift_f5_then_f6_do_nothing_for_f5() {
    let mut keyboard = Keyboard::new(f5_shortcut());
    press_with(&mut keyboard, &[Modifier::Shift], f(5), 1_000);
    press_with(&mut keyboard, &[], f(6), 2_000);
    assert_eq!(keyboard.toggles(), 0);
    press_with(&mut keyboard, &[], f(5), 3_000);
    assert_eq!(keyboard.toggles(), 1);
}

// @spec raccourci.reconnaitre-exactement.touche-de-fonction-avec-modificateur
#[test]
fn only_shift_f5_toggles_for_shift_f5() {
    let shortcut = DictationShortcut::FunctionKey {
        key: FunctionKey::new(5).expect("F5"),
        modifiers: Modifiers::NONE.with(Modifier::Shift),
    };
    let mut keyboard = Keyboard::new(shortcut);
    press_with(&mut keyboard, &[], f(5), 1_000);
    press_with(
        &mut keyboard,
        &[Modifier::Shift, Modifier::Option],
        f(5),
        2_000,
    );
    assert_eq!(keyboard.toggles(), 0);
    press_with(&mut keyboard, &[Modifier::Shift], f(5), 3_000);
    assert_eq!(keyboard.toggles(), 1);
}

/// Partie « domaine » des critères du verrouillage des majuscules et de Fn : ni l'un ni l'autre n'est représentable
/// dans un événement du clavier du domaine ; un ⌃D est un ⌃D (l'adaptateur les écarte, voir ses tests).
// @spec raccourci.reconnaitre-exactement.verrouillage-majuscules
#[test]
fn control_d_toggles_for_control_d() {
    let shortcut = DictationShortcut::Combination {
        key: CombinationKey::Character(KeyCharacter::new('d')),
        modifiers: Modifiers::NONE.with(Modifier::Control),
    };
    let mut keyboard = Keyboard::new(shortcut);
    press_with(&mut keyboard, &[Modifier::Control], letter('d'), 1_000);
    assert_eq!(keyboard.toggles(), 1);
}

#[test]
fn a_named_key_combination_toggles_on_its_key_only() {
    let shortcut = DictationShortcut::Combination {
        key: CombinationKey::Named(NamedKey::Return),
        modifiers: Modifiers::NONE.with(Modifier::Control),
    };
    let mut keyboard = Keyboard::new(shortcut);
    press_with(
        &mut keyboard,
        &[Modifier::Control],
        Key::Named(NamedKey::Tab),
        1_000,
    );
    press_with(&mut keyboard, &[Modifier::Control], Key::Unknown, 1_500);
    press_with(&mut keyboard, &[Modifier::Control], letter('r'), 1_800);
    assert_eq!(keyboard.toggles(), 0);
    press_with(
        &mut keyboard,
        &[Modifier::Control],
        Key::Named(NamedKey::Return),
        2_000,
    );
    assert_eq!(keyboard.toggles(), 1);
}

#[test]
fn a_function_key_number_is_bounded() {
    assert_eq!(FunctionKey::new(0), None);
    assert_eq!(FunctionKey::new(1).map(FunctionKey::number), Some(1));
    assert_eq!(FunctionKey::new(19).map(FunctionKey::number), Some(19));
    assert_eq!(FunctionKey::new(20), None);
}

#[test]
fn a_modifier_set_contains_only_what_was_added() {
    let set = Modifiers::NONE.with(Modifier::Option);
    assert!(set.contains(Modifier::Option));
    assert!(!set.contains(Modifier::Command));
    assert_eq!(
        PressedModifiers::NONE
            .with(OPTION_LEFT)
            .with(CMD_LEFT)
            .unsided(),
        set.with(Modifier::Command)
    );
    assert!(set.with(Modifier::Option).contains(Modifier::Option));
}

#[test]
fn both_sides_of_a_modifier_count_once_in_a_combination() {
    let mut keyboard = Keyboard::new(control_shift_d());
    keyboard.press_modifier(CONTROL_LEFT, 900);
    keyboard.press_modifier(CONTROL_RIGHT, 920);
    keyboard.press_modifier(SHIFT_LEFT, 950);
    keyboard.press_modifier(SHIFT_LEFT, 960);
    assert_eq!(keyboard.press(letter('d'), 1_000), Recognition::Toggle);
}

fn any_key() -> impl Strategy<Value = Key> {
    prop_oneof![
        Just(letter('d')),
        Just(letter('e')),
        Just(f(5)),
        Just(Key::Named(NamedKey::Return)),
        Just(Key::Unknown),
        (0_usize..8).prop_map(|i| Key::Modifier(crate::common::EVERY_SIDED_MODIFIER[i].0)),
    ]
}

fn any_event() -> impl Strategy<Value = KeyboardEvent> {
    (any_key(), 0_u8..3, any::<u8>(), 0_u64..5_000).prop_map(|(key, action, mask, ms)| {
        let action = [KeyAction::Press, KeyAction::Release, KeyAction::Repeat][usize::from(action)];
        let mut modifiers = PressedModifiers::NONE;
        for (i, (m, _)) in crate::common::EVERY_SIDED_MODIFIER.iter().enumerate() {
            if mask & (1 << i) != 0 {
                modifiers = modifiers.with(*m);
            }
        }
        KeyboardEvent {
            key,
            action,
            modifiers,
            at: KeyTime::from_nanos(ms * 1_000_000),
        }
    })
}

fn any_shortcut() -> impl Strategy<Value = DictationShortcut> {
    prop_oneof![
        Just(control_shift_d()),
        Just(f5_shortcut()),
        Just(domain::shortcut::DEFAULT_SHORTCUT),
        Just(DictationShortcut::Tap(domain::shortcut::Tap(OPTION_LEFT))),
    ]
}

proptest! {
    // @rule raccourci.une-pression-une-bascule
    #[test]
    fn a_repeat_never_toggles(shortcut in any_shortcut(), events in prop::collection::vec(any_event(), 0..40)) {
        let mut detector = ShortcutDetector::new(shortcut);
        for event in &events {
            let recognition = detector.on_event(event);
            if event.action == KeyAction::Repeat {
                prop_assert_eq!(recognition, Recognition::Nothing);
            }
        }
    }

    // @rule raccourci.une-pression-une-bascule
    #[test]
    fn at_most_one_toggle_per_press(
        shortcut in any_shortcut(),
        events in prop::collection::vec(any_event(), 0..40),
    ) {
        let mut detector = ShortcutDetector::new(shortcut);
        let presses = events.iter().filter(|e| e.action == KeyAction::Press).count();
        let toggles = events.iter().filter(|e| detector.on_event(e) == Recognition::Toggle).count();
        prop_assert!(toggles <= presses);
    }
}
