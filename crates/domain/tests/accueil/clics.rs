//! Clics sur les boutons de l'accueil : garde d'1 s par bouton (`ButtonPresses`), une seule demande d'accès au micro
//! à la fois (`MicrophoneRequest`), clic sur un bouton retiré, page des Réglages système de chaque bouton.

use crate::common::{ALL_GRANTED, MICROPHONE_ONLY, NOTHING_GRANTED, millis, second};
use domain::shortcut::DEFAULT_SHORTCUT;
use domain::welcome::{
    AccessibilityHistory, ButtonPresses, CLICK_GUARD, MicrophoneRequest, SystemSettingsPage,
    WelcomeButton, welcome_view,
};
use std::time::Duration;

#[test]
fn the_click_guard_is_one_second() {
    assert_eq!(CLICK_GUARD, Duration::from_secs(1));
}

// @spec accueil.guider.double-clic
#[test]
fn a_second_click_within_a_second_is_ignored_and_two_buttons_do_not_hinder_each_other() {
    let mut presses = ButtonPresses::default();
    let clicks = [
        (WelcomeButton::OpenAccessibilitySettings, millis(0)),
        (WelcomeButton::OpenAccessibilitySettings, millis(100)),
        (WelcomeButton::OpenMicrophoneSettings, millis(200)),
        (WelcomeButton::OpenMicrophoneSettings, millis(300)),
    ];

    let pages: Vec<Option<SystemSettingsPage>> = clicks
        .into_iter()
        .filter(|(button, at)| presses.accept(*button, *at))
        .map(|(button, _)| button.page())
        .collect();

    assert_eq!(
        pages,
        vec![
            Some(SystemSettingsPage::Accessibility),
            Some(SystemSettingsPage::Microphone)
        ]
    );
}

// @spec accueil.guider.second-clic-plus-tard
#[test]
fn a_second_click_five_seconds_later_counts() {
    let mut presses = ButtonPresses::default();

    assert!(presses.accept(WelcomeButton::OpenAccessibilitySettings, second(0)));
    assert!(presses.accept(WelcomeButton::OpenAccessibilitySettings, second(5)));
}

#[test]
fn the_guard_counts_from_the_last_accepted_click_and_ends_at_one_second() {
    let mut presses = ButtonPresses::default();

    assert!(presses.accept(WelcomeButton::AskMicrophone, millis(1_000)));
    assert!(!presses.accept(WelcomeButton::AskMicrophone, millis(1_999)));
    assert!(presses.accept(WelcomeButton::AskMicrophone, millis(2_000)));
    assert!(!presses.accept(WelcomeButton::AskMicrophone, millis(2_500)));
    assert!(!presses.accept(WelcomeButton::AskMicrophone, millis(2_999)));
    assert!(presses.accept(WelcomeButton::AskMicrophone, millis(3_000)));
    assert!(presses.accept(WelcomeButton::OpenMicrophoneSettings, millis(3_000)));
    assert!(presses.accept(WelcomeButton::OpenAccessibilitySettings, millis(3_000)));
}

// @spec accueil.guider.demande-micro-sans-reponse
#[test]
fn a_single_microphone_request_waits_for_its_answer() {
    let mut request = MicrophoneRequest::default();
    assert_eq!(request, MicrophoneRequest::Idle);

    assert!(request.ask());
    assert_eq!(request, MicrophoneRequest::Pending);
    assert!(!request.ask());
    assert_eq!(request, MicrophoneRequest::Pending);

    request.answered();
    assert_eq!(request, MicrophoneRequest::Idle);
    assert!(request.ask());
}

// @spec accueil.guider.accessibilite
// @spec accueil.guider.micro-refuse
// @spec accueil.guider.micro
// @spec accueil.nouvelle-version.bouton
#[test]
fn each_button_names_its_system_settings_page_and_asking_for_the_microphone_opens_none() {
    assert_eq!(
        WelcomeButton::OpenAccessibilitySettings.page(),
        Some(SystemSettingsPage::Accessibility)
    );
    assert_eq!(
        WelcomeButton::OpenMicrophoneSettings.page(),
        Some(SystemSettingsPage::Microphone)
    );
    assert_eq!(WelcomeButton::AskMicrophone.page(), None);
}

// @spec accueil.guider.clic-sur-un-bouton-retire
#[test]
fn a_button_counts_only_while_the_view_shows_it() {
    let before = welcome_view(
        &MICROPHONE_ONLY,
        AccessibilityHistory::NeverGranted,
        &DEFAULT_SHORTCUT,
    );
    let after = welcome_view(
        &ALL_GRANTED,
        AccessibilityHistory::NeverGranted,
        &DEFAULT_SHORTCUT,
    );
    let first_install = welcome_view(
        &NOTHING_GRANTED,
        AccessibilityHistory::NeverGranted,
        &DEFAULT_SHORTCUT,
    );

    assert!(before.shows(WelcomeButton::OpenAccessibilitySettings));
    assert!(!before.shows(WelcomeButton::AskMicrophone));
    assert!(!after.shows(WelcomeButton::OpenAccessibilitySettings));
    assert!(first_install.shows(WelcomeButton::AskMicrophone));
    assert!(!first_install.shows(WelcomeButton::OpenMicrophoneSettings));
}
