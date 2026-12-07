//! Propriétés du texte à écrire, sur des textes faits au hasard.

use domain::writing::TextToWrite;
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;

/// Lettres, accents, émoji, espaces ordinaires et insécables, séparateurs et caractères de contrôle mêlés.
const MIXED: &str = "[aé😀 \\x{a0}\\x{202f}\\t\\n\\r\\x{b}\\x{c}\\x{85}\\x{2028}\\x{2029}\\x{0}\\x{1b}\\x{7f}\\x{9f}]{0,16}";

fn is_separator(c: char) -> bool {
    matches!(
        c,
        '\n' | '\r' | '\t' | '\u{b}' | '\u{c}' | '\u{85}' | '\u{2028}' | '\u{2029}'
    )
}

proptest! {
    // Graines de ce fichier seulement, à côté de lui (`proprietes.regressions`) : les fichiers de propriétés des
    // autres dossiers portent le même nom et partageaient sinon un seul fichier de graines.
    #![proptest_config(ProptestConfig {
        failure_persistence: Some(Box::new(FileFailurePersistence::WithSource("regressions"))),
        ..ProptestConfig::default()
    })]

    // @rule ecriture.espace-finale
    #[test]
    fn the_text_starts_without_blank_and_ends_with_exactly_one_space(recognized in MIXED) {
        if let Some(text) = TextToWrite::from_recognized(&recognized) {
            let text = text.as_str();
            prop_assert!(!text.starts_with(char::is_whitespace), "{text:?}");
            prop_assert!(text.ends_with(' '), "{text:?}");
            let before_last = text.chars().rev().nth(1);
            prop_assert!(before_last.is_some_and(|c| !c.is_whitespace()), "{text:?}");
            prop_assert!(!text.chars().any(|c| is_separator(c) || c.is_control()), "{text:?}");
        }
    }

    // @rule ecriture.rien-si-texte-vide
    #[test]
    fn nothing_is_written_exactly_when_nothing_but_blanks_and_controls_was_recognized(recognized in MIXED) {
        let nothing_to_write = recognized.chars().all(|c| c.is_whitespace() || c.is_control());
        prop_assert_eq!(TextToWrite::from_recognized(&recognized).is_none(), nothing_to_write);
    }

    #[test]
    fn a_text_without_blank_nor_control_is_kept_as_is_followed_by_a_space(recognized in "[^\\s\\p{Cc}]{1,16}") {
        let text = TextToWrite::from_recognized(&recognized).map(TextToWrite::into_string);
        prop_assert_eq!(text, Some(format!("{recognized} ")));
    }

    #[test]
    fn preparing_a_text_to_write_again_changes_nothing(recognized in MIXED) {
        if let Some(text) = TextToWrite::from_recognized(&recognized) {
            prop_assert_eq!(TextToWrite::from_recognized(text.as_str()), Some(text));
        }
    }

    #[test]
    fn any_text_gives_a_text_without_control_character(recognized in any::<String>()) {
        if let Some(text) = TextToWrite::from_recognized(&recognized) {
            prop_assert!(!text.as_str().chars().any(char::is_control), "{text:?}");
        }
    }
}
