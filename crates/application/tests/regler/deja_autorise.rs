//! « Déjà autorisé » dans les réglages (doc/specs/accueil.md, exigence `accueil.nouvelle-version`) : retenu par
//! `AdjustSettings::remember_accessibility_granted`, seul écrivain, sous le verrou des réglages ; et la conclusion de
//! l'accueil remise à jour quand le raccourci de dictée en vigueur change (`accueil.conclure`).

use crate::fakes::{FakeSettingsStore, FakeSystemShortcuts, LAUNCH_TIME, Mac, Shown, beeps_field};
use application::adjust_settings::{AdjustSettings, FileAccess, SaveOutcome};
use application::welcome_requests::{WelcomeInput, WelcomeRequests};
use domain::keyboard::{Key, Modifier, Modifiers, NamedKey};
use domain::settings::{
    Beeps, SetAsideName, Settings, SettingsFileFate, SettingsRead, StoredFields, StoredValue,
};
use domain::shortcut::{DEFAULT_SHORTCUT, DictationShortcut, SystemShortcut};
use domain::welcome::AccessibilityHistory;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError};
use std::thread;

/// Un fichier sans « déjà autorisé », aux bips désactivés.
fn file_without_history() -> FakeSettingsStore {
    FakeSettingsStore::readable(beeps_field(false))
}

/// Les champs connus du fichier de `retenir-garde-les-reglages` : bips activés, « F5 », `en-US`, sans « déjà
/// autorisé ». Le champ inconnu `"theme": "sombre"` reste à l'adaptateur du fichier (niveau 3).
fn file_with_choices() -> StoredFields {
    StoredFields {
        beeps: Some(StoredValue::Bool(true)),
        dictation_shortcut: Some(StoredValue::Text("F5".to_owned())),
        dictation_language: Some(StoredValue::Text("en-US".to_owned())),
        ..StoredFields::default()
    }
}

fn f5() -> DictationShortcut {
    DictationShortcut::from_stored("F5").expect("F5 est une touche de fonction")
}

fn granted_before(fields: StoredFields) -> StoredFields {
    StoredFields {
        accessibility_granted_before: Some(StoredValue::Bool(true)),
        ..fields
    }
}

/// Fait `first` puis `second`, chacun sur son propre fil, comme le fil de l'accueil et le fil principal.
fn on_two_threads(
    settings: &Arc<AdjustSettings>,
    first: fn(&AdjustSettings) -> SaveOutcome,
    second: fn(&AdjustSettings) -> SaveOutcome,
) -> (SaveOutcome, SaveOutcome) {
    let run = |change: fn(&AdjustSettings) -> SaveOutcome| {
        let settings = Arc::clone(settings);
        thread::spawn(move || change(&settings))
            .join()
            .expect("le fil du changement finit")
    };
    let first = run(first);
    let second = run(second);
    (first, second)
}

fn check_beeps(settings: &AdjustSettings) -> SaveOutcome {
    settings.set_beeps(Beeps::On)
}

fn remember(settings: &AdjustSettings) -> SaveOutcome {
    settings.remember_accessibility_granted()
}

// @spec accueil.nouvelle-version.retenir-pendant-un-changement
#[test]
fn the_beeps_checked_first_then_the_accessibility_granted_are_both_kept_in_the_file() {
    let mac = Mac::new(file_without_history());
    let (settings, _) = mac.launch();

    let outcomes = on_two_threads(&settings, check_beeps, remember);

    assert_eq!(outcomes, (SaveOutcome::Saved, SaveOutcome::Saved));
    assert_eq!(
        mac.store.content(),
        SettingsRead::Readable(granted_before(beeps_field(true)))
    );
}

// @spec accueil.nouvelle-version.retenir-pendant-un-changement
#[test]
fn the_accessibility_granted_first_then_the_beeps_checked_are_both_kept_in_the_file() {
    let mac = Mac::new(file_without_history());
    let (settings, _) = mac.launch();

    let outcomes = on_two_threads(&settings, remember, check_beeps);

    assert_eq!(outcomes, (SaveOutcome::Saved, SaveOutcome::Saved));
    assert_eq!(
        mac.store.content(),
        SettingsRead::Readable(granted_before(beeps_field(true)))
    );
}

// @spec accueil.nouvelle-version.retenir-pendant-un-changement
#[test]
fn the_beeps_and_the_accessibility_at_the_same_time_are_both_kept_in_the_file() {
    let mac = Mac::new(file_without_history());
    let (settings, _) = mac.launch();
    let beeps = {
        let settings = Arc::clone(&settings);
        thread::spawn(move || check_beeps(&settings))
    };
    let granted = {
        let settings = Arc::clone(&settings);
        thread::spawn(move || remember(&settings))
    };

    assert_eq!(beeps.join().expect("fil des bips"), SaveOutcome::Saved);
    assert_eq!(
        granted.join().expect("fil de l'accueil"),
        SaveOutcome::Saved
    );
    assert_eq!(
        mac.store.content(),
        SettingsRead::Readable(granted_before(beeps_field(true)))
    );
    assert_eq!(mac.store.writes(), 2);
}

