//! Texte à écrire : préparé à partir du texte reconnu à l'arrêt, sans espace au début et suivi d'une seule espace.

use domain::dictation::RecognizedText;
use domain::writing::TextToWrite;

enum Received<'a> {
    Fixed(&'a str),
    Provisional(&'a str),
}

use Received::{Fixed, Provisional};

/// Le texte à écrire d'une dictée qui a reçu ces morceaux, comme à l'arrêt.
fn written(received: &[Received<'_>]) -> Option<String> {
    let mut text = RecognizedText::default();
    for piece in received {
        match piece {
            Fixed(t) => text.add_fixed((*t).to_owned()),
            Provisional(t) => text.set_provisional((*t).to_owned()),
        }
    }
    TextToWrite::from_recognized(&text.text()).map(TextToWrite::into_string)
}

// @spec dictee.ecrire.sans-espace-au-debut
#[test]
fn the_spaces_at_the_start_are_removed() {
    let text = written(&[Fixed("  Bonjour.")]).unwrap();
    assert_eq!(text, "Bonjour. ");
    assert_eq!(text.chars().count(), 9);
}

// @spec dictee.ecrire.espace-finale-deja-la
#[test]
fn a_space_already_at_the_end_is_not_doubled() {
    let text = written(&[Provisional("Bonjour. ")]).unwrap();
    assert_eq!(text, "Bonjour. ");
    assert_eq!(text.chars().count(), 9);
}

// @spec dictee.rien-si-vide.aucune-parole
#[test]
fn nothing_is_written_without_any_recognized_text() {
    assert_eq!(written(&[]), None);
}

// @spec dictee.rien-si-vide.seulement-des-espaces
#[test]
fn nothing_is_written_when_the_text_has_spaces_only() {
    assert_eq!(written(&[Fixed("   ")]), None);
}

// @spec dictee.rien-si-vide.espaces-insecables
#[test]
fn nothing_is_written_when_the_text_has_no_break_spaces_only() {
    assert_eq!(written(&[Fixed("\u{a0}\u{202f}")]), None);
}

// @spec dictee.ecrire.retour-a-la-ligne
#[test]
fn a_line_break_is_written_as_a_space() {
    let text = written(&[Fixed("Ligne un.\nLigne deux.")]).unwrap();
    assert_eq!(text, "Ligne un. Ligne deux. ");
    assert!(!text.contains('\n'));
}

// @spec dictee.ecrire.retours-a-la-ligne-groupes
#[test]
fn every_run_of_line_breaks_tabs_and_their_spaces_becomes_one_space() {
    for separators in ["\n\n", "\r\n", "\r", "\u{2028}", "\u{2029}", " \n ", "\t"] {
        let text = written(&[Fixed(&format!("a{separators}b"))]).unwrap();
        assert_eq!(text, "a b ", "séparateurs {separators:?}");
        assert_eq!(text.chars().count(), 4);
    }
}

// @spec dictee.ecrire.retours-a-la-ligne-groupes
#[test]
fn two_spaces_without_line_break_nor_tab_are_kept() {
    assert_eq!(written(&[Fixed("a  b")]).unwrap(), "a  b ");
}

// @spec dictee.ecrire.retour-a-la-ligne-aux-bords
#[test]
fn a_line_break_at_either_end_leaves_no_space_at_the_start_and_one_at_the_end() {
    for recognized in ["\nBonjour.", "Bonjour.\n"] {
        let text = written(&[Fixed(recognized)]).unwrap();
        assert_eq!(text, "Bonjour. ", "texte reconnu {recognized:?}");
        assert_eq!(text.chars().count(), 9);
    }
}

// @spec dictee.ecrire.retour-a-la-ligne-a-la-jonction
#[test]
fn a_line_break_at_the_junction_gives_one_space() {
    let text = written(&[Fixed("Bonjour.\n"), Provisional("Merci.")]).unwrap();
    assert_eq!(text, "Bonjour. Merci. ");
}

// @spec dictee.rien-si-vide.seulement-des-retours-a-la-ligne
#[test]
fn nothing_is_written_when_the_text_has_line_breaks_tabs_and_spaces_only() {
    assert_eq!(written(&[Fixed("\n\n\t ")]), None);
}

// @spec dictee.ecrire.caracteres-de-controle
#[test]
fn control_characters_other_than_line_breaks_and_tab_are_removed_without_space() {
    let text = written(&[Fixed("a\u{0}b\u{1b}c\u{7f}d")]).unwrap();
    assert_eq!(text, "abcd ");
}

// @spec dictee.rien-si-vide.seulement-des-caracteres-de-controle
#[test]
fn nothing_is_written_when_the_text_has_control_characters_only() {
    assert_eq!(written(&[Fixed("\u{0}\u{1b}")]), None);
}
