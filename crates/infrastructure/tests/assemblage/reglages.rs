//! `DefaultSettings` : aucun fichier des réglages tant que l'adaptateur du fichier n'existe pas (plan technique du
//! changement `reglages`, étape 8).

use application::ports::SettingsStore;
use domain::settings::{
    Beeps, LoadedSettings, LocalDateTime, MicrophoneChoice, Settings, SettingsRead,
};
use infrastructure::default_settings::DefaultSettings;

#[test]
fn the_default_settings_have_no_beep_the_mac_microphone_and_the_mac_language() {
    let read = DefaultSettings.read();
    assert_eq!(read, SettingsRead::Missing);

    let settings = LoadedSettings::from_read(read).settings;
    assert_eq!(settings.beeps, Beeps::Off);
    assert_eq!(settings.microphone, MicrophoneChoice::MacDefault);
    assert_eq!(settings.dictation_language, None);
}

#[test]
fn the_default_settings_neither_write_nor_set_aside_anything() {
    let at = LocalDateTime {
        year: 2026,
        month: 12,
        day: 7,
        hour: 14,
        minute: 3,
        second: 5,
    };
    assert!(DefaultSettings.write(&Settings::default()).is_err());
    assert!(DefaultSettings.set_aside(at).is_err());
}
