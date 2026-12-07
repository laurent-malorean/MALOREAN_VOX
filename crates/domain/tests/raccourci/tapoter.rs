//! Exigence `raccourci.tapoter` : tapoter la touche seule du raccourci de dictée bascule la dictée.

use crate::common::{
    CMD_LEFT, CMD_RIGHT, EVERY_SIDED_MODIFIER, Keyboard, OPTION_LEFT, OPTION_RIGHT, SHIFT_LEFT,
    letter,
};
use domain::keyboard::KeyCharacter;
use domain::shortcut::{DEFAULT_SHORTCUT, DictationShortcut, Recognition, TAP_LIMIT_MS, Tap};

fn default_keyboard() -> Keyboard {
    Keyboard::new(DEFAULT_SHORTCUT)
}

// @spec raccourci.tapoter.rapide
// @rule tapotement.limite
#[test]
fn tap_of_right_command_in_100_ms_toggles() {
    let mut keyboard = default_keyboard();
    assert_eq!(
        keyboard.press_modifier(CMD_RIGHT, 1_000),
        Recognition::Nothing
    );
    assert_eq!(
        keyboard.release_modifier(CMD_RIGHT, 1_100),
        Recognition::Toggle
    );
    assert_eq!(keyboard.toggles(), 1);
}

#[test]
fn default_shortcut_is_right_command_tapped() {
    assert_eq!(DEFAULT_SHORTCUT, DictationShortcut::Tap(Tap(CMD_RIGHT)));
    assert_eq!(TAP_LIMIT_MS, 500);
}

// @spec raccourci.tapoter.trop-long
// @rule tapotement.limite
#[test]
fn holding_right_command_600_ms_does_nothing() {
    let mut keyboard = default_keyboard();
    keyboard.tap_modifier(CMD_RIGHT, 1_000, 600);
    assert_eq!(keyboard.toggles(), 0);
}

// @spec raccourci.tapoter.combinaison
// @rule tapotement.limite
#[test]
fn right_command_with_c_does_nothing() {
    let mut keyboard = default_keyboard();
    keyboard.press_modifier(CMD_RIGHT, 1_000);
    keyboard.press(letter('c'), 1_030);
    keyboard.release(letter('c'), 1_060);
    keyboard.release_modifier(CMD_RIGHT, 1_090);
    assert_eq!(keyboard.toggles(), 0);
}

// @spec raccourci.tapoter.autre-cote
#[test]
fn tap_of_left_command_does_nothing() {
    let mut keyboard = default_keyboard();
    keyboard.tap_modifier(CMD_LEFT, 1_000, 100);
    assert_eq!(keyboard.toggles(), 0);
}

// @spec raccourci.tapoter.limite-500
// @rule tapotement.limite
#[test]
fn tap_of_exactly_500_ms_toggles() {
    let mut keyboard = default_keyboard();
    keyboard.tap_modifier(CMD_RIGHT, 1_000, 500);
    assert_eq!(keyboard.toggles(), 1);
}

// @spec raccourci.tapoter.limite-501
// @rule tapotement.limite
#[test]
fn tap_of_501_ms_does_nothing() {
    let mut keyboard = default_keyboard();
    keyboard.tap_modifier(CMD_RIGHT, 1_000, 501);
    assert_eq!(keyboard.toggles(), 0);
}

// @spec raccourci.tapoter.autre-modificateur
// @rule tapotement.limite
#[test]
fn another_modifier_tapped_during_the_tap_does_nothing() {
    let mut keyboard = default_keyboard();
    keyboard.press_modifier(CMD_RIGHT, 1_000);
    keyboard.tap_modifier(OPTION_LEFT, 1_050, 50);
    keyboard.release_modifier(CMD_RIGHT, 1_200);
    assert_eq!(keyboard.toggles(), 0);
}

// @spec raccourci.tapoter.autre-touche-seule
#[test]
fn left_option_shortcut_toggles_on_its_own_tap_only() {
    let mut keyboard = Keyboard::new(DictationShortcut::Tap(Tap(OPTION_LEFT)));
    keyboard.tap_modifier(OPTION_LEFT, 1_000, 100);
    assert_eq!(keyboard.toggles(), 1);
    keyboard.tap_modifier(CMD_RIGHT, 2_000, 100);
    keyboard.tap_modifier(OPTION_RIGHT, 3_000, 100);
    assert_eq!(keyboard.toggles(), 1);
}

// @spec raccourci.tapoter.modificateur-deja-presse
#[test]
fn tap_while_left_shift_is_held_does_nothing() {
    let mut keyboard = default_keyboard();
    keyboard.press_modifier(SHIFT_LEFT, 900);
    keyboard.tap_modifier(CMD_RIGHT, 1_000, 100);
    assert_eq!(keyboard.toggles(), 0);
}

// @spec raccourci.tapoter.touche-relachee-pendant
// @rule tapotement.limite
#[test]
fn release_of_a_key_pressed_before_the_tap_does_not_interrupt_it() {
    let mut keyboard = default_keyboard();
    keyboard.press(letter('a'), 980);
    keyboard.press_modifier(CMD_RIGHT, 1_000);
    assert_eq!(keyboard.release(letter('a'), 1_030), Recognition::Nothing);
    assert_eq!(
        keyboard.release_modifier(CMD_RIGHT, 1_100),
        Recognition::Toggle
    );
    assert_eq!(keyboard.toggles(), 1);
}

