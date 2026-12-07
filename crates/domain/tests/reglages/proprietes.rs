//! Propriétés des réglages, sur des champs lus, des langues et des micros faits au hasard.

use domain::keyboard::{FunctionKey, KeyCharacter, Modifier, Modifiers};
use domain::settings::{
    Beeps, DictationLanguage, LoadedSettings, Microphone, MicrophoneChoice, MicrophoneId,
    MicrophoneLabel, Settings, SettingsFileFate, SettingsRead, StoredFields, StoredValue,
    default_dictation_language, microphone_options,
};
use domain::shortcut::{CombinationKey, DictationShortcut};
use domain::welcome::AccessibilityHistory;
use proptest::prelude::*;
use std::collections::HashSet;

/// Textes courts, parfois vides.
const TEXT: &str = "[a-zA-Z0-9 -]{0,6}";
/// Identifiants de langue proches de ceux de macOS, parfois sans région ou illisibles.
const LANGUAGE_ID: &str = "(fr|de|en|pt|br|FR|En)(-(FR|BE|DE|US|GB|BR|PT|fr|us))?";
/// Peu de noms, pour faire naître des noms identiques.
const MICROPHONE_NAME: &str = "(Micro USB|Casque|Micro de Léa 🎙)";

fn stored_value() -> impl Strategy<Value = StoredValue> {
    prop_oneof![
        any::<bool>().prop_map(StoredValue::Bool),
        TEXT.prop_map(StoredValue::Text),
        (TEXT, TEXT).prop_map(|(id, name)| {
            StoredValue::Microphone(Box::new(Microphone {
                id: MicrophoneId(id),
                name,
            }))
        }),
        Just(StoredValue::Other),
    ]
}

fn stored_fields() -> impl Strategy<Value = StoredFields> {
    (
        prop::option::of(stored_value()),
        prop::option::of(stored_value()),
        prop::option::of(stored_value()),
        prop::option::of(stored_value()),
        prop::option::of(stored_value()),
    )
        .prop_map(
            |(
                beeps,
                dictation_language,
                microphone,
                dictation_shortcut,
                accessibility_granted_before,
            )| {
                StoredFields {
                    beeps,
                    dictation_language,
                    microphone,
                    dictation_shortcut,
                    accessibility_granted_before,
                }
            },
        )
}

fn microphone() -> impl Strategy<Value = Microphone> {
    ("[a-z0-9-]{1,4}", MICROPHONE_NAME).prop_map(|(id, name)| Microphone {
        id: MicrophoneId(id),
        name,
    })
}

/// Raccourcis acceptés : touches de fonction F1 à F12, combinaisons avec ⌘ ou ⌃.
fn shortcut() -> impl Strategy<Value = DictationShortcut> {
    let with = |control: bool, rest: u8| {
        let mut modifiers = Modifiers::NONE.with(if control {
            Modifier::Control
        } else {
            Modifier::Command
        });
        for (bit, modifier) in [
            (1, Modifier::Option),
            (2, Modifier::Shift),
            (4, Modifier::Command),
        ] {
            if rest & bit != 0 {
                modifiers = modifiers.with(modifier);
            }
        }
        modifiers
    };
    prop_oneof![
        (1_u8..=12, any::<bool>(), 0_u8..8).prop_map(move |(n, control, rest)| {
            DictationShortcut::FunctionKey {
                key: FunctionKey::new(n).expect("F1 à F12"),
                modifiers: with(control, rest),
            }
        }),
        ("[a-z0-9,.é+]", any::<bool>(), 0_u8..8).prop_map(move |(c, control, rest)| {
            DictationShortcut::Combination {
                key: CombinationKey::Character(KeyCharacter::new(
                    c.chars().next().expect("un caractère"),
                )),
                modifiers: with(control, rest),
            }
        }),
    ]
}

fn settings() -> impl Strategy<Value = Settings> {
    (
        any::<bool>(),
        prop::option::of(shortcut()),
        prop::option::of(microphone()),
        prop::option::of("[a-zA-Z-]{1,8}"),
        any::<bool>(),
    )
        .prop_map(
            |(beeps, dictation_shortcut, microphone, language, granted_before)| Settings {
                beeps: if beeps { Beeps::On } else { Beeps::Off },
                dictation_shortcut,
                microphone: microphone
                    .map_or(MicrophoneChoice::MacDefault, MicrophoneChoice::Chosen),
                dictation_language: language.map(DictationLanguage),
                accessibility_history: if granted_before {
                    AccessibilityHistory::GrantedBefore
                } else {
                    AccessibilityHistory::NeverGranted
                },
            },
        )
}

