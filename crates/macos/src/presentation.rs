//! Ce que montrent le panneau d'écoute, l'icône et le menu pour chaque vue décidée par le domaine. Aucune règle ici :
//! une simple correspondance, prouvée sans fenêtre.

use crate::accessibility_ids;
use crate::texts::TextKey;
use application::dictation_requests::DictationRequests;
use domain::dictation::{IconState, Notice, PanelView};

/// Le pictogramme montré à côté d'un texte du panneau d'écoute.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Glyph {
    /// Indicateur de chargement (préparation de la langue).
    Progress,
    /// Pictogramme d'avertissement (message).
    Warning,
}

/// Le contenu du panneau d'écoute.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelContent {
    /// Démarrage et écoute : barres du niveau du micro, avec le voyant en écoute seulement.
    Bars {
        /// Le voyant est présent.
        indicator: bool,
    },
    /// Préparation de la langue ou message : pictogramme et texte.
    Text {
        /// Pictogramme.
        glyph: Glyph,
        /// Texte.
        text: TextKey,
        /// Le texte est un « Message » (nommé pour l'accessibilité et annoncé par VoiceOver).
        message: bool,
    },
}

impl PanelContent {
    /// Le contenu pour `view` ; `None` pour un panneau caché.
    #[must_use]
    pub const fn of(view: PanelView) -> Option<Self> {
        match view {
            PanelView::Hidden => None,
            PanelView::Starting => Some(Self::Bars { indicator: false }),
            PanelView::Listening => Some(Self::Bars { indicator: true }),
            PanelView::Preparing => Some(Self::Text {
                glyph: Glyph::Progress,
                text: TextKey::Preparing,
                message: false,
            }),
            PanelView::Notice(notice) => Some(Self::Text {
                glyph: Glyph::Warning,
                text: notice_text(notice),
                message: true,
            }),
        }
    }
}

/// Le texte d'un message du panneau d'écoute.
#[must_use]
pub const fn notice_text(notice: Notice) -> TextKey {
    match notice {
        Notice::PreparationFailed => TextKey::PreparationFailed,
        Notice::DictationStopped => TextKey::DictationStopped,
        Notice::NoMicrophone => TextKey::NoMicrophone,
        Notice::SecureInputRefused => TextKey::SecureInputRefused,
        Notice::WriteFailed => TextKey::WriteFailed,
        Notice::WriteInterrupted => TextKey::WriteInterrupted,
    }
}

/// Ce qu'envoie un élément du menu de l'icône quand il est choisi.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuAction {
    /// « Démarrer la dictée »
    Start,
    /// « Arrêter la dictée »
    Stop,
    /// « Réglages… »
    OpenSettings,
    /// « Accueil »
    OpenWelcome,
    /// « Quitter »
    Quit,
}

impl MenuAction {
    /// Envoie la demande dans la file de la dictée.
    pub fn send(self, requests: &DictationRequests) {
        match self {
            Self::Start => requests.start(),
            Self::Stop => requests.stop(),
            Self::OpenSettings => requests.open_settings(),
            Self::OpenWelcome => requests.open_welcome(),
            Self::Quit => requests.quit(),
        }
    }
}

/// Une ligne du menu de l'icône.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusMenuEntry {
    /// Un élément qu'on choisit.
    Item {
        /// Identifiant d'accessibilité (`accessibility_ids`).
        id: &'static str,
        /// Libellé.
        label: TextKey,
        /// Ce qu'il envoie.
        action: MenuAction,
    },
    /// Un séparateur.
    Separator,
}

/// Le menu de l'icône pour `state`, dans l'ordre : l'élément de la dictée, séparateur, « Réglages… », « Accueil »,
/// séparateur, « Quitter ». Seule description du menu ; seul le premier élément dépend de l'état.
#[must_use]
pub const fn status_menu_entries(state: IconState) -> [StatusMenuEntry; 6] {
    let look = IconLook::of(state);
    [
        StatusMenuEntry::Item {
            id: accessibility_ids::MENU_DICTATE,
            label: look.menu_label,
            action: look.menu_action,
        },
        StatusMenuEntry::Separator,
        StatusMenuEntry::Item {
            id: accessibility_ids::MENU_SETTINGS,
            label: TextKey::MenuSettings,
            action: MenuAction::OpenSettings,
        },
        StatusMenuEntry::Item {
            id: accessibility_ids::MENU_WELCOME,
            label: TextKey::MenuWelcome,
            action: MenuAction::OpenWelcome,
        },
        StatusMenuEntry::Separator,
        StatusMenuEntry::Item {
            id: accessibility_ids::MENU_QUIT,
            label: TextKey::MenuQuit,
            action: MenuAction::Quit,
        },
    ]
}

/// L'aspect de l'icône et de l'élément du menu pour un état de l'icône.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IconLook {
    /// Nom du symbole système de l'icône.
    pub symbol: &'static str,
    /// Description accessible de l'icône.
    pub description: TextKey,
    /// Libellé de l'élément du menu.
    pub menu_label: TextKey,
    /// Ce que l'élément du menu envoie.
    pub menu_action: MenuAction,
}

impl IconLook {
    /// L'aspect pour `state`.
    #[must_use]
    pub const fn of(state: IconState) -> Self {
        match state {
            IconState::Idle => Self {
                symbol: "mic",
                description: TextKey::IconIdle,
                menu_label: TextKey::MenuStart,
                menu_action: MenuAction::Start,
            },
            IconState::Dictating => Self {
                symbol: "mic.and.signal.meter.fill",
                description: TextKey::IconDictating,
                menu_label: TextKey::MenuStop,
                menu_action: MenuAction::Stop,
            },
        }
    }
}
