//! Textes de l'accueil dans les six catalogues (niveau 1, sans fenêtre) : présence, titre de la fenêtre dans chaque
//! langue, place unique du raccourci dans les conclusions, nom MALOREAN_VOX non traduit, textes français de la
//! spécification.

use domain::interface_language::InterfaceLanguage;
use macos::texts::{Phrase, TextKey, Texts};

fn texts(language: InterfaceLanguage) -> Texts {
    Texts::new(language).unwrap_or_else(|e| panic!("{e}"))
}

/// Les douze textes de l'accueil.
const WELCOME_KEYS: [TextKey; 12] = [
    TextKey::WelcomeWindowTitle,
    TextKey::WelcomeTitle,
    TextKey::WelcomeMicrophoneGranted,
    TextKey::WelcomeMicrophoneNotGranted,
    TextKey::WelcomeAccessibilityGranted,
    TextKey::WelcomeAccessibilityNotGranted,
    TextKey::WelcomeAllowMicrophone,
    TextKey::WelcomeOpenMicrophoneSettings,
    TextKey::WelcomeOpenAccessibilitySettings,
    TextKey::WelcomeNewVersion,
    TextKey::WelcomeConclusionTap,
    TextKey::WelcomeConclusionPress,
];

/// Une valeur témoin à la place du raccourci, pour compter ses apparitions.
const MARK: &str = "<RACCOURCI>";

// @spec interface.parler-la-langue-du-mac.accueil-dans-les-six-langues
#[test]
fn the_welcome_texts_exist_in_the_six_languages_with_their_window_title() {
    let titles = [
        (InterfaceLanguage::German, "Willkommen"),
        (InterfaceLanguage::English, "Welcome"),
        (InterfaceLanguage::Spanish, "Bienvenida"),
        (InterfaceLanguage::French, "Accueil"),
        (InterfaceLanguage::Italian, "Benvenuto"),
        (InterfaceLanguage::BrazilianPortuguese, "Boas-vindas"),
    ];
    for (language, title) in titles {
        let texts = texts(language);
        let tag = language.tag();
        for key in WELCOME_KEYS {
            let text = texts.get(key);
            assert!(!text.is_empty(), "{key:?} vide en {tag}");
            assert_eq!(text, text.trim(), "{key:?} entouré d'espaces en {tag}");
        }
        for phrase in [
            Phrase::ConclusionTap { shortcut: MARK },
            Phrase::ConclusionPress { shortcut: MARK },
        ] {
            let conclusion = texts.phrase(phrase);
            assert_eq!(conclusion.matches(MARK).count(), 1, "{conclusion} en {tag}");
            assert_eq!(conclusion, conclusion.trim(), "{conclusion} en {tag}");
        }
        assert!(texts.get(TextKey::WelcomeTitle).contains("MALOREAN_VOX"));
        assert!(
            texts
                .get(TextKey::WelcomeNewVersion)
                .contains("MALOREAN_VOX")
        );
        let buttons = [
            texts.get(TextKey::WelcomeAllowMicrophone),
            texts.get(TextKey::WelcomeOpenMicrophoneSettings),
            texts.get(TextKey::WelcomeOpenAccessibilitySettings),
        ];
        assert_ne!(buttons[0], buttons[1], "{tag}");
        assert_ne!(buttons[0], buttons[2], "{tag}");
        assert_ne!(buttons[1], buttons[2], "{tag}");
        assert_eq!(texts.get(TextKey::WelcomeWindowTitle), title);
    }
}

#[test]
fn the_french_welcome_texts_are_those_of_the_specification() {
    let fr = texts(InterfaceLanguage::French);

    assert_eq!(fr.get(TextKey::WelcomeTitle), "Bienvenue dans MALOREAN_VOX");
    assert_eq!(
        fr.get(TextKey::WelcomeMicrophoneGranted),
        "Micro : accordée. Pour entendre votre voix."
    );
    assert_eq!(
        fr.get(TextKey::WelcomeMicrophoneNotGranted),
        "Micro : non accordée. Pour entendre votre voix."
    );
    assert_eq!(
        fr.get(TextKey::WelcomeAccessibilityGranted),
        "Accessibilité : accordée. Pour écrire le texte et reconnaître le raccourci de dictée dans les autres \
         applications."
    );
    assert_eq!(
        fr.get(TextKey::WelcomeAccessibilityNotGranted),
        "Accessibilité : non accordée. Pour écrire le texte et reconnaître le raccourci de dictée dans les autres \
         applications."
    );
    assert_eq!(
        fr.get(TextKey::WelcomeAllowMicrophone),
        "Autoriser le micro"
    );
    assert_eq!(
        fr.get(TextKey::WelcomeOpenMicrophoneSettings),
        "Ouvrir les réglages du micro"
    );
    assert_eq!(
        fr.get(TextKey::WelcomeOpenAccessibilitySettings),
        "Ouvrir les réglages d'accessibilité"
    );
    assert_eq!(
        fr.get(TextKey::WelcomeNewVersion),
        "Nouvelle version : désactivez puis réactivez MALOREAN_VOX dans Accessibilité."
    );
    assert_eq!(
        fr.phrase(Phrase::ConclusionTap {
            shortcut: "⌘ droite"
        }),
        "Tout est prêt : tapotez ⌘ droite pour dicter."
    );
    assert_eq!(
        fr.phrase(Phrase::ConclusionPress { shortcut: "F5" }),
        "Tout est prêt : pressez F5 pour dicter."
    );
}
