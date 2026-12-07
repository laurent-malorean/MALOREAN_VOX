//! Exigence `raccourci.choisir` : le geste fait dans le contrôle « Raccourci » devient le raccourci de dictée. Le
//! domaine décide de la forme du geste (`ShortcutCapture`, `DictationShortcut::from_gesture`) ; l'affichage
//! (« ⌃⇧D ») revient à l'interface.

use crate::common::{
    CMD_LEFT, CMD_RIGHT, CONTROL_LEFT, Capture, OPTION_LEFT, OPTION_RIGHT, SHIFT_LEFT, character,
    f, function, letter, named, tap,
};
use domain::keyboard::{Key, KeyCharacter, Modifier, Modifiers, NamedKey};
use domain::shortcut::{CaptureStep, DictationShortcut};

/// Attente commencée à 1 000 ms ; les gestes suivent.
fn waiting() -> Capture {
    Capture::since(1_000)
}

// @spec raccourci.choisir.combinaison
#[test]
fn control_shift_d_becomes_the_shortcut() {
    let mut capture = waiting();
    capture.chord(&[CONTROL_LEFT, SHIFT_LEFT], letter('d'), 2_000);

    assert_eq!(
        capture.only_gesture(),
        Ok(character('d', &[Modifier::Control, Modifier::Shift]))
    );
}

// @spec raccourci.choisir.touche-de-fonction
#[test]
fn f5_becomes_the_shortcut() {
    let mut capture = waiting();
    capture.chord(&[], f(5), 2_000);

    assert_eq!(capture.only_gesture(), Ok(function(5, &[])));
}

// @spec raccourci.choisir.touche-de-fonction-avec-maj
#[test]
fn shift_f5_becomes_the_shortcut() {
    let mut capture = waiting();
    capture.chord(&[SHIFT_LEFT], f(5), 2_000);

    assert_eq!(capture.only_gesture(), Ok(function(5, &[Modifier::Shift])));
}

// @spec raccourci.choisir.touche-de-fonction-avec-option
#[test]
fn option_f5_becomes_the_shortcut() {
    let mut capture = waiting();
    capture.chord(&[OPTION_LEFT], f(5), 2_000);

    assert_eq!(capture.only_gesture(), Ok(function(5, &[Modifier::Option])));
}

// @spec raccourci.choisir.touche-seule
#[test]
fn a_tap_of_left_option_becomes_the_shortcut() {
    let mut capture = waiting();
    capture.tap_modifier(OPTION_LEFT, 2_000, 100);

    assert_eq!(capture.only_gesture(), Ok(tap(OPTION_LEFT)));
}

// @spec raccourci.choisir.touche-speciale-avec-ctrl
#[test]
fn control_return_becomes_the_shortcut() {
    let mut capture = waiting();
    capture.chord(&[CONTROL_LEFT], Key::Named(NamedKey::Return), 2_000);

    assert_eq!(
        capture.only_gesture(),
        Ok(named(NamedKey::Return, &[Modifier::Control]))
    );
}

// @spec raccourci.choisir.touche-de-fonction-avec-maj-et-option
#[test]
fn shift_option_f5_becomes_the_shortcut() {
    let mut capture = waiting();
    capture.chord(&[SHIFT_LEFT, OPTION_LEFT], f(5), 2_000);

    assert_eq!(
        capture.only_gesture(),
        Ok(function(5, &[Modifier::Option, Modifier::Shift]))
    );
}

// @spec raccourci.choisir.touche-de-fonction-avec-cmd
#[test]
fn command_f5_becomes_the_shortcut() {
    let mut capture = waiting();
    capture.chord(&[CMD_LEFT], f(5), 2_000);

    assert_eq!(
        capture.only_gesture(),
        Ok(function(5, &[Modifier::Command]))
    );
}

// @spec raccourci.choisir.ponctuation-avec-cmd
#[test]
fn command_comma_becomes_the_shortcut() {
    let mut capture = waiting();
    capture.chord(&[CMD_LEFT], letter(','), 2_000);

    assert_eq!(
        capture.only_gesture(),
        Ok(character(',', &[Modifier::Command]))
    );
}