// @spec accueil.nouvelle-version.retenir-fichier-verrouille
#[test]
fn a_read_only_file_is_left_unchanged_and_nothing_is_shown() {
    let mac = Mac::new(file_without_history().read_only());
    let (settings, _) = mac.launch();

    assert_eq!(
        settings.remember_accessibility_granted(),
        SaveOutcome::NotSaved
    );

    assert_eq!(
        mac.store.content(),
        SettingsRead::Readable(beeps_field(false))
    );
    assert_eq!(mac.store.writes(), 0);
    assert_eq!(mac.display.shown(), Vec::<Shown>::new());
    assert_eq!(
        settings.accessibility_history(),
        AccessibilityHistory::GrantedBefore,
        "retenu en mémoire pour ce lancement"
    );
}

// @spec accueil.nouvelle-version.retenir-fichier-verrouille
#[test]
fn a_file_that_cannot_be_written_during_this_launch_is_not_touched_and_nothing_is_shown() {
    let mac = Mac::new(FakeSettingsStore::with_content(SettingsRead::Inaccessible));
    let (settings, report) = mac.launch();
    assert_eq!(report.access, FileAccess::Blocked);

    assert_eq!(
        settings.remember_accessibility_granted(),
        SaveOutcome::NotSaved
    );

    assert_eq!(mac.store.write_attempts(), 0);
    assert_eq!(mac.store.content(), SettingsRead::Inaccessible);
    assert_eq!(mac.display.shown(), Vec::<Shown>::new());
}

// @spec accueil.nouvelle-version.retenir-garde-les-reglages
#[test]
fn remembering_keeps_the_beeps_the_shortcut_and_the_language_of_the_file() {
    let mac = Mac::new(FakeSettingsStore::readable(file_with_choices()));
    let (settings, _) = mac.launch();

    assert_eq!(
        settings.remember_accessibility_granted(),
        SaveOutcome::Saved
    );

    assert_eq!(
        mac.store.content(),
        SettingsRead::Readable(granted_before(file_with_choices()))
    );
    assert_eq!(mac.display.shown(), Vec::<Shown>::new());
}

// @spec accueil.nouvelle-version.retenir-apres-mise-de-cote
#[test]
fn after_an_unreadable_file_is_set_aside_the_defaults_are_written_with_the_accessibility() {
    let mac = Mac::new(FakeSettingsStore::with_content(SettingsRead::Unreadable));
    let (settings, report) = mac.launch();
    assert_eq!(report.set_aside, Some(SetAsideName::new(LAUNCH_TIME, 1)));

    assert_eq!(
        settings.remember_accessibility_granted(),
        SaveOutcome::Saved
    );

    let expected = Settings {
        accessibility_history: AccessibilityHistory::GrantedBefore,
        ..Settings::default()
    };
    assert_eq!(
        mac.store.content(),
        SettingsRead::Readable(expected.stored_fields())
    );
    assert_eq!(
        mac.store.content(),
        SettingsRead::Readable(granted_before(StoredFields {
            beeps: Some(StoredValue::Bool(false)),
            ..StoredFields::default()
        }))
    );
    assert_eq!(
        mac.store.set_asides(),
        vec![LAUNCH_TIME],
        "une seule mise de côté"
    );
}

// @spec accueil.nouvelle-version.message-a-chaque-lancement
#[test]
fn the_accessibility_granted_before_is_read_again_at_each_launch_and_never_removed() {
    let mac = Mac::new(FakeSettingsStore::readable(granted_before(beeps_field(
        false,
    ))));

    let (first, _) = mac.launch();
    assert_eq!(
        first.accessibility_history(),
        AccessibilityHistory::GrantedBefore
    );
    assert_eq!(
        first.remember_accessibility_granted(),
        SaveOutcome::Unchanged
    );
    assert_eq!(mac.store.write_attempts(), 0);
    assert_eq!(first.set_beeps(Beeps::On), SaveOutcome::Saved);
    drop(first);

    let (second, _) = mac.launch();
    assert_eq!(
        second.accessibility_history(),
        AccessibilityHistory::GrantedBefore
    );
    assert_eq!(
        mac.store.content(),
        SettingsRead::Readable(granted_before(beeps_field(true)))
    );
}

// @spec accueil.nouvelle-version.retenir-une-seule-fois
#[test]
fn the_accessibility_is_written_once_then_unchanged() {
    let mac = Mac::new(file_without_history());
    let (settings, _) = mac.launch();
    assert_eq!(
        settings.accessibility_history(),
        AccessibilityHistory::NeverGranted
    );

    assert_eq!(
        settings.remember_accessibility_granted(),
        SaveOutcome::Saved
    );
    assert_eq!(
        settings.remember_accessibility_granted(),
        SaveOutcome::Unchanged
    );

    assert_eq!(mac.store.write_attempts(), 1);
    assert_eq!(
        settings.accessibility_history(),
        AccessibilityHistory::GrantedBefore
    );
}

