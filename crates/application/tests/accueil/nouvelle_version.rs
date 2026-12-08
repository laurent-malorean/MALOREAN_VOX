//! « Déjà autorisé » : le message de nouvelle version au lancement et à la réouverture, et l'accord retenu dans le
//! fichier des réglages, au lancement ou dès qu'il est vu, une seule fois, sans rien perdre (doc/specs/accueil.md,
//! `accueil.nouvelle-version`).

use crate::fakes::permissions;
use crate::faux_reglages::{FakeSettingsStore, Mac, beeps_field};
use crate::support::{Bench, MICROPHONE_ONLY, NOTHING_GRANTED, Rig, shortcut};
use application::welcome::WelcomeAtLaunch;
use domain::permission::{AccessibilityState, PermissionState};
use domain::settings::{Beeps, Settings, SettingsRead, StoredFields, StoredValue};
use domain::welcome::{
    AccessibilityHistory, NewVersionNotice, PermissionRow, RowState, SystemSettingsPage,
    WelcomeButton,
};
use std::thread;

/// Un fichier des réglages qui garde « déjà autorisé ».
fn granted_before() -> Mac {
    Mac::new(FakeSettingsStore::readable(StoredFields {
        accessibility_granted_before: Some(StoredValue::Bool(true)),
        ..StoredFields::default()
    }))
}

/// « Déjà autorisé » tel que le fichier des réglages le garde ; aucun si le fichier n'est pas lisible.
fn stored_grant(mac: &Mac) -> Option<StoredValue> {
    match mac.store.content() {
        SettingsRead::Readable(fields) => fields.accessibility_granted_before,
        _ => None,
    }
}

/// L'autorisation accessibilité est accordée dans les Réglages système juste après le lancement, puis l'horloge
/// avance de 2 s.
fn grant_accessibility(rig: &mut Rig) {
    rig.wait_ms(1);
    rig.bench.permissions.grant_accessibility();
    rig.wait_ms(2_000);
}

// @spec accueil.nouvelle-version.message
#[test]
fn a_file_that_keeps_granted_before_opens_the_welcome_with_the_new_version_message() {
    let rig = Bench::on(granted_before(), MICROPHONE_ONLY).launch();

    assert_eq!(rig.report.opened, WelcomeAtLaunch::Opened);
    assert_eq!(rig.view().new_version, NewVersionNotice::Shown);
}

// @spec accueil.nouvelle-version.bouton
#[test]
fn the_button_beside_the_new_version_message_asks_for_the_accessibility_page() {
    let mut rig = Bench::on(granted_before(), MICROPHONE_ONLY).launch();

    rig.press(WelcomeButton::OpenAccessibilitySettings);

    assert_eq!(rig.view().new_version, NewVersionNotice::Shown);
    assert_eq!(
        rig.bench.opener.pages(),
        vec![SystemSettingsPage::Accessibility]
    );
}

// @spec accueil.nouvelle-version.premiere-installation
#[test]
fn without_a_file_the_welcome_opens_without_the_new_version_message() {
    let rig = Bench::new(NOTHING_GRANTED).launch();

    assert_eq!(rig.bench.display.opens().len(), 1);
    assert_eq!(rig.view().new_version, NewVersionNotice::Hidden);
}

// @spec accueil.nouvelle-version.retenir
#[test]
fn an_accessibility_granted_while_running_is_written_at_once() {
    let mut rig = Bench::new(MICROPHONE_ONLY).launch();
    assert_eq!(stored_grant(&rig.bench.mac), None);

    grant_accessibility(&mut rig);

    assert_eq!(stored_grant(&rig.bench.mac), Some(StoredValue::Bool(true)));
    assert_eq!(
        rig.settings.accessibility_history(),
        AccessibilityHistory::GrantedBefore
    );
}

// @spec accueil.nouvelle-version.retenir-au-lancement
#[test]
fn an_accessibility_granted_while_closed_is_written_at_launch() {
    let current = permissions(PermissionState::Refused, AccessibilityState::Granted);

    let rig = Bench::new(current).launch();

    assert_eq!(stored_grant(&rig.bench.mac), Some(StoredValue::Bool(true)));
    assert_eq!(rig.bench.mac.store.writes(), 1);
}

