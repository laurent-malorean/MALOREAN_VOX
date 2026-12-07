//! Appui des tests du domaine : un clavier écrit d'avance, qui tient l'ensemble des modificateurs enfoncés comme le
//! fait l'écoute du clavier (modificateurs après l'événement), et compte les bascules du `ShortcutDetector`.

use domain::keyboard::{
    FunctionKey, Key, KeyAction, KeyCharacter, KeyTime, KeyboardEvent, Modifier, PressedModifiers,
    Side, SidedModifier,
};
use domain::shortcut::{DictationShortcut, Recognition, ShortcutDetector};

pub(crate) const fn sided(modifier: Modifier, side: Side) -> SidedModifier {
    SidedModifier { modifier, side }
}

pub(crate) const CMD_LEFT: SidedModifier = sided(Modifier::Command, Side::Left);
pub(crate) const CMD_RIGHT: SidedModifier = sided(Modifier::Command, Side::Right);
pub(crate) const OPTION_LEFT: SidedModifier = sided(Modifier::Option, Side::Left);
pub(crate) const CONTROL_LEFT: SidedModifier = sided(Modifier::Control, Side::Left);
pub(crate) const CONTROL_RIGHT: SidedModifier = sided(Modifier::Control, Side::Right);
pub(crate) const OPTION_RIGHT: SidedModifier = sided(Modifier::Option, Side::Right);
pub(crate) const SHIFT_LEFT: SidedModifier = sided(Modifier::Shift, Side::Left);
pub(crate) const SHIFT_RIGHT: SidedModifier = sided(Modifier::Shift, Side::Right);

/// Les huit touches de modificateur, chacune avec celle de l'autre côté.
pub(crate) const EVERY_SIDED_MODIFIER: [(SidedModifier, SidedModifier); 8] = [
    (CMD_LEFT, CMD_RIGHT),
    (CMD_RIGHT, CMD_LEFT),
    (OPTION_LEFT, OPTION_RIGHT),
    (OPTION_RIGHT, OPTION_LEFT),
    (CONTROL_LEFT, CONTROL_RIGHT),
    (CONTROL_RIGHT, CONTROL_LEFT),
    (SHIFT_LEFT, SHIFT_RIGHT),
    (SHIFT_RIGHT, SHIFT_LEFT),
];

pub(crate) fn letter(c: char) -> Key {
    Key::Character(KeyCharacter::new(c))
}

// exception: clippy::expect_used — appui de test, même règle que les tests eux-mêmes (clippy.toml : allow-expect-in-tests)
#[expect(
    clippy::expect_used,
    reason = "appui de test : un numéro hors de F1 à F19 est une erreur du test"
)]
pub(crate) fn f(n: u8) -> Key {
    Key::Function(FunctionKey::new(n).expect("touche de fonction F1 à F19"))
}

/// Clavier simulé : chaque geste porte son heure en millisecondes.
#[derive(Debug)]
pub(crate) struct Keyboard {
    pressed: PressedModifiers,
    detector: ShortcutDetector,
    toggles: usize,
}

impl Keyboard {
    pub(crate) fn new(shortcut: DictationShortcut) -> Self {
        Self {
            pressed: PressedModifiers::NONE,
            detector: ShortcutDetector::new(shortcut),
            toggles: 0,
        }
    }

    /// Modificateur déjà enfoncé avant le début de l'écoute du clavier : aucun événement n'est vu.
    pub(crate) fn already_down(&mut self, modifier: SidedModifier) {
        self.pressed = self.pressed.with(modifier);
    }

    pub(crate) fn press_modifier(&mut self, modifier: SidedModifier, at_ms: u64) -> Recognition {
        self.pressed = self.pressed.with(modifier);
        self.send(Key::Modifier(modifier), KeyAction::Press, at_ms)
    }

    pub(crate) fn release_modifier(&mut self, modifier: SidedModifier, at_ms: u64) -> Recognition {
        self.pressed = self.pressed.without(modifier);
        self.send(Key::Modifier(modifier), KeyAction::Release, at_ms)
    }

    pub(crate) fn tap_modifier(&mut self, modifier: SidedModifier, at_ms: u64, duration_ms: u64) {
        self.press_modifier(modifier, at_ms);
        self.release_modifier(modifier, at_ms + duration_ms);
    }

    pub(crate) fn press(&mut self, key: Key, at_ms: u64) -> Recognition {
        self.send(key, KeyAction::Press, at_ms)
    }

    pub(crate) fn repeat(&mut self, key: Key, at_ms: u64) -> Recognition {
        self.send(key, KeyAction::Repeat, at_ms)
    }

    pub(crate) fn release(&mut self, key: Key, at_ms: u64) -> Recognition {
        self.send(key, KeyAction::Release, at_ms)
    }

    /// Maintien d'une touche : pression, répétitions toutes les 50 ms après 500 ms, relâchement.
    pub(crate) fn hold(&mut self, key: Key, at_ms: u64, duration_ms: u64) {
        self.press(key, at_ms);
        let mut t = at_ms + 500;
        while t < at_ms + duration_ms {
            self.repeat(key, t);
            t += 50;
        }
        self.release(key, at_ms + duration_ms);
    }

    pub(crate) fn send(&mut self, key: Key, action: KeyAction, at_ms: u64) -> Recognition {
        let event = KeyboardEvent {
            key,
            action,
            modifiers: self.pressed,
            at: KeyTime::from_nanos(at_ms * 1_000_000),
        };
        let recognition = self.detector.on_event(&event);
        if recognition == Recognition::Toggle {
            self.toggles += 1;
        }
        recognition
    }

    pub(crate) fn reset(&mut self) {
        self.detector.reset();
    }

    pub(crate) fn toggles(&self) -> usize {
        self.toggles
    }
}
