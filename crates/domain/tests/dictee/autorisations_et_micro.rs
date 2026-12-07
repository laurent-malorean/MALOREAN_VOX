//! Autorisations demandées pour dicter, réglages par défaut et micro à ouvrir
//! (règle `autorisation.requise-pour-dicter` ; les critères sont prouvés au niveau 2 par le cas d'usage).

use domain::permission::{AccessibilityState, PermissionState, Permissions, may_dictate};
use domain::settings::{
    Beeps, Microphone, MicrophoneChoice, MicrophoneId, Settings, microphone_to_open,
};
use domain::welcome::AccessibilityHistory;

fn permissions(microphone: PermissionState, accessibility: AccessibilityState) -> Permissions {
    Permissions {
        microphone,
        accessibility,
    }
}

fn usb_microphone() -> MicrophoneId {
    MicrophoneId("micro-usb-1".to_owned())
}

fn usb_choice() -> MicrophoneChoice {
    MicrophoneChoice::Chosen(Microphone {
        id: usb_microphone(),
        name: "Micro USB".to_owned(),
    })
}

// @rule autorisation.requise-pour-dicter
#[test]
fn dictating_is_allowed_when_the_microphone_and_accessibility_are_granted() {
    assert!(may_dictate(&permissions(
        PermissionState::Granted,
        AccessibilityState::Granted
    )));
}

// @rule autorisation.requise-pour-dicter
#[test]
fn dictating_is_refused_while_the_microphone_is_never_asked_or_refused() {
    for microphone in [PermissionState::NeverAsked, PermissionState::Refused] {
        assert!(
            !may_dictate(&permissions(microphone, AccessibilityState::Granted)),
            "autorisation micro {microphone:?} : la dictée doit être refusée"
        );
    }
}

// @rule autorisation.requise-pour-dicter
#[test]
fn dictating_is_refused_while_accessibility_is_not_granted() {
    assert!(!may_dictate(&permissions(
        PermissionState::Granted,
        AccessibilityState::NotGranted
    )));
}

// @rule autorisation.requise-pour-dicter
#[test]
fn dictating_is_refused_while_neither_permission_is_granted() {
    for microphone in [PermissionState::NeverAsked, PermissionState::Refused] {
        assert!(!may_dictate(&permissions(
            microphone,
            AccessibilityState::NotGranted
        )));
    }
}

#[test]
fn default_settings_have_beeps_off_the_mac_microphone_and_the_mac_language() {
    assert_eq!(
        Settings::default(),
        Settings {
            beeps: Beeps::Off,
            dictation_shortcut: None,
            microphone: MicrophoneChoice::MacDefault,
            dictation_language: None,
            accessibility_history: AccessibilityHistory::NeverGranted,
        }
    );
}

#[test]
fn a_chosen_microphone_that_is_connected_is_opened_by_its_identifier() {
    let connected = [MicrophoneId("micro-integre".to_owned()), usb_microphone()];

    assert_eq!(
        microphone_to_open(&usb_choice(), &connected),
        Some(usb_microphone())
    );
}

#[test]
fn a_chosen_microphone_that_is_unplugged_gives_way_to_the_mac_microphone() {
    let connected = [MicrophoneId("micro-integre".to_owned())];

    assert_eq!(microphone_to_open(&usb_choice(), &connected), None);
}

#[test]
fn the_mac_microphone_is_opened_without_an_identifier() {
    assert_eq!(
        microphone_to_open(&MicrophoneChoice::MacDefault, &[usb_microphone()]),
        None
    );
}
