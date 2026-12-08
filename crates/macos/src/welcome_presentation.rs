//! Ce que montre l'accueil, sans fenêtre : textes de la vue (phrase et bouton de chaque ligne, message de nouvelle
//! version, conclusion avec le raccourci mis en forme comme dans les Réglages), annonces de VoiceOver à une mise à
//! jour, place du focus quand un bouton disparaît, touches que la fenêtre jette ou traite. Aucune règle d'accueil
//! ici : la vue vient du domaine ; ces fonctions ne font que la traduire pour AppKit.

use crate::permission_presentation::sentence_text;
use crate::settings_presentation::shortcut_label;
use crate::texts::{Phrase, TextKey, Texts};
use domain::welcome::{Conclusion, NewVersionNotice, WelcomeButton, WelcomeView};

pub use crate::permission_presentation::{ButtonRow, FocusChange, focus_after_show};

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
            .get(sentence_text(ButtonRow::Microphone, view.microphone.state))
            .to_owned(),
        microphone_button: button(view.microphone.button),
        accessibility: texts
            .get(sentence_text(
                ButtonRow::Accessibility,
                view.accessibility.state,
            ))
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
