//! Présentation des Réglages, sans fenêtre : textes et identifiants de la fenêtre, libellé d'un raccourci de dictée,
//! libellés des micros, zone de chaque message, raccourcis d'édition, place des traductions allongées de 30 %.
//! Attendus : doc/changes/reglages/ui-plan.md (« Textes », « Clavier et accessibilité de la fenêtre », « Taille et
//! place ») et technical-plan.md (étape 10, décision « Raccourcis d'édition du champ d'essai et ⌘W »).

use application::ports::{LaunchAtLoginNotice, SettingsControl, ShortcutNotice};
use domain::interface_language::InterfaceLanguage;
use domain::keyboard::{
    FunctionKey, KeyCharacter, Modifier, Modifiers, NamedKey, Side, SidedModifier,
};
use domain::settings::MicrophoneLabel;
use domain::shortcut::{CombinationKey, DEFAULT_SHORTCUT, DictationShortcut, ShortcutRefusal, Tap};
use macos::accessibility_ids;
use macos::settings_presentation::{
    KeyFlags, MessageZone, StandardKeyAction, launch_at_login_notice_text, message_zone,
    microphone_label, shortcut_label, shortcut_notice_text, standard_key_action,
};
use macos::texts::{TextKey, Texts, catalog, lengthened_by_30_percent};

fn texts(language: InterfaceLanguage) -> Texts {
    Texts::new(language).unwrap_or_else(|e| panic!("{e}"))
}

fn fr() -> Texts {
    texts(InterfaceLanguage::French)
}

/// Les 29 clés de la section « Textes » du plan d'interface.
const SETTINGS_TEXT_IDS: [&str; 29] = [
    "reglages-titre",
    "reglages-raccourci",
    "reglages-raccourci-aide",
    "reglages-raccourci-en-attente",
    "reglages-retablir-le-raccourci",
    "reglages-langue-de-dictee",
    "reglages-micro",
    "reglages-micro-de-macos",
    "reglages-micro-debranche",
    "reglages-micro-numerote",
    "reglages-essai-de-la-dictee",
    "reglages-bips",
    "reglages-lancer-a-l-ouverture-de-session",
    "reglages-ouvrir-l-accueil",
    "reglages-ouvrir-l-accueil-aide",
    "message-raccourci-texte",
    "message-raccourci-touche-seule",
    "message-raccourci-hors-des-formes",
    "message-raccourci-de-macos",
    "message-enregistrement-impossible",
    "message-activation-impossible",
    "message-desactivation-impossible",
    "raccourci-touche-seule-gauche",
    "raccourci-touche-seule-droite",
    "touche-espace",
    "touche-retour",
    "touche-suppr",
    "touche-tab",
    "touche-echap",
];

const fn modifiers(list: &[Modifier]) -> Modifiers {
    let mut all = Modifiers::NONE;
    let mut i = 0;
    while i < list.len() {
        all = all.with(list[i]);
        i += 1;
    }
    all
}

fn function_key(number: u8, list: &[Modifier]) -> DictationShortcut {
    DictationShortcut::FunctionKey {
        key: FunctionKey::new(number).unwrap_or_else(|| panic!("F{number}")),
        modifiers: modifiers(list),
    }
}

fn character(c: char, list: &[Modifier]) -> DictationShortcut {
    DictationShortcut::Combination {
        key: CombinationKey::Character(KeyCharacter::new(c)),
        modifiers: modifiers(list),
    }
}

fn named(key: NamedKey, list: &[Modifier]) -> DictationShortcut {
    DictationShortcut::Combination {
        key: CombinationKey::Named(key),
        modifiers: modifiers(list),
    }
}

const fn command() -> KeyFlags {
    KeyFlags {
        command: true,
        shift: false,
        option: false,
        control: false,
        caps_lock: false,
    }
}

// --- Textes et identifiants ---

