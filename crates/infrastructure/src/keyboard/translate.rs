//! Seul endroit où un code de touche devient une `Key`, et où le verrouillage des majuscules et Fn sont écartés.

use crate::bounded_lines::json_message;
use crate::keyboard::contract::{
    KeyFlag, KeyMessage, KeyMessageAction, ShortcutFlag, SystemShortcutFields,
    SystemShortcutsMessage,
};
use application::ports::CatalogUnavailable;
use domain::keyboard::{
    FunctionKey, Key, KeyAction, KeyCharacter, KeyTime, KeyboardEvent, Modifier, Modifiers,
    NamedKey, PressedModifiers, Side, SidedModifier,
};
use domain::shortcut::SystemShortcut;

/// Plus grand code de touche virtuel de macOS.
const MAX_CODE: u8 = 127;

/// Codes de touche de F1 à F19, dans l'ordre.
const FUNCTION_KEY_CODES: [u8; 19] = [
    122, 120, 99, 118, 96, 97, 98, 100, 101, 109, 103, 111, 105, 107, 113, 106, 64, 79, 80,
];

/// L'événement du clavier d'un message ; rien pour un message qui n'en est pas un. Un code hors du contrat ou un
/// caractère inutilisable (plusieurs caractères) donne `Key::Unknown` : c'est quand même une autre touche.
#[must_use]
pub fn event_of(message: &KeyMessage) -> Option<KeyboardEvent> {
    let KeyMessage::Key(fields) = message else {
        return None;
    };
    let key = if fields.code > MAX_CODE {
        Key::Unknown
    } else {
        key_of(fields.code, single_character(fields.character.as_deref()))
    };
    let action = match fields.action {
        KeyMessageAction::Down => KeyAction::Press,
        KeyMessageAction::Up => KeyAction::Release,
        KeyMessageAction::Repeat => KeyAction::Repeat,
    };
    let modifiers = fields
        .flags
        .iter()
        .filter_map(|flag| sided_modifier_of_flag(*flag))
        .fold(PressedModifiers::NONE, PressedModifiers::with);
    Some(KeyboardEvent {
        key,
        action,
        modifiers,
        at: KeyTime::from_nanos(fields.time_ns),
    })
}

/// Les raccourcis de macOS d'une réponse de `vox-clavier system-shortcuts`. Un raccourci sans touche (code au-delà de
/// 127) est laissé de côté. Réponse illisible, ou échec de lecture dit par le programme : `CatalogUnavailable`.
///
/// # Errors
/// `CatalogUnavailable` si la réponse ne donne pas le catalogue.
pub fn parse_system_shortcuts(line: &[u8]) -> Result<Vec<SystemShortcut>, CatalogUnavailable> {
    let Some(SystemShortcutsMessage::SystemShortcuts {
        shortcuts: Some(shortcuts),
        error: None | Some(false),
    }) = json_message(line)
    else {
        return Err(CatalogUnavailable);
    };
    Ok(shortcuts.iter().filter_map(system_shortcut_of).collect())
}

fn system_shortcut_of(fields: &SystemShortcutFields) -> Option<SystemShortcut> {
    let code = u8::try_from(fields.code)
        .ok()
        .filter(|code| *code <= MAX_CODE)?;
    let modifiers = fields
        .flags
        .iter()
        .map(|flag| match flag {
            ShortcutFlag::Cmd => Modifier::Command,
            ShortcutFlag::Option => Modifier::Option,
            ShortcutFlag::Control => Modifier::Control,
            ShortcutFlag::Shift => Modifier::Shift,
        })
        .fold(Modifiers::NONE, Modifiers::with);
    Some(SystemShortcut {
        key: key_of(code, single_character(fields.character.as_deref())),
        modifiers,
        enabled: fields.enabled,
    })
}

/// Le caractère d'un texte qui n'en compte qu'un ; rien sinon.
fn single_character(text: Option<&str>) -> Option<char> {
    let mut chars = text?.chars();
    match (chars.next(), chars.next()) {
        (Some(single), None) => Some(single),
        _ => None,
    }
}

const fn sided_modifier_of_flag(flag: KeyFlag) -> Option<SidedModifier> {
    let (modifier, side) = match flag {
        KeyFlag::CmdLeft => (Modifier::Command, Side::Left),
        KeyFlag::CmdRight => (Modifier::Command, Side::Right),
        KeyFlag::OptionLeft => (Modifier::Option, Side::Left),
        KeyFlag::OptionRight => (Modifier::Option, Side::Right),
        KeyFlag::ControlLeft => (Modifier::Control, Side::Left),
        KeyFlag::ControlRight => (Modifier::Control, Side::Right),
        KeyFlag::ShiftLeft => (Modifier::Shift, Side::Left),
        KeyFlag::ShiftRight => (Modifier::Shift, Side::Right),
        KeyFlag::CapsLock | KeyFlag::Fn => return None,
    };
    Some(SidedModifier { modifier, side })
}

/// La touche d'un code de touche : d'abord les codes qui ne dépendent pas de la disposition du clavier
/// (modificateurs, touches de fonction, touches nommées), puis le caractère, sinon `Key::Unknown`.
#[must_use]
pub fn key_of(code: u8, character: Option<char>) -> Key {
    if let Some(modifier) = sided_modifier_of_code(code) {
        return Key::Modifier(modifier);
    }
    if let Some(key) = FUNCTION_KEY_CODES
        .iter()
        .zip(1_u8..)
        .find(|(c, _)| **c == code)
        .and_then(|(_, number)| FunctionKey::new(number))
    {
        return Key::Function(key);
    }
    if let Some(named) = named_key_of_code(code) {
        return Key::Named(named);
    }
    match character {
        Some(c) if !c.is_control() && !is_private_use(c) => Key::Character(KeyCharacter::new(c)),
        _ => Key::Unknown,
    }
}

const fn sided_modifier_of_code(code: u8) -> Option<SidedModifier> {
    let (modifier, side) = match code {
        55 => (Modifier::Command, Side::Left),
        54 => (Modifier::Command, Side::Right),
        58 => (Modifier::Option, Side::Left),
        61 => (Modifier::Option, Side::Right),
        59 => (Modifier::Control, Side::Left),
        62 => (Modifier::Control, Side::Right),
        56 => (Modifier::Shift, Side::Left),
        60 => (Modifier::Shift, Side::Right),
        _ => return None,
    };
    Some(SidedModifier { modifier, side })
}

const fn named_key_of_code(code: u8) -> Option<NamedKey> {
    Some(match code {
        36 | 76 => NamedKey::Return,
        48 => NamedKey::Tab,
        49 => NamedKey::Space,
        53 => NamedKey::Escape,
        51 | 117 => NamedKey::Delete,
        123 => NamedKey::LeftArrow,
        124 => NamedKey::RightArrow,
        125 => NamedKey::DownArrow,
        126 => NamedKey::UpArrow,
        _ => return None,
    })
}

/// Caractère de la zone privée d'Unicode : `UCKeyTranslate` en rend pour des touches sans caractère.
const fn is_private_use(c: char) -> bool {
    matches!(c, '\u{E000}'..='\u{F8FF}')
}
