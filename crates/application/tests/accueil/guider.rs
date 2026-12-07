//! Les lignes et les boutons de l'accueil : état de chaque autorisation, demande d'accès au micro, pages des Réglages
//! système, garde des clics (doc/specs/accueil.md, `accueil.guider`).

use crate::fakes::{MicrophoneReply, WelcomeShown, permissions};
use crate::support::{Bench, MICROPHONE_ONLY, NOTHING_GRANTED};
use domain::permission::{AccessibilityState, PermissionState};
use domain::shortcut::DEFAULT_SHORTCUT;
use domain::welcome::{Conclusion, PermissionRow, RowState, SystemSettingsPage, WelcomeButton};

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

// @spec accueil.guider.accessibilite
#[test]
fn open_accessibility_settings_asks_for_the_accessibility_page() {
    let mut rig = Bench::new(MICROPHONE_ONLY).launch();

    rig.press(WelcomeButton::OpenAccessibilitySettings);

    assert_eq!(
        rig.bench.opener.pages(),
        vec![SystemSettingsPage::Accessibility]
    );
}

// @spec accueil.guider.micro
#[test]
fn allow_the_microphone_asks_macos_once_and_opens_no_page() {
    let mut rig = Bench::new(NOTHING_GRANTED).launch();

    rig.press(WelcomeButton::AskMicrophone);

    assert_eq!(rig.bench.requester.asks(), 1);
    assert_eq!(rig.bench.opener.pages(), Vec::new());
}

// @spec accueil.guider.etats
// @spec accueil.guider.bouton-absent-si-accordee
#[test]
fn a_granted_microphone_has_no_button_and_a_missing_accessibility_offers_its_page() {
    let rig = Bench::new(MICROPHONE_ONLY).launch();

    let view = rig.bench.display.opens()[0];
    assert_eq!(view.microphone, GRANTED);
    assert_eq!(
        view.accessibility,
        not_granted(WelcomeButton::OpenAccessibilitySettings)
    );
}

// @spec accueil.guider.micro-refuse
#[test]
fn open_microphone_settings_asks_for_the_microphone_page() {
    let current = permissions(PermissionState::Refused, AccessibilityState::Granted);
    let mut rig = Bench::new(current).launch();

    rig.press(WelcomeButton::OpenMicrophoneSettings);

    assert_eq!(
        rig.bench.opener.pages(),
        vec![SystemSettingsPage::Microphone]
    );
    assert_eq!(rig.bench.requester.asks(), 0);
}

// @spec accueil.guider.etats-inverses
#[test]
fn a_refused_microphone_offers_its_page_and_a_granted_accessibility_has_no_button() {
    let current = permissions(PermissionState::Refused, AccessibilityState::Granted);

    let rig = Bench::new(current).launch();

    let view = rig.bench.display.opens()[0];
    assert_eq!(
        view.microphone,
        not_granted(WelcomeButton::OpenMicrophoneSettings)
    );
    assert_eq!(view.accessibility, GRANTED);
}

// @spec accueil.guider.micro-refuse-a-la-demande
#[test]
fn a_refused_request_turns_allow_the_microphone_into_open_microphone_settings() {
    let bench = Bench::new(NOTHING_GRANTED);
    bench.requester.replies(MicrophoneReply::Refuses);
    let mut rig = bench.launch();

    rig.press(WelcomeButton::AskMicrophone);

    let shows = rig.bench.display.shows();
    assert_eq!(shows.len(), 1, "montré dès la réponse");
    assert_eq!(
        shows[0].microphone,
        not_granted(WelcomeButton::OpenMicrophoneSettings)
    );
    assert_eq!(shows[0].conclusion, Conclusion::Empty);
}

// @spec accueil.guider.demande-micro-sans-reponse
#[test]
fn a_microphone_request_without_answer_is_made_once_and_the_row_stays_unchanged() {
    let mut rig = Bench::new(NOTHING_GRANTED).launch();

    rig.press(WelcomeButton::AskMicrophone);
    rig.wait_ms(5_000);
    rig.press(WelcomeButton::AskMicrophone);
    rig.close();

    assert_eq!(rig.bench.requester.asks(), 1);
    assert_eq!(
        rig.view().microphone,
        not_granted(WelcomeButton::AskMicrophone)
    );
    assert_eq!(rig.bench.display.shows(), Vec::new());
}