#[test]
fn the_29_settings_texts_are_in_each_of_the_six_catalogues() {
    for id in SETTINGS_TEXT_IDS {
        let key = TextKey::from_id(id).unwrap_or_else(|| panic!("clé absente de TextKey : {id}"));
        for language in InterfaceLanguage::ALL {
            let texts = texts(language);
            assert!(
                catalog(language)
                    .lines()
                    .any(|line| line.starts_with(&format!("{id} = "))),
                "{id} absent du catalogue {}",
                language.tag()
            );
            let text = texts.get(key);
            assert!(!text.trim().is_empty(), "{id} vide en {}", language.tag());
            assert_eq!(
                text,
                text.trim(),
                "{id} entouré d'espaces en {}",
                language.tag()
            );
            assert!(
                !text.contains("..."),
                "{id} : trois points en {}",
                language.tag()
            );
        }
    }
}

const FRENCH_SETTINGS_TEXTS: [(TextKey, &str); 25] = [
    (TextKey::SettingsTitle, "Réglages"),
    (TextKey::SettingsShortcut, "Raccourci"),
    (
        TextKey::SettingsShortcutHelp,
        "Cliquez, ou appuyez sur Espace, puis pressez le nouveau raccourci.",
    ),
    (TextKey::SettingsShortcutWaiting, "Pressez un raccourci…"),
    (
        TextKey::SettingsRestoreShortcut,
        "Rétablir le raccourci par défaut",
    ),
    (TextKey::SettingsLanguage, "Langue de dictée"),
    (TextKey::SettingsMicrophone, "Micro"),
    (TextKey::SettingsMacMicrophone, "Micro de macOS"),
    (TextKey::SettingsTryDictation, "Essai de la dictée"),
    (
        TextKey::SettingsBeeps,
        "Bips au début et à la fin de la dictée",
    ),
    (
        TextKey::SettingsLaunchAtLogin,
        "Lancer à l'ouverture de session",
    ),
    (TextKey::SettingsOpenWelcome, "Ouvrir l'accueil"),
    (
        TextKey::SettingsOpenWelcomeHelp,
        "Autorisations micro et accessibilité",
    ),
    (
        TextKey::ShortcutTypesText,
        "Ce raccourci taperait du texte : ajoutez ⌘ ou ⌃.",
    ),
    (
        TextKey::ShortcutSpecialKeyAlone,
        "Cette touche ne peut pas servir seule : ajoutez ⌘ ou ⌃.",
    ),
    (
        TextKey::ShortcutNotAShortcut,
        "Ce geste ne peut pas servir de raccourci.",
    ),
    (
        TextKey::ShortcutTakenByMacos,
        "Ce raccourci est déjà pris par macOS.",
    ),
    (
        TextKey::SaveFailed,
        "Impossible d'enregistrer les réglages.",
    ),
    (
        TextKey::EnableLaunchAtLoginFailed,
        "Impossible d'activer le lancement à l'ouverture de session.",
    ),
    (
        TextKey::DisableLaunchAtLoginFailed,
        "Impossible de désactiver le lancement à l'ouverture de session.",
    ),
    (TextKey::KeySpace, "Espace"),
    (TextKey::KeyReturn, "Retour"),
    (TextKey::KeyDelete, "Suppr"),
    (TextKey::KeyTab, "Tab"),
    (TextKey::KeyEscape, "Échap"),
];

#[test]
fn the_french_settings_texts_are_those_of_the_interface_plan() {
    let fr = fr();
    for (key, text) in FRENCH_SETTINGS_TEXTS {
        assert_eq!(fr.get(key), text, "{key:?}");
    }
}

