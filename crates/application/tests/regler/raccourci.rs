//! Raccourci de dictée au lancement : le choix lu dans le fichier, sauf s'il est pris par macOS (règle
//! `raccourci.pas-celui-de-macos`).

use crate::fakes::{FakeSettingsStore, FakeSystemShortcuts, Mac};
use application::adjust_settings::{FileAccess, SaveOutcome};
use application::ports::{CatalogUnavailable, ShortcutControlState};
use domain::keyboard::{Key, Modifier, Modifiers, NamedKey};
use domain::settings::{Beeps, SettingsFileFate, SettingsRead, StoredFields, StoredValue};
use domain::shortcut::{DEFAULT_SHORTCUT, DictationShortcut, SystemShortcut};

fn file_with_command_space() -> StoredFields {
    StoredFields {
        beeps: Some(StoredValue::Bool(true)),
        dictation_shortcut: Some(StoredValue::Text("Cmd+Space".to_owned())),
        ..StoredFields::default()
    }
}

fn command_space() -> DictationShortcut {
    DictationShortcut::from_stored("Cmd+Space").expect("⌘Espace est une combinaison")
}

fn spotlight(enabled: bool) -> SystemShortcut {
    SystemShortcut {
        key: Key::Named(NamedKey::Space),
        modifiers: Modifiers::NONE.with(Modifier::Command),
        enabled,
    }
}

// @spec raccourci.refuser-un-raccourci-de-macos.dans-le-fichier
// @rule raccourci.pas-celui-de-macos
#[test]
fn a_shortcut_of_the_file_taken_by_macos_gives_way_to_right_command_and_stays_in_the_file() {
    let mut mac = Mac::new(FakeSettingsStore::readable(file_with_command_space()));
    mac.system_shortcuts = FakeSystemShortcuts(Ok(vec![spotlight(true)]));

    let (settings, report) = mac.launch();

    assert_eq!(settings.effective_shortcut(), DEFAULT_SHORTCUT);
    assert_eq!(settings.beeps(), Beeps::On);
    assert_eq!(report.file, SettingsFileFate::Kept);
    assert_eq!(report.set_aside, None);
    assert_eq!(report.access, FileAccess::Writable);
    assert_eq!(
        mac.store.content(),
        SettingsRead::Readable(file_with_command_space())
    );
    assert_eq!(settings.current().dictation_shortcut, Some(command_space()));

    settings.opened();
    let shown = mac.display.last_settings().shortcut;
    assert_eq!(shown.shortcut, DEFAULT_SHORTCUT);
    assert_eq!(shown.state, ShortcutControlState::Showing);
    assert_eq!(shown.notice, None);

    assert_eq!(settings.set_beeps(Beeps::Off), SaveOutcome::Saved);
    let SettingsRead::Readable(written) = mac.store.content() else {
        panic!("fichier lisible après l'écriture");
    };
    assert_eq!(
        written.dictation_shortcut,
        Some(StoredValue::Text("Cmd+Space".to_owned())),
        "« ⌘Espace » reste dans le fichier"
    );
}

#[test]
fn a_shortcut_of_the_file_that_macos_does_not_take_is_the_shortcut() {
    let mut mac = Mac::new(FakeSettingsStore::readable(file_with_command_space()));
    mac.system_shortcuts = FakeSystemShortcuts(Ok(vec![spotlight(false)]));

    let (settings, _) = mac.launch();

    assert_eq!(settings.effective_shortcut(), command_space());
}

#[test]
fn an_unreadable_catalog_of_macos_takes_no_shortcut() {
    let mut mac = Mac::new(FakeSettingsStore::readable(file_with_command_space()));
    mac.system_shortcuts = FakeSystemShortcuts(Err(CatalogUnavailable));

    let (settings, _) = mac.launch();

    assert_eq!(settings.effective_shortcut(), command_space());
}
