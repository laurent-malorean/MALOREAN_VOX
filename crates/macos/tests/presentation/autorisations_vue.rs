//! La section « Autorisations » des Réglages, décrite sans fenêtre : texte de l'état et du bouton de chaque ligne,
//! phrase lue par l'accessibilité, forme de la pastille, focus après une mise à jour, annonces, noms accessibles
//! uniques (doc/specs/reglages-autorisations.md, `reglages.montrer-les-autorisations.etat-sans-la-couleur`,
//! `reglages.autorisations-accessibles.*`).

use domain::interface_language::InterfaceLanguage;
use domain::permission::{AccessibilityState, PermissionState, Permissions};
use domain::welcome::{
    AccessibilityHistory, PermissionsSection, RowState, WelcomeButton, permissions_section,
};
use macos::accessibility_ids;
use macos::permission_presentation::{
    BadgeTint, ButtonRow, FocusChange, badge_look, focus_after_show, section_announcements,
    sentence_text, settings_announcements,
};
use macos::settings_presentation::{row_name_text, settings_button_text, state_text};
use macos::texts::{TextKey, Texts};

fn texts(language: InterfaceLanguage) -> Texts {
    Texts::new(language).unwrap_or_else(|e| panic!("{e}"))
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

fn section(permissions: Permissions) -> PermissionsSection {
    permissions_section(&permissions, AccessibilityHistory::NeverGranted)
}

const ALL_GRANTED: Permissions = permissions(PermissionState::Granted, AccessibilityState::Granted);
const NOTHING_GRANTED: Permissions =
    permissions(PermissionState::NeverAsked, AccessibilityState::NotGranted);
const MICROPHONE_ONLY: Permissions =
    permissions(PermissionState::Granted, AccessibilityState::NotGranted);
const ACCESSIBILITY_ONLY: Permissions =
    permissions(PermissionState::NeverAsked, AccessibilityState::Granted);
const MICROPHONE_REFUSED: Permissions =
    permissions(PermissionState::Refused, AccessibilityState::Granted);

#[test]
fn each_row_has_its_name_and_its_state_text_by_row_and_by_state() {
    assert_eq!(
        row_name_text(ButtonRow::Microphone),
        TextKey::SettingsMicrophoneAccess
    );
    assert_eq!(
        row_name_text(ButtonRow::Accessibility),
        TextKey::SettingsAccessibility
    );
    assert_eq!(
        state_text(ButtonRow::Microphone, RowState::Granted),
        TextKey::SettingsStateGranted
    );
    assert_eq!(
        state_text(ButtonRow::Microphone, RowState::NotGranted),
        TextKey::SettingsStateNotGranted
    );
    assert_eq!(
        state_text(ButtonRow::Accessibility, RowState::Granted),
        TextKey::SettingsAccessibilityStateGranted
    );
    assert_eq!(
        state_text(ButtonRow::Accessibility, RowState::NotGranted),
        TextKey::SettingsAccessibilityStateNotGranted
    );
}

#[test]
fn each_button_has_its_text_the_ask_button_being_the_one_of_the_welcome() {
    assert_eq!(
        settings_button_text(WelcomeButton::AskMicrophone),
        TextKey::WelcomeAllowMicrophone
    );
    assert_eq!(
        settings_button_text(WelcomeButton::OpenMicrophoneSettings),
        TextKey::SettingsMicrophoneSettings
    );
    assert_eq!(
        settings_button_text(WelcomeButton::OpenAccessibilitySettings),
        TextKey::SettingsAccessibilitySettings
    );
}

// @spec reglages.autorisations-accessibles.phrases-non-accordees
#[test]
fn the_sentence_of_each_row_is_the_one_of_the_welcome_for_its_state() {
    assert_eq!(
        sentence_text(ButtonRow::Microphone, RowState::Granted),
        TextKey::WelcomeMicrophoneGranted
    );
    assert_eq!(
        sentence_text(ButtonRow::Microphone, RowState::NotGranted),
        TextKey::WelcomeMicrophoneNotGranted
    );
    assert_eq!(
        sentence_text(ButtonRow::Accessibility, RowState::Granted),
        TextKey::WelcomeAccessibilityGranted
    );
    assert_eq!(
        sentence_text(ButtonRow::Accessibility, RowState::NotGranted),
        TextKey::WelcomeAccessibilityNotGranted
    );
    let fr = texts(InterfaceLanguage::French);
    assert_eq!(
        fr.get(sentence_text(ButtonRow::Microphone, RowState::NotGranted)),
        "Micro : non accordée. Pour entendre votre voix."
    );
}

// @spec reglages.montrer-les-autorisations.etat-sans-la-couleur
#[test]
fn the_two_states_of_each_row_differ_by_the_badge_shape_and_the_state_text_not_only_by_the_color() {
    let granted = badge_look(RowState::Granted);
    let missing = badge_look(RowState::NotGranted);
    assert_eq!(granted.symbol, "checkmark.circle.fill");
    assert_eq!(missing.symbol, "exclamationmark.circle.fill");
    assert_ne!(granted.symbol, missing.symbol, "la forme diffère");
    assert_eq!(granted.tint, BadgeTint::Green);
    assert_eq!(missing.tint, BadgeTint::Orange);
    for language in InterfaceLanguage::ALL {
        let texts = texts(language);
        for row in [ButtonRow::Microphone, ButtonRow::Accessibility] {
            assert_ne!(
                texts.get(state_text(row, RowState::Granted)),
                texts.get(state_text(row, RowState::NotGranted)),
                "{row:?} en {}",
                language.tag()
            );
            assert_ne!(
                texts.get(sentence_text(row, RowState::Granted)),
                texts.get(sentence_text(row, RowState::NotGranted)),
            );
        }
    }
}

#[test]
fn each_row_gives_its_own_button_and_the_other_row() {
    let first = section(NOTHING_GRANTED);

    assert_eq!(
        ButtonRow::Microphone.button(&first),
        Some(WelcomeButton::AskMicrophone)
    );
    assert_eq!(
        ButtonRow::Accessibility.button(&first),
        Some(WelcomeButton::OpenAccessibilitySettings)
    );
    assert_eq!(
        ButtonRow::Microphone.button(&section(MICROPHONE_ONLY)),
        None
    );
    assert_eq!(ButtonRow::Microphone.other(), ButtonRow::Accessibility);
    assert_eq!(ButtonRow::Accessibility.other(), ButtonRow::Microphone);
}

// @spec reglages.autorisations-accessibles.focus-apres-mise-a-jour
#[test]
fn a_hidden_button_hands_the_focus_to_the_other_visible_button_or_to_nothing() {
    // Dans l'ordre des cas du critère : micro accordé, accessibilité non accordée ; puis les deux accordées ; puis
    // le focus sur la ligne accessibilité et seul le bouton du micro retiré.
    assert_eq!(
        focus_after_show(Some(ButtonRow::Microphone), &section(MICROPHONE_ONLY)),
        FocusChange::Move(ButtonRow::Accessibility)
    );
    assert_eq!(
        focus_after_show(Some(ButtonRow::Microphone), &section(ALL_GRANTED)),
        FocusChange::Clear
    );
    assert_eq!(
        focus_after_show(Some(ButtonRow::Accessibility), &section(NOTHING_GRANTED)),
        FocusChange::Keep
    );
    assert_eq!(
        focus_after_show(Some(ButtonRow::Accessibility), &section(ACCESSIBILITY_ONLY)),
        FocusChange::Move(ButtonRow::Microphone)
    );
    assert_eq!(
        focus_after_show(Some(ButtonRow::Microphone), &section(MICROPHONE_REFUSED)),
        FocusChange::Keep,
        "un bouton qui reste visible garde le focus, même si son libellé change"
    );
    assert_eq!(
        focus_after_show(None, &section(ALL_GRANTED)),
        FocusChange::Keep
    );
}

// @spec reglages.autorisations-accessibles.annonces
#[test]
fn only_a_row_whose_state_changes_is_announced_and_nothing_at_opening() {
    assert_eq!(section_announcements(None, &section(MICROPHONE_ONLY)), []);
    assert_eq!(
        section_announcements(Some(&section(NOTHING_GRANTED)), &section(MICROPHONE_ONLY)),
        [ButtonRow::Microphone]
    );
    assert_eq!(
        section_announcements(Some(&section(MICROPHONE_ONLY)), &section(ALL_GRANTED)),
        [ButtonRow::Accessibility]
    );
    assert_eq!(
        section_announcements(Some(&section(NOTHING_GRANTED)), &section(ALL_GRANTED)),
        [ButtonRow::Microphone, ButtonRow::Accessibility]
    );
    assert_eq!(
        section_announcements(Some(&section(NOTHING_GRANTED)), &section(NOTHING_GRANTED)),
        []
    );
    assert_eq!(
        section_announcements(
            Some(&section(NOTHING_GRANTED)),
            &section(permissions(
                PermissionState::Refused,
                AccessibilityState::NotGranted
            ))
        ),
        [],
        "un bouton qui change seul n'est pas annoncé"
    );
}

// @spec reglages.autorisations-accessibles.annonces
#[test]
fn the_settings_announce_a_change_only_when_visible_and_alone_to_do_it() {
    let before = section(NOTHING_GRANTED);
    let after = section(MICROPHONE_ONLY);

    // Réglages visibles, accueil caché : l'annonce de la ligne du micro, une seule.
    assert_eq!(
        settings_announcements(true, false, Some(&before), &after),
        [ButtonRow::Microphone]
    );
    // Réglages fermés : jamais.
    assert_eq!(
        settings_announcements(false, false, Some(&after), &section(ALL_GRANTED)),
        []
    );
    // L'accueil, visible, annonce déjà : une seule annonce, pas une par fenêtre.
    assert_eq!(
        settings_announcements(true, true, Some(&before), &after),
        []
    );
    // À l'ouverture (aucune section avant) : jamais.
    assert_eq!(settings_announcements(true, false, None, &after), []);
}

// @spec reglages.autorisations-accessibles.noms-des-boutons
#[test]
fn the_accessible_names_of_the_controls_and_buttons_are_unique_in_every_language() {
    let names = [
        TextKey::SettingsShortcut,
        TextKey::SettingsRestoreShortcut,
        TextKey::SettingsLanguage,
        TextKey::SettingsMicrophone,
        TextKey::SettingsTryDictation,
        TextKey::SettingsBeeps,
        TextKey::SettingsLaunchAtLogin,
        TextKey::WelcomeAllowMicrophone,
        TextKey::SettingsMicrophoneSettings,
        TextKey::SettingsAccessibilitySettings,
    ];
    for language in InterfaceLanguage::ALL {
        let texts = texts(language);
        for (i, a) in names.iter().enumerate() {
            for b in &names[i + 1..] {
                assert_ne!(
                    texts.get(*a),
                    texts.get(*b),
                    "{a:?}/{b:?} en {}",
                    language.tag()
                );
            }
        }
        assert_ne!(
            texts.get(TextKey::SettingsMicrophone),
            texts.get(TextKey::SettingsMicrophoneAccess),
            "le nom « Micro » n'est porté que par le menu local en {}",
            language.tag()
        );
    }
}

#[test]
fn the_section_identifiers_are_the_five_of_the_plan_and_among_all() {
    for (id, expected) in [
        (
            accessibility_ids::SETTINGS_PERMISSION_MICROPHONE,
            "vox.reglages.autorisation-micro",
        ),
        (
            accessibility_ids::SETTINGS_PERMISSION_MICROPHONE_BUTTON,
            "vox.reglages.autorisation-micro.bouton",
        ),
        (
            accessibility_ids::SETTINGS_PERMISSION_ACCESSIBILITY,
            "vox.reglages.autorisation-accessibilite",
        ),
        (
            accessibility_ids::SETTINGS_PERMISSION_ACCESSIBILITY_BUTTON,
            "vox.reglages.autorisation-accessibilite.bouton",
        ),
        (
            accessibility_ids::SETTINGS_PERMISSION_ACCESSIBILITY_MESSAGE,
            "vox.reglages.autorisation-accessibilite.message",
        ),
    ] {
        assert_eq!(id, expected);
        assert!(accessibility_ids::ALL.contains(&id), "{id} absent de ALL");
    }
    assert_eq!(accessibility_ids::ALL.len(), 35);
}
