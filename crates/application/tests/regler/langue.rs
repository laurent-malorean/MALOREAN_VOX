//! Langue de dictée dans les Réglages : la langue en vigueur et la liste proposée (exigence
//! `reglages.choisir-la-langue-de-dictee`).

use crate::fakes::{FakeLanguageCatalog, FakeSettingsStore, Mac, language, transcribable};
use application::adjust_settings::SaveOutcome;
use domain::settings::{Beeps, StoredFields, StoredValue};

fn names(view: &application::ports::SettingsView) -> Vec<String> {
    view.languages
        .iter()
        .map(|language| language.name.clone())
        .collect()
}

// @spec reglages.choisir-la-langue-de-dictee.defaut
#[test]
fn without_a_choice_the_mac_language_is_the_dictation_language() {
    let (_, view) = Mac::without_file().preferring(&["fr-FR"]).open_settings();

    assert_eq!(view.language, language("fr-FR"));
    let shown = view
        .languages
        .iter()
        .find(|offered| offered.language == view.language)
        .expect("la langue en vigueur est dans la liste");
    assert_eq!(shown.name, "Français (France)");
}

// @spec reglages.choisir-la-langue-de-dictee.liste
#[test]
fn the_list_offers_exactly_the_languages_macos_can_transcribe() {
    let (_, view) = Mac::without_file().open_settings();

    let mut offered: Vec<String> = view
        .languages
        .iter()
        .map(|offered| offered.language.0.clone())
        .collect();
    offered.sort();
    assert_eq!(offered, vec!["de-DE", "en-US", "fr-FR"]);
}

// @spec reglages.choisir-la-langue-de-dictee.ordre-alphabetique
#[test]
fn the_list_is_in_alphabetical_order_of_the_names() {
    let mut mac = Mac::without_file();
    mac.languages = FakeLanguageCatalog::knowing(&["fr-FR", "en-US", "de-DE"]);

    let (_, view) = mac.open_settings();

    assert_eq!(
        names(&view),
        vec![
            "Deutsch (Deutschland)",
            "English (United States)",
            "Français (France)"
        ]
    );
}

/// Décision prise pendant le développement (plan technique) : le tri ne tient compte ni de la casse ni des accents.
// @spec reglages.choisir-la-langue-de-dictee.ordre-alphabetique
#[test]
fn the_alphabetical_order_ignores_the_accents() {
    let mut mac = Mac::without_file();
    mac.languages = FakeLanguageCatalog::knowing(&["it-IT", "is-IS", "de-DE", "cs-CZ", "en-US"]);

    let (_, view) = mac.open_settings();

    assert_eq!(
        names(&view),
        vec![
            "Čeština (Česko)",
            "Deutsch (Deutschland)",
            "English (United States)",
            "Íslenska (Ísland)",
            "Italiano (Italia)"
        ]
    );
}

// @spec reglages.choisir-la-langue-de-dictee.variante
#[test]
fn a_variant_of_the_mac_language_gives_the_closest_transcribed_language() {
    let (_, view) = Mac::without_file().preferring(&["fr-BE"]).open_settings();

    assert_eq!(view.language, language("fr-FR"));
}

// @spec reglages.choisir-la-langue-de-dictee.choix-garde
#[test]
fn a_chosen_language_stays_when_the_mac_language_changes() {
    let mac = Mac::without_file().preferring(&["fr-FR"]);
    let (settings, _) = mac.launch();
    assert_eq!(
        settings.choose_language(language("en-US")),
        SaveOutcome::Saved
    );

    let (_, view) = mac.preferring(&["de-DE"]).open_settings();

    assert_eq!(view.language, language("en-US"));
}

// @spec reglages.choisir-la-langue-de-dictee.premiere-langue-transcrite
#[test]
fn the_first_preferred_language_that_macos_transcribes_is_taken() {
    let (_, view) = Mac::without_file()
        .preferring(&["br-FR", "de-DE"])
        .open_settings();

    assert_eq!(view.language, language("de-DE"));
}

// @spec reglages.choisir-la-langue-de-dictee.anglais-a-defaut
#[test]
fn without_any_transcribed_preferred_language_english_is_taken() {
    let (_, view) = Mac::without_file().preferring(&["br-FR"]).open_settings();

    assert_eq!(view.language, language("en-US"));
}

// @spec reglages.choisir-la-langue-de-dictee.choix-plus-transcrit-garde
#[test]
fn a_chosen_language_macos_no_longer_transcribes_is_kept_in_the_file() {
    let mut mac = Mac::new(FakeSettingsStore::readable(StoredFields {
        dictation_language: Some(StoredValue::Text("it-IT".to_owned())),
        ..StoredFields::default()
    }));
    let (settings, view) = mac.open_settings();
    assert_eq!(view.language, language("fr-FR"), "la langue utilisée");
    assert_eq!(settings.set_beeps(Beeps::On), SaveOutcome::Saved);

    mac.languages = FakeLanguageCatalog::knowing(&["fr-FR", "de-DE", "en-US", "it-IT"]);
    let (relaunched, view) = mac.open_settings();

    assert_eq!(view.language, language("it-IT"));
    assert_eq!(
        relaunched.current().dictation_language,
        Some(language("it-IT"))
    );
}

// @spec reglages.choisir-la-langue-de-dictee.catalogue-vide
#[test]
fn an_empty_catalog_offers_english_alone() {
    let mut mac = Mac::without_file().preferring(&["fr-FR"]);
    mac.languages = FakeLanguageCatalog::knowing(&[]);

    let (_, view) = mac.open_settings();

    assert_eq!(view.language, language("en-US"));
    assert_eq!(view.languages, vec![transcribable("en-US")]);
    assert_eq!(names(&view), vec!["English (United States)"]);
}

#[test]
fn english_by_default_is_offered_even_when_macos_transcribes_other_languages_only() {
    let mut mac = Mac::without_file().preferring(&["br-FR"]);
    mac.languages = FakeLanguageCatalog::knowing(&["fr-FR", "de-DE"]);

    let (_, view) = mac.open_settings();

    assert_eq!(view.language, language("en-US"));
    assert_eq!(
        names(&view),
        vec![
            "Deutsch (Deutschland)",
            "English (United States)",
            "Français (France)"
        ]
    );
}

#[test]
fn the_list_is_read_again_at_each_opening() {
    let mac = Mac::without_file();
    let (settings, _) = mac.open_settings();
    mac.languages.set(&["fr-FR", "de-DE"]);

    settings.opened();

    let view = mac.display.last_settings();
    assert_eq!(
        view.languages,
        vec![transcribable("de-DE"), transcribable("fr-FR")]
    );
    assert_eq!(view.language, language("fr-FR"));
}

#[test]
fn english_by_default_appears_once_when_macos_offers_it() {
    let (_, view) = Mac::without_file().preferring(&["br-FR"]).open_settings();

    assert_eq!(view.language, language("en-US"));
    assert_eq!(
        names(&view),
        vec![
            "Deutsch (Deutschland)",
            "English (United States)",
            "Français (France)"
        ]
    );
}
