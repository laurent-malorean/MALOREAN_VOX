//! Le panneau d'écoute réel (AppKit), sans autorisation : contenu de chaque vue lu par l'accessibilité, taille,
//! niveau du micro, style d'un panneau qui ne prend jamais le focus. Textes français.

use crate::support::{element, french, inside, label, pump_until, value};
use crate::{Case, test};
use domain::dictation::{MicLevel, Notice, PanelView};
use macos::accessibility_ids::{LISTENING_INDICATOR, LISTENING_PANEL, MESSAGE, MIC_LEVEL};
use macos::listening_panel::ListeningPanel;
use macos::panel_layout::bar_heights;
use objc2::MainThreadMarker;
use objc2_app_kit::{
    NSAccessibility, NSFloatingWindowLevel, NSTextField, NSWindowCollectionBehavior,
    NSWindowStyleMask,
};
use objc2_foundation::NSString;

pub(crate) fn cases() -> Vec<Case> {
    vec![
        test(
            "panneau::a_test_message_is_shown_whole",
            a_test_message_is_shown_whole,
        ),
        test(
            "panneau::the_capsule_corners_are_half_its_height",
            the_capsule_corners_are_half_its_height,
        ),
        test(
            "panneau::listening_shows_the_indicator_and_the_level",
            listening_shows_the_indicator_and_the_level,
        ),
        test(
            "panneau::starting_shows_the_level_without_the_indicator",
            starting_shows_the_level_without_the_indicator,
        ),
        test(
            "panneau::a_notice_shows_its_whole_sentence_named_message",
            a_notice_shows_its_whole_sentence_named_message,
        ),
        test(
            "panneau::preparing_shows_its_text_without_the_message_name",
            preparing_shows_its_text_without_the_message_name,
        ),
        test("panneau::hidden_hides_the_panel", hidden_hides_the_panel),
        test(
            "panneau::the_level_moves_the_bars_only_while_bars_are_shown",
            the_level_moves_the_bars_only_while_bars_are_shown,
        ),
        test(
            "panneau::a_new_view_replaces_the_previous_one",
            a_new_view_replaces_the_previous_one,
        ),
        test(
            "panneau::the_panel_never_takes_the_focus",
            the_panel_never_takes_the_focus,
        ),
        test(
            "panneau::the_window_is_named_listening_panel",
            the_window_is_named_listening_panel,
        ),
    ]
}

fn listening_shows_the_indicator_and_the_level(mtm: MainThreadMarker) {
    let panel = ListeningPanel::new(mtm, french());

    panel.show(PanelView::Listening);

    let window = panel.window();
    assert!(window.isVisible());
    assert_eq!(window.frame().size.width, 168.0);
    assert_eq!(window.frame().size.height, 40.0);
    let indicator = element(&panel, LISTENING_INDICATOR).expect("voyant présent en écoute");
    assert_eq!(label(&indicator), "Voyant d'écoute");
    let level = element(&panel, MIC_LEVEL).expect("niveau du micro présent");
    assert_eq!(label(&level), "Niveau du micro");
    assert_eq!(value(&level), "0");
    assert!(element(&panel, MESSAGE).is_none());
}

// Appui de dictee.montrer-le-demarrage.sans-voyant (prouvé au niveau 2) : l'élément « Voyant d'écoute » n'existe pas.
fn starting_shows_the_level_without_the_indicator(mtm: MainThreadMarker) {
    let panel = ListeningPanel::new(mtm, french());

    panel.show(PanelView::Starting);

    assert!(panel.window().isVisible());
    assert!(element(&panel, LISTENING_INDICATOR).is_none());
    let level = element(&panel, MIC_LEVEL).expect("niveau du micro présent au démarrage");
    assert_eq!(value(&level), "0");
    assert_eq!(panel.window().frame().size.width, 168.0);
}

fn a_notice_shows_its_whole_sentence_named_message(mtm: MainThreadMarker) {
    let panel = ListeningPanel::new(mtm, french());

    panel.show(PanelView::Notice(Notice::PreparationFailed));

    let message = element(&panel, MESSAGE).expect("message présent");
    assert_eq!(label(&message), "Message");
    assert_eq!(
        value(&message),
        "Impossible de préparer la langue : vérifiez la connexion."
    );
    let window = panel.window().frame();
    assert!(window.size.width > 168.0 && window.size.width <= 520.0);
    assert_eq!(window.size.height, 40.0);
    assert!(inside(message.accessibilityFrame(), window));
    assert!(element(&panel, MIC_LEVEL).is_none());
    assert!(element(&panel, LISTENING_INDICATOR).is_none());
}

fn preparing_shows_its_text_without_the_message_name(mtm: MainThreadMarker) {
    let panel = ListeningPanel::new(mtm, french());

    panel.show(PanelView::Preparing);

    assert!(panel.window().isVisible());
    assert!(element(&panel, MESSAGE).is_none());
    assert!(element(&panel, MIC_LEVEL).is_none());
    let texts: Vec<String> = panel
        .window()
        .contentView()
        .expect("contenu")
        .subviews()
        .iter()
        .filter_map(|view| view.downcast::<NSTextField>().ok())
        .map(|text| text.stringValue().to_string())
        .collect();
    assert_eq!(texts, ["Préparation de la langue…"]);
}

