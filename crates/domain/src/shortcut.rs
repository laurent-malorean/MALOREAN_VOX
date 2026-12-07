//! Le raccourci de dictée et sa reconnaissance à partir des événements du clavier.

use crate::keyboard::{
    FunctionKey, Key, KeyAction, KeyCharacter, KeyTime, KeyboardEvent, Modifier, Modifiers,
    NamedKey, PressedModifiers, Side, SidedModifier,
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
    /// Touche de fonction, seule ou avec des modificateurs.
    FunctionKey {
        /// La touche.
        key: FunctionKey,
        /// Ses modificateurs exacts, sans côté.
        modifiers: Modifiers,
    },
    /// Combinaison : une autre touche avec des modificateurs.
    Combination {
        /// La touche.
        key: CombinationKey,
        /// Ses modificateurs exacts, sans côté.
        modifiers: Modifiers,
    },
}

/// Touche d'une combinaison.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CombinationKey {
    /// Touche reconnue par le caractère qu'elle donne.
    Character(KeyCharacter),
    /// Touche nommée.
    Named(NamedKey),
}

impl CombinationKey {
    const fn key(self) -> Key {
        match self {
            Self::Character(character) => Key::Character(character),
            Self::Named(named) => Key::Named(named),
        }
    }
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

/// Reconnaît le raccourci de dictée dans la suite des événements du clavier. Une touche seule passe par son
/// `TapDetector` ; une touche de fonction ou une combinaison bascule à la pression de sa touche avec exactement ses
/// modificateurs, jamais à une répétition (règle `raccourci.une-pression-une-bascule`).
#[derive(Debug)]
pub struct ShortcutDetector {
    shortcut: DictationShortcut,
    tap: Option<TapDetector>,
}

impl ShortcutDetector {
    /// Un détecteur du raccourci `shortcut`.
    #[must_use]
    pub const fn new(shortcut: DictationShortcut) -> Self {
        let tap = match shortcut {
            DictationShortcut::Tap(tap) => Some(TapDetector::new(tap)),
            _ => None,
        };
        Self { shortcut, tap }
    }

    /// Ce que donne `event`.
    pub fn on_event(&mut self, event: &KeyboardEvent) -> Recognition {
        if let Some(tap) = &mut self.tap {
            return tap.on_event(event);
        }
        let key = match self.shortcut {
            DictationShortcut::FunctionKey { key, modifiers } => {
                Some((Key::Function(key), modifiers))
            }
            DictationShortcut::Combination { key, modifiers } => Some((key.key(), modifiers)),
            DictationShortcut::Tap(_) => None,
        };
        match key {
            Some((key, modifiers))
                if event.action == KeyAction::Press
                    && event.key == key
                    && event.modifiers.unsided() == modifiers =>
            {
                Recognition::Toggle
            }
            _ => Recognition::Nothing,
        }
    }

    /// Oublie une pression vue avant un arrêt de l'écoute du clavier.
    pub const fn reset(&mut self) {
        if let Some(tap) = &mut self.tap {
            tap.reset();
        }
    }
}
