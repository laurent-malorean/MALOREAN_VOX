//! Les pages des Réglages système qu'ouvrent les boutons de l'accueil : l'adresse de chaque page, et le résultat de
//! l'ouverture selon la réponse de macOS. Sans ouvrir les Réglages système.

use application::ports::SystemSettingsUnavailable;
use domain::welcome::SystemSettingsPage;
use macos::system_settings::{opening_result, system_settings_url};

// @spec accueil.guider.micro-refuse
#[test]
fn the_microphone_settings_button_opens_the_microphone_page_of_privacy_and_security() {
    assert_eq!(
        system_settings_url(SystemSettingsPage::Microphone),
        "x-apple.systempreferences:com.apple.preference.security?Privacy_Microphone"
    );
}

// @spec accueil.guider.accessibilite
// @spec accueil.nouvelle-version.bouton
#[test]
fn the_accessibility_settings_button_opens_the_accessibility_page_of_privacy_and_security() {
    assert_eq!(
        system_settings_url(SystemSettingsPage::Accessibility),
        "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility"
    );
}

#[test]
fn a_page_refused_by_macos_is_reported_as_unavailable() {
    assert_eq!(opening_result(false), Err(SystemSettingsUnavailable));
    assert_eq!(opening_result(true), Ok(()));
}
