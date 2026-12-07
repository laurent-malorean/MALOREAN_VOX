//! Lecture du fichier des réglages : ce que le domaine décide de chaque forme lue (règle
//! `reglages.illisibles-mis-de-cote`). Le classement des octets (vide, tronqué, pas un objet, encodage) revient à
//! l'adaptateur du fichier ; le domaine reçoit `SettingsRead` et décide des réglages et du sort du fichier.

use crate::common::{beeps_on, language, languages, text};
use domain::keyboard::{FunctionKey, Modifiers};
use domain::settings::{
    Beeps, LoadedSettings, MicrophoneChoice, Settings, SettingsFileFate, SettingsRead,
    StoredFields, StoredValue, effective_dictation_language, microphone_to_open,
};
use domain::shortcut::{DEFAULT_SHORTCUT, DictationShortcut, effective_dictation_shortcut};

fn load(read: SettingsRead) -> LoadedSettings {
    LoadedSettings::from_read(read)
}

fn assert_defaults_and_set_aside(read: SettingsRead) {
    let loaded = load(read);
    assert_eq!(loaded.file, SettingsFileFate::SetAside);
    assert_eq!(loaded.settings, Settings::default());
    assert_eq!(loaded.settings.beeps, Beeps::Off);
    assert_eq!(loaded.settings.microphone, MicrophoneChoice::MacDefault);
    assert_eq!(loaded.settings.dictation_language, None);
}

// @spec reglages.appliquer.valeurs-par-defaut
#[test]
fn without_a_settings_file_the_defaults_apply_and_nothing_is_set_aside() {
    let loaded = load(SettingsRead::Missing);

    assert_eq!(loaded.file, SettingsFileFate::Missing);
    assert_eq!(loaded.settings.dictation_shortcut, None);
    assert_eq!(
        effective_dictation_shortcut(loaded.settings.dictation_shortcut.as_ref(), &[]),
        DEFAULT_SHORTCUT
    );
    assert_eq!(DEFAULT_SHORTCUT.to_stored(), "Cmd droite");
    assert_eq!(loaded.settings.beeps, Beeps::Off);
    assert_eq!(loaded.settings.microphone, MicrophoneChoice::MacDefault);
    assert_eq!(microphone_to_open(&loaded.settings.microphone, &[]), None);
    assert_eq!(loaded.settings.dictation_language, None);
    assert_eq!(
        effective_dictation_language(
            loaded.settings.dictation_language.as_ref(),
            &["fr-FR"],
            &languages(&["fr-FR"])
        ),
        language("fr-FR")
    );
}

// @spec reglages.appliquer.champ-inconnu-garde
#[test]
fn a_readable_file_with_an_unknown_field_is_kept_and_its_known_fields_apply() {
    // L'adaptateur du fichier garde `"theme": "sombre"` pour lui : il ne passe au domaine que les champs connus.
    let loaded = load(SettingsRead::Readable(beeps_on()));

    assert_eq!(loaded.file, SettingsFileFate::Kept);
    assert_eq!(loaded.settings.beeps, Beeps::On);
}

// @spec reglages.lire-un-fichier-illisible.abime
// @rule reglages.illisibles-mis-de-cote
#[test]
fn a_damaged_file_is_set_aside_and_the_defaults_apply() {
    assert_defaults_and_set_aside(SettingsRead::Unreadable);
}

// @spec reglages.lire-un-fichier-illisible.vide
#[test]
fn an_empty_file_is_set_aside_and_the_defaults_apply() {
    assert_defaults_and_set_aside(SettingsRead::Unreadable);
}

// @spec reglages.lire-un-fichier-illisible.tronque
#[test]
fn a_truncated_file_is_set_aside_and_the_beeps_stay_off() {
    let loaded = load(SettingsRead::Unreadable);

    assert_eq!(loaded.file, SettingsFileFate::SetAside);
    assert_eq!(loaded.settings.beeps, Beeps::Off);
}

// @spec reglages.lire-un-fichier-illisible.pas-un-objet
#[test]
fn json_that_is_not_an_object_is_set_aside_and_the_defaults_apply() {
    assert_defaults_and_set_aside(SettingsRead::Unreadable);
}

// @spec reglages.lire-un-fichier-illisible.encodage-invalide
#[test]
fn bytes_that_are_not_utf8_are_set_aside_and_the_defaults_apply() {
    assert_defaults_and_set_aside(SettingsRead::Unreadable);
}

#[test]
fn a_file_that_may_not_be_read_is_left_untouched_and_the_defaults_apply() {
    let loaded = load(SettingsRead::Inaccessible);

    assert_eq!(loaded.file, SettingsFileFate::Untouchable);
    assert_eq!(loaded.settings, Settings::default());
}

// @spec reglages.lire-un-fichier-illisible.valeur-absente
#[test]
fn a_file_with_only_the_beeps_turns_them_on_and_leaves_the_rest_to_its_defaults() {
    let loaded = load(SettingsRead::Readable(beeps_on()));

    assert_eq!(loaded.file, SettingsFileFate::Kept);
    assert_eq!(
        loaded.settings,
        Settings {
            beeps: Beeps::On,
            ..Settings::default()
        }
    );
}

