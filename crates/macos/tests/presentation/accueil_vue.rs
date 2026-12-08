//! Ce que montre l'accueil, sans fenêtre (`welcome_presentation`) : phrases exactes des vues du domaine, conclusion
//! formée avec le libellé du contrôle « Raccourci » des Réglages dans les six langues, annonces de VoiceOver, focus
//! après une mise à jour, touches jetées ou traitées par la fenêtre.

use domain::interface_language::InterfaceLanguage;
use domain::keyboard::SYNTHETIC_KEY_TAG;
use domain::permission::{AccessibilityState, PermissionState, Permissions};
use domain::shortcut::{DEFAULT_SHORTCUT, DictationShortcut};
use domain::welcome::{AccessibilityHistory, Conclusion, WelcomeButton, WelcomeView, welcome_view};
use macos::key_events::is_dictation_keystroke;
use macos::settings_presentation::shortcut_label;
use macos::settings_presentation::{KeyFlags, StandardKeyAction, standard_key_action};
use macos::texts::{TextKey, Texts};
use macos::welcome_presentation::{
    Announcement, ButtonRow, FocusChange, WelcomeTexts, button_text, conclusion_text,
    focus_after_show, welcome_announcements, welcome_texts,
};

fn texts(language: InterfaceLanguage) -> Texts {
    Texts::new(language).unwrap_or_else(|e| panic!("{e}"))
}

fn french() -> Texts {
    texts(InterfaceLanguage::French)
}

fn shortcut(text: &str) -> DictationShortcut {
    DictationShortcut::from_stored(text).unwrap_or_else(|| panic!("{text}"))
}

const fn permissions(
    microphone: PermissionState,
    accessibility: AccessibilityState,
) -> Permissions {
    Permissions {
        microphone,
        accessibility,
    }
}

const ALL_GRANTED: Permissions = permissions(PermissionState::Granted, AccessibilityState::Granted);
const NOTHING_GRANTED: Permissions =
    permissions(PermissionState::NeverAsked, AccessibilityState::NotGranted);
const MICROPHONE_ONLY: Permissions =
    permissions(PermissionState::Granted, AccessibilityState::NotGranted);
const ACCESSIBILITY_ONLY: Permissions =
    permissions(PermissionState::NeverAsked, AccessibilityState::Granted);
const MICROPHONE_REFUSED: Permissions =
    permissions(PermissionState::Refused, AccessibilityState::NotGranted);

fn view(permissions: Permissions) -> WelcomeView {
    welcome_view(
        &permissions,
        AccessibilityHistory::NeverGranted,
        &DEFAULT_SHORTCUT,
    )
}

fn ready(chosen: &str) -> WelcomeView {
    welcome_view(
        &ALL_GRANTED,
        AccessibilityHistory::NeverGranted,
        &shortcut(chosen),
    )
}

const MICROPHONE_GRANTED: &str = "Micro : accordée. Pour entendre votre voix.";
const MICROPHONE_NOT_GRANTED: &str = "Micro : non accordée. Pour entendre votre voix.";
const ACCESSIBILITY_GRANTED: &str = "Accessibilité : accordée. Pour écrire le texte et reconnaître le raccourci \
                                     de dictée dans les autres applications.";
const ACCESSIBILITY_NOT_GRANTED: &str = "Accessibilité : non accordée. Pour écrire le texte et reconnaître le \
                                         raccourci de dictée dans les autres applications.";

// @spec accueil.montrer-au-lancement.les-deux-manquantes
#[test]
fn with_nothing_granted_both_rows_show_their_sentence_and_button_and_no_conclusion() {
    assert_eq!(
        welcome_texts(&view(NOTHING_GRANTED), &french()),
        WelcomeTexts {
            microphone: MICROPHONE_NOT_GRANTED.to_owned(),
            microphone_button: Some("Autoriser le micro".to_owned()),
            accessibility: ACCESSIBILITY_NOT_GRANTED.to_owned(),
            accessibility_button: Some("Ouvrir les réglages d'accessibilité".to_owned()),
            new_version: None,
            conclusion: None,
        }
    );
}

