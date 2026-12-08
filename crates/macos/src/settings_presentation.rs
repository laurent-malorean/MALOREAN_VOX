//! Ce que montrent les Réglages, sans fenêtre : texte d'un raccourci de dictée (une seule mise en forme, reprise par
//! l'accueil), libellés des micros, zone et texte de chaque message, raccourcis d'édition du champ d'essai et ⌘W.
//! Aucune règle ici : une simple correspondance, prouvée sans fenêtre. L'ordre des langues de dictée vient du cas
//! d'usage, jamais retrié ici.

use crate::accessibility_ids;
use crate::permission_presentation::ButtonRow;
use crate::texts::{Phrase, TapSide, TextKey, Texts};
use application::ports::{LaunchAtLoginNotice, SettingsControl, ShortcutNotice};
use domain::keyboard::{Modifier, Modifiers, NamedKey, Side};
use domain::settings::MicrophoneLabel;
use domain::shortcut::{CombinationKey, DictationShortcut, ShortcutRefusal};
use domain::welcome::{RowState, WelcomeButton};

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

/// Le texte d'un élément de la liste des micros.
#[must_use]
pub fn microphone_label(label: &MicrophoneLabel, texts: &Texts) -> String {
    match label {
        MicrophoneLabel::MacDefault => texts.get(TextKey::SettingsMacMicrophone).to_owned(),
        MicrophoneLabel::Named(name) => name.clone(),
        MicrophoneLabel::Numbered(name, number) => texts.phrase(Phrase::MicrophoneNumbered {
            micro: name,
            number: *number,
        }),
        MicrophoneLabel::Disconnected(name) => {
            texts.phrase(Phrase::MicrophoneDisconnected { micro: name })
        }
    }
}

/// Une zone de message des Réglages, toujours réservée sous son contrôle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MessageZone {
    /// Sous le contrôle « Raccourci ».
    Shortcut,
    /// Sous « Langue de dictée ».
    Language,
    /// Sous « Micro ».
    Microphone,
    /// Sous la case des bips.
    Beeps,
    /// Sous la case « Lancer à l'ouverture de session ».
    LaunchAtLogin,
    /// Sous la ligne « Accessibilité » de la section « Autorisations ».
    Accessibility,
}

impl MessageZone {
    /// Les six zones, dans l'ordre de la fenêtre.
    pub const ALL: [Self; 6] = [
        Self::Shortcut,
        Self::Language,
        Self::Microphone,
        Self::Beeps,
        Self::LaunchAtLogin,
        Self::Accessibility,
    ];

    /// L'identifiant d'accessibilité de la zone.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Shortcut => accessibility_ids::SETTINGS_SHORTCUT_MESSAGE,
            Self::Language => accessibility_ids::SETTINGS_LANGUAGE_MESSAGE,
            Self::Microphone => accessibility_ids::SETTINGS_MICROPHONE_MESSAGE,
            Self::Beeps => accessibility_ids::SETTINGS_BEEPS_MESSAGE,
            Self::LaunchAtLogin => accessibility_ids::SETTINGS_LAUNCH_AT_LOGIN_MESSAGE,
            Self::Accessibility => accessibility_ids::SETTINGS_PERMISSION_ACCESSIBILITY_MESSAGE,
        }
    }

    /// Le nombre de lignes réservées.
    #[must_use]
    pub const fn lines(self) -> usize {
        match self {
            Self::Shortcut | Self::Language | Self::Microphone | Self::Beeps => 1,
            Self::LaunchAtLogin | Self::Accessibility => 2,
        }
    }

    /// La place de la zone dans `ALL`.
    #[must_use]
    pub const fn index(self) -> usize {
        self as usize
    }
}

/// La zone où va « Impossible d'enregistrer les réglages. » quand le changement de `control` n'a pas pu l'être.
#[must_use]
pub const fn message_zone(control: SettingsControl) -> MessageZone {
    match control {
        SettingsControl::Shortcut => MessageZone::Shortcut,
        SettingsControl::Language => MessageZone::Language,
        SettingsControl::Microphone => MessageZone::Microphone,
        SettingsControl::Beeps => MessageZone::Beeps,
    }
}

/// Le nom d'une ligne de la section « Autorisations » (nom accessible du badge et de la ligne).
#[must_use]
pub const fn row_name_text(row: ButtonRow) -> TextKey {
    match row {
        ButtonRow::Microphone => TextKey::SettingsMicrophoneAccess,
        ButtonRow::Accessibility => TextKey::SettingsAccessibility,
    }
}

/// Le texte d'état d'une ligne de la section « Autorisations » : l'accord de genre suit la ligne.
#[must_use]
pub const fn state_text(row: ButtonRow, state: RowState) -> TextKey {
    match (row, state) {
        (ButtonRow::Microphone, RowState::Granted) => TextKey::SettingsStateGranted,
        (ButtonRow::Microphone, RowState::NotGranted) => TextKey::SettingsStateNotGranted,
        (ButtonRow::Accessibility, RowState::Granted) => TextKey::SettingsAccessibilityStateGranted,
        (ButtonRow::Accessibility, RowState::NotGranted) => {
            TextKey::SettingsAccessibilityStateNotGranted
        }
    }
}

