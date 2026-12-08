//! Enregistrement des réglages dans le fichier : gardés après une relance, écrits en entier (fichier temporaire puis
//! renommage), jamais relus pendant que l'application tourne, champs inconnus gardés.

use crate::support::{
    Mac, StopAfter, TestDir, language, microphone, names_in, set_aside_names, set_mode,
    settings_bytes, settings_json, write_settings,
};
use application::ports::{SettingsControl, SettingsStore};
use domain::keyboard::{Key, KeyCharacter, Modifier, Modifiers};
use domain::settings::{Beeps, MicrophoneChoice, MicrophoneId, Settings, SettingsFileFate};
use domain::shortcut::{DEFAULT_SHORTCUT, DictationShortcut, ShortcutRefusal};
use domain::welcome::AccessibilityHistory;
use infrastructure::settings_file::{JsonSettingsFile, SETTINGS_FILE_NAME};
use serde_json::{Value, json};
use std::path::Path;
use std::thread;

fn f5() -> DictationShortcut {
    DictationShortcut::from_stored("F5").expect("F5 accepté")
}

// @spec reglages.appliquer.relance
#[test]
fn beeps_turned_on_are_still_on_after_a_relaunch() {
    let test = TestDir::new("relance");
    let dir = test.created_settings_dir();
    let mac = Mac::new(&dir);
    let (settings, _) = mac.launch();

    settings.set_beeps(Beeps::On);
    drop(settings);
    let (relaunched, report) = mac.launch();

    assert_eq!(relaunched.beeps(), Beeps::On);
    assert_eq!(report.file, SettingsFileFate::Kept);
}

// @spec reglages.appliquer.premier-enregistrement
#[test]
fn the_first_save_creates_the_folder_and_the_file() {
    let test = TestDir::new("premier-enregistrement");
    let dir = test.root().join("Application Support").join("MALOREAN_VOX");
    let mac = Mac::new(&dir);
    let (settings, _) = mac.launch();

    settings.set_beeps(Beeps::On);

    assert!(dir.join(SETTINGS_FILE_NAME).is_file());
    assert_eq!(names_in(&dir), vec![SETTINGS_FILE_NAME]);
    assert_eq!(mac.launch().0.beeps(), Beeps::On);
}

/// Le fichier des bips désactivés, à l'ancienne forme.
const BEEPS_OFF: &[u8] = br#"{"beeps": false}"#;

// @spec reglages.appliquer.enregistrement-entier
#[test]
fn a_crash_at_any_step_of_a_save_leaves_a_whole_readable_file() {
    let mut seen = Vec::new();
    for limit in 0..=4 {
        let test = TestDir::new(&format!("enregistrement-entier-{limit}"));
        let dir = test.created_settings_dir();
        write_settings(&dir, BEEPS_OFF);
        let mac = Mac::new(&dir);
        let (crashed, _) =
            mac.launch_with(JsonSettingsFile::in_dir(&dir).with_steps(StopAfter::new(limit)));
        crashed.set_beeps(Beeps::On);
        drop(crashed);
        // Le fichier temporaire laissé par l'arrêt est retiré au lancement, une fois vieux (un récent est peut-être
        // en cours d'écriture par une autre instance).
        crate::fichier_temporaire::make_stale_temporaries(&dir);

        let (relaunched, report) = mac.launch();

        assert_eq!(report.file, SettingsFileFate::Kept, "arrêt après {limit}");
        assert!(set_aside_names(&dir).is_empty(), "arrêt après {limit}");
        seen.push(relaunched.beeps());

        relaunched.set_beeps(Beeps::Off);
        relaunched.set_beeps(Beeps::On);
        assert_eq!(
            names_in(&dir),
            vec![SETTINGS_FILE_NAME],
            "arrêt après {limit}"
        );
        assert_eq!(settings_json(&dir)["beeps"], Value::Bool(true));
    }
    assert_eq!(
        seen,
        vec![Beeps::Off, Beeps::Off, Beeps::Off, Beeps::On, Beeps::On],
        "ancien fichier jusqu'au renommage, nouveau ensuite"
    );
}

