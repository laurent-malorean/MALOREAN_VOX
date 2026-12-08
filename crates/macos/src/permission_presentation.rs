//! Ce que partagent l'accueil et la section « Autorisations » des Réglages, sans fenêtre : les deux lignes (micro,
//! accessibilité), la phrase lue pour chaque état, la forme et la couleur de la pastille, la place du focus quand un
//! bouton disparaît, les lignes à annoncer à une mise à jour. Aucune règle d'autorisation ici : la section vient du
//! domaine (`PermissionsSection`) ; ces fonctions ne font que la traduire pour AppKit.

use crate::texts::TextKey;
use domain::welcome::{PermissionsSection, RowState, WelcomeButton};

/// Une ligne d'autorisation qui porte un bouton.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonRow {
    /// Ligne du micro.
    Microphone,
    /// Ligne de l'accessibilité.
    Accessibility,
}

impl ButtonRow {
    /// Les deux lignes, dans l'ordre de la fenêtre.
    pub const ALL: [Self; 2] = [Self::Microphone, Self::Accessibility];

    /// Le bouton de cette ligne dans `section` ; aucun si la ligne n'en montre pas.
    #[must_use]
    pub const fn button(self, section: &PermissionsSection) -> Option<WelcomeButton> {
        match self {
            Self::Microphone => section.microphone.button,
            Self::Accessibility => section.accessibility.button,
        }
    }

    /// L'état de cette ligne dans `section`.
    #[must_use]
    pub const fn state(self, section: &PermissionsSection) -> RowState {
        match self {
            Self::Microphone => section.microphone.state,
            Self::Accessibility => section.accessibility.state,
        }
    }

    /// L'autre ligne.
    #[must_use]
    pub const fn other(self) -> Self {
        match self {
            Self::Microphone => Self::Accessibility,
            Self::Accessibility => Self::Microphone,
        }
    }
}

/// La phrase d'état d'une ligne, la même dans l'accueil et dans les Réglages (lue par l'accessibilité).
#[must_use]
pub const fn sentence_text(row: ButtonRow, state: RowState) -> TextKey {
    match (row, state) {
        (ButtonRow::Microphone, RowState::Granted) => TextKey::WelcomeMicrophoneGranted,
        (ButtonRow::Microphone, RowState::NotGranted) => TextKey::WelcomeMicrophoneNotGranted,
        (ButtonRow::Accessibility, RowState::Granted) => TextKey::WelcomeAccessibilityGranted,
        (ButtonRow::Accessibility, RowState::NotGranted) => TextKey::WelcomeAccessibilityNotGranted,
    }
}

/// La couleur d'une pastille.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BadgeTint {
    /// Vert du système.
    Green,
    /// Orange du système.
    Orange,
}

/// La forme et la couleur de la pastille d'un état : la forme seule suffit à distinguer les deux états.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BadgeLook {
    /// Nom du symbole SF.
    pub symbol: &'static str,
    /// Couleur.
    pub tint: BadgeTint,
}

/// La pastille de `state` : coche verte (accordée) ou point d'exclamation orange (non accordée).
#[must_use]
pub const fn badge_look(state: RowState) -> BadgeLook {
    match state {
        RowState::Granted => BadgeLook {
            symbol: "checkmark.circle.fill",
            tint: BadgeTint::Green,
        },
        RowState::NotGranted => BadgeLook {
            symbol: "exclamationmark.circle.fill",
            tint: BadgeTint::Orange,
        },
    }
}

/// Ce que devient le focus quand une section est montrée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusChange {
    /// Le focus ne bouge pas.
    Keep,
    /// Le focus passe au bouton de cette ligne.
    Move(ButtonRow),
    /// Aucun élément n'a plus le focus.
    Clear,
}

/// Le focus après une mise à jour qui montre `next`, quand le bouton de `focused` a le focus (aucun : ni bouton ni
/// rien à faire). Un bouton qui reste visible garde le focus, même si son libellé change ; un bouton masqué le passe
/// au bouton de l'autre ligne s'il est visible, sinon à aucun élément.
#[must_use]
pub const fn focus_after_show(
    focused: Option<ButtonRow>,
    next: &PermissionsSection,
) -> FocusChange {
    let Some(row) = focused else {
        return FocusChange::Keep;
    };
    if row.button(next).is_some() {
        FocusChange::Keep
    } else if row.other().button(next).is_some() {
        FocusChange::Move(row.other())
    } else {
        FocusChange::Clear
    }
}

/// Les lignes à annoncer à une mise à jour qui passe de `previous` à `next`, dans l'ordre : une ligne dont l'état
/// change. Aucune à l'ouverture (`previous` absent) : VoiceOver lit déjà la fenêtre.
#[must_use]
pub fn section_announcements(
    previous: Option<&PermissionsSection>,
    next: &PermissionsSection,
) -> Vec<ButtonRow> {
    let Some(previous) = previous else {
        return Vec::new();
    };
    ButtonRow::ALL
        .into_iter()
        .filter(|row| row.state(previous) != row.state(next))
        .collect()
}

/// Les lignes que la fenêtre des Réglages annonce à une mise à jour : celles dont l'état change, seulement si les
/// Réglages sont visibles et si l'accueil ne l'est pas (visible, il annonce déjà : une annonce par changement, jamais
/// une par fenêtre). Aucune à l'ouverture (`previous` absent) ni fenêtre fermée.
#[must_use]
pub fn settings_announcements(
    settings_visible: bool,
    welcome_visible: bool,
    previous: Option<&PermissionsSection>,
    next: &PermissionsSection,
) -> Vec<ButtonRow> {
    if settings_visible && !welcome_visible {
        section_announcements(previous, next)
    } else {
        Vec::new()
    }
}
