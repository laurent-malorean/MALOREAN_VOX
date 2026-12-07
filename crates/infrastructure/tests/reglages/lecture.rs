//! Lecture du fichier des réglages : classement sans disque par `parse_settings` (taille, UTF-8, JSON, objet), puis
//! lecture sur disque au lancement, avec `AdjustSettings` réel.

use crate::support::{
    Mac, TestDir, microphone, mode_of, set_aside_names, set_mode, settings_bytes, write_settings,
};
use application::adjust_settings::FileAccess;
use application::ports::{SettingsControl, SettingsStore};
use domain::settings::{
    Beeps, DictationLanguage, MicrophoneChoice, SETTINGS_FILE_MAX_BYTES, SettingsFileFate,
    SettingsRead, StoredFields, StoredValue,
};
use domain::shortcut::DEFAULT_SHORTCUT;
use infrastructure::settings_file::{JsonSettingsFile, SETTINGS_FILE_NAME, parse_settings};
use std::fs;

/// Un contenu valide aux bips activés, complété par des espaces jusqu'à `size` octets.
fn beeps_on_padded_to(size: u64) -> Vec<u8> {
    let mut bytes = br#"{"beeps": true}"#.to_vec();
    let size = usize::try_from(size).expect("taille en mémoire");
    bytes.resize(size, b' ');
    bytes
}

fn beeps_on() -> SettingsRead {
    SettingsRead::Readable(StoredFields {
        beeps: Some(StoredValue::Bool(true)),
        ..StoredFields::default()
    })
}

// @spec reglages.lire-un-fichier-illisible.vide
#[test]
fn an_empty_file_is_unreadable() {
    assert_eq!(parse_settings(b""), SettingsRead::Unreadable);
}

// @spec reglages.lire-un-fichier-illisible.tronque
#[test]
fn a_truncated_file_is_unreadable() {
    assert_eq!(
        parse_settings(br#"{"beeps": tru"#),
        SettingsRead::Unreadable
    );
}

// @spec reglages.lire-un-fichier-illisible.abime
#[test]
fn a_file_that_is_not_json_is_unreadable() {
    assert_eq!(parse_settings(b"{pas du json"), SettingsRead::Unreadable);
}

// @spec reglages.lire-un-fichier-illisible.pas-un-objet
#[test]
fn valid_json_that_is_not_an_object_is_unreadable() {
    for content in [&b"[]"[..], b"null", b"42", br#""bips""#] {
        assert_eq!(
            parse_settings(content),
            SettingsRead::Unreadable,
            "{}",
            String::from_utf8_lossy(content)
        );
    }
}

// @spec reglages.lire-un-fichier-illisible.encodage-invalide
#[test]
fn bytes_that_are_not_utf8_are_unreadable() {
    assert_eq!(
        parse_settings(&[0xFF, 0xFE, 0x00, 0x7B]),
        SettingsRead::Unreadable
    );
}

// @spec reglages.lire-un-fichier-illisible.taille-limite
#[test]
fn a_file_of_exactly_the_limit_is_read_and_one_byte_more_is_unreadable() {
    assert_eq!(SETTINGS_FILE_MAX_BYTES, 1_000_000);
    assert_eq!(
        parse_settings(&beeps_on_padded_to(SETTINGS_FILE_MAX_BYTES)),
        beeps_on()
    );
    assert_eq!(
        parse_settings(&beeps_on_padded_to(SETTINGS_FILE_MAX_BYTES + 1)),
        SettingsRead::Unreadable
    );
}

#[test]
fn every_known_field_is_read_by_the_form_of_its_value() {
    let read = parse_settings(
        br#"{"beeps": true, "dictation_language": "en-US",
             "microphone": {"id": "micro-usb-1", "name": "Micro USB"},
             "dictation_shortcut": "F5", "theme": "sombre"}"#,
    );
    assert_eq!(
        read,
        SettingsRead::Readable(StoredFields {
            beeps: Some(StoredValue::Bool(true)),
            dictation_language: Some(StoredValue::Text("en-US".to_owned())),
            microphone: Some(StoredValue::Microphone(Box::new(microphone(
                "micro-usb-1",
                "Micro USB"
            )))),
            dictation_shortcut: Some(StoredValue::Text("F5".to_owned())),
            accessibility_granted_before: None,
        })
    );
}