/// Le texte d'un bouton de la section « Autorisations » : « Autoriser le micro » est celui de l'accueil, les deux
/// autres sont plus courts que ceux de l'accueil.
#[must_use]
pub const fn settings_button_text(button: WelcomeButton) -> TextKey {
    match button {
        WelcomeButton::AskMicrophone => TextKey::WelcomeAllowMicrophone,
        WelcomeButton::OpenMicrophoneSettings => TextKey::SettingsMicrophoneSettings,
        WelcomeButton::OpenAccessibilitySettings => TextKey::SettingsAccessibilitySettings,
    }
}

/// Le texte d'un message sous le contrôle « Raccourci ».
#[must_use]
pub const fn shortcut_notice_text(notice: ShortcutNotice) -> TextKey {
    match notice {
        ShortcutNotice::Refused(ShortcutRefusal::TypesText) => TextKey::ShortcutTypesText,
        ShortcutNotice::Refused(ShortcutRefusal::SpecialKeyAlone) => {
            TextKey::ShortcutSpecialKeyAlone
        }
        ShortcutNotice::Refused(ShortcutRefusal::NotAShortcut) => TextKey::ShortcutNotAShortcut,
        ShortcutNotice::Refused(ShortcutRefusal::TakenByMacos) => TextKey::ShortcutTakenByMacos,
        ShortcutNotice::SaveFailed => TextKey::SaveFailed,
    }
}

/// Le texte d'un message sous la case « Lancer à l'ouverture de session ».
#[must_use]
pub const fn launch_at_login_notice_text(notice: LaunchAtLoginNotice) -> TextKey {
    match notice {
        LaunchAtLoginNotice::EnableFailed => TextKey::EnableLaunchAtLoginFailed,
        LaunchAtLoginNotice::DisableFailed => TextKey::DisableLaunchAtLoginFailed,
    }
}

/// Les modificateurs d'un événement clavier d'AppKit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
// exception: clippy::struct_excessive_bools — un booléen par touche de modificateur, comme les indicateurs d'AppKit — revoir: 2027-03-01
#[expect(
    clippy::struct_excessive_bools,
    reason = "un booléen par touche de modificateur, comme les indicateurs d'AppKit"
)]
pub struct KeyFlags {
    /// ⌘
    pub command: bool,
    /// ⇧
    pub shift: bool,
    /// ⌥
    pub option: bool,
    /// ⌃
    pub control: bool,
    /// Verrouillage des majuscules (ignoré).
    pub caps_lock: bool,
}

/// Une action d'édition standard ou la fermeture de la fenêtre.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StandardKeyAction {
    /// ⌘A
    SelectAll,
    /// ⌘C
    Copy,
    /// ⌘V
    Paste,
    /// ⌘X
    Cut,
    /// ⌘Z
    Undo,
    /// ⇧⌘Z
    Redo,
    /// ⌘W
    Close,
}

impl StandardKeyAction {
    /// Le sélecteur d'AppKit qui fait l'action, envoyé à la chaîne des répondeurs.
    #[must_use]
    pub const fn selector(self) -> &'static str {
        match self {
            Self::SelectAll => "selectAll:",
            Self::Copy => "copy:",
            Self::Paste => "paste:",
            Self::Cut => "cut:",
            Self::Undo => "undo:",
            Self::Redo => "redo:",
            Self::Close => "performClose:",
        }
    }
}

/// L'action d'un équivalent clavier des Réglages, d'après `charactersIgnoringModifiers` et les modificateurs : ⌘A,
/// ⌘C, ⌘V, ⌘X, ⌘Z, ⇧⌘Z, ⌘W ; tout autre geste n'en a aucune. Casse et verrouillage des majuscules ignorés,
/// modificateurs exacts.
#[must_use]
pub fn standard_key_action(characters: &str, flags: KeyFlags) -> Option<StandardKeyAction> {
    if !flags.command || flags.option || flags.control {
        return None;
    }
    let mut chars = characters.chars().flat_map(char::to_lowercase);
    let (Some(character), None) = (chars.next(), chars.next()) else {
        return None;
    };
    match (character, flags.shift) {
        ('a', false) => Some(StandardKeyAction::SelectAll),
        ('c', false) => Some(StandardKeyAction::Copy),
        ('v', false) => Some(StandardKeyAction::Paste),
        ('x', false) => Some(StandardKeyAction::Cut),
        ('z', false) => Some(StandardKeyAction::Undo),
        ('z', true) => Some(StandardKeyAction::Redo),
        ('w', false) => Some(StandardKeyAction::Close),
        _ => None,
    }
}
