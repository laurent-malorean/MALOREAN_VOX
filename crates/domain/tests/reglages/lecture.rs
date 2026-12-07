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
use domain::welcome::AccessibilityHistory;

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
        accessibility_granted_before: text("oui"),
    }));

    assert_eq!(loaded.file, SettingsFileFate::Kept);
    assert_eq!(loaded.settings, Settings::default());
}

#[test]
fn an_empty_language_or_microphone_identifier_is_malformed() {
    let loaded = load(SettingsRead::Readable(StoredFields {
        dictation_language: text(""),
        microphone: Some(StoredValue::Microphone(Box::new(
            crate::common::microphone("", "Micro USB"),
        ))),
        ..beeps_on()
    }));

    assert_eq!(loaded.settings.dictation_language, None);
    assert_eq!(loaded.settings.microphone, MicrophoneChoice::MacDefault);
    assert_eq!(loaded.settings.beeps, Beeps::On);
}

#[test]
fn a_chosen_microphone_is_read_with_its_identifier_and_its_name() {
    let loaded = load(SettingsRead::Readable(StoredFields {
        microphone: Some(StoredValue::Microphone(Box::new(
            crate::common::microphone("micro-usb-1", "Micro USB"),
        ))),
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
        accessibility_history: AccessibilityHistory::GrantedBefore,
    };

    assert_eq!(
        settings.stored_fields(),
        StoredFields {
            beeps: Some(StoredValue::Bool(true)),
            dictation_language: text("en-US"),
            microphone: Some(StoredValue::Microphone(Box::new(
                crate::common::microphone("micro-usb-1", "Micro USB")
            ))),
            dictation_shortcut: text("F5"),
            accessibility_granted_before: Some(StoredValue::Bool(true)),
        }
    );
}

fn granted_before(value: StoredValue) -> LoadedSettings {
    load(SettingsRead::Readable(StoredFields {
        accessibility_granted_before: Some(value),
        ..beeps_on()
    }))
}

#[test]
fn granted_before_true_is_read_as_granted_before() {
    let loaded = granted_before(StoredValue::Bool(true));

    assert_eq!(
        loaded.settings.accessibility_history,
        AccessibilityHistory::GrantedBefore
    );
    assert_eq!(loaded.settings.beeps, Beeps::On);
}

#[test]
fn without_granted_before_the_history_is_never_granted() {
    for read in [
        SettingsRead::Missing,
        SettingsRead::Unreadable,
        SettingsRead::Inaccessible,
        SettingsRead::Readable(beeps_on()),
    ] {
        assert_eq!(
            load(read).settings.accessibility_history,
            AccessibilityHistory::NeverGranted
        );
    }
}

// @spec accueil.nouvelle-version.valeur-mal-formee
#[test]
fn a_malformed_granted_before_is_never_granted_and_the_file_and_its_beeps_are_kept() {
    for malformed in [
        StoredValue::Text("oui".to_owned()),
        StoredValue::Other,
        StoredValue::Microphone(Box::new(crate::common::microphone("a", "b"))),
    ] {
        let loaded = granted_before(malformed.clone());

        assert_eq!(loaded.file, SettingsFileFate::Kept, "{malformed:?}");
        assert_eq!(loaded.settings.beeps, Beeps::On, "{malformed:?}");
        assert_eq!(
            loaded.settings.accessibility_history,
            AccessibilityHistory::NeverGranted,
            "{malformed:?}"
        );
    }
}

// @spec accueil.nouvelle-version.valeur-fausse
#[test]
fn granted_before_false_is_never_granted_and_the_file_and_its_beeps_are_kept() {
    let loaded = granted_before(StoredValue::Bool(false));

    assert_eq!(loaded.file, SettingsFileFate::Kept);
    assert_eq!(loaded.settings.beeps, Beeps::On);
    assert_eq!(
        loaded.settings.accessibility_history,
        AccessibilityHistory::NeverGranted
    );
}

// @spec accueil.nouvelle-version.message-a-chaque-lancement
#[test]
fn granted_before_is_written_true_and_read_back_at_the_next_launch() {
    let settings = Settings {
        accessibility_history: AccessibilityHistory::GrantedBefore,
        ..Settings::default()
    };

    let fields = settings.stored_fields();

    assert_eq!(
        fields.accessibility_granted_before,
        Some(StoredValue::Bool(true))
    );
    let relaunched = load(SettingsRead::Readable(fields));
    assert_eq!(
        relaunched.settings.accessibility_history,
        AccessibilityHistory::GrantedBefore
    );
}

// @spec accueil.nouvelle-version.jamais-ecrit-a-faux
#[test]
fn never_granted_writes_no_granted_before_field() {
    let settings = Settings {
        beeps: Beeps::On,
        ..Settings::default()
    };

    let fields = settings.stored_fields();

    assert_eq!(fields.beeps, Some(StoredValue::Bool(true)));
    assert_eq!(fields.accessibility_granted_before, None);
}