#[test]
fn the_14_settings_identifiers_are_those_of_the_interface_plan() {
    let expected = [
        (accessibility_ids::SETTINGS, "vox.reglages"),
        (
            accessibility_ids::SETTINGS_SHORTCUT,
            "vox.reglages.raccourci",
        ),
        (
            accessibility_ids::SETTINGS_SHORTCUT_MESSAGE,
            "vox.reglages.raccourci.message",
        ),
        (
            accessibility_ids::SETTINGS_RESTORE_SHORTCUT,
            "vox.reglages.retablir-le-raccourci",
        ),
        (
            accessibility_ids::SETTINGS_LANGUAGE,
            "vox.reglages.langue-de-dictee",
        ),
        (
            accessibility_ids::SETTINGS_LANGUAGE_MESSAGE,
            "vox.reglages.langue-de-dictee.message",
        ),
        (accessibility_ids::SETTINGS_MICROPHONE, "vox.reglages.micro"),
        (
            accessibility_ids::SETTINGS_MICROPHONE_MESSAGE,
            "vox.reglages.micro.message",
        ),
        (
            accessibility_ids::SETTINGS_TRY_DICTATION,
            "vox.reglages.essai-de-la-dictee",
        ),
        (accessibility_ids::SETTINGS_BEEPS, "vox.reglages.bips"),
        (
            accessibility_ids::SETTINGS_BEEPS_MESSAGE,
            "vox.reglages.bips.message",
        ),
        (
            accessibility_ids::SETTINGS_LAUNCH_AT_LOGIN,
            "vox.reglages.lancer-a-l-ouverture-de-session",
        ),
        (
            accessibility_ids::SETTINGS_LAUNCH_AT_LOGIN_MESSAGE,
            "vox.reglages.lancer-a-l-ouverture-de-session.message",
        ),
        (
            accessibility_ids::SETTINGS_OPEN_WELCOME,
            "vox.reglages.ouvrir-l-accueil",
        ),
    ];
    for (id, text) in expected {
        assert_eq!(id, text);
    }
    let settings = accessibility_ids::ALL
        .iter()
        .filter(|id| id.starts_with("vox.reglages"))
        .count();
    assert_eq!(settings, 14, "identifiants des Réglages dans ALL");
}