// @spec reglages.appliquer.changements-rapproches
#[test]
fn two_changes_made_together_are_both_kept() {
    let test = TestDir::new("changements-rapproches");
    let dir = test.created_settings_dir();
    write_settings(&dir, br#"{"beeps": false, "dictation_language": "fr-FR"}"#);
    let mac = Mac::new(&dir);
    let (settings, _) = mac.launch();

    let beeps = {
        let settings = settings.clone();
        thread::spawn(move || settings.set_beeps(Beeps::On))
    };
    let english = {
        let settings = settings.clone();
        thread::spawn(move || settings.choose_language(language("en-US")))
    };
    beeps.join().expect("bips");
    english.join().expect("langue");
    drop(settings);

    let (relaunched, _) = mac.launch();
    assert_eq!(relaunched.beeps(), Beeps::On);
    assert_eq!(relaunched.next_dictation().language, language("en-US"));
}

// @spec reglages.appliquer.fichier-verrouille
#[test]
fn a_read_only_file_and_folder_keep_their_bytes_and_the_beeps_are_off_after_a_relaunch() {
    let test = TestDir::new("fichier-verrouille");
    let dir = test.created_settings_dir();
    write_settings(&dir, BEEPS_OFF);
    set_mode(&dir.join(SETTINGS_FILE_NAME), 0o444);
    set_mode(&dir, 0o555);
    let mac = Mac::new(&dir);
    let (settings, _) = mac.launch();

    settings.set_beeps(Beeps::On);

    assert_eq!(settings.beeps(), Beeps::On);
    assert_eq!(mac.display.save_failed(), vec![SettingsControl::Beeps]);
    assert_eq!(settings_bytes(&dir), BEEPS_OFF);
    assert_eq!(names_in(&dir), vec![SETTINGS_FILE_NAME]);
    drop(settings);
    assert_eq!(mac.launch().0.beeps(), Beeps::Off);
}

// @spec reglages.appliquer.modification-externe
#[test]
fn the_file_written_by_another_program_is_read_only_at_the_next_launch() {
    let test = TestDir::new("modification-externe");
    let dir = test.created_settings_dir();
    write_settings(&dir, BEEPS_OFF);
    let mac = Mac::new(&dir);
    let (settings, _) = mac.launch();

    write_settings(&dir, br#"{"beeps": true}"#);

    assert_eq!(settings.beeps(), Beeps::Off);
    drop(settings);
    assert_eq!(mac.launch().0.beeps(), Beeps::On);
}

// @spec reglages.appliquer.modification-externe-puis-changement
#[test]
fn the_last_save_of_the_application_wins_over_the_other_program() {
    let test = TestDir::new("modification-externe-puis-changement");
    let dir = test.created_settings_dir();
    write_settings(&dir, br#"{"beeps": false, "dictation_language": "fr-FR"}"#);
    let mac = Mac::new(&dir);
    let (settings, _) = mac.launch();
    write_settings(&dir, br#"{"beeps": true, "dictation_language": "fr-FR"}"#);

    settings.choose_language(language("en-US"));
    drop(settings);
    let (relaunched, report) = mac.launch();

    assert_eq!(relaunched.next_dictation().language, language("en-US"));
    assert_eq!(relaunched.beeps(), Beeps::Off);
    assert_eq!(report.file, SettingsFileFate::Kept);
    assert!(set_aside_names(&dir).is_empty());
}

/// Lance l'application sur `content`, éteint puis rallume les bips ; rend le fichier réécrit.
fn rewritten_after_beeps_on(dir: &Path, content: &[u8]) -> Value {
    write_settings(dir, content);
    let (settings, report) = Mac::new(dir).launch();
    assert_eq!(report.file, SettingsFileFate::Kept);
    settings.set_beeps(Beeps::Off);
    settings.set_beeps(Beeps::On);
    settings_json(dir)
}

// @spec reglages.appliquer.champ-inconnu-garde
#[test]
fn an_unknown_field_is_written_back_as_it_was() {
    let test = TestDir::new("champ-inconnu-garde");
    let dir = test.created_settings_dir();

    let written = rewritten_after_beeps_on(&dir, br#"{"theme": "sombre", "beeps": false}"#);

    assert_eq!(written, json!({"theme": "sombre", "beeps": true}));
    assert!(set_aside_names(&dir).is_empty());
}

// @spec reglages.lancer-a-l-ouverture-de-session.fichier-sans-effet
#[test]
fn the_launch_at_login_field_of_the_file_is_written_back_as_it_was() {
    let test = TestDir::new("fichier-sans-effet");
    let dir = test.created_settings_dir();

    let written = rewritten_after_beeps_on(&dir, br#"{"beeps": true, "launch_at_login": true}"#);

    assert_eq!(written, json!({"beeps": true, "launch_at_login": true}));
}

#[test]
fn every_choice_is_written_under_its_name_and_no_choice_is_absent() {
    let test = TestDir::new("forme-du-fichier");
    let dir = test.created_settings_dir();
    let mut file = JsonSettingsFile::in_dir(&dir);

    file.write(&Settings::default()).expect("écrit");
    assert_eq!(settings_json(&dir), json!({"beeps": false}));

    let chosen = Settings {
        beeps: Beeps::On,
        dictation_shortcut: Some(f5()),
        microphone: MicrophoneChoice::Chosen(microphone("micro-usb-1", "Micro USB")),
        dictation_language: Some(language("en-US")),
        accessibility_history: AccessibilityHistory::NeverGranted,
    };
    file.write(&chosen).expect("écrit");
    assert_eq!(
        settings_json(&dir),
        json!({
            "beeps": true,
            "dictation_shortcut": "F5",
            "microphone": {"id": "micro-usb-1", "name": "Micro USB"},
            "dictation_language": "en-US"
        })
    );
}

// @spec raccourci.choisir.garde-apres-relance
#[test]
fn the_f5_shortcut_is_still_f5_after_a_relaunch() {
    let test = TestDir::new("garde-apres-relance");
    let dir = test.created_settings_dir();
    let mac = Mac::new(&dir);
    let (settings, _) = mac.launch();

    settings.shortcut_chosen(f5());
    drop(settings);

    assert_eq!(mac.launch().0.effective_shortcut(), f5());
}

// @spec raccourci.refuser-une-touche-de-texte.non-garde
#[test]
fn a_refused_shift_a_is_not_kept_after_a_relaunch() {
    let test = TestDir::new("non-garde");
    let dir = test.created_settings_dir();
    write_settings(&dir, br#"{"dictation_shortcut": "Cmd droite"}"#);
    let mac = Mac::new(&dir);
    let (settings, _) = mac.launch();

    let shift_a = DictationShortcut::from_gesture(
        Key::Character(KeyCharacter::new('A')),
        Modifiers::NONE.with(Modifier::Shift),
    );
    assert_eq!(shift_a, Err(ShortcutRefusal::TypesText));
    drop(settings);

    assert_eq!(mac.launch().0.effective_shortcut(), DEFAULT_SHORTCUT);
    assert_eq!(
        settings_bytes(&dir),
        br#"{"dictation_shortcut": "Cmd droite"}"#
    );
}

// @spec raccourci.retablir.s-applique-et-se-garde
#[test]
fn the_restored_default_shortcut_is_kept_after_a_relaunch() {
    let test = TestDir::new("retablir");
    let dir = test.created_settings_dir();
    write_settings(&dir, br#"{"dictation_shortcut": "F5"}"#);
    let mac = Mac::new(&dir);
    let (settings, _) = mac.launch();
    assert_eq!(settings.effective_shortcut(), f5());

    settings.shortcut_chosen(DEFAULT_SHORTCUT);
    drop(settings);

    assert_eq!(mac.launch().0.effective_shortcut(), DEFAULT_SHORTCUT);
    assert_eq!(
        settings_json(&dir)["dictation_shortcut"],
        json!("Cmd droite")
    );
}

// @spec reglages.choisir-la-langue-de-dictee.choix-plus-transcrit-garde
#[test]
fn a_language_macos_no_longer_transcribes_stays_in_the_file_and_serves_again_later() {
    let test = TestDir::new("choix-plus-transcrit-garde");
    let dir = test.created_settings_dir();
    write_settings(&dir, br#"{"dictation_language": "it-IT"}"#);
    let mac = Mac::new(&dir);
    let (settings, _) = mac.launch();
    assert_eq!(settings.next_dictation().language, language("fr-FR"));

    settings.set_beeps(Beeps::On);
    drop(settings);
    mac.languages.set(&["fr-FR", "it-IT"]);

    assert_eq!(mac.launch().0.next_dictation().language, language("it-IT"));
}

// @spec reglages.choisir-le-micro.retour-au-micro-de-macos
#[test]
fn going_back_to_the_mac_microphone_is_kept_while_usb_is_plugged() {
    let test = TestDir::new("retour-au-micro-de-macos");
    let dir = test.created_settings_dir();
    write_settings(
        &dir,
        br#"{"microphone": {"id": "micro-usb-1", "name": "Micro USB"}}"#,
    );
    let mac = Mac::new(&dir).plugging(&[microphone("micro-usb-1", "Micro USB")]);
    let (settings, _) = mac.launch();
    assert_eq!(
        settings.next_dictation().microphone,
        Some(MicrophoneId("micro-usb-1".to_owned()))
    );

    settings.choose_microphone(MicrophoneChoice::MacDefault);
    drop(settings);
    let (relaunched, _) = mac.launch();

    assert_eq!(
        relaunched.current().microphone,
        MicrophoneChoice::MacDefault
    );
    assert_eq!(relaunched.next_dictation().microphone, None);
    assert_eq!(settings_json(&dir).get("microphone"), None);
}

// @spec reglages.recevoir-la-dictee.essai-jamais-enregistre
#[test]
fn opening_closing_and_reopening_the_settings_leave_the_file_byte_for_byte() {
    let test = TestDir::new("essai-jamais-enregistre");
    let dir = test.created_settings_dir();
    let content = br#"{"beeps": true}"#;
    write_settings(&dir, content);
    let mac = Mac::new(&dir);

    let (settings, _) = mac.launch();
    settings.opened();
    settings.opened();
    drop(settings);
    mac.launch().0.opened();

    let after = settings_bytes(&dir);
    assert_eq!(after, content);
    assert!(!String::from_utf8_lossy(&after).contains("Bonjour."));
}

#[test]
fn the_user_file_is_in_the_application_support_folder_of_the_home() {
    let test = TestDir::new("emplacement");
    let home = test.root();

    let file = JsonSettingsFile::under_home(Some(home));

    assert_eq!(
        file.path(),
        Some(
            home.join("Library/Application Support/MALOREAN_VOX")
                .join(SETTINGS_FILE_NAME)
        )
    );
    assert!(JsonSettingsFile::user().path().is_some_and(|path| {
        path.ends_with("Library/Application Support/MALOREAN_VOX/settings.json")
    }));
}

#[test]
fn without_a_home_the_file_cannot_be_read_nor_written() {
    let mut file = JsonSettingsFile::under_home(None);

    assert_eq!(file.path(), None);
    assert_eq!(file.read(), domain::settings::SettingsRead::Inaccessible);
    assert!(file.write(&Settings::default()).is_err());
    assert!(file.set_aside(crate::support::LAUNCH_TIME).is_err());
}

#[test]
fn the_file_shows_its_folder_for_debugging() {
    let test = TestDir::new("debogage");
    let dir = test.settings_dir();

    let shown = format!("{:?}", JsonSettingsFile::in_dir(&dir));

    assert!(shown.contains("JsonSettingsFile"), "{shown}");
    assert!(shown.contains(&dir.display().to_string()), "{shown}");
}
