//! Appui des tests du domaine : un clavier écrit d'avance, qui tient l'ensemble des modificateurs enfoncés comme le
//! fait l'écoute du clavier (modificateurs après l'événement), et compte les bascules du `ShortcutDetector` ; la même
//! frappe pour l'attente d'un geste du contrôle « Raccourci » (`ShortcutCapture`), qui garde les gestes rendus.

use domain::keyboard::{
    FunctionKey, Key, KeyAction, KeyCharacter, KeyTime, KeyboardEvent, Modifier, Modifiers,
    NamedKey, PressedModifiers, Side, SidedModifier,
};
use domain::shortcut::{
    CaptureStep, CombinationKey, DictationShortcut, Recognition, ShortcutCapture, ShortcutDetector,
    ShortcutRefusal, Tap,
};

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

/// Ce que donne un geste dans le contrôle « Raccourci » : le raccourci accepté ou son refus.
pub(crate) type Gesture = Result<DictationShortcut, ShortcutRefusal>;

pub(crate) fn mods(modifiers: &[Modifier]) -> Modifiers {
    modifiers
        .iter()
        .fold(Modifiers::NONE, |all, modifier| all.with(*modifier))
}

pub(crate) fn function(number: u8, modifiers: &[Modifier]) -> DictationShortcut {
    DictationShortcut::FunctionKey {
        key: FunctionKey::new(number).expect("touche de fonction F1 à F19"),
        modifiers: mods(modifiers),
    }
}

pub(crate) fn character(c: char, modifiers: &[Modifier]) -> DictationShortcut {
    DictationShortcut::Combination {
        key: CombinationKey::Character(KeyCharacter::new(c)),
        modifiers: mods(modifiers),
    }
}

pub(crate) fn named(key: NamedKey, modifiers: &[Modifier]) -> DictationShortcut {
    DictationShortcut::Combination {
        key: CombinationKey::Named(key),
        modifiers: mods(modifiers),
    }
}

pub(crate) const fn tap(modifier: SidedModifier) -> DictationShortcut {
    DictationShortcut::Tap(Tap(modifier))
}

/// Contrôle « Raccourci » en attente d'un geste depuis une heure donnée, avec un clavier simulé qui tient l'ensemble
/// des modificateurs enfoncés. Garde chaque geste rendu par l'attente.
#[derive(Debug)]
pub(crate) struct Capture {
    pressed: PressedModifiers,
    capture: ShortcutCapture,
    gestures: Vec<Gesture>,
}

impl Capture {
    /// Une attente commencée à `since_ms`.
    pub(crate) fn since(since_ms: u64) -> Self {
        Self {
            pressed: PressedModifiers::NONE,
            capture: ShortcutCapture::new(KeyTime::from_nanos(since_ms * 1_000_000)),
            gestures: Vec::new(),
        }
    }

    /// Modificateur déjà enfoncé avant le début de l'attente : aucun événement n'est vu.
    pub(crate) fn already_down(&mut self, modifier: SidedModifier) {
        self.pressed = self.pressed.with(modifier);
    }

    pub(crate) fn press_modifier(&mut self, modifier: SidedModifier, at_ms: u64) -> CaptureStep {
        self.pressed = self.pressed.with(modifier);
        self.send(Key::Modifier(modifier), KeyAction::Press, at_ms)
    }

    pub(crate) fn release_modifier(&mut self, modifier: SidedModifier, at_ms: u64) -> CaptureStep {
        self.pressed = self.pressed.without(modifier);
        self.send(Key::Modifier(modifier), KeyAction::Release, at_ms)
    }

    pub(crate) fn tap_modifier(&mut self, modifier: SidedModifier, at_ms: u64, duration_ms: u64) {
        self.press_modifier(modifier, at_ms);
        self.release_modifier(modifier, at_ms + duration_ms);
    }

    pub(crate) fn press(&mut self, key: Key, at_ms: u64) -> CaptureStep {
        self.send(key, KeyAction::Press, at_ms)
    }

    pub(crate) fn release(&mut self, key: Key, at_ms: u64) -> CaptureStep {
        self.send(key, KeyAction::Release, at_ms)
    }

    pub(crate) fn repeat(&mut self, key: Key, at_ms: u64) -> CaptureStep {
        self.send(key, KeyAction::Repeat, at_ms)
    }

    /// Presse les modificateurs (10 ms d'écart), puis la touche, puis relâche tout.
    pub(crate) fn chord(&mut self, modifiers: &[SidedModifier], key: Key, at_ms: u64) {
        let mut t = at_ms;
        for modifier in modifiers {
            self.press_modifier(*modifier, t);
            t += 10;
        }
        self.press(key, t);
        self.release(key, t + 30);
        for modifier in modifiers.iter().rev() {
            self.release_modifier(*modifier, t + 40);
        }
    }

    pub(crate) fn send(&mut self, key: Key, action: KeyAction, at_ms: u64) -> CaptureStep {
        let event = KeyboardEvent {
            key,
            action,
            modifiers: self.pressed,
            at: KeyTime::from_nanos(at_ms * 1_000_000),
        };
        let step = self.capture.on_event(&event);
        if let CaptureStep::Gesture(gesture) = &step {
            self.gestures.push(*gesture);
        }
        step
    }

    /// Les gestes rendus, dans l'ordre.
    pub(crate) fn gestures(&self) -> &[Gesture] {
        &self.gestures
    }

    /// Le seul geste rendu ; échoue s'il y en a zéro ou plusieurs.
    pub(crate) fn only_gesture(&self) -> Gesture {
        assert_eq!(
            self.gestures.len(),
            1,
            "gestes rendus : {:?}",
            self.gestures
        );
        self.gestures[0]
    }
}
