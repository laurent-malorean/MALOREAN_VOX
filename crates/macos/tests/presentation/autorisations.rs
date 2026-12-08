//! Les textes de la section « Autorisations » des Réglages (doc/specs/reglages-autorisations.md,
//! `reglages.parler-les-autorisations`) : neuf textes dans les six catalogues, repris de l'accueil quand ils le sont,
//! et leur place une fois allongés de 30 % (premier filet, sans Mac).

use domain::interface_language::InterfaceLanguage;
use macos::texts::{TextKey, Texts, lengthened_by_30_percent};

fn texts(language: InterfaceLanguage) -> Texts {
    Texts::new(language).unwrap_or_else(|e| panic!("{e}"))
}

/// Les neuf textes, dans l'ordre : nom micro, nom accessibilité, état micro accordé, état micro non accordé, état
/// accessibilité accordé, état accessibilité non accordé, bouton « autoriser », bouton « page du micro », bouton
/// « page d'accessibilité ».
const SECTION_KEYS: [TextKey; 9] = [
    TextKey::SettingsMicrophoneAccess,
    TextKey::SettingsAccessibility,
    TextKey::SettingsStateGranted,
    TextKey::SettingsStateNotGranted,
    TextKey::SettingsAccessibilityStateGranted,
    TextKey::SettingsAccessibilityStateNotGranted,
    TextKey::WelcomeAllowMicrophone,
    TextKey::SettingsMicrophoneSettings,
    TextKey::SettingsAccessibilitySettings,
];

const EXPECTED: [(InterfaceLanguage, [&str; 9]); 6] = [
    (
        InterfaceLanguage::French,
        [
            "Accès au micro",
            "Accessibilité",
            "Accordée",
            "Non accordée",
            "Accordée",
            "Non accordée",
            "Autoriser le micro",
            "Réglages du micro…",
            "Réglages d'accessibilité…",
        ],
    ),
    (
        InterfaceLanguage::German,
        [
            "Mikrofonzugriff",
            "Bedienungshilfen",
            "Erlaubt",
            "Nicht erlaubt",
            "Erlaubt",
            "Nicht erlaubt",
            "Mikrofon erlauben",
            "Mikrofoneinstellungen…",
            "Bedienungshilfen öffnen…",
        ],
    ),
    (
        InterfaceLanguage::English,
        [
            "Microphone Access",
            "Accessibility",
            "Allowed",
            "Not allowed",
            "Allowed",
            "Not allowed",
            "Allow Microphone",
            "Microphone Settings…",
            "Accessibility Settings…",
        ],
    ),
    (
        InterfaceLanguage::Spanish,
        [
            "Acceso a micrófono",
            "Accesibilidad",
            "Permitido",
            "No permitido",
            "Permitida",
            "No permitida",
            "Permitir micrófono",
            "Ajustes del micrófono…",
            "Ajustes de accesibilidad…",
        ],
    ),
    (
        InterfaceLanguage::Italian,
        [
            "Accesso microfono",
            "Accessibilità",
            "Consentito",
            "Non consentito",
            "Consentita",
            "Non consentita",
            "Consenti microfono",
            "Impostazioni microfono…",
            "Impostazioni accessibilità…",
        ],
    ),
    (
        InterfaceLanguage::BrazilianPortuguese,
        [
            "Acesso a microfone",
            "Acessibilidade",
            "Permitido",
            "Não permitido",
            "Permitida",
            "Não permitida",
            "Permitir microfone",
            "Ajustes do microfone…",
            "Ajustes de acessibilidade…",
        ],
    ),
];

// @spec reglages.parler-les-autorisations.textes-dans-les-six-langues
#[test]
fn the_nine_texts_of_the_section_are_those_of_the_specification_in_each_language() {
    for (language, expected) in EXPECTED {
        let texts = texts(language);
        for (key, text) in SECTION_KEYS.into_iter().zip(expected) {
            assert_eq!(texts.get(key), text, "{key:?} en {}", language.tag());
        }
    }
}

