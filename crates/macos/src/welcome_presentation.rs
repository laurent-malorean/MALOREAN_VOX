//! Ce que montre l'accueil, sans fenêtre : textes de la vue (phrase et bouton de chaque ligne, message de nouvelle
//! version, conclusion avec le raccourci mis en forme comme dans les Réglages), annonces de VoiceOver à une mise à
//! jour, place du focus quand un bouton disparaît, touches que la fenêtre jette ou traite. Aucune règle d'accueil
//! ici : la vue vient du domaine ; ces fonctions ne font que la traduire pour AppKit.

use crate::settings_presentation::shortcut_label;
use crate::texts::{Phrase, TextKey, Texts};
use domain::keyboard::SYNTHETIC_KEY_TAG;
use domain::welcome::{Conclusion, NewVersionNotice, RowState, WelcomeButton, WelcomeView};

/// Les textes d'une vue de l'accueil.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WelcomeTexts {
    /// Phrase d'état du micro.
    pub microphone: String,
    /// Libellé du bouton du micro ; aucun si la ligne n'a pas de bouton.
    pub microphone_button: Option<String>,
    /// Phrase d'état de l'accessibilité.
    pub accessibility: String,
    /// Libellé du bouton de l'accessibilité ; aucun si la ligne n'a pas de bouton.
    pub accessibility_button: Option<String>,
    /// Message de nouvelle version ; aucun s'il est absent.
    pub new_version: Option<String>,
    /// Conclusion ; aucune tant qu'une autorisation manque.
    pub conclusion: Option<String>,
}

/// Les textes de `view` dans la langue de `texts`.
#[must_use]
pub fn welcome_texts(view: &WelcomeView, texts: &Texts) -> WelcomeTexts {
    let button = |button: Option<WelcomeButton>| {
        button.map(|button| texts.get(button_text(button)).to_owned())
    };
    WelcomeTexts {
        microphone: texts
            .get(match view.microphone.state {
                RowState::Granted => TextKey::WelcomeMicrophoneGranted,
                RowState::NotGranted => TextKey::WelcomeMicrophoneNotGranted,
            })
            .to_owned(),
        microphone_button: button(view.microphone.button),
        accessibility: texts
            .get(match view.accessibility.state {
                RowState::Granted => TextKey::WelcomeAccessibilityGranted,
                RowState::NotGranted => TextKey::WelcomeAccessibilityNotGranted,
            })
            .to_owned(),
        accessibility_button: button(view.accessibility.button),
        new_version: match view.new_version {
            NewVersionNotice::Hidden => None,
            NewVersionNotice::Shown => Some(texts.get(TextKey::WelcomeNewVersion).to_owned()),
        },
        conclusion: conclusion_text(&view.conclusion, texts),
    }
}

/// Le texte du bouton `button`.
#[must_use]
pub const fn button_text(button: WelcomeButton) -> TextKey {
    match button {
        WelcomeButton::AskMicrophone => TextKey::WelcomeAllowMicrophone,
        WelcomeButton::OpenMicrophoneSettings => TextKey::WelcomeOpenMicrophoneSettings,
        WelcomeButton::OpenAccessibilitySettings => TextKey::WelcomeOpenAccessibilitySettings,
    }
}

/// La conclusion `conclusion`, raccourci mis en forme par `shortcut_label` ; aucune si elle est vide.
#[must_use]
pub fn conclusion_text(conclusion: &Conclusion, texts: &Texts) -> Option<String> {
    match conclusion {
        Conclusion::Empty => None,
        Conclusion::Tap(shortcut) => Some(texts.phrase(Phrase::ConclusionTap {
            shortcut: &shortcut_label(shortcut, texts),
        })),
        Conclusion::Press(shortcut) => Some(texts.phrase(Phrase::ConclusionPress {
            shortcut: &shortcut_label(shortcut, texts),
        })),
    }
}

/// Une ligne de l'accueil qui porte un bouton.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonRow {
    /// Ligne du micro.
    Microphone,
    /// Ligne de l'accessibilité.
    Accessibility,
}

impl ButtonRow {
    /// Le bouton de cette ligne dans `view` ; aucun si la ligne n'en montre pas.
    #[must_use]
    pub const fn button(self, view: &WelcomeView) -> Option<WelcomeButton> {
        match self {
            Self::Microphone => view.microphone.button,
            Self::Accessibility => view.accessibility.button,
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

/// Ce que devient le focus quand une vue est montrée.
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
pub const fn focus_after_show(focused: Option<ButtonRow>, next: &WelcomeView) -> FocusChange {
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

/// Un élément de l'accueil à annoncer par VoiceOver.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Announcement {
    /// La phrase du micro.
    Microphone,
    /// La phrase de l'accessibilité.
    Accessibility,
    /// La conclusion.
    Conclusion,
}

/// Les annonces d'une mise à jour qui passe de `previous` à `next`, dans l'ordre (lignes, puis conclusion) : une
/// ligne dont l'état change, une conclusion qui apparaît ou change. Aucune à l'ouverture (`previous` absent) :
/// VoiceOver lit déjà la fenêtre.
#[must_use]
pub fn welcome_announcements(
    previous: Option<&WelcomeView>,
    next: &WelcomeView,
) -> Vec<Announcement> {
    let Some(previous) = previous else {
        return Vec::new();
    };
    [
        (
            previous.microphone.state != next.microphone.state,
            Announcement::Microphone,
        ),
        (
            previous.accessibility.state != next.accessibility.state,
            Announcement::Accessibility,
        ),
        (
            previous.conclusion != next.conclusion && next.conclusion != Conclusion::Empty,
            Announcement::Conclusion,
        ),
    ]
    .into_iter()
    .filter_map(|(changed, announcement)| changed.then_some(announcement))
    .collect()
}

/// Vrai pour une frappe simulée par l'écriture de la dictée (marque `SYNTHETIC_KEY_TAG` dans les données de la
/// source de l'événement) : l'accueil n'a aucun champ de texte, il la jette.
#[must_use]
pub const fn is_dictation_keystroke(source_user_data: i64) -> bool {
    source_user_data == SYNTHETIC_KEY_TAG
}

/// Vrai pour ⌘W, seul équivalent clavier de l'accueil (fermer la fenêtre) : `characters` sans modificateurs, ⌘
/// pressé et aucun autre modificateur. Casse ignorée.
#[must_use]
pub fn is_close_key(characters: &str, command: bool, other_modifiers: bool) -> bool {
    command && !other_modifiers && characters.eq_ignore_ascii_case("w")
}
