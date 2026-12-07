//! « Déjà autorisé » dans le fichier des réglages : le champ `accessibility_granted_before`, traduit sans disque par
//! `parse_settings`, puis retenu sur disque par `AdjustSettings::remember_accessibility_granted` (appelé par l'accueil
//! quand l'autorisation accessibilité est vue accordée, au lancement ou pendant que l'application tourne).

use crate::support::{
    Mac, StopAfter, TestDir, names_in, set_aside_names, settings_bytes, settings_json,
    write_settings,
};
use application::adjust_settings::{AdjustSettings, SaveOutcome};
use domain::permission::{AccessibilityState, PermissionState, Permissions};
use domain::settings::{Beeps, SettingsFileFate, SettingsRead, StoredFields, StoredValue};
use domain::welcome::{AccessibilityHistory, NewVersionNotice, welcome_view};
use infrastructure::settings_file::{JsonSettingsFile, SETTINGS_FILE_NAME, parse_settings};
use serde_json::json;
use std::fs;

/// Le message de nouvelle version que l'accueil montrerait avec ces réglages, micro accordé et accessibilité non
/// accordée.
fn new_version_notice(settings: &AdjustSettings) -> NewVersionNotice {
    let permissions = Permissions {
        microphone: PermissionState::Granted,
        accessibility: AccessibilityState::NotGranted,
    };
    welcome_view(
        &permissions,
        settings.accessibility_history(),
        &settings.effective_shortcut(),
    )
    .new_version
}

fn granted_before_read_from(bytes: &[u8]) -> Option<StoredValue> {
    match parse_settings(bytes) {
        SettingsRead::Readable(StoredFields {
            accessibility_granted_before,
            ..
        }) => accessibility_granted_before,
        other => panic!("fichier lisible attendu, lu : {other:?}"),
    }
}