// @spec accueil.guider.double-clic
#[test]
fn two_quick_clicks_on_each_page_button_open_each_page_once() {
    let current = permissions(PermissionState::Refused, AccessibilityState::NotGranted);
    let mut rig = Bench::new(current).launch();

    rig.press(WelcomeButton::OpenAccessibilitySettings);
    rig.wait_ms(100);
    rig.press(WelcomeButton::OpenAccessibilitySettings);
    rig.press(WelcomeButton::OpenMicrophoneSettings);
    rig.wait_ms(100);
    rig.press(WelcomeButton::OpenMicrophoneSettings);

    assert_eq!(
        rig.bench.opener.pages(),
        vec![
            SystemSettingsPage::Accessibility,
            SystemSettingsPage::Microphone
        ]
    );
}

// @spec accueil.guider.second-clic-plus-tard
#[test]
fn a_second_click_five_seconds_later_opens_the_page_again() {
    let mut rig = Bench::new(MICROPHONE_ONLY).launch();

    rig.press(WelcomeButton::OpenAccessibilitySettings);
    rig.wait_ms(5_000);
    rig.press(WelcomeButton::OpenAccessibilitySettings);

    assert_eq!(
        rig.bench.opener.pages(),
        vec![
            SystemSettingsPage::Accessibility,
            SystemSettingsPage::Accessibility
        ]
    );
}

// @spec accueil.guider.ouverture-des-reglages-systeme-en-echec
#[test]
fn a_page_that_macos_refuses_to_open_changes_nothing_and_a_new_click_tries_again() {
    let bench = Bench::new(MICROPHONE_ONLY);
    bench.opener.fails();
    let mut rig = bench.launch();
    let opened = rig.bench.display.log();

    rig.press(WelcomeButton::OpenAccessibilitySettings);
    rig.wait_ms(5_000);
    rig.press(WelcomeButton::OpenAccessibilitySettings);

    assert_eq!(rig.bench.opener.pages().len(), 2);
    assert_eq!(rig.bench.display.log(), opened, "ni message ni changement");
}

// @spec accueil.guider.accessibilite-sans-autre-demande
#[test]
fn open_accessibility_settings_makes_one_page_request_and_no_microphone_request() {
    let mut rig = Bench::new(NOTHING_GRANTED).launch();

    rig.press(WelcomeButton::OpenAccessibilitySettings);

    assert_eq!(
        rig.bench.opener.pages(),
        vec![SystemSettingsPage::Accessibility]
    );
    assert_eq!(rig.bench.requester.asks(), 0);
}

// @spec accueil.guider.clic-sur-un-bouton-retire
#[test]
fn a_click_on_a_button_that_the_last_view_removed_opens_nothing() {
    let mut rig = Bench::new(MICROPHONE_ONLY).launch();
    rig.wait_ms(1);
    rig.bench.permissions.grant_accessibility();
    rig.wait_ms(999);

    rig.press(WelcomeButton::OpenAccessibilitySettings);

    assert_eq!(rig.bench.opener.pages(), Vec::new());
    assert_eq!(rig.view().conclusion, Conclusion::Tap(DEFAULT_SHORTCUT));
    assert_eq!(rig.bench.display.shows().len(), 1, "aucun message");
}

// @spec accueil.guider.reponse-micro-accueil-ferme
#[test]
fn a_microphone_answer_after_closing_does_not_reopen_and_the_reopened_welcome_shows_it() {
    let mut rig = Bench::new(NOTHING_GRANTED).launch();
    rig.press(WelcomeButton::AskMicrophone);
    rig.close();

    rig.bench.requester.answer(PermissionState::Granted);
    rig.pump();
    let before_reopening = rig.bench.display.since_closed();
    rig.open_from_settings();

    assert!(
        before_reopening
            .iter()
            .all(|shown| !matches!(shown, WelcomeShown::Open(_))),
        "aucune ouverture avant « Ouvrir l'accueil » : {before_reopening:?}"
    );
    let opens = rig.bench.display.opens();
    assert_eq!(opens.len(), 2);
    assert_eq!(opens[1].microphone, GRANTED);
}
