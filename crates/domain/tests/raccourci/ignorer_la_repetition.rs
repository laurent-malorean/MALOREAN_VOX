//! Exigence `raccourci.ignorer-la-repetition` : une touche maintenue qui se répète ne bascule qu'une fois.

use crate::common::{CONTROL_LEFT, Keyboard, SHIFT_LEFT, f, letter};
use domain::keyboard::{FunctionKey, KeyCharacter, Modifier, Modifiers};
use domain::shortcut::{CombinationKey, DictationShortcut, Recognition};

// exception: clippy::expect_used — appui de test, même règle que les tests eux-mêmes (clippy.toml : allow-expect-in-tests)
#[expect(
    clippy::expect_used,
    reason = "appui de test : un numéro hors de F1 à F19 est une erreur du test"
)]
pub(crate) fn f5_shortcut() -> DictationShortcut {
    DictationShortcut::FunctionKey {
        key: FunctionKey::new(5).expect("F5"),
        modifiers: Modifiers::NONE,
    }
}

pub(crate) fn control_shift_d() -> DictationShortcut {
    DictationShortcut::Combination {
        key: CombinationKey::Character(KeyCharacter::new('d')),
        modifiers: Modifiers::NONE
            .with(Modifier::Control)
            .with(Modifier::Shift),
    }
}

// @spec raccourci.ignorer-la-repetition.maintien
// @rule raccourci.une-pression-une-bascule
#[test]
fn holding_f5_two_seconds_toggles_once() {
    let mut keyboard = Keyboard::new(f5_shortcut());
    keyboard.hold(f(5), 1_000, 2_000);
    assert_eq!(keyboard.toggles(), 1);
}

// @spec raccourci.ignorer-la-repetition.combinaison
// @rule raccourci.une-pression-une-bascule
#[test]
fn holding_control_shift_d_two_seconds_toggles_once() {
    let mut keyboard = Keyboard::new(control_shift_d());
    keyboard.press_modifier(CONTROL_LEFT, 900);
    keyboard.press_modifier(SHIFT_LEFT, 950);
    keyboard.hold(letter('d'), 1_000, 2_000);
    keyboard.release_modifier(SHIFT_LEFT, 3_050);
    keyboard.release_modifier(CONTROL_LEFT, 3_100);
    assert_eq!(keyboard.toggles(), 1);
}

// @spec raccourci.ignorer-la-repetition.nouvelle-pression
// @rule raccourci.une-pression-une-bascule
#[test]
fn a_new_press_of_f5_after_holding_it_toggles_again() {
    let mut keyboard = Keyboard::new(f5_shortcut());
    keyboard.hold(f(5), 1_000, 2_000);
    assert_eq!(keyboard.press(f(5), 3_200), Recognition::Toggle);
    assert_eq!(keyboard.toggles(), 2);
}

// @spec raccourci.ignorer-la-repetition.represser-la-touche
#[test]
fn pressing_d_again_with_control_and_shift_held_toggles_again() {
    let mut keyboard = Keyboard::new(control_shift_d());
    keyboard.press_modifier(CONTROL_LEFT, 900);
    keyboard.press_modifier(SHIFT_LEFT, 950);
    keyboard.press(letter('d'), 1_000);
    keyboard.release(letter('d'), 1_100);
    keyboard.press(letter('d'), 1_300);
    assert_eq!(keyboard.toggles(), 2);
}

// @spec raccourci.ignorer-la-repetition.modificateur-relache-puis-repris
// @rule raccourci.une-pression-une-bascule
#[test]
fn releasing_and_pressing_shift_again_while_d_repeats_does_not_toggle_again() {
    let mut keyboard = Keyboard::new(control_shift_d());
    keyboard.press_modifier(CONTROL_LEFT, 900);
    keyboard.press_modifier(SHIFT_LEFT, 950);
    keyboard.press(letter('d'), 1_000);
    keyboard.repeat(letter('d'), 1_500);
    keyboard.release_modifier(SHIFT_LEFT, 1_520);
    keyboard.repeat(letter('d'), 1_550);
    keyboard.press_modifier(SHIFT_LEFT, 1_580);
    keyboard.repeat(letter('d'), 1_600);
    keyboard.repeat(letter('d'), 1_650);
    assert_eq!(keyboard.toggles(), 1);
}

// @spec raccourci.ignorer-la-repetition.repetition-sans-pression
// @rule raccourci.une-pression-une-bascule
#[test]
fn repeats_and_release_of_f5_without_seen_press_do_nothing() {
    let mut keyboard = Keyboard::new(f5_shortcut());
    keyboard.repeat(f(5), 1_000);
    keyboard.repeat(f(5), 1_050);
    keyboard.release(f(5), 1_100);
    assert_eq!(keyboard.toggles(), 0);
}

// @spec raccourci.ignorer-la-repetition.a-la-pression
#[test]
fn f5_toggles_on_press_without_waiting_for_release() {
    let mut keyboard = Keyboard::new(f5_shortcut());
    assert_eq!(keyboard.press(f(5), 1_000), Recognition::Toggle);
    assert_eq!(keyboard.toggles(), 1);
}

#[test]
fn reset_of_a_function_key_detector_keeps_it_recognizing_presses() {
    let mut keyboard = Keyboard::new(f5_shortcut());
    keyboard.reset();
    assert_eq!(keyboard.press(f(5), 1_000), Recognition::Toggle);
}
