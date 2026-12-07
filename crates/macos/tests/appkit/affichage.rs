//! `AppKitDisplay`, l'adaptateur du port de l'affichage : appelé depuis un autre fil (celui de la dictée), il poste
//! chaque appel sur le fil principal, dans l'ordre, sans l'attendre.

use crate::support::{QuitWitness, element, french, pump_until, value};
use crate::{Case, test};
use application::dictation_requests::DictationRequests;
use application::ports::DictationDisplay;
use domain::dictation::{IconState, MicLevel, PanelView};
use macos::accessibility_ids::MIC_LEVEL;
use macos::application::accessory_application;
use macos::display::AppKitDisplay;
use objc2::MainThreadMarker;
use objc2_app_kit::NSApplicationActivationPolicy;
use std::thread;

pub(crate) fn cases() -> Vec<Case> {
    vec![
        test(
            "affichage::calls_from_another_thread_reach_the_main_thread_in_order",
            calls_from_another_thread_reach_the_main_thread_in_order,
        ),
        test(
            "affichage::opening_the_welcome_changes_nothing_yet",
            opening_the_welcome_changes_nothing_yet,
        ),
        test(
            "affichage::opening_the_settings_changes_nothing_yet",
            opening_the_settings_changes_nothing_yet,
        ),
        test(
            "affichage::quitting_asks_appkit_to_end_the_application_on_the_main_thread",
            quitting_asks_appkit_to_end_the_application_on_the_main_thread,
        ),
        test(
            "affichage::the_application_has_no_dock_icon",
            the_application_has_no_dock_icon,
        ),
    ]
}

fn calls_from_another_thread_reach_the_main_thread_in_order(mtm: MainThreadMarker) {
    let (requests, _inputs) = DictationRequests::channel();
    let display = AppKitDisplay::new(mtm, &french(), requests);
    let from_dictation = display.clone();

    let sender = thread::spawn(move || {
        from_dictation.show_icon(IconState::Dictating);
        from_dictation.show_panel(PanelView::Listening);
        from_dictation.show_level(MicLevel::new(0.4));
        from_dictation.show_level(MicLevel::new(0.7));
    });
    assert!(sender.join().is_ok());

    let interface = display.interface(mtm);
    let shown = || element(&interface.panel, MIC_LEVEL).is_some_and(|level| value(&level) == "0.7");
    assert!(
        pump_until(shown),
        "le dernier niveau est montré, après l'écoute"
    );
    assert!(interface.panel.window().isVisible());
    let title = interface
        .icon
        .menu()
        .itemAtIndex(0)
        .map(|entry| entry.title().to_string());
    assert_eq!(title.as_deref(), Some("Arrêter la dictée"));
}

fn opening_the_welcome_changes_nothing_yet(mtm: MainThreadMarker) {
    let (requests, _inputs) = DictationRequests::channel();
    let display = AppKitDisplay::new(mtm, &french(), requests);

    display.open_welcome();

    let interface = display.interface(mtm);
    assert!(pump_until(|| true));
    assert!(!interface.panel.window().isVisible());
    let title = interface
        .icon
        .menu()
        .itemAtIndex(0)
        .map(|entry| entry.title().to_string());
    assert_eq!(title.as_deref(), Some("Démarrer la dictée"));
}

fn the_application_has_no_dock_icon(mtm: MainThreadMarker) {
    let application = accessory_application(mtm);

    assert_eq!(
        application.activationPolicy(),
        NSApplicationActivationPolicy::Accessory
    );
}

fn opening_the_settings_changes_nothing_yet(mtm: MainThreadMarker) {
    let (requests, _inputs) = DictationRequests::channel();
    let display = AppKitDisplay::new(mtm, &french(), requests);

    display.open_settings();

    let interface = display.interface(mtm);
    assert!(pump_until(|| true));
    assert!(!interface.panel.window().isVisible());
    assert_eq!(interface.icon.menu().numberOfItems(), 5);
    let title = interface
        .icon
        .menu()
        .itemAtIndex(0)
        .map(|entry| entry.title().to_string());
    assert_eq!(title.as_deref(), Some("Démarrer la dictée"));
}

// Appui de menu.proposer.quitter-au-repos (prouvé aux niveaux 2 et 4) : demandée depuis le fil de la dictée, la fin de
// l'application passe par AppKit (`terminate:`), sur le fil principal. Le témoin, délégué de l'application, la relève
// et l'annule : sans lui, le harnais des tests se terminerait.
fn quitting_asks_appkit_to_end_the_application_on_the_main_thread(mtm: MainThreadMarker) {
    let (requests, _inputs) = DictationRequests::channel();
    let display = AppKitDisplay::new(mtm, &french(), requests);
    let witness = QuitWitness::install(mtm);
    let from_dictation = display.clone();

    let sender = thread::spawn(move || from_dictation.quit_application());
    assert!(sender.join().is_ok());

    let asked = pump_until(|| witness.asked() == 1);
    witness.uninstall(mtm);
    assert!(asked, "fin de l'application demandée à AppKit une fois");
    assert_eq!(witness.asked(), 1);
}
