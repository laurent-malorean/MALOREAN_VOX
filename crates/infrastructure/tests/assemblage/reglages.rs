//! `DefaultSettings` : les réglages par défaut tant que la fonction Réglages n'existe pas (plan technique).

use application::ports::SettingsStore;
use domain::settings::{Beeps, MicrophoneChoice};
use infrastructure::default_settings::DefaultSettings;

#[test]
fn the_default_settings_have_no_beep_the_mac_microphone_and_the_mac_language() {
    let settings = DefaultSettings.load();

    assert_eq!(settings.beeps, Beeps::Off);
    assert_eq!(settings.microphone, MicrophoneChoice::MacDefault);
    assert_eq!(settings.dictation_language, None);
}
