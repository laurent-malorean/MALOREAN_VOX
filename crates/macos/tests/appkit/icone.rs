//! L'icône de la barre des menus et son menu, réels (AppKit) : aspect et description d'après l'état de l'icône,
//! menu de six lignes (dictée, séparateur, « Réglages… », « Accueil », séparateur, « Quitter »), libellé du premier élément,
//! demande envoyée par chaque élément. Textes français.

use crate::support::french;
use crate::{Case, test};
use application::dictation_requests::{DictationInput, DictationRequests};
use domain::dictation::{IconState, Request};
use macos::accessibility_ids::{MENU_DICTATE, MENU_QUIT, MENU_SETTINGS, MENU_WELCOME, STATUS_ICON};
use macos::status_item::StatusIcon;
use objc2::MainThreadMarker;
use objc2_app_kit::{NSAccessibility, NSControlStateValueOff, NSUserInterfaceItemIdentification};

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
            "icone::the_menu_is_dictation_separator_settings_welcome_separator_quit",
            the_menu_is_dictation_separator_settings_welcome_separator_quit,
        ),
        test(
            "icone::while_dictating_only_the_first_item_changes",
            while_dictating_only_the_first_item_changes,
        ),
        test(
            "icone::settings_welcome_and_quit_send_their_own_request",
            settings_welcome_and_quit_send_their_own_request,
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
    assert_eq!(icon.menu().numberOfItems(), 6);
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

/// Une ligne du menu réel, lue comme le pilote du niveau 4 la lirait : séparateur, ou élément avec son titre, son
/// identifiant et son équivalent clavier.
#[derive(Debug, PartialEq, Eq)]
enum Line {
    Separator,
    Item {
        title: String,
        id: String,
        key: String,
    },
}

fn lines(icon: &StatusIcon) -> Vec<Line> {
    icon.menu()
        .itemArray()
        .iter()
        .map(|entry| {
            if entry.isSeparatorItem() {
                Line::Separator
            } else {
                Line::Item {
                    title: entry.title().to_string(),
                    id: entry
                        .identifier()
                        .map(|id| id.to_string())
                        .unwrap_or_default(),
                    key: entry.keyEquivalent().to_string(),
                }
            }
        })
        .collect()
}

fn item(title: &str, id: &str) -> Line {
    Line::Item {
        title: title.to_owned(),
        id: id.to_owned(),
        key: String::new(),
    }
}

/// Chaque élément est actif, sans image, sans coche et sans sous-menu (plan d'interface).
fn assert_plain_and_enabled(icon: &StatusIcon) {
    assert!(
        !icon.menu().autoenablesItems(),
        "aucune validation automatique"
    );
    for entry in icon.menu().itemArray().iter() {
        if entry.isSeparatorItem() {
            continue;
        }
        let title = entry.title().to_string();
        assert!(entry.isEnabled(), "{title} : actif");
        assert!(entry.image().is_none(), "{title} : aucune image");
        assert_eq!(
            entry.state(),
            NSControlStateValueOff,
            "{title} : aucune coche"
        );
        assert!(!entry.hasSubmenu(), "{title} : aucun sous-menu");
    }
}

// Appui de menu.proposer.ordre et menu.proposer.repos (prouvés au niveau 4) : le menu réel, au repos.
fn the_menu_is_dictation_separator_settings_welcome_separator_quit(mtm: MainThreadMarker) {
    let (requests, _inputs) = DictationRequests::channel();

    let icon = StatusIcon::new(mtm, french(), requests);

    assert_eq!(
        lines(&icon),
        [
            item("Démarrer la dictée", MENU_DICTATE),
            Line::Separator,
            item("Réglages…", MENU_SETTINGS),
            item("Accueil", MENU_WELCOME),
            Line::Separator,
            item("Quitter", MENU_QUIT),
        ]
    );
    assert_plain_and_enabled(&icon);
}

// Appui de menu.proposer.pendant-la-dictee (prouvé aux niveaux 2 et 4) : seul le premier élément change, à la même
// place, et tous restent actifs.
fn while_dictating_only_the_first_item_changes(mtm: MainThreadMarker) {
    let (requests, _inputs) = DictationRequests::channel();
    let icon = StatusIcon::new(mtm, french(), requests);
    let at_rest = lines(&icon);

    icon.show(IconState::Dictating);

    let dictating = lines(&icon);
    assert_eq!(
        dictating,
        [
            item("Arrêter la dictée", MENU_DICTATE),
            Line::Separator,
            item("Réglages…", MENU_SETTINGS),
            item("Accueil", MENU_WELCOME),
            Line::Separator,
            item("Quitter", MENU_QUIT),
        ]
    );
    assert_eq!(dictating[1..], at_rest[1..]);
    assert_plain_and_enabled(&icon);
}

fn settings_welcome_and_quit_send_their_own_request(mtm: MainThreadMarker) {
    let (requests, inputs) = DictationRequests::channel();
    let icon = StatusIcon::new(mtm, french(), requests);

    icon.menu().performActionForItemAtIndex(2);
    icon.menu().performActionForItemAtIndex(3);
    icon.menu().performActionForItemAtIndex(5);
    icon.show(IconState::Dictating);
    icon.menu().performActionForItemAtIndex(5);

    let received: Vec<DictationInput> = inputs.try_iter().collect();
    assert_eq!(
        received,
        [
            DictationInput::Request(Request::OpenSettings),
            DictationInput::Request(Request::OpenWelcome),
            DictationInput::Request(Request::Quit),
            DictationInput::Request(Request::Quit),
        ]
    );
}