// @spec reglages.lire-un-fichier-illisible.valeur-invalide
#[test]
fn a_refused_shortcut_does_not_spoil_the_other_fields_nor_the_file() {
    let loaded = load(SettingsRead::Readable(StoredFields {
        dictation_language: text("en-US"),
        dictation_shortcut: text("Shift+A"),
        ..beeps_on()
    }));

    assert_eq!(loaded.file, SettingsFileFate::Kept);
    assert_eq!(loaded.settings.dictation_shortcut, None);
    assert_eq!(
        effective_dictation_shortcut(loaded.settings.dictation_shortcut.as_ref(), &[]),
        DEFAULT_SHORTCUT
    );
    assert_eq!(loaded.settings.beeps, Beeps::On);
    assert_eq!(loaded.settings.dictation_language, Some(language("en-US")));
}

#[test]
fn a_shortcut_read_from_the_file_is_the_choice_of_the_user() {
    let loaded = load(SettingsRead::Readable(StoredFields {
        dictation_shortcut: text("F5"),
        ..StoredFields::default()
    }));

    assert_eq!(
        loaded.settings.dictation_shortcut,
        Some(DictationShortcut::FunctionKey {
            key: FunctionKey::new(5).expect("F5"),
            modifiers: Modifiers::NONE,
        })
    );
}

// @spec reglages.lire-un-fichier-illisible.mauvais-type
#[test]
fn beeps_of_the_wrong_type_stay_off_and_the_language_still_applies() {
    let loaded = load(SettingsRead::Readable(StoredFields {
        beeps: text("oui"),
        dictation_language: text("en-US"),
        ..StoredFields::default()
    }));

    assert_eq!(loaded.file, SettingsFileFate::Kept);
    assert_eq!(loaded.settings.beeps, Beeps::Off);
    assert_eq!(loaded.settings.dictation_language, Some(language("en-US")));
}

// @spec reglages.choisir-la-langue-de-dictee.identifiant-casse-differente
#[test]
fn a_language_identifier_of_another_case_is_kept_but_the_mac_language_is_used() {
    let loaded = load(SettingsRead::Readable(StoredFields {
        dictation_language: text("en-us"),
        ..beeps_on()
    }));

    assert_eq!(loaded.file, SettingsFileFate::Kept);
    assert_eq!(loaded.settings.beeps, Beeps::On);
    assert_eq!(loaded.settings.dictation_language, Some(language("en-us")));
    assert_eq!(
        effective_dictation_language(
            loaded.settings.dictation_language.as_ref(),
            &["fr-FR"],
            &languages(&["fr-FR", "en-US"])
        ),
        language("fr-FR")
    );
}

#[test]
fn each_malformed_field_alone_takes_its_default() {
    let loaded = load(SettingsRead::Readable(StoredFields {
        beeps: Some(StoredValue::Other),
        dictation_language: Some(StoredValue::Bool(true)),
        microphone: text("micro-usb-1"),
        dictation_shortcut: Some(StoredValue::Other),
    }));

    assert_eq!(loaded.file, SettingsFileFate::Kept);
    assert_eq!(loaded.settings, Settings::default());
}

#[test]
fn an_empty_language_or_microphone_identifier_is_malformed() {
    let loaded = load(SettingsRead::Readable(StoredFields {
        dictation_language: text(""),
        microphone: Some(StoredValue::Microphone {
            id: String::new(),
            name: "Micro USB".to_owned(),
        }),
        ..beeps_on()
    }));

    assert_eq!(loaded.settings.dictation_language, None);
    assert_eq!(loaded.settings.microphone, MicrophoneChoice::MacDefault);
    assert_eq!(loaded.settings.beeps, Beeps::On);
}

#[test]
fn a_chosen_microphone_is_read_with_its_identifier_and_its_name() {
    let loaded = load(SettingsRead::Readable(StoredFields {
        microphone: Some(StoredValue::Microphone {
            id: "micro-usb-1".to_owned(),
            name: "Micro USB".to_owned(),
        }),
        ..StoredFields::default()
    }));

    assert_eq!(
        loaded.settings.microphone,
        MicrophoneChoice::Chosen(crate::common::microphone("micro-usb-1", "Micro USB"))
    );
}

#[test]
fn stored_fields_leave_out_what_the_user_has_not_chosen() {
    assert_eq!(
        Settings::default().stored_fields(),
        StoredFields {
            beeps: Some(StoredValue::Bool(false)),
            ..StoredFields::default()
        }
    );
}

#[test]
fn stored_fields_write_every_choice_of_the_user() {
    let settings = Settings {
        beeps: Beeps::On,
        dictation_shortcut: Some(DictationShortcut::FunctionKey {
            key: FunctionKey::new(5).expect("F5"),
            modifiers: Modifiers::NONE,
        }),
        microphone: MicrophoneChoice::Chosen(crate::common::microphone("micro-usb-1", "Micro USB")),
        dictation_language: Some(language("en-US")),
    };

    assert_eq!(
        settings.stored_fields(),
        StoredFields {
            beeps: Some(StoredValue::Bool(true)),
            dictation_language: text("en-US"),
            microphone: Some(StoredValue::Microphone {
                id: "micro-usb-1".to_owned(),
                name: "Micro USB".to_owned(),
            }),
            dictation_shortcut: text("F5"),
        }
    );
}