#[test]
fn a_value_of_another_form_is_other_and_a_missing_field_is_absent() {
    let read = parse_settings(
        br#"{"beeps": 1, "dictation_language": null,
             "microphone": {"id": "micro-usb-1"}, "dictation_shortcut": ["F5"]}"#,
    );
    assert_eq!(
        read,
        SettingsRead::Readable(StoredFields {
            beeps: Some(StoredValue::Other),
            dictation_language: Some(StoredValue::Other),
            microphone: Some(StoredValue::Other),
            dictation_shortcut: Some(StoredValue::Other),
            accessibility_granted_before: None,
        })
    );
    assert_eq!(
        parse_settings(b"{}"),
        SettingsRead::Readable(StoredFields::default())
    );
    assert_eq!(
        parse_settings(br#"{"microphone": {"id": 1, "name": "Micro USB"}}"#),
        SettingsRead::Readable(StoredFields {
            microphone: Some(StoredValue::Other),
            ..StoredFields::default()
        })
    );
}

// @spec reglages.appliquer.valeurs-par-defaut
#[test]
fn without_a_file_the_defaults_apply_and_nothing_is_written_or_set_aside() {
    let test = TestDir::new("valeurs-par-defaut");
    let mac = Mac::new(&test.settings_dir());

    let (settings, report) = mac.launch();

    assert_eq!(report.file, SettingsFileFate::Missing);
    assert_eq!(report.set_aside, None);
    assert_eq!(report.access, FileAccess::Writable);
    assert_eq!(settings.effective_shortcut(), DEFAULT_SHORTCUT);
    let next = settings.next_dictation();
    assert_eq!(next.language, DictationLanguage("fr-FR".to_owned()));
    assert_eq!(next.microphone, None);
    assert_eq!(settings.beeps(), Beeps::Off);
    assert_eq!(settings.current().microphone, MicrophoneChoice::MacDefault);
    assert!(
        !test.settings_dir().exists(),
        "rien n'est créé à la lecture"
    );
}

/// Lance l'application sur un fichier illisible de contenu `content` ; vérifie qu'il est mis de côté à l'heure du
/// lancement avec ses octets inchangés, jamais réécrit, et que les valeurs par défaut s'appliquent.
fn assert_set_aside_untouched(name: &str, content: &[u8]) {
    let test = TestDir::new(name);
    let dir = test.created_settings_dir();
    write_settings(&dir, content);

    let (settings, report) = Mac::new(&dir).launch();

    assert_eq!(report.file, SettingsFileFate::SetAside);
    assert_eq!(
        report
            .set_aside
            .as_ref()
            .map(|name| name.as_str().to_owned()),
        Some("reglages.illisible-20261207-140305".to_owned())
    );
    assert_eq!(
        fs::read(dir.join("reglages.illisible-20261207-140305")).expect("fichier mis de côté"),
        content
    );
    assert!(!dir.join(SETTINGS_FILE_NAME).exists(), "jamais réécrit");
    assert_eq!(settings.current(), domain::settings::Settings::default());
}

// @spec reglages.lire-un-fichier-illisible.abime
#[test]
fn a_damaged_file_is_set_aside_under_the_launch_time_with_its_content() {
    assert_set_aside_untouched("abime", b"{pas du json");
}

// @spec reglages.lire-un-fichier-illisible.vide
#[test]
fn an_empty_file_is_set_aside_and_not_rewritten() {
    assert_set_aside_untouched("vide", b"");
}

