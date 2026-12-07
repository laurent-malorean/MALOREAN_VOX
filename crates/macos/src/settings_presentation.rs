//! Ce que montrent les Réglages, sans fenêtre : texte d'un raccourci de dictée (une seule mise en forme, reprise par
//! l'accueil). Aucune règle ici : une simple correspondance, prouvée sans fenêtre.

use crate::texts::{Phrase, TapSide, TextKey, Texts};
use domain::keyboard::{Modifier, Modifiers, NamedKey, Side};
use domain::shortcut::{CombinationKey, DictationShortcut};

/// Les modificateurs dans l'ordre d'Apple (menus, Clavier › Raccourcis) : ⌃⌥⇧⌘.
const APPLE_ORDER: [Modifier; 4] = [
    Modifier::Control,
    Modifier::Option,
    Modifier::Shift,
    Modifier::Command,
];

/// Le symbole d'un modificateur.
#[must_use]
pub const fn modifier_symbol(modifier: Modifier) -> &'static str {
    match modifier {
        Modifier::Control => "⌃",
        Modifier::Option => "⌥",
        Modifier::Shift => "⇧",
        Modifier::Command => "⌘",
    }
}

/// Le texte d'un raccourci de dictée : « ⌘ droite » (l'ordre des mots suit la langue), « F5 », « ⌃⇧D », « ⌥⇧F5 »,
/// « ⇧⌘Espace ». Modificateurs dans l'ordre ⌃⌥⇧⌘, sans espace, puis la touche.
#[must_use]
pub fn shortcut_label(shortcut: &DictationShortcut, texts: &Texts) -> String {
    match shortcut {
        DictationShortcut::Tap(tap) => texts.phrase(Phrase::Tap {
            side: match tap.0.side {
                Side::Left => TapSide::Left,
                Side::Right => TapSide::Right,
            },
            modifier: modifier_symbol(tap.0.modifier),
        }),
        DictationShortcut::FunctionKey { key, modifiers } => {
            format!("{}F{}", symbols(*modifiers), key.number())
        }
        DictationShortcut::Combination { key, modifiers } => {
            format!("{}{}", symbols(*modifiers), combination_key(*key, texts))
        }
    }
}

/// Les symboles de `modifiers`, dans l'ordre ⌃⌥⇧⌘.
fn symbols(modifiers: Modifiers) -> String {
    APPLE_ORDER
        .into_iter()
        .filter(|modifier| modifiers.contains(*modifier))
        .map(modifier_symbol)
        .collect()
}

/// Le texte de la touche d'une combinaison : lettre en capitale, autre caractère tel quel, touche nommée par son nom
/// traduit, flèche par son symbole.
fn combination_key(key: CombinationKey, texts: &Texts) -> String {
    match key {
        CombinationKey::Character(character) => character.character().to_uppercase().collect(),
        CombinationKey::Named(named) => match named {
            NamedKey::Return => texts.get(TextKey::KeyReturn).to_owned(),
            NamedKey::Tab => texts.get(TextKey::KeyTab).to_owned(),
            NamedKey::Space => texts.get(TextKey::KeySpace).to_owned(),
            NamedKey::Escape => texts.get(TextKey::KeyEscape).to_owned(),
            NamedKey::Delete => texts.get(TextKey::KeyDelete).to_owned(),
            NamedKey::LeftArrow => "←".to_owned(),
            NamedKey::RightArrow => "→".to_owned(),
            NamedKey::UpArrow => "↑".to_owned(),
            NamedKey::DownArrow => "↓".to_owned(),
        },
    }
}