#[test]
fn the_accessibility_names_of_the_eight_controls_are_unique_in_every_language() {
    let names = [
        TextKey::SettingsShortcut,
        TextKey::SettingsRestoreShortcut,
        TextKey::SettingsLanguage,
        TextKey::SettingsMicrophone,
        TextKey::SettingsTryDictation,
        TextKey::SettingsBeeps,
        TextKey::SettingsLaunchAtLogin,
        TextKey::SettingsOpenWelcome,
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

// --- Libellé d'un raccourci ---

#[test]
fn the_default_shortcut_reads_right_command_in_the_order_of_each_language() {
    assert_eq!(shortcut_label(&DEFAULT_SHORTCUT, &fr()), "⌘ droite");
    assert_eq!(
        shortcut_label(&DEFAULT_SHORTCUT, &texts(InterfaceLanguage::English)),
        "Right ⌘"
    );
    let left_option = DictationShortcut::Tap(Tap(SidedModifier {
        modifier: Modifier::Option,
        side: Side::Left,
    }));
    assert_eq!(shortcut_label(&left_option, &fr()), "⌥ gauche");
    assert_eq!(
        shortcut_label(&left_option, &texts(InterfaceLanguage::German)),
        "⌥ links"
    );
}

#[test]
fn a_function_key_and_a_combination_read_as_apple_writes_them() {
    let fr = fr();
    assert_eq!(shortcut_label(&function_key(5, &[]), &fr), "F5");
    assert_eq!(
        shortcut_label(&character('d', &[Modifier::Shift, Modifier::Control]), &fr),
        "⌃⇧D"
    );
    assert_eq!(
        shortcut_label(&function_key(5, &[Modifier::Shift, Modifier::Option]), &fr),
        "⌥⇧F5"
    );
    assert_eq!(
        shortcut_label(&character(',', &[Modifier::Command]), &fr),
        "⌘,"
    );
    assert_eq!(
        shortcut_label(&named(NamedKey::Return, &[Modifier::Control]), &fr),
        "⌃Retour"
    );
    assert_eq!(
        shortcut_label(&named(NamedKey::Delete, &[Modifier::Control]), &fr),
        "⌃Suppr"
    );
    assert_eq!(
        shortcut_label(
            &named(NamedKey::Space, &[Modifier::Command, Modifier::Shift]),
            &fr
        ),
        "⇧⌘Espace"
    );
    assert_eq!(
        shortcut_label(&character('é', &[Modifier::Command]), &fr),
        "⌘É"
    );
    assert_eq!(
        shortcut_label(&character('w', &[Modifier::Command]), &fr),
        "⌘W"
    );
}

// @spec raccourci.choisir.ordre-des-modificateurs
#[test]
fn the_four_modifiers_read_in_the_order_of_apple() {
    let pressed = function_key(
        5,
        &[
            Modifier::Command,
            Modifier::Shift,
            Modifier::Option,
            Modifier::Control,
        ],
    );

    assert_eq!(shortcut_label(&pressed, &fr()), "⌃⌥⇧⌘F5");
}

#[test]
fn the_named_keys_read_by_their_translated_name_and_the_arrows_by_their_symbol() {
    let fr = fr();
    let en = texts(InterfaceLanguage::English);
    let ctrl = [Modifier::Control];
    assert_eq!(shortcut_label(&named(NamedKey::Tab, &ctrl), &fr), "⌃Tab");
    assert_eq!(
        shortcut_label(&named(NamedKey::Escape, &ctrl), &fr),
        "⌃Échap"
    );
    assert_eq!(shortcut_label(&named(NamedKey::Escape, &ctrl), &en), "⌃Esc");
    assert_eq!(
        shortcut_label(&named(NamedKey::Space, &ctrl), &en),
        "⌃Space"
    );
    assert_eq!(
        shortcut_label(&named(NamedKey::LeftArrow, &ctrl), &fr),
        "⌃←"
    );
    assert_eq!(
        shortcut_label(&named(NamedKey::RightArrow, &ctrl), &fr),
        "⌃→"
    );
    assert_eq!(shortcut_label(&named(NamedKey::UpArrow, &ctrl), &fr), "⌃↑");
    assert_eq!(
        shortcut_label(&named(NamedKey::DownArrow, &ctrl), &fr),
        "⌃↓"
    );
    assert_eq!(
        shortcut_label(&function_key(12, &[Modifier::Command]), &fr),
        "⌘F12"
    );
}

// --- Libellés des micros ---

#[test]
fn the_microphones_read_with_their_rank_or_disconnected() {
    let fr = fr();
    assert_eq!(
        microphone_label(&MicrophoneLabel::MacDefault, &fr),
        "Micro de macOS"
    );
    assert_eq!(
        microphone_label(&MicrophoneLabel::Named("Micro de Léa 🎙".into()), &fr),
        "Micro de Léa 🎙"
    );
    assert_eq!(
        microphone_label(&MicrophoneLabel::Numbered("Micro USB".into(), 2), &fr),
        "Micro USB (2)"
    );
    assert_eq!(
        microphone_label(&MicrophoneLabel::Disconnected("Micro USB".into()), &fr),
        "Micro USB (débranché)"
    );
    assert_eq!(
        microphone_label(
            &MicrophoneLabel::Disconnected("Micro USB".into()),
            &texts(InterfaceLanguage::English)
        ),
        "Micro USB (disconnected)"
    );
    assert_eq!(
        microphone_label(
            &MicrophoneLabel::MacDefault,
            &texts(InterfaceLanguage::Italian)
        ),
        "Microfono di macOS"
    );
}

// --- Messages ---

#[test]
fn each_save_failure_goes_under_the_control_that_caused_it() {
    assert_eq!(
        message_zone(SettingsControl::Shortcut),
        MessageZone::Shortcut
    );
    assert_eq!(
        message_zone(SettingsControl::Language),
        MessageZone::Language
    );
    assert_eq!(
        message_zone(SettingsControl::Microphone),
        MessageZone::Microphone
    );
    assert_eq!(message_zone(SettingsControl::Beeps), MessageZone::Beeps);
}

#[test]
fn each_message_zone_has_its_identifier_and_reserved_lines() {
    let zones = [
        (
            MessageZone::Shortcut,
            accessibility_ids::SETTINGS_SHORTCUT_MESSAGE,
            2,
        ),
        (
            MessageZone::Language,
            accessibility_ids::SETTINGS_LANGUAGE_MESSAGE,
            2,
        ),
        (
            MessageZone::Microphone,
            accessibility_ids::SETTINGS_MICROPHONE_MESSAGE,
            2,
        ),
        (
            MessageZone::Beeps,
            accessibility_ids::SETTINGS_BEEPS_MESSAGE,
            1,
        ),
        (
            MessageZone::LaunchAtLogin,
            accessibility_ids::SETTINGS_LAUNCH_AT_LOGIN_MESSAGE,
            2,
        ),
    ];
    assert_eq!(MessageZone::ALL.len(), zones.len());
    for (zone, id, lines) in zones {
        assert_eq!(zone.id(), id, "{zone:?}");
        assert_eq!(zone.lines(), lines, "{zone:?}");
    }
}

#[test]
fn each_shortcut_notice_has_its_sentence() {
    let fr = fr();
    let said = |notice| fr.get(shortcut_notice_text(notice)).to_owned();
    assert_eq!(
        said(ShortcutNotice::Refused(ShortcutRefusal::TypesText)),
        "Ce raccourci taperait du texte : ajoutez ⌘ ou ⌃."
    );
    assert_eq!(
        said(ShortcutNotice::Refused(ShortcutRefusal::SpecialKeyAlone)),
        "Cette touche ne peut pas servir seule : ajoutez ⌘ ou ⌃."
    );
    assert_eq!(
        said(ShortcutNotice::Refused(ShortcutRefusal::NotAShortcut)),
        "Ce geste ne peut pas servir de raccourci."
    );
    assert_eq!(
        said(ShortcutNotice::Refused(ShortcutRefusal::TakenByMacos)),
        "Ce raccourci est déjà pris par macOS."
    );
    assert_eq!(
        said(ShortcutNotice::SaveFailed),
        "Impossible d'enregistrer les réglages."
    );
}

#[test]
fn each_launch_at_login_notice_has_its_sentence() {
    let fr = fr();
    assert_eq!(
        fr.get(launch_at_login_notice_text(
            LaunchAtLoginNotice::EnableFailed
        )),
        "Impossible d'activer le lancement à l'ouverture de session."
    );
    assert_eq!(
        fr.get(launch_at_login_notice_text(
            LaunchAtLoginNotice::DisableFailed
        )),
        "Impossible de désactiver le lancement à l'ouverture de session."
    );
}

// --- Raccourcis d'édition et ⌘W ---

#[test]
fn the_editing_shortcuts_and_command_w_give_their_action() {
    let shift_command = KeyFlags {
        shift: true,
        ..command()
    };
    let cases = [
        ("a", command(), StandardKeyAction::SelectAll),
        ("c", command(), StandardKeyAction::Copy),
        ("v", command(), StandardKeyAction::Paste),
        ("x", command(), StandardKeyAction::Cut),
        ("z", command(), StandardKeyAction::Undo),
        ("z", shift_command, StandardKeyAction::Redo),
        ("Z", shift_command, StandardKeyAction::Redo),
        ("w", command(), StandardKeyAction::Close),
    ];
    for (characters, flags, action) in cases {
        assert_eq!(
            standard_key_action(characters, flags),
            Some(action),
            "{characters} {flags:?}"
        );
    }
}

#[test]
fn each_action_is_sent_by_the_selector_of_appkit() {
    let selectors = [
        (StandardKeyAction::SelectAll, "selectAll:"),
        (StandardKeyAction::Copy, "copy:"),
        (StandardKeyAction::Paste, "paste:"),
        (StandardKeyAction::Cut, "cut:"),
        (StandardKeyAction::Undo, "undo:"),
        (StandardKeyAction::Redo, "redo:"),
        (StandardKeyAction::Close, "performClose:"),
    ];
    for (action, selector) in selectors {
        assert_eq!(action.selector(), selector);
    }
}

#[test]
fn caps_lock_and_the_azerty_layout_change_nothing() {
    let caps = KeyFlags {
        caps_lock: true,
        ..command()
    };
    // Avec le verrouillage des majuscules, la touche donne sa capitale.
    assert_eq!(
        standard_key_action("A", caps),
        Some(StandardKeyAction::SelectAll)
    );
    assert_eq!(
        standard_key_action("W", caps),
        Some(StandardKeyAction::Close)
    );
    // En AZERTY, la comparaison porte sur le caractère de la touche (A et Z sont ailleurs qu'en QWERTY, même action).
    assert_eq!(
        standard_key_action("a", command()),
        Some(StandardKeyAction::SelectAll)
    );
    assert_eq!(
        standard_key_action("z", command()),
        Some(StandardKeyAction::Undo)
    );
}

#[test]
fn any_other_gesture_is_no_editing_shortcut() {
    let option_command = KeyFlags {
        option: true,
        ..command()
    };
    let control = KeyFlags {
        command: false,
        control: true,
        ..command()
    };
    let none = KeyFlags {
        command: false,
        ..command()
    };
    let shift_command = KeyFlags {
        shift: true,
        ..command()
    };
    assert_eq!(standard_key_action("c", option_command), None);
    assert_eq!(standard_key_action("c", control), None);
    assert_eq!(standard_key_action("c", none), None);
    assert_eq!(standard_key_action("q", command()), None);
    assert_eq!(standard_key_action("a", shift_command), None);
    assert_eq!(standard_key_action("", command()), None);
    assert_eq!(standard_key_action("ac", command()), None);
}

// --- Place des traductions (+30 %, largeurs du plan d'interface) ---

/// Largeur d'un caractère, base des maquettes : 6,8 pt en 13 pt, 5,5 pt en 11 pt.
const WIDTH_13: f64 = 6.8;
const WIDTH_11: f64 = 5.5;

#[expect(
    clippy::cast_precision_loss,
    reason = "quelques dizaines de caractères"
)]
fn width(text: &str, per_char: f64) -> f64 {
    lengthened_by_30_percent(text.chars().count()) as f64 * per_char
}

