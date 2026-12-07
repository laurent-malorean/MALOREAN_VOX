//! Propriétés du choix du raccourci de dictée, sur des gestes faits au hasard. Fichier distinct de `proprietes.rs` :
//! ses graines `proptest` ont leur propre fichier.

use crate::common::{CMD_LEFT, CMD_RIGHT, OPTION_LEFT, OPTION_RIGHT, SHIFT_LEFT, SHIFT_RIGHT};
use crate::common::{CONTROL_LEFT, CONTROL_RIGHT};
use domain::keyboard::{
    FunctionKey, Key, KeyAction, KeyCharacter, KeyTime, KeyboardEvent, Modifier, Modifiers,
    NamedKey, PressedModifiers, SidedModifier,
};
use domain::shortcut::{CaptureStep, DictationShortcut, ShortcutCapture, ShortcutRefusal};
use proptest::prelude::*;

const SIDED: [SidedModifier; 8] = [
    CMD_LEFT,
    CMD_RIGHT,
    OPTION_LEFT,
    OPTION_RIGHT,
    CONTROL_LEFT,
    CONTROL_RIGHT,
    SHIFT_LEFT,
    SHIFT_RIGHT,
];

const NAMED: [NamedKey; 9] = [
    NamedKey::Return,
    NamedKey::Tab,
    NamedKey::Space,
    NamedKey::Escape,
    NamedKey::Delete,
    NamedKey::LeftArrow,
    NamedKey::RightArrow,
    NamedKey::UpArrow,
    NamedKey::DownArrow,
];

fn modifiers() -> impl Strategy<Value = Modifiers> {
    prop::bits::u8::between(0, 4).prop_map(|bits| {
        Modifier::ALL
            .iter()
            .enumerate()
            .filter(|(i, _)| bits & (1 << i) != 0)
            .fold(Modifiers::NONE, |all, (_, m)| all.with(*m))
    })
}

fn key() -> impl Strategy<Value = Key> {
    prop_oneof![
        prop::sample::select(&SIDED[..]).prop_map(Key::Modifier),
        (1_u8..=19).prop_map(|n| Key::Function(FunctionKey::new(n).expect("F1 à F19"))),
        prop::sample::select(&NAMED[..]).prop_map(Key::Named),
        any::<char>().prop_map(|c| Key::Character(KeyCharacter::new(c))),
        "[a-zA-Z0-9éèàçÉ,.;:+/<>§@ -]".prop_map(|s| Key::Character(KeyCharacter::new(
            s.chars().next().expect("un caractère")
        ))),
        Just(Key::Unknown),
    ]
}

fn event() -> impl Strategy<Value = (Key, KeyAction, u8, u64)> {
    (
        key(),
        prop::sample::select(&[KeyAction::Press, KeyAction::Release, KeyAction::Repeat][..]),
        any::<u8>(),
        0_u64..=1_000,
    )
}

proptest! {
    #[test]
    fn every_accepted_shortcut_is_read_back_from_what_it_writes(key in key(), modifiers in modifiers()) {
        if let Ok(shortcut) = DictationShortcut::from_gesture(key, modifiers) {
            prop_assert_eq!(DictationShortcut::from_stored(&shortcut.to_stored()), Some(shortcut));
        }
    }

    #[test]
    fn a_letter_or_a_digit_without_command_nor_control_is_refused(
        c in "[a-zA-Z0-9éèàçüßøÉ]",
        shift in any::<bool>(),
        option in any::<bool>(),
    ) {
        let mut held = Modifiers::NONE;
        if shift { held = held.with(Modifier::Shift); }
        if option { held = held.with(Modifier::Option); }
        let key = Key::Character(KeyCharacter::new(c.chars().next().expect("un caractère")));

        prop_assert_eq!(DictationShortcut::from_gesture(key, held), Err(ShortcutRefusal::TypesText));
    }

    #[test]
    fn the_capture_ignores_every_event_up_to_its_start(
        events in prop::collection::vec(event(), 0..20),
        since_ms in 1_000_u64..=2_000,
    ) {
        let since = KeyTime::from_nanos(since_ms * 1_000_000);
        let mut capture = ShortcutCapture::new(since);
        for (key, action, bits, before_ms) in events {
            let event = KeyboardEvent {
                key,
                action,
                modifiers: SIDED
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| bits & (1 << i) != 0)
                    .fold(PressedModifiers::NONE, |all, (_, m)| all.with(*m)),
                at: KeyTime::from_nanos((since_ms - before_ms.min(since_ms)) * 1_000_000),
            };
            prop_assert_eq!(capture.on_event(&event), CaptureStep::Pending);
        }
    }
}