// @spec accueil.guider.etats
#[test]
fn a_granted_microphone_and_a_missing_accessibility_show_their_exact_sentences() {
    let shown = welcome_texts(&view(MICROPHONE_ONLY), &french());

    assert_eq!(shown.microphone, MICROPHONE_GRANTED);
    assert_eq!(shown.microphone_button, None);
    assert_eq!(shown.accessibility, ACCESSIBILITY_NOT_GRANTED);
}

// @spec accueil.guider.etats-inverses
// @spec accueil.guider.micro-refuse
#[test]
fn a_refused_microphone_and_a_granted_accessibility_show_their_exact_sentences() {
    let refused = permissions(PermissionState::Refused, AccessibilityState::Granted);

    let shown = welcome_texts(&view(refused), &french());

    assert_eq!(shown.microphone, MICROPHONE_NOT_GRANTED);
    assert_eq!(
        shown.microphone_button.as_deref(),
        Some("Ouvrir les réglages du micro")
    );
    assert_eq!(shown.accessibility, ACCESSIBILITY_GRANTED);
    assert_eq!(shown.accessibility_button, None);
}

// @spec accueil.nouvelle-version.message
#[test]
fn the_new_version_notice_shows_its_exact_sentence() {
    let notice = welcome_view(
        &MICROPHONE_ONLY,
        AccessibilityHistory::GrantedBefore,
        &DEFAULT_SHORTCUT,
    );

    assert_eq!(
        welcome_texts(&notice, &french()).new_version.as_deref(),
        Some("Nouvelle version : désactivez puis réactivez MALOREAN_VOX dans Accessibilité.")
    );
}

// @spec accueil.conclure.pret
// @spec accueil.conclure.raccourci-choisi
// @spec accueil.conclure.combinaison
// @spec accueil.conclure.touche-seule
// @spec accueil.conclure.raccourci-le-plus-long
#[test]
fn the_conclusion_says_tap_for_a_single_key_and_press_otherwise() {
    let cases = [
        (
            "Cmd droite",
            "Tout est prêt : tapotez ⌘ droite pour dicter.",
        ),
        ("F5", "Tout est prêt : pressez F5 pour dicter."),
        ("Ctrl+Shift+D", "Tout est prêt : pressez ⌃⇧D pour dicter."),
        (
            "Option gauche",
            "Tout est prêt : tapotez ⌥ gauche pour dicter.",
        ),
        (
            "Ctrl+Option+Shift+Cmd+F5",
            "Tout est prêt : pressez ⌃⌥⇧⌘F5 pour dicter.",
        ),
    ];
    for (chosen, said) in cases {
        let shown = welcome_texts(&ready(chosen), &french());
        assert_eq!(shown.conclusion.as_deref(), Some(said), "{chosen}");
        assert_eq!(shown.microphone, MICROPHONE_GRANTED);
        assert_eq!(shown.accessibility, ACCESSIBILITY_GRANTED);
        assert_eq!(shown.microphone_button, None);
        assert_eq!(shown.accessibility_button, None);
    }
}

#[test]
fn a_named_key_or_an_arrow_in_the_conclusion_is_written_as_in_the_settings() {
    let cases = [
        (
            "Shift+Cmd+Space",
            "Tout est prêt : pressez ⇧⌘Espace pour dicter.",
        ),
        (
            "Ctrl+Return",
            "Tout est prêt : pressez ⌃Retour pour dicter.",
        ),
        ("Ctrl+Tab", "Tout est prêt : pressez ⌃Tab pour dicter."),
        ("Ctrl+Escape", "Tout est prêt : pressez ⌃Échap pour dicter."),
        ("Ctrl+Delete", "Tout est prêt : pressez ⌃Suppr pour dicter."),
        ("Ctrl+Left", "Tout est prêt : pressez ⌃← pour dicter."),
        ("Ctrl+Right", "Tout est prêt : pressez ⌃→ pour dicter."),
        ("Ctrl+Up", "Tout est prêt : pressez ⌃↑ pour dicter."),
        ("Ctrl+Down", "Tout est prêt : pressez ⌃↓ pour dicter."),
        ("Cmd+,", "Tout est prêt : pressez ⌘, pour dicter."),
    ];
    for (chosen, said) in cases {
        assert_eq!(
            welcome_texts(&ready(chosen), &french())
                .conclusion
                .as_deref(),
            Some(said),
            "{chosen}"
        );
    }
}

