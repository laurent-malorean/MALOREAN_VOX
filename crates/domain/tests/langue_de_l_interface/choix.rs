//! La langue de l'interface est la première langue préférée du Mac parmi les six, l'anglais sinon.

use domain::interface_language::InterfaceLanguage;
use domain::interface_language::InterfaceLanguage::{
    BrazilianPortuguese, English, French, German, Italian, Spanish,
};

fn chosen(preferred: &[&str]) -> InterfaceLanguage {
    InterfaceLanguage::from_preferred_languages(preferred)
}

// @spec interface.parler-la-langue-du-mac.italien
#[test]
fn italian_of_italy_gives_italian() {
    assert_eq!(chosen(&["it-IT"]), Italian);
}

// @spec interface.parler-la-langue-du-mac.japonais
#[test]
fn japanese_gives_english() {
    assert_eq!(chosen(&["ja-JP"]), English);
}

// @spec interface.parler-la-langue-du-mac.portugais-du-bresil
#[test]
fn portuguese_of_brazil_gives_brazilian_portuguese() {
    assert_eq!(chosen(&["pt-BR"]), BrazilianPortuguese);
}

// @spec interface.parler-la-langue-du-mac.portugais-du-portugal
#[test]
fn portuguese_of_portugal_gives_brazilian_portuguese() {
    assert_eq!(chosen(&["pt-PT"]), BrazilianPortuguese);
    assert_eq!(chosen(&["pt-PT", "es-ES"]), BrazilianPortuguese);
}

// @spec interface.parler-la-langue-du-mac.variante
#[test]
fn french_of_canada_gives_french() {
    assert_eq!(chosen(&["fr-CA"]), French);
}

// @spec interface.parler-la-langue-du-mac.premiere-des-six
#[test]
fn the_first_of_the_six_in_the_preferred_order_is_taken() {
    assert_eq!(chosen(&["ja-JP", "it-IT", "de-DE"]), Italian);
}

// @spec interface.parler-la-langue-du-mac.anglais-du-mac
#[test]
fn english_chosen_first_counts_like_the_five_others() {
    assert_eq!(chosen(&["en-GB", "fr-FR"]), English);
}

// @spec interface.parler-la-langue-du-mac.aucune-langue
#[test]
fn no_preferred_language_gives_english() {
    assert_eq!(chosen(&[]), English);
}

// @spec interface.parler-la-langue-du-mac.identifiant-illisible
#[test]
fn unreadable_identifiers_are_skipped() {
    assert_eq!(chosen(&["", "??", "es-ES"]), Spanish);
}

// @spec interface.parler-la-langue-du-mac.seulement-illisibles
#[test]
fn only_unreadable_identifiers_give_english() {
    assert_eq!(chosen(&["", "???"]), English);
}

// @spec interface.parler-la-langue-du-mac.portugais-seul
#[test]
fn portuguese_alone_gives_brazilian_portuguese() {
    assert_eq!(chosen(&["pt"]), BrazilianPortuguese);
}

// @spec interface.parler-la-langue-du-mac.ecriture-et-region
#[test]
fn a_script_does_not_save_another_language_and_a_numeric_region_keeps_its_language() {
    assert_eq!(chosen(&["zh-Hans-CN", "es-419"]), Spanish);
}

// @spec interface.parler-la-langue-du-mac.ancien-format
#[test]
fn underscore_and_unusual_case_are_read() {
    assert_eq!(chosen(&["PT_br"]), BrazilianPortuguese);
}

// @spec interface.parler-la-langue-du-mac.espace-finale
#[test]
fn blanks_around_the_identifier_are_ignored() {
    assert_eq!(chosen(&["it-IT "]), Italian);
    assert_eq!(chosen(&["\tfr-FR"]), French);
}

#[test]
fn each_language_of_the_six_is_found_by_its_bare_identifier() {
    assert_eq!(chosen(&["de"]), German);
    assert_eq!(chosen(&["en"]), English);
    assert_eq!(chosen(&["es"]), Spanish);
    assert_eq!(chosen(&["fr"]), French);
    assert_eq!(chosen(&["it"]), Italian);
    assert_eq!(chosen(&["pt"]), BrazilianPortuguese);
}

#[test]
fn a_first_part_of_one_or_four_letters_or_with_a_non_letter_is_unreadable() {
    assert_eq!(chosen(&["f", "it"]), Italian);
    assert_eq!(chosen(&["fren", "it"]), Italian);
    assert_eq!(chosen(&["f1", "it"]), Italian);
    assert_eq!(chosen(&["fré", "it"]), Italian);
    assert_eq!(chosen(&["-fr", "it"]), Italian);
}

#[test]
fn a_three_letter_language_outside_the_six_is_skipped() {
    assert_eq!(chosen(&["fil-PH", "de-DE"]), German);
}

#[test]
fn a_language_is_found_by_its_identifier_and_only_by_it() {
    for language in InterfaceLanguage::ALL {
        assert_eq!(InterfaceLanguage::from_tag(language.tag()), Some(language));
    }
    assert_eq!(InterfaceLanguage::from_tag("fr-FR"), None);
    assert_eq!(InterfaceLanguage::from_tag(""), None);
}