// @spec reglages.lire-un-fichier-illisible.tronque
#[test]
fn a_truncated_file_is_set_aside_and_the_beeps_are_off() {
    assert_set_aside_untouched("tronque", br#"{"beeps": tru"#);
}

// @spec reglages.lire-un-fichier-illisible.encodage-invalide
#[test]
fn a_file_that_is_not_utf8_is_set_aside_with_its_bytes() {
    assert_set_aside_untouched("encodage", &[0xFF, 0xFE, 0x00, 0x7B]);
}

// @spec reglages.lire-un-fichier-illisible.trop-gros
#[test]
fn a_file_of_two_megabytes_is_set_aside_and_not_rewritten() {
    let mut content = br#"{"beeps": true}"#.to_vec();
    content.resize(2_000_000, b' ');
    assert_set_aside_untouched("trop-gros", &content);
}

// @spec reglages.lire-un-fichier-illisible.taille-limite
#[test]
fn on_disk_a_file_of_the_limit_is_kept_and_one_byte_more_is_set_aside() {
    let test = TestDir::new("taille-limite");
    let dir = test.created_settings_dir();
    write_settings(&dir, &beeps_on_padded_to(SETTINGS_FILE_MAX_BYTES));

    let (settings, report) = Mac::new(&dir).launch();

    assert_eq!(report.file, SettingsFileFate::Kept);
    assert_eq!(settings.beeps(), Beeps::On);
    assert!(set_aside_names(&dir).is_empty());

    assert_set_aside_untouched(
        "taille-limite-plus-un",
        &beeps_on_padded_to(SETTINGS_FILE_MAX_BYTES + 1),
    );
}

// @spec reglages.lire-un-fichier-illisible.valeur-invalide
#[test]
fn a_refused_shortcut_in_the_file_gives_the_default_shortcut_and_keeps_the_other_values() {
    let test = TestDir::new("valeur-invalide");
    let dir = test.created_settings_dir();
    write_settings(
        &dir,
        br#"{"beeps": true, "dictation_language": "en-US", "dictation_shortcut": "Shift+A"}"#,
    );

    let (settings, report) = Mac::new(&dir).launch();

    assert_eq!(settings.effective_shortcut(), DEFAULT_SHORTCUT);
    assert_eq!(settings.beeps(), Beeps::On);
    assert_eq!(
        settings.next_dictation().language,
        DictationLanguage("en-US".to_owned())
    );
    assert_eq!(report.file, SettingsFileFate::Kept);
    assert!(set_aside_names(&dir).is_empty());
}

// @spec reglages.lire-un-fichier-illisible.lecture-refusee
#[test]
fn a_file_the_application_may_not_read_is_never_touched() {
    let test = TestDir::new("lecture-refusee");
    let dir = test.created_settings_dir();
    let content = br#"{"beeps": true}"#;
    write_settings(&dir, content);
    let path = dir.join(SETTINGS_FILE_NAME);
    set_mode(&path, 0o000);
    let mac = Mac::new(&dir);

    let (settings, report) = mac.launch();
    assert_eq!(report.file, SettingsFileFate::Untouchable);
    assert_eq!(settings.beeps(), Beeps::Off);

    settings.choose_language(DictationLanguage("en-US".to_owned()));

    assert_eq!(
        settings.next_dictation().language,
        DictationLanguage("en-US".to_owned())
    );
    assert_eq!(mac.display.save_failed(), vec![SettingsControl::Language]);
    assert_eq!(mode_of(&path), 0o000);
    assert!(set_aside_names(&dir).is_empty());
    set_mode(&path, 0o644);
    assert_eq!(settings_bytes(&dir), content);
}

#[test]
fn a_settings_path_that_is_a_folder_is_untouchable() {
    let test = TestDir::new("dossier-a-la-place");
    let dir = test.created_settings_dir();
    fs::create_dir(dir.join(SETTINGS_FILE_NAME)).expect("dossier à la place du fichier");

    assert_eq!(
        JsonSettingsFile::in_dir(&dir).read(),
        SettingsRead::Inaccessible
    );
}