// @spec interface.parler-la-langue-du-mac.conclusion-avec-le-raccourci
#[test]
fn the_longest_shortcut_appears_once_as_is_in_the_conclusion_of_each_language() {
    for language in InterfaceLanguage::ALL {
        let conclusion = welcome_texts(&ready("Ctrl+Option+Shift+Cmd+F5"), &texts(language))
            .conclusion
            .unwrap_or_default();
        let tag = language.tag();
        assert_eq!(
            conclusion.matches("⌃⌥⇧⌘F5").count(),
            1,
            "{conclusion} ({tag})"
        );
        for mark in ["%@", "{}", "{", "}", "$"] {
            assert!(!conclusion.contains(mark), "{conclusion} ({tag})");
        }
    }
}

// @spec interface.parler-la-langue-du-mac.conclusion-comme-les-reglages
#[test]
fn the_conclusion_holds_the_label_of_the_settings_shortcut_control_once() {
    for language in InterfaceLanguage::ALL {
        let texts = texts(language);
        for chosen in [
            "Cmd droite",
            "Option gauche",
            "F5",
            "Ctrl+Option+Shift+Cmd+F5",
        ] {
            let label = shortcut_label(&shortcut(chosen), &texts);
            let conclusion = welcome_texts(&ready(chosen), &texts)
                .conclusion
                .unwrap_or_default();
            assert!(!label.is_empty());
            assert_eq!(
                conclusion.matches(label.as_str()).count(),
                1,
                "{conclusion} ({})",
                language.tag()
            );
        }
    }
    let default = ready("Cmd droite");
    assert_eq!(
        welcome_texts(&default, &texts(InterfaceLanguage::English))
            .conclusion
            .as_deref(),
        Some("All set: tap Right ⌘ to dictate.")
    );
    assert_eq!(
        welcome_texts(&default, &texts(InterfaceLanguage::Italian))
            .conclusion
            .as_deref(),
        Some("Tutto pronto: premi brevemente ⌘ destro per dettare.")
    );
}

#[test]
fn each_button_has_its_own_text() {
    assert_eq!(
        button_text(WelcomeButton::AskMicrophone),
        TextKey::WelcomeAllowMicrophone
    );
    assert_eq!(
        button_text(WelcomeButton::OpenMicrophoneSettings),
        TextKey::WelcomeOpenMicrophoneSettings
    );
    assert_eq!(
        button_text(WelcomeButton::OpenAccessibilitySettings),
        TextKey::WelcomeOpenAccessibilitySettings
    );
}

#[test]
fn an_empty_conclusion_has_no_text() {
    assert_eq!(conclusion_text(&Conclusion::Empty, &french()), None);
}

#[test]
fn each_row_gives_its_own_button_and_the_other_row() {
    let first = view(NOTHING_GRANTED);

    assert_eq!(
        ButtonRow::Microphone.button(&first.section()),
        Some(WelcomeButton::AskMicrophone)
    );
    assert_eq!(
        ButtonRow::Accessibility.button(&first.section()),
        Some(WelcomeButton::OpenAccessibilitySettings)
    );
    assert_eq!(
        ButtonRow::Microphone.button(&view(MICROPHONE_ONLY).section()),
        None
    );
    assert_eq!(ButtonRow::Microphone.other(), ButtonRow::Accessibility);
    assert_eq!(ButtonRow::Accessibility.other(), ButtonRow::Microphone);
}