#[test]
fn every_settings_text_lengthened_by_30_percent_fits_its_place() {
    for language in InterfaceLanguage::ALL {
        let t = texts(language);
        let tag = language.tag();
        for key in [
            TextKey::SettingsShortcut,
            TextKey::SettingsLanguage,
            TextKey::SettingsMicrophone,
            TextKey::SettingsTryDictation,
        ] {
            assert!(width(t.get(key), WIDTH_13) <= 180.0, "{key:?} en {tag}");
        }
        assert!(
            width(t.get(TextKey::SettingsShortcutWaiting), WIDTH_13) + 16.0 <= 296.0,
            "attente en {tag}"
        );
        for key in [
            TextKey::ShortcutTypesText,
            TextKey::ShortcutSpecialKeyAlone,
            TextKey::ShortcutNotAShortcut,
            TextKey::ShortcutTakenByMacos,
            TextKey::SaveFailed,
        ] {
            assert!(
                width(t.get(key), WIDTH_11) <= 2.0 * (296.0 - 16.0),
                "{key:?} sous un contrôle de la colonne en {tag}"
            );
        }
        assert!(
            width(t.get(TextKey::SaveFailed), WIDTH_11) <= 466.0 - 16.0,
            "message sous la case des bips en {tag}"
        );
        for key in [
            TextKey::EnableLaunchAtLoginFailed,
            TextKey::DisableLaunchAtLoginFailed,
        ] {
            assert!(
                width(t.get(key), WIDTH_11) <= 2.0 * (466.0 - 16.0),
                "{key:?} en {tag}"
            );
        }
        for key in [TextKey::SettingsBeeps, TextKey::SettingsLaunchAtLogin] {
            assert!(
                width(t.get(key), WIDTH_13) + 22.0 <= 488.0,
                "{key:?} en {tag}"
            );
        }
        assert!(
            width(t.get(TextKey::SettingsRestoreShortcut), WIDTH_13) + 20.0 <= 488.0,
            "« Rétablir » en {tag}"
        );
        let button = width(t.get(TextKey::SettingsOpenWelcome), WIDTH_13) + 20.0;
        assert!(
            width(t.get(TextKey::SettingsOpenWelcomeHelp), WIDTH_11)
                <= 2.0 * (488.0 - button - 12.0),
            "aide de l'accueil en {tag}"
        );
    }
}
