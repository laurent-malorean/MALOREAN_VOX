//! Ouvrir les Réglages : le contenu montré, sans aucun message, et rien n'est enregistré.

use crate::fakes::{FakeSettingsStore, Mac, Shown, beeps_field, language};
use application::ports::{SettingsView, ShortcutControlState, ShortcutControlView};
use domain::permission::{AccessibilityState, PermissionState, Permissions};
use domain::settings::{Beeps, SettingsRead};
use domain::shortcut::DEFAULT_SHORTCUT;
use domain::welcome::{AccessibilityHistory, permissions_section};

// @spec reglages.recevoir-la-dictee.essai-jamais-enregistre
#[test]
fn opening_closing_and_reopening_the_settings_never_writes_the_file() {
    let mac = Mac::new(FakeSettingsStore::readable(beeps_field(true)));
    let (settings, _) = mac.launch();

    settings.opened();
    settings.opened();
    let (relaunched, _) = mac.launch();
    relaunched.opened();

    assert_eq!(mac.store.write_attempts(), 0);
    assert_eq!(
        mac.store.content(),
        SettingsRead::Readable(beeps_field(true))
    );
    // Le contenu des Réglages n'a aucun champ pour le texte d'essai : ajouter un champ ferait échouer la compilation
    // de cette déstructuration, qui les nomme tous.
    let SettingsView {
        shortcut: _,
        languages: _,
        language: _,
        microphones: _,
        beeps,
        launch_at_login: _,
    } = mac.display.last_settings();
    assert_eq!(beeps, Beeps::On);
}

#[test]
fn opening_shows_the_whole_content_once_without_any_message() {
    let mac = Mac::new(FakeSettingsStore::readable(beeps_field(true)));
    let (settings, _) = mac.launch();

    settings.opened();

    let view = mac.display.last_settings();
    assert_eq!(mac.display.shown(), vec![Shown::Settings(view.clone())]);
    assert_eq!(
        view.shortcut,
        ShortcutControlView {
            shortcut: DEFAULT_SHORTCUT,
            state: ShortcutControlState::Showing,
            notice: None,
        }
    );
    assert_eq!(view.beeps, Beeps::On);
    assert_eq!(view.language, language("fr-FR"));
    assert_eq!(settings.settings_view(), view);
}

#[test]
fn the_content_follows_the_changes_made_since_the_opening() {
    let mac = Mac::without_file();
    let (settings, _) = mac.open_settings();
    mac.display.clear();

    settings.set_beeps(Beeps::On);
    settings.choose_language(language("de-DE"));

    let view = settings.settings_view();
    assert_eq!(view.beeps, Beeps::On);
    assert_eq!(view.language, language("de-DE"));
}

#[test]
fn the_permissions_section_given_by_the_welcome_goes_to_the_display_as_is_and_changes_nothing_else()
{
    let mac = Mac::without_file();
    let (settings, _) = mac.launch();
    let section = permissions_section(
        &Permissions {
            microphone: PermissionState::Refused,
            accessibility: AccessibilityState::NotGranted,
        },
        AccessibilityHistory::GrantedBefore,
    );

    settings.show_permissions(section);

    assert_eq!(mac.display.sections(), vec![section]);
    assert_eq!(mac.display.shown(), vec![Shown::Permissions(section)]);
    assert_eq!(mac.store.write_attempts(), 0);
}