// @spec accueil.guider.focus-apres-mise-a-jour
#[test]
fn a_hidden_button_hands_the_focus_to_the_other_visible_button_or_to_nothing() {
    // Dans l'ordre des cas du critère.
    assert_eq!(
        focus_after_show(
            Some(ButtonRow::Microphone),
            &view(MICROPHONE_ONLY).section()
        ),
        FocusChange::Move(ButtonRow::Accessibility)
    );
    assert_eq!(
        focus_after_show(
            Some(ButtonRow::Accessibility),
            &view(ACCESSIBILITY_ONLY).section()
        ),
        FocusChange::Move(ButtonRow::Microphone)
    );
    assert_eq!(
        focus_after_show(Some(ButtonRow::Accessibility), &view(ALL_GRANTED).section()),
        FocusChange::Clear
    );
    assert_eq!(
        focus_after_show(
            Some(ButtonRow::Microphone),
            &view(MICROPHONE_REFUSED).section()
        ),
        FocusChange::Keep
    );
    assert_eq!(
        focus_after_show(
            Some(ButtonRow::Accessibility),
            &view(MICROPHONE_ONLY).section()
        ),
        FocusChange::Keep
    );
    assert_eq!(
        focus_after_show(None, &view(ALL_GRANTED).section()),
        FocusChange::Keep
    );
}

#[test]
fn nothing_is_announced_at_opening() {
    assert_eq!(welcome_announcements(None, &view(MICROPHONE_ONLY)), []);
}

#[test]
fn a_row_whose_state_changes_is_announced_then_the_conclusion_that_appears() {
    assert_eq!(
        welcome_announcements(Some(&view(NOTHING_GRANTED)), &view(MICROPHONE_ONLY)),
        [Announcement::Microphone]
    );
    assert_eq!(
        welcome_announcements(Some(&view(MICROPHONE_ONLY)), &view(ALL_GRANTED)),
        [Announcement::Accessibility, Announcement::Conclusion]
    );
    assert_eq!(
        welcome_announcements(Some(&view(NOTHING_GRANTED)), &view(ALL_GRANTED)),
        [
            Announcement::Microphone,
            Announcement::Accessibility,
            Announcement::Conclusion
        ]
    );
}

#[test]
fn a_changed_conclusion_is_announced_and_a_changed_button_alone_is_not() {
    assert_eq!(
        welcome_announcements(Some(&ready("Cmd droite")), &ready("F5")),
        [Announcement::Conclusion]
    );
    assert_eq!(
        welcome_announcements(Some(&view(NOTHING_GRANTED)), &view(MICROPHONE_REFUSED)),
        []
    );
    assert_eq!(welcome_announcements(Some(&ready("F5")), &ready("F5")), []);
}

// @spec accueil.guider.frappe-de-la-dictee
#[test]
fn only_a_keystroke_marked_by_the_dictation_is_thrown_away() {
    assert!(is_dictation_keystroke(SYNTHETIC_KEY_TAG));
    assert!(!is_dictation_keystroke(0));
    assert!(!is_dictation_keystroke(SYNTHETIC_KEY_TAG + 1));
}

/// Vrai si `characters` avec ces modificateurs ferme l'accueil : seul ⌘W, partagé avec les Réglages.
fn closes_the_welcome(characters: &str, command: bool, shift: bool) -> bool {
    let flags = KeyFlags {
        command,
        shift,
        ..KeyFlags::default()
    };
    standard_key_action(characters, flags) == Some(StandardKeyAction::Close)
}

#[test]
fn only_command_w_closes_the_welcome() {
    assert!(closes_the_welcome("w", true, false));
    assert!(closes_the_welcome("W", true, false));
    assert!(!closes_the_welcome("w", false, false));
    assert!(!closes_the_welcome("w", true, true));
    assert!(!closes_the_welcome("q", true, false));
    assert!(!closes_the_welcome("ww", true, false));
    assert!(!closes_the_welcome("", true, false));
}