/// Micros branchés aux identifiants deux à deux distincts, comme macOS les donne.
fn connected() -> impl Strategy<Value = Vec<Microphone>> {
    prop::collection::vec(microphone(), 0..6).prop_map(|microphones| {
        let mut seen = HashSet::new();
        microphones
            .into_iter()
            .filter(|microphone| seen.insert(microphone.id.clone()))
            .collect()
    })
}

proptest! {
    #[test]
    fn a_readable_file_is_kept_and_each_malformed_field_alone_takes_its_default(fields in stored_fields()) {
        let loaded = LoadedSettings::from_read(SettingsRead::Readable(fields.clone()));

        prop_assert_eq!(loaded.file, SettingsFileFate::Kept);
        let beeps_on = fields.beeps == Some(StoredValue::Bool(true));
        prop_assert_eq!(loaded.settings.beeps == Beeps::On, beeps_on);
        match fields.dictation_language {
            Some(StoredValue::Text(id)) if !id.is_empty() => {
                prop_assert_eq!(loaded.settings.dictation_language, Some(DictationLanguage(id)));
            }
            _ => prop_assert_eq!(loaded.settings.dictation_language, None),
        }
        match fields.microphone {
            Some(StoredValue::Microphone(microphone)) if !microphone.id.0.is_empty() => {
                prop_assert_eq!(loaded.settings.microphone, MicrophoneChoice::Chosen(*microphone));
            }
            _ => prop_assert_eq!(loaded.settings.microphone, MicrophoneChoice::MacDefault),
        }
        if !matches!(fields.dictation_shortcut, Some(StoredValue::Text(_))) {
            prop_assert_eq!(loaded.settings.dictation_shortcut, None);
        }
        prop_assert_eq!(
            loaded.settings.accessibility_history == AccessibilityHistory::GrantedBefore,
            fields.accessibility_granted_before == Some(StoredValue::Bool(true))
        );
    }

    // « Déjà autorisé » écrit puis relu est gardé : rien ne le ramène à « jamais autorisé ».
    // @spec accueil.nouvelle-version.message-a-chaque-lancement
    #[test]
    fn stored_fields_read_back_give_the_same_settings(settings in settings()) {
        let loaded = LoadedSettings::from_read(SettingsRead::Readable(settings.stored_fields()));

        prop_assert_eq!(loaded.settings, settings);
    }

    #[test]
    fn the_default_language_is_transcribed_or_american_english(
        preferred in prop::collection::vec(LANGUAGE_ID, 0..4),
        transcribable in prop::collection::vec(LANGUAGE_ID, 0..6),
    ) {
        let preferred: Vec<&str> = preferred.iter().map(String::as_str).collect();
        let transcribable: Vec<DictationLanguage> =
            transcribable.into_iter().map(DictationLanguage).collect();

        let language = default_dictation_language(&preferred, &transcribable);

        prop_assert!(
            transcribable.contains(&language) || language.0 == DictationLanguage::FALLBACK,
            "{:?} n'est ni transcrite ni en-US", language
        );
    }

    #[test]
    fn the_microphone_labels_are_distinct_and_the_choice_is_selected(
        connected in connected(),
        chosen in prop::option::of(microphone()),
    ) {
        let choice = chosen.map_or(MicrophoneChoice::MacDefault, MicrophoneChoice::Chosen);

        let options = microphone_options(&choice, &connected);

        let labels: HashSet<&MicrophoneLabel> = options.entries.iter().map(|entry| &entry.label).collect();
        prop_assert_eq!(labels.len(), options.entries.len());
        let selected = &options.entries[options.selected].choice;
        match (&choice, selected) {
            (MicrophoneChoice::MacDefault, MicrophoneChoice::MacDefault) => {}
            (MicrophoneChoice::Chosen(wanted), MicrophoneChoice::Chosen(shown)) => {
                prop_assert_eq!(&wanted.id, &shown.id);
            }
            _ => prop_assert!(false, "choix {:?}, élément choisi {:?}", choice, selected),
        }
        prop_assert_eq!(options.entries.len(), connected.len() + 1 + usize::from(
            matches!(&choice, MicrophoneChoice::Chosen(wanted) if !connected.iter().any(|m| m.id == wanted.id))
        ));
    }
}