// @spec accueil.nouvelle-version.valeur-mal-formee
#[test]
fn a_malformed_accessibility_value_is_read_never_granted_and_the_file_is_kept() {
    let fields = StoredFields {
        beeps: Some(StoredValue::Bool(true)),
        accessibility_granted_before: Some(StoredValue::Text("oui".to_owned())),
        ..StoredFields::default()
    };
    let mac = Mac::new(FakeSettingsStore::readable(fields.clone()));

    let (settings, report) = mac.launch();

    assert_eq!(
        settings.accessibility_history(),
        AccessibilityHistory::NeverGranted
    );
    assert_eq!(settings.beeps(), Beeps::On);
    assert_eq!(report.file, SettingsFileFate::Kept);
    assert!(mac.store.set_asides().is_empty(), "aucune mise de côté");
    assert_eq!(mac.store.content(), SettingsRead::Readable(fields));
}

/// Un Mac dont les réglages remettent l'accueil à jour par la file `requests` (gardée ouverte par le test).
fn mac_with_welcome(store: FakeSettingsStore) -> (Mac, WelcomeRequests, Receiver<WelcomeInput>) {
    let (requests, inputs) = WelcomeRequests::channel();
    let mut mac = Mac::new(store);
    mac.welcome = requests.feedback();
    (mac, requests, inputs)
}

// @spec accueil.conclure.raccourci-change-accueil-ouvert
#[test]
fn choosing_a_new_shortcut_asks_the_welcome_to_refresh_once() {
    let (mac, _requests, inputs) = mac_with_welcome(file_without_history());
    let (settings, _) = mac.launch();

    assert_eq!(settings.shortcut_chosen(f5()), SaveOutcome::Saved);

    assert_eq!(inputs.try_recv(), Ok(WelcomeInput::Refresh));
    assert_eq!(inputs.try_recv(), Err(TryRecvError::Empty));
    assert_eq!(settings.effective_shortcut(), f5());
}

// @spec accueil.conclure.raccourci-change-accueil-ouvert
#[test]
fn a_new_shortcut_that_cannot_be_saved_still_asks_the_welcome_to_refresh() {
    let (mac, _requests, inputs) = mac_with_welcome(file_without_history().read_only());
    let (settings, _) = mac.launch();

    assert_eq!(settings.shortcut_chosen(f5()), SaveOutcome::NotSaved);

    assert_eq!(inputs.try_recv(), Ok(WelcomeInput::Refresh));
    assert_eq!(settings.effective_shortcut(), f5());
}

// @spec accueil.conclure.raccourci-change-accueil-ouvert
#[test]
fn the_same_shortcut_again_does_not_refresh_the_welcome() {
    let (mac, _requests, inputs) =
        mac_with_welcome(FakeSettingsStore::readable(file_with_choices()));
    let (settings, _) = mac.launch();

    assert_eq!(settings.shortcut_chosen(f5()), SaveOutcome::Unchanged);

    assert_eq!(inputs.try_recv(), Err(TryRecvError::Empty));
}

// @spec accueil.conclure.raccourci-change-accueil-ouvert
#[test]
fn a_new_shortcut_with_the_welcome_queue_closed_is_still_saved() {
    let (mac, requests, inputs) = mac_with_welcome(file_without_history());
    drop(requests);
    drop(inputs);
    let (settings, _) = mac.launch();

    assert_eq!(settings.shortcut_chosen(f5()), SaveOutcome::Saved);

    assert_eq!(settings.effective_shortcut(), f5());
}

// @spec accueil.conclure.raccourci-change-accueil-ouvert
#[test]
fn the_settings_do_not_keep_the_welcome_queue_open() {
    let (mac, requests, inputs) = mac_with_welcome(file_without_history());
    let (_settings, _) = mac.launch();

    drop(requests);

    assert_eq!(inputs.try_recv(), Err(TryRecvError::Disconnected));
}

// @spec accueil.conclure.raccourci-du-fichier-refuse
#[test]
fn the_conclusion_shortcut_is_right_command_when_macos_takes_the_shortcut_of_the_file() {
    let fields = StoredFields {
        dictation_shortcut: Some(StoredValue::Text("Cmd+Space".to_owned())),
        ..StoredFields::default()
    };
    let mut mac = Mac::new(FakeSettingsStore::readable(fields));
    mac.system_shortcuts = FakeSystemShortcuts(Ok(vec![SystemShortcut {
        key: Key::Named(NamedKey::Space),
        modifiers: Modifiers::NONE.with(Modifier::Command),
        enabled: true,
    }]));

    let (settings, _) = mac.launch();

    assert_eq!(settings.effective_shortcut(), DEFAULT_SHORTCUT);
    assert_ne!(
        settings.current().dictation_shortcut,
        Some(DEFAULT_SHORTCUT),
        "le choix du fichier reste en mémoire"
    );
}
