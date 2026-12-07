//! Changer un réglage : appliqué tout de suite, écrit si le fichier peut l'être, message sous le contrôle changé
//! sinon (exigence `reglages.appliquer`).

use crate::fakes::{FakeSettingsStore, Mac, Shown, beeps_field, language, microphone};
use application::adjust_settings::SaveOutcome;
use application::ports::SettingsControl;
use domain::settings::{Beeps, MicrophoneChoice, SettingsRead};

// @spec reglages.appliquer.fichier-verrouille
#[test]
fn beeps_turned_on_in_a_locked_file_apply_now_show_a_message_under_the_beeps_and_leave_the_file() {
    let mac = Mac::new(FakeSettingsStore::readable(beeps_field(false)).read_only());
    let (settings, report) = mac.launch();

    let outcome = settings.set_beeps(Beeps::On);

    assert_eq!(outcome, SaveOutcome::NotSaved);
    assert_eq!(settings.beeps(), Beeps::On, "appliqué pendant ce lancement");
    assert_eq!(
        mac.display.shown(),
        vec![Shown::SaveFailed(SettingsControl::Beeps)]
    );
    assert_eq!(
        mac.store.content(),
        SettingsRead::Readable(beeps_field(false)),
        "le fichier garde son contenu d'origine"
    );
    assert_eq!(mac.store.writes(), 0);
    assert_eq!(report.set_aside, None);
    assert!(
        mac.store.set_asides().is_empty(),
        "aucun fichier mis de côté"
    );

    let (relaunched, _) = mac.launch();
    assert_eq!(relaunched.beeps(), Beeps::Off, "après une relance");
}

#[test]
fn a_change_in_a_writable_file_is_written_whole_and_clears_the_message_of_its_control() {
    let mac = Mac::new(FakeSettingsStore::readable(beeps_field(false)));
    let (settings, _) = mac.launch();

    assert_eq!(settings.set_beeps(Beeps::On), SaveOutcome::Saved);

    assert_eq!(settings.beeps(), Beeps::On);
    assert_eq!(
        mac.display.shown(),
        vec![Shown::Saved(SettingsControl::Beeps)]
    );
    assert_eq!(
        mac.store.content(),
        SettingsRead::Readable(settings.current().stored_fields())
    );
    assert_eq!(
        mac.store.content(),
        SettingsRead::Readable(beeps_field(true))
    );
    let (relaunched, _) = mac.launch();
    assert_eq!(relaunched.beeps(), Beeps::On);
}

#[test]
fn a_change_to_the_same_value_writes_nothing_and_shows_nothing() {
    let mac = Mac::new(FakeSettingsStore::readable(beeps_field(true)));
    let (settings, _) = mac.launch();

    assert_eq!(settings.set_beeps(Beeps::On), SaveOutcome::Unchanged);
    assert_eq!(
        settings.choose_language(language("fr-FR")),
        SaveOutcome::Saved
    );
    assert_eq!(
        settings.choose_language(language("fr-FR")),
        SaveOutcome::Unchanged
    );
    assert_eq!(
        settings.choose_microphone(MicrophoneChoice::MacDefault),
        SaveOutcome::Unchanged
    );

    assert_eq!(
        mac.store.write_attempts(),
        1,
        "seul le premier choix de langue"
    );
    assert_eq!(
        mac.display.shown(),
        vec![Shown::Saved(SettingsControl::Language)]
    );
}

#[test]
fn each_message_goes_under_the_control_whose_change_caused_it_and_only_its_success_removes_it() {
    let mac = Mac::new(FakeSettingsStore::readable(beeps_field(false)).read_only());
    let (settings, _) = mac.launch();
    let usb = microphone("micro-usb-1", "Micro USB");

    assert_eq!(
        settings.choose_language(language("de-DE")),
        SaveOutcome::NotSaved
    );
    assert_eq!(
        settings.current().dictation_language,
        Some(language("de-DE")),
        "appliqué malgré l'échec"
    );
    mac.store.state.with(|file| file.read_only = false);
    assert_eq!(
        settings.choose_language(language("en-US")),
        SaveOutcome::Saved
    );
    assert_eq!(
        settings.choose_microphone(MicrophoneChoice::Chosen(usb.clone())),
        SaveOutcome::Saved
    );
    mac.store.state.with(|file| file.read_only = true);
    assert_eq!(
        settings.choose_microphone(MicrophoneChoice::MacDefault),
        SaveOutcome::NotSaved
    );
    assert_eq!(settings.set_beeps(Beeps::On), SaveOutcome::NotSaved);

    assert_eq!(
        mac.display.shown(),
        vec![
            Shown::SaveFailed(SettingsControl::Language),
            Shown::Saved(SettingsControl::Language),
            Shown::Saved(SettingsControl::Microphone),
            Shown::SaveFailed(SettingsControl::Microphone),
            Shown::SaveFailed(SettingsControl::Beeps),
        ]
    );
    assert_eq!(settings.current().microphone, MicrophoneChoice::MacDefault);
    assert_eq!(settings.beeps(), Beeps::On);
}
