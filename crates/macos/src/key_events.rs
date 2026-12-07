//! Ce que les fenêtres de l'accueil et des Réglages lisent d'un événement clavier d'AppKit, en un seul endroit : la
//! marque des frappes simulées par l'écriture de la dictée, et les modificateurs donnés à `standard_key_action`.

use crate::settings_presentation::KeyFlags;
use domain::keyboard::SYNTHETIC_KEY_TAG;
use objc2_app_kit::{NSEvent, NSEventModifierFlags, NSEventType};
use objc2_core_graphics::{CGEvent, CGEventField};

/// Vrai pour une frappe simulée par l'écriture de la dictée (marque `SYNTHETIC_KEY_TAG` dans les données de la
/// source de l'événement).
#[must_use]
pub const fn is_dictation_keystroke(source_user_data: i64) -> bool {
    source_user_data == SYNTHETIC_KEY_TAG
}

/// Vrai si l'événement est une frappe (touche pressée ou relâchée) tapée par l'écriture de la dictée (marquée par
/// `vox-clavier`).
#[must_use]
pub fn is_from_dictation(event: &NSEvent) -> bool {
    let kind = event.r#type();
    if kind != NSEventType::KeyDown && kind != NSEventType::KeyUp {
        return false;
    }
    event.CGEvent().is_some_and(|cg| {
        is_dictation_keystroke(CGEvent::integer_value_field(
            Some(&cg),
            CGEventField::EventSourceUserData,
        ))
    })
}

/// Les modificateurs d'un événement, pour `standard_key_action`.
#[must_use]
pub fn key_flags(flags: NSEventModifierFlags) -> KeyFlags {
    KeyFlags {
        command: flags.contains(NSEventModifierFlags::Command),
        shift: flags.contains(NSEventModifierFlags::Shift),
        option: flags.contains(NSEventModifierFlags::Option),
        control: flags.contains(NSEventModifierFlags::Control),
        caps_lock: flags.contains(NSEventModifierFlags::CapsLock),
    }
}
