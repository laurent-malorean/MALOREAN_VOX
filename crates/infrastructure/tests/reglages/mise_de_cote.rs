//! Mise de côté d'un fichier des réglages illisible : sous un nom libre, sans jamais écraser ni réécrire, même
//! arrêtée brutalement.

use crate::support::{
    LAUNCH_TIME, Mac, NEXT_DAY, StopAfter, TestDir, set_aside_names, set_mode, settings_json,
    write_settings,
};
use application::adjust_settings::FileAccess;
use application::ports::{SettingsControl, SettingsStore};
use domain::settings::{Beeps, SETTINGS_SET_ASIDE_ATTEMPTS, SetAsideName, SettingsFileFate};
use infrastructure::settings_file::{JsonSettingsFile, SETTINGS_FILE_NAME};
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::Path;

const FIRST_NAME: &str = "reglages.illisible-20261207-140305";

/// Les fichiers de `dir` dont le contenu est `content`, un seul par fichier réel : deux noms du même fichier (lien
/// dur d'une mise de côté arrêtée à mi-chemin) ne sont pas deux copies.
fn files_holding(dir: &Path, content: &[u8]) -> Vec<String> {
    let mut seen_files = Vec::new();
    crate::support::names_in(dir)
        .into_iter()
        .filter(|name| {
            let holds = fs::read(dir.join(name)).is_ok_and(|bytes| bytes == content);
            let file =
                fs::metadata(dir.join(name)).map(|metadata| (metadata.dev(), metadata.ino()));
            holds
                && file.is_ok_and(|file| {
                    let new = !seen_files.contains(&file);
                    seen_files.push(file);
                    new
                })
        })
        .collect()
}

// @spec reglages.lire-un-fichier-illisible.mis-de-cote-intact
#[test]
fn the_set_aside_file_keeps_its_bytes_when_the_beeps_are_turned_on() {
    let test = TestDir::new("mis-de-cote-intact");
    let dir = test.created_settings_dir();
    write_settings(&dir, b"{pas du json");
    let (settings, _) = Mac::new(&dir).launch();

    settings.set_beeps(Beeps::On);

    assert_eq!(
        fs::read(dir.join(FIRST_NAME)).expect("fichier mis de côté"),
        b"{pas du json"
    );
    assert_eq!(settings_json(&dir)["beeps"], serde_json::Value::Bool(true));
}

// @spec reglages.lire-un-fichier-illisible.deux-fois
#[test]
fn two_unreadable_files_found_on_two_days_are_kept_side_by_side() {
    let test = TestDir::new("deux-fois");
    let dir = test.created_settings_dir();
    write_settings(&dir, b"{pas du json");
    let _first = Mac::new(&dir).launch();
    write_settings(&dir, b"{pas du json non plus");

    let (_, report) = Mac::new(&dir).at(NEXT_DAY).launch();

    assert_eq!(report.set_aside, Some(SetAsideName::new(NEXT_DAY, 1)));
    assert_eq!(
        set_aside_names(&dir),
        vec![FIRST_NAME, "reglages.illisible-20261208-091500"]
    );
    assert_eq!(
        fs::read(dir.join(FIRST_NAME)).expect("premier"),
        b"{pas du json"
    );
    assert_eq!(
        fs::read(dir.join("reglages.illisible-20261208-091500")).expect("second"),
        b"{pas du json non plus"
    );
}

// @spec reglages.lire-un-fichier-illisible.meme-seconde
#[test]
fn a_set_aside_name_already_taken_in_the_same_second_gets_a_number() {
    let test = TestDir::new("meme-seconde");
    let dir = test.created_settings_dir();
    fs::write(dir.join(FIRST_NAME), b"{ancien").expect("fichier déjà mis de côté");
    write_settings(&dir, b"{autre");

    let (_, report) = Mac::new(&dir).launch();

    assert_eq!(
        report.set_aside.as_ref().map(SetAsideName::as_str),
        Some("reglages.illisible-20261207-140305-2")
    );
    assert_eq!(fs::read(dir.join(FIRST_NAME)).expect("premier"), b"{ancien");
    assert_eq!(
        fs::read(dir.join("reglages.illisible-20261207-140305-2")).expect("second"),
        b"{autre"
    );
}