// @spec raccourci.choisir.autre-touche-avec-ctrl
#[test]
fn control_delete_becomes_the_shortcut() {
    let mut capture = waiting();
    capture.chord(&[CONTROL_LEFT], Key::Named(NamedKey::Delete), 2_000);

    assert_eq!(
        capture.only_gesture(),
        Ok(named(NamedKey::Delete, &[Modifier::Control]))
    );
}

// @spec raccourci.choisir.modificateurs-puis-touche
#[test]
fn modifiers_pressed_first_are_not_a_gesture_of_their_own() {
    let mut capture = waiting();
    assert_eq!(
        capture.press_modifier(CONTROL_LEFT, 2_000),
        CaptureStep::Pending
    );
    assert_eq!(
        capture.press_modifier(SHIFT_LEFT, 2_080),
        CaptureStep::Pending
    );
    capture.press(letter('d'), 2_160);
    assert_eq!(capture.release(letter('d'), 2_200), CaptureStep::Pending);
    assert_eq!(
        capture.release_modifier(SHIFT_LEFT, 2_220),
        CaptureStep::Pending
    );
    assert_eq!(
        capture.release_modifier(CONTROL_LEFT, 2_240),
        CaptureStep::Pending
    );

    assert_eq!(
        capture.gestures(),
        [Ok(character('d', &[Modifier::Control, Modifier::Shift]))]
    );
}

// @spec raccourci.choisir.modificateur-maintenu
#[test]
fn a_modifier_held_800_ms_alone_is_no_gesture_and_the_wait_goes_on() {
    let mut capture = waiting();
    capture.tap_modifier(OPTION_LEFT, 2_000, 800);

    assert_eq!(capture.gestures(), []);
    capture.chord(&[], f(5), 4_000);
    assert_eq!(capture.gestures(), [Ok(function(5, &[]))]);
}

// @spec raccourci.choisir.deux-modificateurs-maintenus
#[test]
fn two_modifiers_held_800_ms_together_are_no_gesture_and_the_wait_goes_on() {
    let mut capture = waiting();
    capture.press_modifier(CMD_LEFT, 2_000);
    capture.press_modifier(SHIFT_LEFT, 2_000);
    assert_eq!(
        capture.release_modifier(CMD_LEFT, 2_800),
        CaptureStep::Pending
    );
    assert_eq!(
        capture.release_modifier(SHIFT_LEFT, 2_800),
        CaptureStep::Pending
    );

    assert_eq!(capture.gestures(), []);
    capture.chord(&[], f(5), 4_000);
    assert_eq!(capture.gestures(), [Ok(function(5, &[]))]);
}

// @spec raccourci.choisir.ordre-des-modificateurs
#[test]
fn the_order_in_which_the_modifiers_are_pressed_does_not_matter() {
    let mut command_first = waiting();
    command_first.chord(
        &[CMD_LEFT, SHIFT_LEFT, OPTION_LEFT, CONTROL_LEFT],
        f(5),
        2_000,
    );
    let mut control_first = waiting();
    control_first.chord(
        &[CONTROL_LEFT, OPTION_LEFT, SHIFT_LEFT, CMD_LEFT],
        f(5),
        2_000,
    );

    let all_four = function(
        5,
        &[
            Modifier::Control,
            Modifier::Option,
            Modifier::Shift,
            Modifier::Command,
        ],
    );
    assert_eq!(command_first.only_gesture(), Ok(all_four));
    assert_eq!(control_first.only_gesture(), Ok(all_four));
    assert_eq!(all_four.to_stored(), "Ctrl+Option+Shift+Cmd+F5");
}

// @spec raccourci.choisir.cmd-w-pendant-l-attente
#[test]
fn command_w_is_a_gesture_like_any_combination() {
    let mut capture = waiting();
    capture.chord(&[CMD_LEFT], letter('w'), 2_000);

    assert_eq!(
        capture.only_gesture(),
        Ok(character('w', &[Modifier::Command]))
    );
}

