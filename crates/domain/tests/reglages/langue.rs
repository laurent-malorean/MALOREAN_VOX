//! Langue de dictée par défaut et langue en vigueur (ontologie, « Langue de dictée ») : les critères du choix sont
//! prouvés au niveau 2 par le cas d'usage ; ici, la règle elle-même.

use crate::common::{language, languages};
use domain::settings::{
    DictationLanguage, default_dictation_language, effective_dictation_language,
};

const CATALOG: [&str; 3] = ["fr-FR", "de-DE", "en-US"];

fn default_for(preferred: &[&str], transcribable: &[&str]) -> DictationLanguage {
    default_dictation_language(preferred, &languages(transcribable))
}

#[test]
fn the_first_preferred_language_that_macos_transcribes_is_the_default() {
    assert_eq!(default_for(&["fr-FR"], &CATALOG), language("fr-FR"));
    assert_eq!(
        default_for(&["de-DE", "fr-FR"], &CATALOG),
        language("de-DE")
    );
}

#[test]
fn a_variant_gives_the_closest_language_whose_region_is_the_language() {
    assert_eq!(default_for(&["fr-BE"], &CATALOG), language("fr-FR"));
    assert_eq!(
        default_for(&["fr-BE"], &["fr-CA", "fr-FR", "fr-CH"]),
        language("fr-FR")
    );
}

#[test]
fn a_variant_is_matched_whatever_the_case_of_the_preference() {
    assert_eq!(default_for(&["FR-be"], &CATALOG), language("fr-FR"));
}

#[test]
fn an_english_variant_gives_american_english() {
    assert_eq!(
        default_for(&["en-IE"], &["en-AU", "en-GB", "en-US"]),
        language("en-US")
    );
}

#[test]
fn otherwise_a_variant_gives_the_first_identifier_of_its_language() {
    assert_eq!(
        default_for(&["es-MX"], &["es-US", "fr-FR", "es-CL"]),
        language("es-CL")
    );
}

#[test]
fn a_preferred_language_without_any_transcribed_variant_gives_way_to_the_next() {
    assert_eq!(
        default_for(&["br-FR", "de-DE"], &CATALOG),
        language("de-DE")
    );
}

#[test]
fn an_exact_preference_wins_over_the_closest_variant() {
    assert_eq!(
        default_for(&["fr-CA"], &["fr-FR", "fr-CA"]),
        language("fr-CA")
    );
}

#[test]
fn without_any_transcribed_preferred_language_the_default_is_american_english() {
    assert_eq!(default_for(&["br-FR"], &CATALOG), language("en-US"));
    assert_eq!(default_for(&[], &CATALOG), language("en-US"));
}

#[test]
fn with_an_empty_catalog_the_default_is_american_english() {
    assert_eq!(
        default_for(&["fr-FR"], &[]),
        language(DictationLanguage::FALLBACK)
    );
    assert_eq!(DictationLanguage::FALLBACK, "en-US");
}

#[test]
fn a_chosen_language_that_macos_transcribes_is_used() {
    assert_eq!(
        effective_dictation_language(Some(&language("en-US")), &["fr-FR"], &languages(&CATALOG)),
        language("en-US")
    );
}

#[test]
fn a_chosen_language_that_macos_no_longer_transcribes_gives_way_to_the_default() {
    assert_eq!(
        effective_dictation_language(Some(&language("it-IT")), &["fr-FR"], &languages(&CATALOG)),
        language("fr-FR")
    );
}

#[test]
fn without_a_choice_the_default_is_used() {
    assert_eq!(
        effective_dictation_language(None, &["de-DE"], &languages(&CATALOG)),
        language("de-DE")
    );
}