// @spec raccourci.tapoter.touche-repetee-pendant
// @rule tapotement.limite
#[test]
fn repeat_of_a_held_letter_during_the_tap_does_nothing() {
    let mut keyboard = default_keyboard();
    keyboard.press(letter('a'), 400);
    keyboard.press_modifier(CMD_RIGHT, 1_000);
    keyboard.repeat(letter('a'), 1_050);
    keyboard.release_modifier(CMD_RIGHT, 1_100);
    assert_eq!(keyboard.toggles(), 0);
}

// @spec raccourci.tapoter.deux-tapotements
#[test]
fn two_taps_200_ms_apart_toggle_twice_in_order() {
    let mut keyboard = default_keyboard();
    keyboard.press_modifier(CMD_RIGHT, 1_000);
    assert_eq!(
        keyboard.release_modifier(CMD_RIGHT, 1_100),
        Recognition::Toggle
    );
    keyboard.press_modifier(CMD_RIGHT, 1_300);
    assert_eq!(
        keyboard.release_modifier(CMD_RIGHT, 1_400),
        Recognition::Toggle
    );
    assert_eq!(keyboard.toggles(), 2);
}

// @spec raccourci.tapoter.apres-combinaison
#[test]
fn tap_after_a_combination_toggles_once() {
    let mut keyboard = default_keyboard();
    keyboard.press_modifier(CMD_RIGHT, 1_000);
    keyboard.press(letter('c'), 1_030);
    keyboard.release(letter('c'), 1_060);
    keyboard.release_modifier(CMD_RIGHT, 1_090);
    assert_eq!(keyboard.toggles(), 0);
    keyboard.tap_modifier(CMD_RIGHT, 2_000, 100);
    assert_eq!(keyboard.toggles(), 1);
}

// @spec raccourci.tapoter.zero-ms
#[test]
fn press_and_release_at_the_same_time_toggles() {
    let mut keyboard = default_keyboard();
    keyboard.tap_modifier(CMD_RIGHT, 1_000, 0);
    assert_eq!(keyboard.toggles(), 1);
}

// @spec raccourci.tapoter.relachement-sans-pression
#[test]
fn release_without_seen_press_does_nothing_then_tap_toggles_once() {
    let mut keyboard = default_keyboard();
    keyboard.already_down(CMD_RIGHT);
    assert_eq!(
        keyboard.release_modifier(CMD_RIGHT, 1_000),
        Recognition::Nothing
    );
    keyboard.tap_modifier(CMD_RIGHT, 1_200, 100);
    assert_eq!(keyboard.toggles(), 1);
}

/// Le domaine ne connaît que l'heure des événements du clavier : l'heure de réception n'y entre jamais. Les deux
/// critères de réception le montrent en ne donnant au domaine que l'heure portée par chaque événement.
// @spec raccourci.tapoter.reception-tardive
#[test]
fn late_reception_does_not_lengthen_the_tap() {
    let mut keyboard = default_keyboard();
    // Pression à 1 000 ms et relâchement à 1 100 ms, tous deux reçus à 1 700 ms.
    keyboard.tap_modifier(CMD_RIGHT, 1_000, 100);
    assert_eq!(keyboard.toggles(), 1);
}

// @spec raccourci.tapoter.reception-groupee
#[test]
fn grouped_reception_does_not_shorten_a_long_press() {
    let mut keyboard = default_keyboard();
    // Pression à 1 000 ms et relâchement à 1 600 ms, reçus ensemble au même instant.
    keyboard.tap_modifier(CMD_RIGHT, 1_000, 600);
    assert_eq!(keyboard.toggles(), 0);
}

#[test]
fn reset_forgets_a_press_seen_before_the_keyboard_listening_stopped() {
    let mut keyboard = default_keyboard();
    keyboard.press_modifier(CMD_RIGHT, 1_000);
    keyboard.reset();
    assert_eq!(
        keyboard.release_modifier(CMD_RIGHT, 1_100),
        Recognition::Nothing
    );
    keyboard.tap_modifier(CMD_RIGHT, 1_300, 100);
    assert_eq!(keyboard.toggles(), 1);
}

#[test]
fn each_sided_modifier_as_shortcut_toggles_on_its_own_tap_only() {
    for (modifier, other_side) in EVERY_SIDED_MODIFIER {
        let mut keyboard = Keyboard::new(DictationShortcut::Tap(Tap(modifier)));
        keyboard.tap_modifier(modifier, 1_000, 100);
        keyboard.tap_modifier(other_side, 1_200, 100);
        assert_eq!(keyboard.toggles(), 1, "{modifier:?}");
    }
}

#[test]
fn a_key_character_ignores_case() {
    assert_eq!(KeyCharacter::new('D'), KeyCharacter::new('d'));
    assert_ne!(KeyCharacter::new('D'), KeyCharacter::new('e'));
    // « İ » n'a pas de minuscule d'un seul caractère : il reste lui-même.
    assert_eq!(KeyCharacter::new('İ'), KeyCharacter::new('İ'));
    assert_ne!(KeyCharacter::new('İ'), KeyCharacter::new('i'));
}
