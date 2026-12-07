//! Le raccourci de dictée et sa reconnaissance à partir des événements du clavier.

use crate::keyboard::{
    Key, KeyAction, KeyTime, KeyboardEvent, Modifier, PressedModifiers, Side, SidedModifier,
};
use std::time::Duration;

/// Durée maximale d'un tapotement, en millisecondes (règle `tapotement.limite`).
pub const TAP_LIMIT_MS: u64 = 500;

/// Touche seule : une touche de modificateur prise seule comme raccourci de dictée, déclenchée par un tapotement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tap(pub SidedModifier);

/// Le raccourci de dictée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DictationShortcut {
    /// Touche seule.
    Tap(Tap),
}

/// Raccourci de dictée par défaut : « ⌘ droite » tapoté.
pub const DEFAULT_SHORTCUT: DictationShortcut = DictationShortcut::Tap(Tap(SidedModifier {
    modifier: Modifier::Command,
    side: Side::Right,
}));

/// Ce que donne un événement du clavier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Recognition {
    /// La dictée bascule.
    Toggle,
    /// Rien ne se déclenche.
    Nothing,
}

/// Reconnaît le tapotement d'une touche seule (règle `tapotement.limite`) : presser puis relâcher la touche en
/// `TAP_LIMIT_MS` au plus, sans aucune autre touche entre les deux. Le tapotement se décide au relâchement.
#[derive(Debug)]
pub struct TapDetector {
    key: SidedModifier,
    state: TapState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TapState {
    Idle,
    Pressed { since: KeyTime },
}

impl TapDetector {
    /// Un détecteur du tapotement de `tap`.
    #[must_use]
    pub const fn new(tap: Tap) -> Self {
        Self {
            key: tap.0,
            state: TapState::Idle,
        }
    }

    /// Ce que donne `event`.
    pub fn on_event(&mut self, event: &KeyboardEvent) -> Recognition {
        let is_key = event.key == Key::Modifier(self.key);
        match (self.state, event.action) {
            (_, KeyAction::Press)
                if is_key && event.modifiers == PressedModifiers::NONE.with(self.key) =>
            {
                self.state = TapState::Pressed { since: event.at };
                Recognition::Nothing
            }
            (TapState::Pressed { since }, KeyAction::Release) if is_key => {
                self.state = TapState::Idle;
                let limit = Duration::from_millis(TAP_LIMIT_MS);
                match event.at.since(since) {
                    Some(held) if held <= limit => Recognition::Toggle,
                    _ => Recognition::Nothing,
                }
            }
            (_, KeyAction::Press | KeyAction::Repeat) => {
                self.state = TapState::Idle;
                Recognition::Nothing
            }
            (_, KeyAction::Release) => Recognition::Nothing,
        }
    }

    /// Oublie une pression vue.
    pub const fn reset(&mut self) {
        self.state = TapState::Idle;
    }
}

/// Reconnaît le raccourci de dictée dans la suite des événements du clavier.
#[derive(Debug)]
pub struct ShortcutDetector {
    detector: TapDetector,
}

impl ShortcutDetector {
    /// Un détecteur du raccourci `shortcut`.
    #[must_use]
    pub const fn new(shortcut: DictationShortcut) -> Self {
        match shortcut {
            DictationShortcut::Tap(tap) => Self {
                detector: TapDetector::new(tap),
            },
        }
    }

    /// Ce que donne `event`.
    pub fn on_event(&mut self, event: &KeyboardEvent) -> Recognition {
        self.detector.on_event(event)
    }

    /// Oublie une pression vue avant un arrêt de l'écoute du clavier.
    pub const fn reset(&mut self) {
        self.detector.reset();
    }
}