// @spec raccourci.choisir.verrouillage-des-majuscules
#[test]
fn caps_lock_gives_the_same_shortcut() {
    // Verrouillage des majuscules actif : la touche D donne « D » ; il n'est jamais un modificateur.
    let mut with_caps_lock = waiting();
    with_caps_lock.chord(&[CONTROL_LEFT], letter('D'), 2_000);
    let mut without = waiting();
    without.chord(&[CONTROL_LEFT], letter('d'), 2_000);

    let control_d = DictationShortcut::Combination {
        key: domain::shortcut::CombinationKey::Character(KeyCharacter::new('d')),
        modifiers: Modifiers::NONE.with(Modifier::Control),
    };
    assert_eq!(with_caps_lock.only_gesture(), Ok(control_d));
    assert_eq!(without.only_gesture(), Ok(control_d));
}

#[test]
fn a_tap_of_right_command_is_the_right_command_shortcut_not_the_left_one() {
    let mut capture = waiting();
    capture.tap_modifier(CMD_RIGHT, 2_000, 100);

    assert_eq!(capture.only_gesture(), Ok(tap(CMD_RIGHT)));
}

#[test]
fn a_tap_of_exactly_500_ms_is_a_gesture_and_501_ms_is_not() {
    let mut at_limit = waiting();
    at_limit.tap_modifier(OPTION_LEFT, 2_000, 500);
    let mut beyond = waiting();
    beyond.tap_modifier(OPTION_LEFT, 2_000, 501);

    assert_eq!(at_limit.only_gesture(), Ok(tap(OPTION_LEFT)));
    assert_eq!(beyond.gestures(), []);
}

#[test]
fn the_press_that_began_the_wait_and_earlier_events_are_not_gestures() {
    // Espace pressé à 1 000 ms a commencé l'attente : ni sa pression ni son relâchement ne sont un geste.
    let mut capture = waiting();
    assert_eq!(
        capture.press(Key::Named(NamedKey::Space), 1_000),
        CaptureStep::Pending
    );
    assert_eq!(capture.press(letter('a'), 900), CaptureStep::Pending);
    assert_eq!(
        capture.release(Key::Named(NamedKey::Space), 1_050),
        CaptureStep::Pending
    );

    assert_eq!(capture.gestures(), []);
}

#[test]
fn a_modifier_released_without_its_press_seen_is_no_gesture() {
    let mut capture = waiting();
    assert_eq!(
        capture.release_modifier(CMD_RIGHT, 2_000),
        CaptureStep::Pending
    );

    assert_eq!(capture.gestures(), []);
}

#[test]
fn a_repeat_of_a_held_key_is_not_a_new_gesture() {
    let mut capture = waiting();
    capture.press(f(5), 2_000);
    assert_eq!(capture.repeat(f(5), 2_500), CaptureStep::Pending);

    assert_eq!(capture.gestures(), [Ok(function(5, &[]))]);
}

#[test]
fn a_tap_interrupted_by_another_key_gives_the_combination_only() {
    let mut capture = waiting();
    capture.press_modifier(CMD_LEFT, 2_000);
    capture.press(letter(','), 2_050);
    capture.release(letter(','), 2_080);
    capture.release_modifier(CMD_LEFT, 2_100);

    assert_eq!(
        capture.gestures(),
        [Ok(character(',', &[Modifier::Command]))]
    );
}

#[test]
fn modifiers_tapped_with_one_already_held_before_the_wait_are_not_a_shortcut() {
    // ⌥ droite était enfoncé avant l'attente ; ⌘ gauche et ⌥ gauche sont tapotés ensemble.
    let mut capture = waiting();
    capture.already_down(OPTION_RIGHT);
    capture.press_modifier(CMD_LEFT, 2_000);
    capture.press_modifier(OPTION_LEFT, 2_010);
    capture.release_modifier(OPTION_LEFT, 2_100);
    capture.release_modifier(CMD_LEFT, 2_110);

    assert_eq!(
        capture.only_gesture(),
        Err(domain::shortcut::ShortcutRefusal::NotAShortcut)
    );
}

#[test]
fn a_tap_with_another_modifier_held_since_before_the_wait_is_not_a_shortcut() {
    let mut capture = waiting();
    capture.already_down(SHIFT_LEFT);
    capture.tap_modifier(CMD_RIGHT, 2_000, 100);

    assert_eq!(
        capture.only_gesture(),
        Err(domain::shortcut::ShortcutRefusal::NotAShortcut)
    );
}
