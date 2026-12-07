//! Le contrôle « Raccourci » réel (AppKit), sans fenêtre montrée ni autorisation : ce qu'il envoie à la file du
//! raccourci pour un clic, Espace ou toute autre touche, ce qu'il avale pendant l'attente d'un geste, et ce qu'il dit
//! à l'accessibilité. Attendus : doc/changes/reglages/ui-plan.md, « Contrôle « Raccourci » ».

use crate::support::{french, key_event, label, mouse_down, value};
use crate::{Case, test};
use application::ports::{ShortcutControlState, ShortcutControlView};
use application::shortcut_requests::{ShortcutInput, ShortcutRequests};
use domain::keyboard::{FunctionKey, KeyTime, Modifiers};
use domain::shortcut::{DEFAULT_SHORTCUT, DictationShortcut};
use macos::accessibility_ids::SETTINGS_SHORTCUT;
use macos::shortcut_control::ShortcutControl;
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{
    NSAccessibility, NSAccessibilityButtonRole, NSEventModifierFlags, NSResponder,
};
use std::sync::mpsc::Receiver;

pub(crate) fn cases() -> Vec<Case> {
    vec![
        test(
            "raccourci::a_click_at_rest_asks_for_a_gesture_from_the_time_of_the_click",
            a_click_at_rest_asks_for_a_gesture_from_the_time_of_the_click,
        ),
        test(
            "raccourci::a_second_click_while_waiting_cancels_the_wait",
            a_second_click_while_waiting_cancels_the_wait,
        ),
        test(
            "raccourci::space_at_rest_asks_for_a_gesture_and_other_keys_do_not",
            space_at_rest_asks_for_a_gesture_and_other_keys_do_not,
        ),
        test(
            "raccourci::while_waiting_every_key_is_swallowed",
            while_waiting_every_key_is_swallowed,
        ),
        test(
            "raccourci::the_control_always_takes_the_keyboard_focus",
            the_control_always_takes_the_keyboard_focus,
        ),
        test(
            "raccourci::the_control_reads_as_a_button_named_shortcut_with_its_value",
            the_control_reads_as_a_button_named_shortcut_with_its_value,
        ),
        test(
            "raccourci::pressing_the_control_by_accessibility_asks_for_a_gesture",
            pressing_the_control_by_accessibility_asks_for_a_gesture,
        ),
    ]
}

fn f5() -> DictationShortcut {
    DictationShortcut::FunctionKey {
        key: FunctionKey::new(5).expect("F5"),
        modifiers: Modifiers::NONE,
    }
}

fn control(mtm: MainThreadMarker) -> (Retained<ShortcutControl>, Receiver<ShortcutInput>) {
    let (requests, inputs) = ShortcutRequests::channel();
    (ShortcutControl::new(mtm, french(), requests), inputs)
}

const fn view(shortcut: DictationShortcut, state: ShortcutControlState) -> ShortcutControlView {
    ShortcutControlView {
        shortcut,
        state,
        notice: None,
    }
}

fn waiting(control: &ShortcutControl) {
    control.show(&view(DEFAULT_SHORTCUT, ShortcutControlState::Waiting));
}

fn a_click_at_rest_asks_for_a_gesture_from_the_time_of_the_click(mtm: MainThreadMarker) {
    let (control, inputs) = control(mtm);

    control.mouseDown(&mouse_down(12.5));

    let received: Vec<ShortcutInput> = inputs.try_iter().collect();
    assert!(
        matches!(
            received.as_slice(),
            [ShortcutInput::BeginCapture { since }] if *since == KeyTime::from_nanos(12_500_000_000)
        ),
        "{received:?}"
    );
}

fn a_second_click_while_waiting_cancels_the_wait(mtm: MainThreadMarker) {
    let (control, inputs) = control(mtm);
    waiting(&control);

    control.mouseDown(&mouse_down(13.0));

    let received: Vec<ShortcutInput> = inputs.try_iter().collect();
    assert!(
        matches!(received.as_slice(), [ShortcutInput::CancelCapture]),
        "{received:?}"
    );
}

