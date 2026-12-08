//! Niveau 3 : le panneau d'écoute dessiné pour de vrai à l'écran, ses cadres lus par l'accessibilité, et les symboles
//! de l'icône sous macOS 26. Marqués non exécutés hors du lanceur de tests (`scripts/ci.sh --fonction`) : ils
//! montrent des fenêtres sur l'écran du Mac de développement, jamais dans la barrière.

use crate::support::{element, inside, label, pump_until, texts, value};
use crate::{Case, mac};
use domain::dictation::IconState;
use domain::interface_language::InterfaceLanguage;
use macos::accessibility_ids::{LISTENING_PANEL, MESSAGE};
use macos::listening_panel::ListeningPanel;
use macos::panel_layout::{LINE_WIDTH, MAX_WIDTH, TWO_LINES_HEIGHT};
use macos::presentation::IconLook;
use macos::status_item::symbol;
use macos::texts::{TextKey, lengthened, lengthened_by_30_percent};
use objc2::MainThreadMarker;
use objc2_app_kit::{NSAccessibility, NSTextField};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};

const ON_SCREEN: &str = "mac: dessine le panneau d'écoute sur l'écran du Mac de développement";
const SYMBOLS: &str = "mac: symboles système de macOS 26";

pub(crate) fn cases() -> Vec<Case> {
    vec![
        mac(
            "niveau3::a_74_character_message_fits_on_two_lines_in_520_points",
            ON_SCREEN,
            a_74_character_message_fits_on_two_lines_in_520_points,
        ),
        mac(
            "niveau3::every_panel_text_lengthened_by_30_percent_fits_in_every_language",
            ON_SCREEN,
            every_panel_text_lengthened_by_30_percent_fits_in_every_language,
        ),
        mac(
            "niveau3::the_interrupted_writing_message_fits_whole_in_the_panel_and_the_screen_in_every_language",
            ON_SCREEN,
            the_interrupted_writing_message_fits_whole_in_the_panel_and_the_screen_in_every_language,
        ),
        mac(
            "niveau3::the_icon_symbols_exist",
            SYMBOLS,
            the_icon_symbols_exist,
        ),
    ]
}

/// Montre `text` comme message, puis vérifie, par l'accessibilité, ce qu'exige le plan d'interface : valeur entière,
/// deux lignes au plus, élément « Message » dans la fenêtre « Panneau d'écoute », 520 pt de large au plus.
fn assert_fits(panel: &ListeningPanel, text: &str, case: &str) {
    panel.show_message(text);
    let window = panel.window();
    assert!(
        pump_until(|| window.isVisible()),
        "{case} : panneau visible"
    );
    assert_eq!(
        window
            .accessibilityIdentifier()
            .map(|id| id.to_string())
            .unwrap_or_default(),
        LISTENING_PANEL
    );
    let frame = window.accessibilityFrame();
    let message = element(panel, MESSAGE).expect("élément « Message »");
    assert_eq!(value(&message), text, "{case} : texte entier");
    assert!(!label(&message).is_empty(), "{case} : élément nommé");
    assert!(
        frame.size.width <= MAX_WIDTH,
        "{case} : largeur {}",
        frame.size.width
    );
    assert!(
        frame.size.height <= TWO_LINES_HEIGHT,
        "{case} : hauteur {}",
        frame.size.height
    );
    assert!(
        inside(message.accessibilityFrame(), frame),
        "{case} : message dans la fenêtre"
    );
    let field = message.downcast::<NSTextField>().expect("champ de texte");
    // Hauteur du texte entier, sans la limite de lignes du champ : avec elle, la cellule coupe le texte à deux lignes
    // et ne mesure jamais plus, quel que soit le texte.
    let lines = field.maximumNumberOfLines();
    field.setMaximumNumberOfLines(0);
    let needed = field
        .cell()
        .expect("cellule du texte")
        .cellSizeForBounds(NSRect::new(
            NSPoint::new(0.0, 0.0),
            NSSize::new(LINE_WIDTH, 1000.0),
        ));
    field.setMaximumNumberOfLines(lines);
    assert!(
        needed.height <= field.frame().size.height,
        "{case} : {} pt de texte pour {} pt de place (plus de deux lignes)",
        needed.height,
        field.frame().size.height
    );
}

// @spec dictee.echec-de-preparation.message-allonge
fn a_74_character_message_fits_on_two_lines_in_520_points(mtm: MainThreadMarker) {
    let fr = texts(InterfaceLanguage::French);
    let text = lengthened(fr.get(TextKey::PreparationFailed), 74);
    assert_eq!(text.chars().count(), 74);
    let panel = ListeningPanel::new(mtm, fr);

    assert_fits(&panel, &text, "fr, 74 caractères");
}

fn every_panel_text_lengthened_by_30_percent_fits_in_every_language(mtm: MainThreadMarker) {
    for language in InterfaceLanguage::ALL {
        let texts = texts(language);
        let panel = ListeningPanel::new(mtm, texts.clone());
        for key in TextKey::ALL.into_iter().filter(|key| key.is_panel_text()) {
            let original = texts.get(key);
            let text = lengthened(original, lengthened_by_30_percent(original.chars().count()));
            assert_fits(&panel, &text, &format!("{} {key:?}", language.tag()));
        }
    }
}

// @spec dictee.ecrire-vers-la-destination.message-dans-le-panneau
fn the_interrupted_writing_message_fits_whole_in_the_panel_and_the_screen_in_every_language(
    mtm: MainThreadMarker,
) {
    for language in InterfaceLanguage::ALL {
        let texts = texts(language);
        let text = texts.get(TextKey::WriteInterrupted).to_owned();
        let panel = ListeningPanel::new(mtm, texts);
        let case = format!("{} message de l'écriture interrompue", language.tag());

        assert_fits(&panel, &text, &case);

        let window = panel.window();
        let screen = window.screen().expect("panneau sur un écran").frame();
        let message = element(&panel, MESSAGE).expect("élément « Message »");
        assert!(
            inside(window.accessibilityFrame(), screen),
            "{case} : panneau dans l'écran"
        );
        assert!(
            inside(message.accessibilityFrame(), screen),
            "{case} : message dans l'écran"
        );
    }
}

fn the_icon_symbols_exist(_mtm: MainThreadMarker) {
    for state in [IconState::Idle, IconState::Dictating] {
        let name = IconLook::of(state).symbol;
        assert!(
            symbol(name, &NSString::from_str("MALOREAN_VOX")).is_some(),
            "symbole absent : {name}"
        );
    }
}