fn hidden_hides_the_panel(mtm: MainThreadMarker) {
    let panel = ListeningPanel::new(mtm, french());
    panel.show(PanelView::Listening);

    panel.show(PanelView::Hidden);

    assert!(!panel.window().isVisible());
}

fn the_level_moves_the_bars_only_while_bars_are_shown(mtm: MainThreadMarker) {
    let panel = ListeningPanel::new(mtm, french());
    panel.show(PanelView::Listening);

    panel.show_level(MicLevel::new(0.4));

    let level = element(&panel, MIC_LEVEL).expect("niveau du micro");
    assert_eq!(value(&level), "0.4");
    let heights: Vec<f64> = level
        .subviews()
        .iter()
        .map(|bar| bar.frame().size.height)
        .collect();
    assert_eq!(heights, bar_heights(MicLevel::new(0.4)));

    panel.show(PanelView::Notice(Notice::DictationStopped));
    panel.show_level(MicLevel::new(1.0));

    assert_eq!(value(&level), "0.4", "niveau reçu hors écoute ignoré");
    let after: Vec<f64> = level
        .subviews()
        .iter()
        .map(|bar| bar.frame().size.height)
        .collect();
    assert_eq!(after, heights);
}

// Appui de dictee.demarrer.efface-le-message (prouvé au niveau 2) : la vue suivante remplace le message.
fn a_new_view_replaces_the_previous_one(mtm: MainThreadMarker) {
    let panel = ListeningPanel::new(mtm, french());
    panel.show(PanelView::Notice(Notice::NoMicrophone));

    panel.show(PanelView::Starting);

    assert!(element(&panel, MESSAGE).is_none());
    assert!(element(&panel, MIC_LEVEL).is_some());
    assert_eq!(panel.window().frame().size.width, 168.0);
    let subviews = panel
        .window()
        .contentView()
        .expect("contenu")
        .subviews()
        .count();
    assert_eq!(subviews, 1, "seul le niveau du micro reste");
}

// @rule panneau-d-ecoute.sans-focus
// Partie AppKit : panneau non activant, sans bordure, qui ne devient jamais fenêtre clé ; la preuve avec une
// application au premier plan est au niveau 4.
fn the_panel_never_takes_the_focus(mtm: MainThreadMarker) {
    let panel = ListeningPanel::new(mtm, french());

    panel.show(PanelView::Listening);

    let window = panel.window();
    assert!(!window.canBecomeKeyWindow());
    assert!(!window.canBecomeMainWindow());
    assert!(!window.isKeyWindow());
    assert!(
        window
            .styleMask()
            .contains(NSWindowStyleMask::NonactivatingPanel)
    );
    assert!(!window.styleMask().contains(NSWindowStyleMask::Titled));
    assert!(window.becomesKeyOnlyIfNeeded());
    assert!(!window.isMovable());
    assert_eq!(window.level(), NSFloatingWindowLevel);
    let behavior = window.collectionBehavior();
    assert!(behavior.contains(NSWindowCollectionBehavior::CanJoinAllSpaces));
    assert!(behavior.contains(NSWindowCollectionBehavior::FullScreenAuxiliary));
    assert!(pump_until(|| window.isVisible()));
    assert!(!window.isKeyWindow());
}

fn the_window_is_named_listening_panel(mtm: MainThreadMarker) {
    let panel = ListeningPanel::new(mtm, french());

    panel.show(PanelView::Listening);

    let window = panel.window();
    assert_eq!(window.title(), NSString::from_str("Panneau d'écoute"));
    assert_eq!(
        window.accessibilityLabel().map(|l| l.to_string()),
        Some("Panneau d'écoute".to_owned())
    );
    assert_eq!(
        window
            .accessibilityIdentifier()
            .map(|id| id.to_string())
            .unwrap_or_default(),
        LISTENING_PANEL
    );
}

fn a_test_message_is_shown_whole(mtm: MainThreadMarker) {
    let panel = ListeningPanel::new(mtm, french());

    panel.show_message("Message d'essai.");

    assert!(panel.window().isVisible());
    let message = element(&panel, MESSAGE).expect("message présent");
    assert_eq!(value(&message), "Message d'essai.");
    assert_eq!(label(&message), "Message");
}

fn corner_radius(panel: &ListeningPanel) -> f64 {
    panel
        .window()
        .contentView()
        .and_then(|view| view.layer())
        .map(|layer| layer.cornerRadius())
        .expect("fond à calque")
}

fn the_capsule_corners_are_half_its_height(mtm: MainThreadMarker) {
    let panel = ListeningPanel::new(mtm, french());

    panel.show(PanelView::Listening);
    assert_eq!(corner_radius(&panel), 20.0);

    let long = "Un message d'essai assez long pour passer sur deux lignes dans le panneau d'écoute, sans troncature.";
    panel.show_message(long);
    assert_eq!(panel.window().frame().size.height, 58.0);
    assert_eq!(corner_radius(&panel), 29.0);
}
