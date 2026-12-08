//! La section « Autorisations » des Réglages (`permissions_section`) : les deux lignes et le message de nouvelle
//! version, calculés au même endroit que la vue de l'accueil (`welcome_view`), qui en reprend les lignes.

use crate::common::{ALL_GRANTED, MICROPHONE_ONLY, NOTHING_GRANTED, permissions};
use domain::permission::{AccessibilityState, PermissionState};
use domain::shortcut::DEFAULT_SHORTCUT;
use domain::welcome::{
    AccessibilityHistory, NewVersionNotice, PermissionRow, PermissionsSection, RowState,
    WelcomeButton, permissions_section, welcome_view,
};

const GRANTED: PermissionRow = PermissionRow {
    state: RowState::Granted,
    button: None,
};

const fn not_granted(button: WelcomeButton) -> PermissionRow {
    PermissionRow {
        state: RowState::NotGranted,
        button: Some(button),
    }
}

const MICROPHONES: [PermissionState; 3] = [
    PermissionState::Granted,
    PermissionState::NeverAsked,
    PermissionState::Refused,
];
const ACCESSIBILITIES: [AccessibilityState; 2] =
    [AccessibilityState::Granted, AccessibilityState::NotGranted];

// Les six combinaisons micro × accessibilité, état et bouton de chaque ligne (appui de
// `reglages.montrer-les-autorisations.tout-accorde`, `.micro-jamais-demande`, `.micro-refuse`,
// `.accessibilite-non-accordee` et `.les-deux-manquantes`, prouvés au niveau 2).
#[test]
fn each_of_the_six_combinations_has_its_state_and_its_button_on_its_own_row() {
    for microphone in MICROPHONES {
        for accessibility in ACCESSIBILITIES {
            let section = permissions_section(
                &permissions(microphone, accessibility),
                AccessibilityHistory::NeverGranted,
            );

            let expected_microphone = match microphone {
                PermissionState::Granted => GRANTED,
                PermissionState::NeverAsked => not_granted(WelcomeButton::AskMicrophone),
                PermissionState::Refused => not_granted(WelcomeButton::OpenMicrophoneSettings),
            };
            let expected_accessibility = match accessibility {
                AccessibilityState::Granted => GRANTED,
                AccessibilityState::NotGranted => {
                    not_granted(WelcomeButton::OpenAccessibilitySettings)
                }
            };
            assert_eq!(
                section,
                PermissionsSection {
                    microphone: expected_microphone,
                    accessibility: expected_accessibility,
                    new_version: NewVersionNotice::Hidden,
                },
                "{microphone:?} / {accessibility:?}"
            );
        }
    }
}

// @spec reglages.montrer-les-autorisations.etat-sans-la-couleur
#[test]
fn the_two_states_of_each_row_differ_by_their_state_and_by_the_presence_of_a_button() {
    let granted = permissions_section(&ALL_GRANTED, AccessibilityHistory::NeverGranted);
    let microphone_missing = permissions_section(
        &permissions(PermissionState::NeverAsked, AccessibilityState::Granted),
        AccessibilityHistory::NeverGranted,
    );
    let accessibility_missing =
        permissions_section(&MICROPHONE_ONLY, AccessibilityHistory::NeverGranted);

    assert_eq!(granted.microphone.state, RowState::Granted);
    assert_eq!(granted.accessibility.state, RowState::Granted);
    assert_eq!(microphone_missing.microphone.state, RowState::NotGranted);
    assert_eq!(
        accessibility_missing.accessibility.state,
        RowState::NotGranted
    );
    assert_ne!(granted.microphone, microphone_missing.microphone);
    assert_ne!(granted.accessibility, accessibility_missing.accessibility);
    assert!(granted.microphone.button.is_none() && granted.accessibility.button.is_none());
    assert!(microphone_missing.microphone.button.is_some());
    assert!(accessibility_missing.accessibility.button.is_some());
}

#[test]
fn the_new_version_message_needs_a_missing_accessibility_and_a_past_grant() {
    for (history, accessibility, expected) in [
        (
            AccessibilityHistory::GrantedBefore,
            AccessibilityState::NotGranted,
            NewVersionNotice::Shown,
        ),
        (
            AccessibilityHistory::GrantedBefore,
            AccessibilityState::Granted,
            NewVersionNotice::Hidden,
        ),
        (
            AccessibilityHistory::NeverGranted,
            AccessibilityState::NotGranted,
            NewVersionNotice::Hidden,
        ),
        (
            AccessibilityHistory::NeverGranted,
            AccessibilityState::Granted,
            NewVersionNotice::Hidden,
        ),
    ] {
        let section = permissions_section(
            &permissions(PermissionState::Granted, accessibility),
            history,
        );
        assert_eq!(
            section.new_version, expected,
            "{history:?} {accessibility:?}"
        );
    }
}

// Une seule implémentation du calcul : la vue de l'accueil reprend exactement la section.
#[test]
fn the_welcome_view_is_built_from_the_same_section() {
    for microphone in MICROPHONES {
        for accessibility in ACCESSIBILITIES {
            for history in [
                AccessibilityHistory::NeverGranted,
                AccessibilityHistory::GrantedBefore,
            ] {
                let permissions = permissions(microphone, accessibility);

                let view = welcome_view(&permissions, history, &DEFAULT_SHORTCUT);

                assert_eq!(view.section(), permissions_section(&permissions, history));
            }
        }
    }
}

#[test]
fn a_section_shows_the_buttons_of_its_two_rows_only() {
    let section = permissions_section(&NOTHING_GRANTED, AccessibilityHistory::NeverGranted);
    assert!(section.shows(WelcomeButton::AskMicrophone));
    assert!(section.shows(WelcomeButton::OpenAccessibilitySettings));
    assert!(!section.shows(WelcomeButton::OpenMicrophoneSettings));

    let refused = permissions_section(
        &permissions(PermissionState::Refused, AccessibilityState::Granted),
        AccessibilityHistory::NeverGranted,
    );
    assert!(refused.shows(WelcomeButton::OpenMicrophoneSettings));
    assert!(!refused.shows(WelcomeButton::AskMicrophone));
    assert!(!refused.shows(WelcomeButton::OpenAccessibilitySettings));
    let granted = permissions_section(&ALL_GRANTED, AccessibilityHistory::NeverGranted);
    assert!(!granted.shows(WelcomeButton::AskMicrophone));
}