#[test]
fn the_granted_before_field_is_read_by_the_form_of_its_value() {
    assert_eq!(
        granted_before_read_from(br#"{"accessibility_granted_before": true}"#),
        Some(StoredValue::Bool(true))
    );
    assert_eq!(
        granted_before_read_from(br#"{"accessibility_granted_before": false}"#),
        Some(StoredValue::Bool(false))
    );
    assert_eq!(
        granted_before_read_from(br#"{"accessibility_granted_before": "oui"}"#),
        Some(StoredValue::Text("oui".to_owned()))
    );
    assert_eq!(granted_before_read_from(br#"{"beeps": true}"#), None);
}

// @spec accueil.nouvelle-version.retenir
#[test]
fn granted_while_running_is_written_at_once_and_read_at_the_next_launch() {
    let test = TestDir::new("deja-autorise-retenir");
    let dir = test.created_settings_dir();
    write_settings(&dir, br#"{"beeps": true}"#);
    let mac = Mac::new(&dir);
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
        settings_json(&dir),
        json!({"beeps": true, "accessibility_granted_before": true})
    );
    drop(settings);
    let (relaunched, report) = mac.launch();
    assert_eq!(report.file, SettingsFileFate::Kept);
    assert_eq!(
        relaunched.accessibility_history(),
        AccessibilityHistory::GrantedBefore
    );
}

// @spec accueil.nouvelle-version.retenir-au-lancement
#[test]
fn granted_while_the_application_was_closed_is_written_at_launch() {
    let test = TestDir::new("deja-autorise-au-lancement");
    let dir = test.created_settings_dir();
    write_settings(&dir, br#"{"beeps": false}"#);
    let mac = Mac::new(&dir);

    // Au lancement, l'accueil voit l'accessibilité accordée et fait retenir « déjà autorisé ».
    let (settings, _) = mac.launch();
    settings.remember_accessibility_granted();

    assert_eq!(
        settings_json(&dir),
        json!({"beeps": false, "accessibility_granted_before": true})
    );
    assert_eq!(names_in(&dir), vec![SETTINGS_FILE_NAME]);
}

// @spec accueil.nouvelle-version.retenir-garde-les-reglages
#[test]
fn remembering_keeps_every_setting_and_the_unknown_field() {
    let test = TestDir::new("deja-autorise-garde");
    let dir = test.created_settings_dir();
    write_settings(
        &dir,
        br#"{"beeps": true, "dictation_shortcut": "F5", "dictation_language": "en-US", "theme": "sombre"}"#,
    );
    let (settings, _) = Mac::new(&dir).launch();

    settings.remember_accessibility_granted();

    assert_eq!(
        settings_json(&dir),
        json!({
            "beeps": true,
            "dictation_shortcut": "F5",
            "dictation_language": "en-US",
            "theme": "sombre",
            "accessibility_granted_before": true
        })
    );
}

// @spec accueil.nouvelle-version.retenir-apres-mise-de-cote
#[test]
fn after_a_set_aside_a_new_file_holds_the_defaults_and_granted_before() {
    let test = TestDir::new("deja-autorise-mise-de-cote");
    let dir = test.created_settings_dir();
    write_settings(&dir, b"{pas du json");
    let (settings, report) = Mac::new(&dir).launch();
    assert_eq!(report.file, SettingsFileFate::SetAside);

    settings.remember_accessibility_granted();

    assert_eq!(
        settings_json(&dir),
        json!({"beeps": false, "accessibility_granted_before": true})
    );
    let set_aside = set_aside_names(&dir);
    assert_eq!(set_aside, vec!["reglages.illisible-20261207-140305"]);
    assert_eq!(
        fs::read(dir.join(&set_aside[0])).expect("fichier mis de côté"),
        b"{pas du json"
    );
}

// @spec accueil.nouvelle-version.retenir-arret-brutal
#[test]
fn a_crash_while_remembering_leaves_the_old_file_or_the_new_one() {
    const OLD: &[u8] = br#"{"beeps": true}"#;
    let mut seen = Vec::new();
    for limit in 0..=4 {
        let test = TestDir::new(&format!("deja-autorise-arret-brutal-{limit}"));
        let dir = test.created_settings_dir();
        write_settings(&dir, OLD);
        let mac = Mac::new(&dir);
        let (crashed, _) =
            mac.launch_with(JsonSettingsFile::in_dir(&dir).with_steps(StopAfter::new(limit)));
        crashed.remember_accessibility_granted();
        drop(crashed);

        let written = settings_bytes(&dir);
        let new = json!({"beeps": true, "accessibility_granted_before": true});
        let whole = written == OLD
            || serde_json::from_slice::<serde_json::Value>(&written).ok() == Some(new);
        assert!(whole, "arrêt après {limit} : {written:?}");
        let (relaunched, report) = mac.launch();
        assert_eq!(report.file, SettingsFileFate::Kept, "arrêt après {limit}");
        assert_eq!(relaunched.beeps(), Beeps::On, "arrêt après {limit}");
        seen.push(relaunched.accessibility_history());
    }
    assert_eq!(
        seen,
        vec![
            AccessibilityHistory::NeverGranted,
            AccessibilityHistory::NeverGranted,
            AccessibilityHistory::NeverGranted,
            AccessibilityHistory::GrantedBefore,
            AccessibilityHistory::GrantedBefore,
        ],
        "ancien fichier jusqu'au renommage, nouveau ensuite"
    );
}

// @spec accueil.nouvelle-version.valeur-mal-formee
#[test]
fn a_malformed_value_is_never_granted_without_setting_the_file_aside() {
    let test = TestDir::new("deja-autorise-mal-forme");
    let dir = test.created_settings_dir();
    write_settings(
        &dir,
        br#"{"beeps": true, "accessibility_granted_before": "oui"}"#,
    );

    let (settings, report) = Mac::new(&dir).launch();

    assert_eq!(report.file, SettingsFileFate::Kept);
    assert!(set_aside_names(&dir).is_empty());
    assert_eq!(settings.beeps(), Beeps::On);
    assert_eq!(new_version_notice(&settings), NewVersionNotice::Hidden);
}

// @spec accueil.nouvelle-version.valeur-mal-formee-remplacee
#[test]
fn a_malformed_value_is_replaced_by_true_when_remembering() {
    let test = TestDir::new("deja-autorise-mal-forme-remplace");
    let dir = test.created_settings_dir();
    write_settings(&dir, br#"{"accessibility_granted_before": "oui"}"#);
    let (settings, _) = Mac::new(&dir).launch();

    settings.remember_accessibility_granted();

    assert_eq!(
        settings_json(&dir),
        json!({"beeps": false, "accessibility_granted_before": true})
    );
}

// @spec accueil.nouvelle-version.champ-casse-differente
#[test]
fn a_field_of_another_case_is_an_unknown_field_kept_as_it_is() {
    let test = TestDir::new("deja-autorise-casse");
    let dir = test.created_settings_dir();
    write_settings(&dir, br#"{"Accessibility_Granted_Before": true}"#);
    let (settings, _) = Mac::new(&dir).launch();

    assert_eq!(new_version_notice(&settings), NewVersionNotice::Hidden);

    settings.set_beeps(Beeps::On);
    assert_eq!(
        settings_json(&dir),
        json!({"Accessibility_Granted_Before": true, "beeps": true})
    );
}

#[test]
fn a_file_granted_before_shows_the_new_version_notice() {
    let test = TestDir::new("deja-autorise-message");
    let dir = test.created_settings_dir();
    write_settings(&dir, br#"{"accessibility_granted_before": true}"#);

    let (settings, _) = Mac::new(&dir).launch();

    assert_eq!(new_version_notice(&settings), NewVersionNotice::Shown);
}
