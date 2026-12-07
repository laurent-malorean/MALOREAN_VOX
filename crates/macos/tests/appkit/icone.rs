//! L'icône de la barre des menus et son menu, réels (AppKit) : aspect et description d'après l'état de l'icône,
//! libellé de l'élément du menu, demande envoyée d'après le libellé affiché. Textes français.

use crate::support::french;
use crate::{Case, test};
use application::dictation_requests::{DictationInput, DictationRequests};
use domain::dictation::{IconState, Request};
use macos::accessibility_ids::{MENU_DICTATE, STATUS_ICON};
use macos::status_item::StatusIcon;
use objc2::MainThreadMarker;
use objc2_app_kit::{NSAccessibility, NSUserInterfaceItemIdentification};

pub(crate) fn cases() -> Vec<Case> {
    vec![
        test(
            "icone::at_rest_the_icon_says_malorean_vox_and_the_menu_starts",
            at_rest_the_icon_says_malorean_vox_and_the_menu_starts,
        ),
        test(
            "icone::while_dictating_the_icon_and_the_menu_change",
            while_dictating_the_icon_and_the_menu_change,
        ),
        test(
            "icone::the_menu_item_sends_the_request_of_its_label",
            the_menu_item_sends_the_request_of_its_label,
        ),
        test(
            "icone::a_dropped_icon_leaves_the_menu_bar",
            a_dropped_icon_leaves_the_menu_bar,
        ),
    ]
}

fn description(icon: &StatusIcon, mtm: MainThreadMarker) -> String {
    let button = icon.item().button(mtm).expect("bouton de l'icône");
    button
        .accessibilityLabel()
        .map(|label| label.to_string())
        .unwrap_or_default()
}

fn menu_title(icon: &StatusIcon) -> String {
    icon.menu()
        .itemAtIndex(0)
        .expect("élément du menu")
        .title()
        .to_string()
}

fn at_rest_the_icon_says_malorean_vox_and_the_menu_starts(mtm: MainThreadMarker) {
    let (requests, _inputs) = DictationRequests::channel();

    let icon = StatusIcon::new(mtm, french(), requests);

    let button = icon.item().button(mtm).expect("bouton de l'icône");
    assert!(button.image().is_some_and(|image| image.isTemplate()));
    assert_eq!(
        button
            .accessibilityIdentifier()
            .map(|id| id.to_string())
            .unwrap_or_default(),
        STATUS_ICON
    );
    assert_eq!(description(&icon, mtm), "MALOREAN_VOX");
    assert_eq!(icon.menu().numberOfItems(), 1);
    let entry = icon.menu().itemAtIndex(0).expect("élément du menu");
    assert_eq!(entry.title().to_string(), "Démarrer la dictée");
    assert_eq!(
        entry.keyEquivalent().to_string(),
        "",
        "aucun équivalent clavier"
    );
    assert_eq!(
        entry.identifier().map(|id| id.to_string()),
        Some(MENU_DICTATE.to_owned())
    );
    assert!(entry.isEnabled());
}

fn while_dictating_the_icon_and_the_menu_change(mtm: MainThreadMarker) {
    let (requests, _inputs) = DictationRequests::channel();
    let icon = StatusIcon::new(mtm, french(), requests);
    let idle_image = icon.item().button(mtm).and_then(|button| button.image());

    icon.show(IconState::Dictating);

    assert_eq!(description(&icon, mtm), "MALOREAN_VOX — dictée en cours");
    assert_eq!(menu_title(&icon), "Arrêter la dictée");
    let dictating_image = icon.item().button(mtm).and_then(|button| button.image());
    assert!(dictating_image.is_some());
    assert_ne!(idle_image, dictating_image, "l'aspect de l'icône change");

    icon.show(IconState::Idle);

    assert_eq!(description(&icon, mtm), "MALOREAN_VOX");
    assert_eq!(menu_title(&icon), "Démarrer la dictée");
}

fn the_menu_item_sends_the_request_of_its_label(mtm: MainThreadMarker) {
    let (requests, inputs) = DictationRequests::channel();
    let icon = StatusIcon::new(mtm, french(), requests);

    icon.menu().performActionForItemAtIndex(0);
    icon.show(IconState::Dictating);
    icon.menu().performActionForItemAtIndex(0);

    let received: Vec<DictationInput> = inputs.try_iter().collect();
    assert_eq!(
        received,
        [
            DictationInput::Request(Request::Start),
            DictationInput::Request(Request::Stop)
        ]
    );
}

fn a_dropped_icon_leaves_the_menu_bar(mtm: MainThreadMarker) {
    let (requests, _inputs) = DictationRequests::channel();
    let icon = StatusIcon::new(mtm, french(), requests);
    let window = icon
        .item()
        .button(mtm)
        .and_then(|button| button.window())
        .expect("fenêtre de l'icône dans la barre des menus");
    assert!(window.isVisible(), "icône montrée dans la barre des menus");

    drop(icon);

    assert!(!window.isVisible(), "icône retirée de la barre des menus");
}
