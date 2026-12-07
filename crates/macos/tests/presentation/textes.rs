//! Textes de l'interface : chaque texte existe dans les six catalogues, les textes français sont ceux de la
//! spécification, chaque texte du panneau d'écoute tient en deux lignes une fois allongé de 30 % (premier filet,
//! sans Mac), et la langue de l'interface est celle du Mac, l'anglais sinon.

use macos::texts::{
    InterfaceLanguage, TextKey, Texts, TextsError, lengthened, lengthened_by_30_percent,
    pick_language,
};

fn texts(language: InterfaceLanguage) -> Texts {
    Texts::new(language).unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn every_text_exists_in_each_of_the_six_catalogues() {
    for language in InterfaceLanguage::ALL {
        let texts = texts(language);
        for key in TextKey::ALL {
            assert!(
                !texts.get(key).trim().is_empty(),
                "{key:?} vide en {}",
                language.tag()
            );
        }
    }
}

#[test]
fn each_catalogue_holds_exactly_the_known_texts() {
    for language in InterfaceLanguage::ALL {
        let ids: Vec<&str> = language
            .catalog()
            .lines()
            .filter(|line| !line.starts_with('#') && !line.trim().is_empty())
            .filter_map(|line| line.split(" = ").next())
            .collect();
        let known: Vec<&str> = TextKey::ALL.iter().map(|key| key.id()).collect();
        assert_eq!(ids, known, "catalogue {}", language.tag());
    }
}

#[test]
fn the_six_languages_have_their_own_tag() {
    let tags: Vec<&str> = InterfaceLanguage::ALL.iter().map(|l| l.tag()).collect();
    assert_eq!(tags, ["de", "en", "es", "fr", "it", "pt-BR"]);
}

#[test]
fn the_french_texts_are_those_of_the_specification() {
    let fr = texts(InterfaceLanguage::French);

    assert_eq!(fr.language(), InterfaceLanguage::French);
    assert_eq!(fr.get(TextKey::ListeningPanel), "Panneau d'écoute");
    assert_eq!(fr.get(TextKey::ListeningIndicator), "Voyant d'écoute");
    assert_eq!(fr.get(TextKey::MicLevel), "Niveau du micro");
    assert_eq!(fr.get(TextKey::Message), "Message");
    assert_eq!(fr.get(TextKey::Preparing), "Préparation de la langue…");
    assert_eq!(
        fr.get(TextKey::PreparationFailed),
        "Impossible de préparer la langue : vérifiez la connexion."
    );
    assert_eq!(
        fr.get(TextKey::DictationStopped),
        "La dictée s'est arrêtée."
    );
    assert_eq!(fr.get(TextKey::NoMicrophone), "Aucun micro disponible.");
    assert_eq!(fr.get(TextKey::IconIdle), "MALOREAN_VOX");
    assert_eq!(
        fr.get(TextKey::IconDictating),
        "MALOREAN_VOX — dictée en cours"
    );
    assert_eq!(fr.get(TextKey::MenuStart), "Démarrer la dictée");
    assert_eq!(fr.get(TextKey::MenuStop), "Arrêter la dictée");
}

#[test]
fn the_french_writing_messages_are_those_of_the_specification() {
    let fr = texts(InterfaceLanguage::French);

    assert_eq!(
        fr.get(TextKey::SecureInputRefused),
        "Champ de mot de passe : rien n'a été écrit."
    );
    assert_eq!(
        fr.get(TextKey::WriteFailed),
        "Le texte n'a pas pu être écrit."
    );
}

#[test]
fn the_italian_menu_says_avvia_dettatura() {
    assert_eq!(
        texts(InterfaceLanguage::Italian).get(TextKey::MenuStart),
        "Avvia dettatura"
    );
}

#[test]
fn the_name_malorean_vox_is_never_translated() {
    for language in InterfaceLanguage::ALL {
        let texts = texts(language);
        assert_eq!(texts.get(TextKey::IconIdle), "MALOREAN_VOX");
        assert!(
            texts
                .get(TextKey::IconDictating)
                .starts_with("MALOREAN_VOX ")
        );
    }
}

#[test]
fn the_ellipsis_is_the_single_character_in_every_language() {
    for language in InterfaceLanguage::ALL {
        let preparing = texts(language).get(TextKey::Preparing).to_owned();
        assert!(preparing.ends_with('…'), "{}", language.tag());
        assert!(!preparing.contains("..."), "{}", language.tag());
    }
}

#[test]
fn accessibility_names_are_unique_in_the_panel_in_every_language() {
    let names = [
        TextKey::ListeningPanel,
        TextKey::ListeningIndicator,
        TextKey::MicLevel,
        TextKey::Message,
    ];
    for language in InterfaceLanguage::ALL {
        let texts = texts(language);
        for (i, a) in names.iter().enumerate() {
            for b in &names[i + 1..] {
                assert_ne!(texts.get(*a), texts.get(*b), "{}", language.tag());
            }
        }
    }
}

#[test]
fn the_menu_labels_differ_in_every_language() {
    for language in InterfaceLanguage::ALL {
        let texts = texts(language);
        assert_ne!(texts.get(TextKey::MenuStart), texts.get(TextKey::MenuStop));
        assert_ne!(
            texts.get(TextKey::IconIdle),
            texts.get(TextKey::IconDictating)
        );
    }
}

#[test]
fn panel_texts_are_the_preparation_and_the_five_notices() {
    let panel: Vec<TextKey> = TextKey::ALL
        .into_iter()
        .filter(|key| key.is_panel_text())
        .collect();
    assert_eq!(
        panel,
        [
            TextKey::Preparing,
            TextKey::PreparationFailed,
            TextKey::DictationStopped,
            TextKey::NoMicrophone,
            TextKey::SecureInputRefused,
            TextKey::WriteFailed
        ]
    );
}

#[test]
fn every_panel_text_lengthened_by_30_percent_has_at_most_104_characters() {
    for language in InterfaceLanguage::ALL {
        let texts = texts(language);
        for key in TextKey::ALL.into_iter().filter(|key| key.is_panel_text()) {
            let chars = texts.get(key).chars().count();
            assert!(
                lengthened_by_30_percent(chars) <= 104,
                "{key:?} en {} : {chars} caractères",
                language.tag()
            );
        }
    }
}

#[test]
fn lengthening_by_30_percent_rounds_up() {
    assert_eq!(lengthened_by_30_percent(57), 75);
    assert_eq!(lengthened_by_30_percent(10), 13);
    assert_eq!(lengthened_by_30_percent(80), 104);
    assert_eq!(lengthened_by_30_percent(81), 106);
    assert_eq!(lengthened_by_30_percent(0), 0);
}

#[test]
fn a_lengthened_text_starts_with_the_text_and_repeats_its_words() {
    let text = "La dictée s'est arrêtée.";

    let long = lengthened(text, 32);

    assert_eq!(long, "La dictée s'est arrêtée. La dict");
    assert_eq!(long.chars().count(), 32);
}

#[test]
fn a_lengthened_text_never_ends_with_a_space() {
    let long = lengthened("abc def", 8);

    assert_eq!(long, "abc def a");
}

#[test]
fn a_text_already_long_enough_is_kept_as_is() {
    assert_eq!(lengthened("abc def", 5), "abc def");
    assert_eq!(lengthened("", 5), "");
}

#[test]
fn the_longest_french_message_lengthened_to_74_characters() {
    let fr = texts(InterfaceLanguage::French);

    let long = lengthened(fr.get(TextKey::PreparationFailed), 74);

    assert_eq!(long.chars().count(), 74);
    assert_eq!(
        long,
        "Impossible de préparer la langue : vérifiez la connexion. Impossible de pr"
    );
}

#[test]
fn an_unreadable_or_incomplete_catalogue_is_reported() {
    let missing = TextsError::Missing(InterfaceLanguage::German, "message");
    assert_eq!(
        missing.to_string(),
        "texte « message » absent du catalogue de"
    );
    assert_eq!(
        TextsError::Unreadable(InterfaceLanguage::French).to_string(),
        "catalogue illisible : fr"
    );
}

// --- Langue de l'interface ---

#[test]
fn the_first_preferred_language_of_the_mac_is_taken() {
    assert_eq!(
        pick_language(&["fr-FR", "en-US"]),
        InterfaceLanguage::French
    );
    assert_eq!(pick_language(&["de-DE"]), InterfaceLanguage::German);
    assert_eq!(pick_language(&["es-419"]), InterfaceLanguage::Spanish);
    assert_eq!(pick_language(&["it"]), InterfaceLanguage::Italian);
    assert_eq!(pick_language(&["en-GB"]), InterfaceLanguage::English);
    assert_eq!(pick_language(&["fr-CA"]), InterfaceLanguage::French);
}

#[test]
fn english_first_wins_over_a_later_language() {
    assert_eq!(
        pick_language(&["en-US", "fr-FR"]),
        InterfaceLanguage::English
    );
}

#[test]
fn an_unavailable_language_is_skipped_for_the_next_preferred_one() {
    assert_eq!(
        pick_language(&["zh-Hans-CN", "ja-JP", "it-IT"]),
        InterfaceLanguage::Italian
    );
}

#[test]
fn english_is_taken_when_no_preferred_language_is_available() {
    assert_eq!(
        pick_language(&["ja-JP", "zh-Hans"]),
        InterfaceLanguage::English
    );
    assert_eq!(pick_language(&[]), InterfaceLanguage::English);
    assert_eq!(pick_language(&["", "???"]), InterfaceLanguage::English);
}

#[test]
fn only_brazilian_portuguese_is_available() {
    assert_eq!(
        pick_language(&["pt-BR"]),
        InterfaceLanguage::BrazilianPortuguese
    );
    assert_eq!(
        pick_language(&["pt"]),
        InterfaceLanguage::BrazilianPortuguese
    );
    assert_eq!(
        pick_language(&["pt-PT", "es-ES"]),
        InterfaceLanguage::Spanish
    );
}

// --- Panneau d'essai : langue et texte donnés par leur identifiant ---

#[test]
fn a_language_and_a_text_are_found_by_their_identifier() {
    for language in InterfaceLanguage::ALL {
        assert_eq!(InterfaceLanguage::from_tag(language.tag()), Some(language));
    }
    for key in TextKey::ALL {
        assert_eq!(TextKey::from_id(key.id()), Some(key));
    }
    assert_eq!(InterfaceLanguage::from_tag("fr-FR"), None);
    assert_eq!(InterfaceLanguage::from_tag(""), None);
    assert_eq!(TextKey::from_id("inconnu"), None);
}