#[test]
fn the_last_of_the_ninety_nine_names_is_tried_and_none_after_it() {
    let test = TestDir::new("quatre-vingt-dix-neuf");
    let dir = test.created_settings_dir();
    for attempt in 1..SETTINGS_SET_ASIDE_ATTEMPTS {
        let name = SetAsideName::new(LAUNCH_TIME, attempt);
        fs::write(dir.join(name.as_str()), b"pris").expect("nom pris");
    }
    write_settings(&dir, b"{pas du json");

    let named = JsonSettingsFile::in_dir(&dir).set_aside(LAUNCH_TIME);
    assert_eq!(
        named.ok(),
        Some(SetAsideName::new(LAUNCH_TIME, SETTINGS_SET_ASIDE_ATTEMPTS))
    );

    write_settings(&dir, b"{encore");
    assert!(
        JsonSettingsFile::in_dir(&dir)
            .set_aside(LAUNCH_TIME)
            .is_err()
    );
    assert_eq!(
        fs::read(dir.join(SETTINGS_FILE_NAME)).expect("resté"),
        b"{encore"
    );
}

// @spec reglages.lire-un-fichier-illisible.mise-de-cote-impossible
#[test]
fn an_unreadable_file_in_a_read_only_folder_stays_and_is_never_rewritten() {
    let test = TestDir::new("mise-de-cote-impossible");
    let dir = test.created_settings_dir();
    write_settings(&dir, b"{pas du json");
    set_mode(&dir, 0o555);
    let mac = Mac::new(&dir);

    let (settings, report) = mac.launch();
    assert_eq!(report.file, SettingsFileFate::SetAside);
    assert_eq!(report.set_aside, None);
    assert_eq!(report.access, FileAccess::Blocked);
    assert_eq!(settings.beeps(), Beeps::Off);

    settings.set_beeps(Beeps::On);

    assert_eq!(settings.beeps(), Beeps::On);
    assert_eq!(mac.display.save_failed(), vec![SettingsControl::Beeps]);
    assert_eq!(
        fs::read(dir.join(SETTINGS_FILE_NAME)).expect("resté à sa place"),
        b"{pas du json"
    );
    assert_eq!(crate::support::names_in(&dir), vec![SETTINGS_FILE_NAME]);
}

// @spec reglages.lire-un-fichier-illisible.arret-brutal-pendant-la-mise-de-cote
#[test]
fn a_crash_at_any_step_of_the_set_aside_neither_loses_nor_duplicates_the_content() {
    let mut set_aside_before_relaunch = Vec::new();
    for limit in 0..=2 {
        let test = TestDir::new(&format!("arret-mise-de-cote-{limit}"));
        let dir = test.created_settings_dir();
        write_settings(&dir, b"{pas du json");
        let mac = Mac::new(&dir);

        let _crashed =
            mac.launch_with(JsonSettingsFile::in_dir(&dir).with_steps(StopAfter::new(limit)));
        set_aside_before_relaunch.push(set_aside_names(&dir).len());
        assert_eq!(
            files_holding(&dir, b"{pas du json").len(),
            1,
            "arrêt après {limit}"
        );

        let (_, report) = mac.at(NEXT_DAY).launch();

        let holders = files_holding(&dir, b"{pas du json");
        assert_eq!(holders.len(), 1, "relance après {limit} : {holders:?}");
        assert!(holders[0].starts_with("reglages.illisible-"), "{holders:?}");
        assert!(!dir.join(SETTINGS_FILE_NAME).exists());
        let set_aside_again = report.file == SettingsFileFate::SetAside;
        assert_eq!(set_aside_again, set_aside_before_relaunch[limit] == 0);
    }
    assert_eq!(
        set_aside_before_relaunch,
        vec![0, 1, 1],
        "les deux cas sont vus"
    );
}
