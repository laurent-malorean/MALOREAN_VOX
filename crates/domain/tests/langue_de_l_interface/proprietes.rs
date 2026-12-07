//! Propriétés du choix de la langue de l'interface, sur des listes d'identifiants faites au hasard.

use domain::interface_language::InterfaceLanguage;
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;

/// Identifiants proches de ceux du Mac (lettres, chiffres, `-`, `_`), parfois illisibles.
const IDENTIFIER: &str = "[a-zA-Z0-9_?-]{0,12}";
/// Blancs ajoutés autour d'un identifiant.
const BLANKS: &str = "[ \\t\\n]{0,3}";

proptest! {
    // Graines de ce fichier seulement, à côté de lui (`proprietes.regressions`) : les fichiers de propriétés des
    // autres dossiers portent le même nom et partageaient sinon un seul fichier de graines.
    #![proptest_config(ProptestConfig {
        failure_persistence: Some(Box::new(FileFailurePersistence::WithSource("regressions"))),
        ..ProptestConfig::default()
    })]

    // @spec interface.parler-la-langue-du-mac.espace-finale
    #[test]
    fn the_choice_is_one_of_the_six_and_ignores_blanks_around_each_identifier(
        entries in prop::collection::vec((IDENTIFIER, BLANKS, BLANKS), 0..6),
    ) {
        let bare: Vec<&str> = entries.iter().map(|(id, _, _)| id.as_str()).collect();
        let padded: Vec<String> = entries
            .iter()
            .map(|(id, before, after)| format!("{before}{id}{after}"))
            .collect();
        let padded: Vec<&str> = padded.iter().map(String::as_str).collect();

        let language = InterfaceLanguage::from_preferred_languages(&bare);

        prop_assert!(InterfaceLanguage::ALL.contains(&language));
        prop_assert_eq!(InterfaceLanguage::from_preferred_languages(&padded), language);
    }
}
