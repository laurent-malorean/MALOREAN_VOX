//! Lecture ligne à ligne bornée, partagée par les lecteurs de `vox-moteur` et `vox-clavier` : une ligne trop longue
//! est sautée jusqu'à sa fin de ligne, ni plus ni moins, et la ligne suivante est lue entière.

use infrastructure::bounded_lines::{Line, next_line};
use std::io::{BufReader, Cursor};

const MAX: usize = 8;

/// Toutes les lignes du flux, lues avec la limite `MAX` et un tampon de lecture de `buffer` octets.
fn lines_of(text: &str, buffer: usize) -> Vec<Line> {
    let mut input = BufReader::with_capacity(buffer, Cursor::new(text.as_bytes().to_vec()));
    std::iter::from_fn(|| next_line(&mut input, MAX)).collect()
}

fn bytes(text: &str) -> Line {
    Line::Bytes(text.as_bytes().to_vec())
}

#[test]
fn a_line_of_the_limit_is_read_whole() {
    assert_eq!(
        lines_of("12345678\nsuite\n", 64),
        vec![bytes("12345678\n"), bytes("suite\n")]
    );
}

#[test]
fn a_line_one_byte_too_long_is_skipped_and_the_next_line_is_read_whole() {
    assert_eq!(
        lines_of("123456789\nsuite\n", 64),
        vec![Line::TooLong, bytes("suite\n")]
    );
}

#[test]
fn a_line_whose_line_end_comes_just_after_the_bound_is_skipped_up_to_it() {
    assert_eq!(
        lines_of("1234567890\nsuite\n", 64),
        vec![Line::TooLong, bytes("suite\n")]
    );
}

#[test]
fn the_end_of_a_long_line_is_never_read_as_a_line() {
    for buffer in [1, 3, 64] {
        assert_eq!(
            lines_of("1234567890{\"type\":\"ended\"}\nsuite\n", buffer),
            vec![Line::TooLong, bytes("suite\n")],
            "tampon de {buffer} octets"
        );
    }
}

#[test]
fn a_long_last_line_without_line_end_ends_the_stream() {
    assert_eq!(
        lines_of("suite\n1234567890abcdef", 4),
        vec![bytes("suite\n"), Line::TooLong]
    );
}
