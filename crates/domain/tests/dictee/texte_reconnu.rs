//! Texte reconnu à l'arrêt : textes fixés, texte provisoire, jonctions, Unicode.

use domain::dictation::{RecognizedText, is_speech};
use proptest::prelude::*;

enum Received {
    Fixed(&'static str),
    Provisional(&'static str),
}

fn recognized(received: &[Received]) -> RecognizedText {
    let mut text = RecognizedText::default();
    for piece in received {
        match piece {
            Received::Fixed(t) => text.add_fixed((*t).to_owned()),
            Received::Provisional(t) => text.set_provisional((*t).to_owned()),
        }
    }
    text
}

use Received::{Fixed, Provisional};

// @spec dictee.arreter.provisoire-fixe
#[test]
fn the_provisional_text_is_kept_as_is_after_the_fixed_text() {
    let text = recognized(&[Fixed("Bonjour."), Provisional("à tous")]);
    assert_eq!(text.text(), "Bonjour. à tous");
}

// @spec dictee.arreter.plusieurs-textes-fixes
#[test]
fn every_fixed_text_is_kept_in_order_then_the_provisional_text() {
    let text = recognized(&[
        Fixed("Bonjour."),
        Fixed("Comment ça va ?"),
        Provisional("à tous"),
    ]);
    assert_eq!(text.text(), "Bonjour. Comment ça va ? à tous");
}

// @spec dictee.arreter.provisoire-corrige
#[test]
fn only_the_last_provisional_text_counts() {
    let text = recognized(&[Provisional("bon jour"), Provisional("bonjour")]);
    assert_eq!(text.text(), "bonjour");
}

// @spec dictee.arreter.jonction-espace-ajoutee
#[test]
fn one_space_is_added_between_two_pieces_without_space() {
    let text = recognized(&[Fixed("Bonjour."), Fixed("Merci.")]);
    assert_eq!(text.text(), "Bonjour. Merci.");
}

// @spec dictee.arreter.jonction-espace-deja-la
#[test]
fn no_space_is_added_when_the_next_piece_starts_with_one() {
    let text = recognized(&[Fixed("Bonjour."), Provisional(" à tous")]);
    assert_eq!(text.text(), "Bonjour. à tous");
}

// @spec dictee.arreter.jonction-tel-quel
#[test]
fn spaces_already_at_the_junction_are_kept_as_they_are() {
    let text = recognized(&[Fixed("Bonjour.  "), Fixed("Merci.")]);
    assert_eq!(text.text(), "Bonjour.  Merci.");
}

// @spec dictee.arreter.provisoire-remplace-par-le-fixe
#[test]
fn a_fixed_text_replaces_the_provisional_text_in_progress() {
    let text = recognized(&[Provisional("bonjour"), Fixed("Bonjour.")]);
    assert_eq!(text.text(), "Bonjour.");
}

// @spec dictee.arreter.provisoire-efface
#[test]
fn an_empty_provisional_text_erases_the_previous_one() {
    let text = recognized(&[Provisional("bonjour"), Provisional("")]);
    assert_eq!(text.text(), "");
    assert!(text.is_empty());
}

#[test]
fn a_text_with_words_is_not_empty_and_one_with_spaces_only_is() {
    assert!(!recognized(&[Fixed("Bonjour.")]).is_empty());
    assert!(recognized(&[Provisional("   ")]).is_empty());
    assert!(RecognizedText::default().is_empty());
}

// @spec dictee.arreter.unicode-intact
#[test]
fn unicode_is_kept_code_point_for_code_point() {
    let fixed = "Déjà là : « œuvre » — ok 😀";
    let provisional = "cafe\u{301}";
    let text = recognized(&[Fixed(fixed), Provisional(provisional)]);
    let expected: Vec<char> = "Déjà là : « œuvre » — ok 😀 cafe\u{301}".chars().collect();
    assert_eq!(text.text().chars().collect::<Vec<_>>(), expected);
}

#[test]
fn only_a_text_with_something_else_than_spaces_is_speech() {
    assert!(is_speech("bonjour"));
    assert!(is_speech("  a "));
    assert!(!is_speech(""));
    assert!(!is_speech("   "));
    assert!(!is_speech(" \u{a0}\t"));
}

proptest! {
    // La jonction n'ajoute jamais deux espaces, et chaque morceau figure tel quel, dans l'ordre.
    #[test]
    fn every_piece_is_kept_and_at_most_one_space_is_added_per_junction(
        pieces in proptest::collection::vec("[ a-zé.]{0,6}", 0..6),
        provisional in "[ a-z]{0,6}",
    ) {
        let mut text = RecognizedText::default();
        for piece in &pieces {
            text.add_fixed(piece.clone());
        }
        text.set_provisional(provisional.clone());
        let result = text.text();
        let kept: Vec<&String> = pieces.iter().chain(std::iter::once(&provisional))
            .filter(|p| !p.is_empty()).collect();
        let mut rest = result.as_str();
        for (i, piece) in kept.iter().enumerate() {
            if i > 0 && rest.starts_with(' ') && !piece.starts_with(' ') {
                rest = &rest[1..];
            }
            prop_assert!(rest.starts_with(piece.as_str()), "{result:?} ne garde pas {piece:?}");
            rest = &rest[piece.len()..];
        }
        prop_assert_eq!(rest, "");
        let pieces_len: usize = kept.iter().map(|p| p.len()).sum();
        prop_assert!(result.len() <= pieces_len + kept.len().saturating_sub(1));
    }
}
