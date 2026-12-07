//! Langues préférées du Mac, lues pour choisir la langue de l'interface au lancement de l'application.

use domain::interface_language::InterfaceLanguage;
use macos::application::{interface_language, preferred_languages};

#[test]
fn the_mac_has_at_least_one_preferred_language_written_as_a_language_tag() {
    let languages = preferred_languages();

    assert!(!languages.is_empty(), "aucune langue préférée lue");
    for language in &languages {
        let base = language.split('-').next().unwrap_or_default();
        assert!(
            (2..=3).contains(&base.len()) && base.chars().all(|c| c.is_ascii_lowercase()),
            "{language}"
        );
    }
}

#[test]
fn the_interface_language_is_the_first_preferred_language_available() {
    let languages = preferred_languages();
    let tags: Vec<&str> = languages.iter().map(String::as_str).collect();

    assert_eq!(
        interface_language(),
        InterfaceLanguage::from_preferred_languages(&tags)
    );
}
