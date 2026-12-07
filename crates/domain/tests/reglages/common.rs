//! Appui des tests des réglages : langues, micros et champs lus, écrits brièvement.

use domain::settings::{DictationLanguage, Microphone, MicrophoneId, StoredFields, StoredValue};

pub(crate) fn language(id: &str) -> DictationLanguage {
    DictationLanguage(id.to_owned())
}

pub(crate) fn languages(ids: &[&str]) -> Vec<DictationLanguage> {
    ids.iter().map(|id| language(id)).collect()
}

pub(crate) fn microphone(id: &str, name: &str) -> Microphone {
    Microphone {
        id: MicrophoneId(id.to_owned()),
        name: name.to_owned(),
    }
}

pub(crate) fn text(value: &str) -> Option<StoredValue> {
    Some(StoredValue::Text(value.to_owned()))
}

pub(crate) fn beeps_on() -> StoredFields {
    StoredFields {
        beeps: Some(StoredValue::Bool(true)),
        ..StoredFields::default()
    }
}