fn space_at_rest_asks_for_a_gesture_and_other_keys_do_not(mtm: MainThreadMarker) {
    let (control, inputs) = control(mtm);

    control.keyDown(&key_event(" ", 49, NSEventModifierFlags::empty(), 2.0));
    control.keyDown(&key_event("a", 0, NSEventModifierFlags::empty(), 3.0));
    control.keyDown(&key_event(" ", 49, NSEventModifierFlags::Shift, 4.0));

    let received: Vec<ShortcutInput> = inputs.try_iter().collect();
    assert!(
        matches!(
            received.as_slice(),
            [ShortcutInput::BeginCapture { since }] if *since == KeyTime::from_nanos(2_000_000_000)
        ),
        "{received:?}"
    );
}

fn while_waiting_every_key_is_swallowed(mtm: MainThreadMarker) {
    let (control, inputs) = control(mtm);
    waiting(&control);
    let keys = [
        ("\t", 48, NSEventModifierFlags::empty()),
        ("\u{1b}", 53, NSEventModifierFlags::empty()),
        ("\r", 36, NSEventModifierFlags::empty()),
        (" ", 49, NSEventModifierFlags::empty()),
        ("w", 13, NSEventModifierFlags::Command),
        ("v", 9, NSEventModifierFlags::Command),
    ];

    for (characters, code, flags) in keys {
        let event = key_event(characters, code, flags, 5.0);
        control.keyDown(&event);
        assert!(
            control.performKeyEquivalent(&event),
            "{characters:?} avalé comme équivalent clavier"
        );
    }

    assert_eq!(
        inputs.try_iter().count(),
        0,
        "rien n'est envoyé : le geste est lu par l'écoute du clavier"
    );
    control.show(&view(DEFAULT_SHORTCUT, ShortcutControlState::Showing));
    let command_w = key_event("w", 13, NSEventModifierFlags::Command, 6.0);
    assert!(
        !control.performKeyEquivalent(&command_w),
        "au repos, ⌘W n'est pas pris par le contrôle"
    );
}

fn the_control_always_takes_the_keyboard_focus(mtm: MainThreadMarker) {
    let (control, _inputs) = control(mtm);
    let responder: &NSResponder = &control;

    assert!(responder.acceptsFirstResponder());
    assert!(control.canBecomeKeyView());
}

fn the_control_reads_as_a_button_named_shortcut_with_its_value(mtm: MainThreadMarker) {
    let (control, _inputs) = control(mtm);

    assert_eq!(
        control.accessibilityRole().map(|role| role.to_string()),
        Some(unsafe_button_role())
    );
    assert_eq!(label(&control), "Raccourci");
    assert_eq!(
        control.accessibilityHelp().map(|help| help.to_string()),
        Some("Cliquez, ou appuyez sur Espace, puis pressez le nouveau raccourci.".to_owned())
    );
    assert_eq!(
        control.accessibilityIdentifier().map(|id| id.to_string()),
        Some(SETTINGS_SHORTCUT.to_owned())
    );
    assert_eq!(value(&control), "⌘ droite");
    assert_eq!(control.text(), "⌘ droite");
    assert!(!control.is_waiting());

    control.show(&view(f5(), ShortcutControlState::Showing));
    assert_eq!(value(&control), "F5");
    assert_eq!(control.text(), "F5");

    control.show(&view(f5(), ShortcutControlState::Waiting));
    assert_eq!(value(&control), "Pressez un raccourci…");
    assert_eq!(control.text(), "Pressez un raccourci…");
    assert!(control.is_waiting());
}

fn pressing_the_control_by_accessibility_asks_for_a_gesture(mtm: MainThreadMarker) {
    let (control, inputs) = control(mtm);

    assert!(control.accessibilityPerformPress());
    waiting(&control);
    assert!(control.accessibilityPerformPress());

    let received: Vec<ShortcutInput> = inputs.try_iter().collect();
    assert_eq!(received.len(), 2);
    assert!(matches!(received[0], ShortcutInput::BeginCapture { .. }));
    assert!(matches!(received[1], ShortcutInput::CancelCapture));
}

/// Le rôle « bouton » d'AppKit.
// exception: unsafe_code — lecture d'une constante d'AppKit (NSAccessibilityButtonRole) — revoir: 2027-03-01
#[expect(unsafe_code, reason = "constante d'AppKit")]
fn unsafe_button_role() -> String {
    // SAFETY : constante d'AppKit, toujours définie.
    unsafe { NSAccessibilityButtonRole }.to_string()
}