// @spec accueil.nouvelle-version.reautorisee
#[test]
fn the_new_version_message_goes_away_once_accessibility_is_granted_again() {
    let mut rig = Bench::on(granted_before(), MICROPHONE_ONLY).launch();
    assert_eq!(rig.view().new_version, NewVersionNotice::Shown);

    grant_accessibility(&mut rig);

    let shows = rig.bench.display.shows();
    assert_eq!(shows.len(), 1);
    assert_eq!(shows[0].new_version, NewVersionNotice::Hidden);
    assert_eq!(shows[0].accessibility.state, RowState::Granted);
}

// @spec accueil.nouvelle-version.micro-aussi-manquant
#[test]
fn the_new_version_message_comes_with_the_microphone_button_when_the_microphone_is_missing_too() {
    let rig = Bench::on(granted_before(), NOTHING_GRANTED).launch();

    let view = rig.view();
    assert_eq!(view.new_version, NewVersionNotice::Shown);
    assert_eq!(
        view.microphone,
        PermissionRow {
            state: RowState::NotGranted,
            button: Some(WelcomeButton::AskMicrophone),
        }
    );
}

// @spec accueil.nouvelle-version.accessibilite-accordee
#[test]
fn a_granted_accessibility_shows_no_new_version_message_even_if_granted_before() {
    let current = permissions(PermissionState::Refused, AccessibilityState::Granted);

    let rig = Bench::on(granted_before(), current).launch();

    assert_eq!(rig.report.opened, WelcomeAtLaunch::Opened);
    assert_eq!(rig.view().new_version, NewVersionNotice::Hidden);
}

// @spec accueil.nouvelle-version.message-a-chaque-lancement
#[test]
fn the_new_version_message_comes_back_at_each_launch_and_granted_before_stays() {
    let bench = Bench::on(granted_before(), MICROPHONE_ONLY);
    let mut first = bench.launch();
    first.wait_ms(10_000);
    drop(first);

    let second = bench.launch();

    assert_eq!(second.view().new_version, NewVersionNotice::Shown);
    assert_eq!(
        stored_grant(&bench.mac),
        Some(StoredValue::Bool(true)),
        "jamais effacé"
    );
    assert_eq!(bench.mac.store.writes(), 0);
}

// @spec accueil.nouvelle-version.valeur-mal-formee
#[test]
fn a_malformed_granted_before_opens_without_the_message_and_keeps_the_file() {
    let mac = Mac::new(FakeSettingsStore::readable(StoredFields {
        accessibility_granted_before: Some(StoredValue::Text("oui".to_owned())),
        ..beeps_field(true)
    }));

    let rig = Bench::on(mac, MICROPHONE_ONLY).launch();

    assert_eq!(rig.bench.display.opens().len(), 1);
    assert_eq!(rig.view().new_version, NewVersionNotice::Hidden);
    assert_eq!(rig.settings.beeps(), Beeps::On);
    assert_eq!(rig.bench.mac.store.set_asides(), Vec::new());
}

// @spec accueil.nouvelle-version.retenir-garde-les-reglages
#[test]
fn writing_granted_before_keeps_the_other_settings() {
    let mac = Mac::new(FakeSettingsStore::readable(StoredFields {
        dictation_shortcut: Some(StoredValue::Text("F5".to_owned())),
        dictation_language: Some(StoredValue::Text("en-US".to_owned())),
        ..beeps_field(true)
    }));
    let mut rig = Bench::on(mac, MICROPHONE_ONLY).launch();

    grant_accessibility(&mut rig);

    assert_eq!(
        rig.bench.mac.store.content(),
        SettingsRead::Readable(StoredFields {
            dictation_shortcut: Some(StoredValue::Text("F5".to_owned())),
            dictation_language: Some(StoredValue::Text("en-US".to_owned())),
            accessibility_granted_before: Some(StoredValue::Bool(true)),
            ..beeps_field(true)
        })
    );
    assert_eq!(rig.settings.effective_shortcut(), shortcut("F5"));
}

// @spec accueil.nouvelle-version.retenir-une-seule-fois
#[test]
fn granted_before_is_written_once_while_macos_keeps_saying_granted() {
    let mut rig = Bench::new(MICROPHONE_ONLY).launch();

    grant_accessibility(&mut rig);
    rig.wait_ms(60_000);

    assert_eq!(rig.bench.mac.store.writes(), 1);
    assert_eq!(stored_grant(&rig.bench.mac), Some(StoredValue::Bool(true)));
}

