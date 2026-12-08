//! Le menu de l'icône, décrit sans fenêtre : ses éléments, leur ordre, leurs identifiants et ce qu'ils envoient.

use application::dictation_requests::{DictationInput, DictationRequests};
use domain::dictation::{IconState, Request};
use macos::accessibility_ids;
use macos::presentation::{MenuAction, StatusMenuEntry, status_menu_entries};
use macos::texts::TextKey;

const SETTINGS: StatusMenuEntry = StatusMenuEntry::Item {
    id: "vox.menu.reglages",
    label: TextKey::MenuSettings,
    action: MenuAction::OpenSettings,
};
const WELCOME: StatusMenuEntry = StatusMenuEntry::Item {
    id: "vox.menu.accueil",
    label: TextKey::MenuWelcome,
    action: MenuAction::OpenWelcome,
};
const QUIT: StatusMenuEntry = StatusMenuEntry::Item {
    id: "vox.menu.quitter",
    label: TextKey::MenuQuit,
    action: MenuAction::Quit,
};

// @spec menu.proposer.ordre
// Appui de menu.proposer.ordre (prouvé au niveau 4) et menu.proposer.repos : au repos, « Démarrer la dictée »,
// séparateur, « Réglages… », « Accueil », séparateur, « Quitter ».
#[test]
fn at_rest_the_menu_is_start_separator_settings_welcome_separator_quit() {
    assert_eq!(
        status_menu_entries(IconState::Idle),
        [
            StatusMenuEntry::Item {
                id: "vox.menu.dicter",
                label: TextKey::MenuStart,
                action: MenuAction::Start,
            },
            StatusMenuEntry::Separator,
            SETTINGS,
            WELCOME,
            StatusMenuEntry::Separator,
            QUIT,
        ]
    );
}

// Appui de menu.proposer.pendant-la-dictee (prouvé aux niveaux 2 et 4) : seul le premier élément change, à la même
// place.
#[test]
fn while_dictating_only_the_first_item_changes_in_place() {
    let idle = status_menu_entries(IconState::Idle);
    let dictating = status_menu_entries(IconState::Dictating);

    assert_eq!(
        dictating[0],
        StatusMenuEntry::Item {
            id: "vox.menu.dicter",
            label: TextKey::MenuStop,
            action: MenuAction::Stop,
        }
    );
    assert_ne!(dictating[0], idle[0]);
    assert_eq!(dictating[1..], idle[1..]);
}

#[test]
fn the_menu_identifiers_are_those_of_accessibility() {
    let ids: Vec<&str> = status_menu_entries(IconState::Idle)
        .into_iter()
        .filter_map(|entry| match entry {
            StatusMenuEntry::Item { id, .. } => Some(id),
            StatusMenuEntry::Separator => None,
        })
        .collect();
    assert_eq!(
        ids,
        [
            accessibility_ids::MENU_DICTATE,
            accessibility_ids::MENU_SETTINGS,
            accessibility_ids::MENU_WELCOME,
            accessibility_ids::MENU_QUIT
        ]
    );
}

#[test]
fn settings_welcome_and_quit_send_their_own_request() {
    let (requests, inputs) = DictationRequests::channel();

    MenuAction::OpenSettings.send(&requests);
    MenuAction::OpenWelcome.send(&requests);
    MenuAction::Quit.send(&requests);

    let received: Vec<DictationInput> = inputs.try_iter().collect();
    assert_eq!(
        received,
        [
            DictationInput::Request(Request::OpenSettings),
            DictationInput::Request(Request::OpenWelcome),
            DictationInput::Request(Request::Quit)
        ]
    );
}
