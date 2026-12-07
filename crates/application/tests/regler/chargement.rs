//! Charger les réglages au lancement : fichier absent, lisible, illisible (mis de côté), ou interdit de lecture. Seul
//! le cas d'usage décide ensuite si le fichier peut être écrit pendant ce lancement (`FileAccess`).

use crate::fakes::{FakeSettingsStore, LAUNCH_TIME, Mac, Shown, beeps_field};
use application::adjust_settings::{FileAccess, LoadReport, SaveOutcome};
use application::ports::SettingsControl;
use domain::settings::{Beeps, SetAsideName, Settings, SettingsFileFate, SettingsRead};

#[test]
fn without_a_file_the_defaults_apply_and_the_first_change_creates_it() {
    let mac = Mac::without_file();
    let (settings, report) = mac.launch();

    assert_eq!(
        report,
        LoadReport {
            file: SettingsFileFate::Missing,
            set_aside: None,
            access: FileAccess::Writable,
        }
    );
    assert_eq!(settings.current(), Settings::default());
    assert_eq!(settings.set_beeps(Beeps::On), SaveOutcome::Saved);
    assert_eq!(
        mac.store.content(),
        SettingsRead::Readable(beeps_field(true))
    );
}

#[test]
fn a_readable_file_is_kept_its_values_apply_and_it_is_not_rewritten_at_launch() {
    let mac = Mac::new(FakeSettingsStore::readable(beeps_field(true)));
    let (settings, report) = mac.launch();

    assert_eq!(report.file, SettingsFileFate::Kept);
    assert_eq!(report.access, FileAccess::Writable);
    assert_eq!(report.set_aside, None);
    assert_eq!(settings.beeps(), Beeps::On);
    assert_eq!(mac.store.write_attempts(), 0);
}

// @rule reglages.illisibles-mis-de-cote
#[test]
fn an_unreadable_file_is_set_aside_under_the_launch_time_and_a_new_file_is_written_later() {
    let mac = Mac::new(FakeSettingsStore::with_content(SettingsRead::Unreadable));
    let (settings, report) = mac.launch();

    assert_eq!(mac.store.set_asides(), vec![LAUNCH_TIME]);
    assert_eq!(
        report,
        LoadReport {
            file: SettingsFileFate::SetAside,
            set_aside: Some(SetAsideName::new(LAUNCH_TIME, 1)),
            access: FileAccess::Writable,
        }
    );
    assert_eq!(settings.current(), Settings::default());
    assert_eq!(mac.store.write_attempts(), 0, "jamais réécrit au lancement");
    assert_eq!(settings.set_beeps(Beeps::On), SaveOutcome::Saved);
    assert_eq!(
        mac.store.content(),
        SettingsRead::Readable(beeps_field(true))
    );
}

// @rule reglages.illisibles-mis-de-cote
#[test]
fn an_unreadable_file_that_cannot_be_set_aside_is_never_rewritten_during_this_launch() {
    let mac = Mac::new(FakeSettingsStore::with_content(SettingsRead::Unreadable));
    mac.store.state.with(|file| file.set_aside_refused = true);
    let (settings, report) = mac.launch();

    assert_eq!(report.file, SettingsFileFate::SetAside);
    assert_eq!(report.set_aside, None);
    assert_eq!(report.access, FileAccess::Blocked);
    assert_eq!(settings.set_beeps(Beeps::On), SaveOutcome::NotSaved);
    assert_eq!(settings.beeps(), Beeps::On, "appliqué pendant ce lancement");
    assert_eq!(mac.store.write_attempts(), 0);
    assert_eq!(mac.store.content(), SettingsRead::Unreadable);
    assert_eq!(
        mac.display.shown(),
        vec![Shown::SaveFailed(SettingsControl::Beeps)]
    );
}

// @rule reglages.illisibles-mis-de-cote
#[test]
fn an_unreadable_file_is_left_in_place_when_the_local_time_cannot_be_read() {
    let mut mac = Mac::new(FakeSettingsStore::with_content(SettingsRead::Unreadable));
    mac.local = None;
    let (settings, report) = mac.launch();

    assert!(
        mac.store.set_asides().is_empty(),
        "aucune mise de côté sans heure"
    );
    assert_eq!(report.set_aside, None);
    assert_eq!(report.access, FileAccess::Blocked);
    assert_eq!(settings.set_beeps(Beeps::On), SaveOutcome::NotSaved);
    assert_eq!(mac.store.write_attempts(), 0);
    assert_eq!(mac.store.content(), SettingsRead::Unreadable);
}

#[test]
fn a_file_that_cannot_be_read_is_never_touched_during_this_launch() {
    let mac = Mac::new(FakeSettingsStore::with_content(SettingsRead::Inaccessible));
    let (settings, report) = mac.launch();

    assert_eq!(
        report,
        LoadReport {
            file: SettingsFileFate::Untouchable,
            set_aside: None,
            access: FileAccess::Blocked,
        }
    );
    assert!(mac.store.set_asides().is_empty());
    assert_eq!(settings.set_beeps(Beeps::On), SaveOutcome::NotSaved);
    assert_eq!(mac.store.write_attempts(), 0);
    assert_eq!(mac.store.content(), SettingsRead::Inaccessible);
}

#[test]
fn the_ports_and_the_use_case_can_be_printed_for_a_diagnosis() {
    let mac = Mac::new(FakeSettingsStore::readable(beeps_field(true)));
    assert_eq!(format!("{:?}", mac.ports()), "SettingsPorts { .. }");

    let (settings, _) = mac.launch();

    let printed = format!("{settings:?}");
    assert!(
        printed.starts_with("AdjustSettings { settings: Settings { beeps: On"),
        "{printed}"
    );
}