/// Les bips cochés pendant que l'accueil voit l'accord, dans l'ordre `beeps_first` ou l'inverse.
fn beeps_and_grant(beeps_first: bool) -> Mac {
    let mut rig = Bench::on(
        Mac::new(FakeSettingsStore::readable(beeps_field(false))),
        MICROPHONE_ONLY,
    )
    .launch();
    rig.wait_ms(1);
    rig.bench.permissions.grant_accessibility();
    if beeps_first {
        rig.settings.set_beeps(Beeps::On);
        rig.wait_ms(2_000);
    } else {
        rig.wait_ms(2_000);
        rig.settings.set_beeps(Beeps::On);
    }
    rig.bench.mac.clone()
}

// @spec accueil.nouvelle-version.retenir-pendant-un-changement
#[test]
fn beeps_checked_before_or_after_the_grant_is_seen_are_both_kept() {
    for beeps_first in [true, false] {
        let mac = beeps_and_grant(beeps_first);

        assert_eq!(
            mac.store.content(),
            SettingsRead::Readable(StoredFields {
                accessibility_granted_before: Some(StoredValue::Bool(true)),
                ..beeps_field(true)
            }),
            "bips d'abord : {beeps_first}"
        );
    }
}

// @spec accueil.nouvelle-version.retenir-pendant-un-changement
#[test]
fn beeps_checked_on_another_thread_while_the_grant_is_seen_are_both_kept() {
    let mut rig = Bench::on(
        Mac::new(FakeSettingsStore::readable(beeps_field(false))),
        MICROPHONE_ONLY,
    )
    .launch();
    rig.wait_ms(1);
    rig.bench.permissions.grant_accessibility();
    let settings = std::sync::Arc::clone(&rig.settings);

    let beeps = thread::spawn(move || settings.set_beeps(Beeps::On));
    rig.wait_ms(2_000);
    beeps.join().expect("les bips sont cochés");

    assert_eq!(
        rig.bench.mac.store.content(),
        SettingsRead::Readable(StoredFields {
            accessibility_granted_before: Some(StoredValue::Bool(true)),
            ..beeps_field(true)
        })
    );
}

// @spec accueil.nouvelle-version.retenir-fichier-verrouille
#[test]
fn a_read_only_file_stays_unchanged_and_the_welcome_still_shows_the_grant_without_a_message() {
    let store = FakeSettingsStore::readable(beeps_field(true)).read_only();
    let before = store.content();
    let mut rig = Bench::on(Mac::new(store), MICROPHONE_ONLY).launch();

    grant_accessibility(&mut rig);

    let shows = rig.bench.display.shows();
    assert_eq!(shows.len(), 1);
    assert_eq!(shows[0].accessibility.state, RowState::Granted);
    assert_eq!(shows[0].new_version, NewVersionNotice::Hidden);
    assert_eq!(rig.keyboard_starts_ms, vec![1_000]);
    assert_eq!(rig.bench.mac.store.content(), before);
    assert_eq!(rig.bench.mac.store.write_attempts(), 1);
    let messages: Vec<_> = rig
        .bench
        .mac
        .display
        .shown()
        .into_iter()
        .filter(|shown| !matches!(shown, crate::faux_reglages::Shown::Permissions(_)))
        .collect();
    assert_eq!(messages, Vec::new(), "aucun message dans les Réglages");
}

// @spec accueil.nouvelle-version.retenir-apres-mise-de-cote
#[test]
fn after_an_unreadable_file_was_set_aside_a_new_file_keeps_granted_before_and_the_defaults() {
    let mac = Mac::new(FakeSettingsStore::with_content(SettingsRead::Unreadable));
    let mut rig = Bench::on(mac, MICROPHONE_ONLY).launch();
    assert_eq!(rig.bench.mac.store.set_asides().len(), 1);

    grant_accessibility(&mut rig);

    let expected = Settings {
        accessibility_history: AccessibilityHistory::GrantedBefore,
        ..Settings::default()
    };
    assert_eq!(
        rig.bench.mac.store.content(),
        SettingsRead::Readable(expected.stored_fields())
    );
    assert_eq!(rig.bench.mac.store.set_asides().len(), 1);
}