// @spec reglages.parler-les-autorisations.textes-dans-les-six-langues
#[test]
fn the_accessibility_states_are_feminine_in_spanish_italian_and_portuguese_only() {
    for language in InterfaceLanguage::ALL {
        let texts = texts(language);
        let same = texts.get(TextKey::SettingsStateGranted)
            == texts.get(TextKey::SettingsAccessibilityStateGranted)
            && texts.get(TextKey::SettingsStateNotGranted)
                == texts.get(TextKey::SettingsAccessibilityStateNotGranted);
        let feminine = matches!(
            language,
            InterfaceLanguage::Spanish
                | InterfaceLanguage::Italian
                | InterfaceLanguage::BrazilianPortuguese
        );
        assert_eq!(
            same,
            !feminine,
            "états de l'accessibilité en {}",
            language.tag()
        );
    }
}

// @spec reglages.parler-les-autorisations.textes-dans-les-six-langues
#[test]
fn the_three_buttons_differ_and_only_the_two_page_buttons_end_with_the_ellipsis() {
    for language in InterfaceLanguage::ALL {
        let texts = texts(language);
        let ask = texts.get(TextKey::WelcomeAllowMicrophone);
        let microphone = texts.get(TextKey::SettingsMicrophoneSettings);
        let accessibility = texts.get(TextKey::SettingsAccessibilitySettings);
        assert!(ask != microphone && ask != accessibility && microphone != accessibility);
        assert!(!ask.contains('…') && !ask.contains("..."), "{ask}");
        for page in [microphone, accessibility] {
            assert!(page.ends_with('…'), "« {page} » en {}", language.tag());
            assert_eq!(page.matches('…').count(), 1);
            assert!(!page.contains("..."));
        }
    }
}

// @spec reglages.parler-les-autorisations.textes-dans-les-six-langues
#[test]
fn the_section_reuses_the_welcome_texts_where_the_specification_says_so() {
    for language in InterfaceLanguage::ALL {
        let texts = texts(language);
        assert_eq!(
            texts.get(TextKey::MenuWelcome),
            texts.get(TextKey::WelcomeWindowTitle),
            "entrée « Accueil » du menu = titre de la fenêtre en {}",
            language.tag()
        );
        for key in [
            TextKey::WelcomeAllowMicrophone,
            TextKey::WelcomeNewVersion,
            TextKey::WelcomeMicrophoneGranted,
            TextKey::WelcomeMicrophoneNotGranted,
            TextKey::WelcomeAccessibilityGranted,
            TextKey::WelcomeAccessibilityNotGranted,
        ] {
            assert!(!texts.get(key).is_empty(), "{key:?} en {}", language.tag());
        }
    }
}

const WIDTH_13: f64 = 6.8;
const WIDTH_11: f64 = 5.5;

#[expect(
    clippy::cast_precision_loss,
    reason = "quelques dizaines de caractères"
)]
fn width(text: &str, per_char: f64) -> f64 {
    lengthened_by_30_percent(text.chars().count()) as f64 * per_char
}

// @spec reglages.parler-les-autorisations.place
#[test]
fn every_section_text_fits_its_place_alone_and_lengthened_by_30_percent() {
    for language in InterfaceLanguage::ALL {
        let texts = texts(language);
        let tag = language.tag();
        for key in [
            TextKey::SettingsMicrophoneAccess,
            TextKey::SettingsAccessibility,
        ] {
            let name = texts.get(key);
            assert!(name.chars().count() <= 18, "nom « {name} » en {tag}");
            assert_eq!(name, name.trim());
            assert!(
                width(name, WIDTH_13) <= 164.0,
                "nom « {name} » à +30 % en {tag}"
            );
        }
        for key in [
            TextKey::SettingsStateGranted,
            TextKey::SettingsStateNotGranted,
            TextKey::SettingsAccessibilityStateGranted,
            TextKey::SettingsAccessibilityStateNotGranted,
        ] {
            let state = texts.get(key);
            assert!(state.chars().count() <= 14, "état « {state} » en {tag}");
            assert_eq!(state, state.trim());
            assert!(
                width(state, WIDTH_11) <= 164.0,
                "état « {state} » à +30 % en {tag}"
            );
        }
        for key in [
            TextKey::WelcomeAllowMicrophone,
            TextKey::SettingsMicrophoneSettings,
            TextKey::SettingsAccessibilitySettings,
        ] {
            let button = texts.get(key);
            assert!(button.chars().count() <= 28, "bouton « {button} » en {tag}");
            assert_eq!(button, button.trim());
            assert!(
                width(button, WIDTH_13) + 24.0 <= 292.0,
                "bouton « {button} » à +30 % en {tag}"
            );
        }
    }
}
