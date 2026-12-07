//! Suivi des autorisations (`PermissionWatch`) : quand interroger macOS, quand montrer, quand mettre en route
//! l'écoute du clavier et quand retenir « déjà autorisé ». Partie 1 des critères de niveau 2, décidés ici.

use crate::common::{ALL_GRANTED, MICROPHONE_ONLY, NOTHING_GRANTED, millis, permissions, second};
use domain::permission::{AccessibilityState, PermissionState, Permissions};
use domain::time::Moment;
use domain::welcome::{POLL_INTERVAL, PermissionWatch, WatchEffect};
use std::time::Duration;

/// Micro jamais demandé, accessibilité accordée.
const ACCESSIBILITY_ONLY: Permissions =
    permissions(PermissionState::NeverAsked, AccessibilityState::Granted);

/// Interroge à chaque échéance jusqu'à `until` compris, avec l'état `permissions` ; rend tous les effets.
fn poll_until(
    watch: &mut PermissionWatch,
    permissions: Permissions,
    until: Moment,
) -> Vec<WatchEffect> {
    let mut effects = Vec::new();
    while let Some(due) = watch.deadline().filter(|due| *due <= until) {
        effects.extend(watch.tick(due));
        if watch.reads_permissions() {
            effects.extend(watch.poll(permissions, due));
        }
    }
    effects
}

fn count(effects: &[WatchEffect], wanted: WatchEffect) -> usize {
    effects.iter().filter(|effect| **effect == wanted).count()
}

#[test]
fn the_poll_interval_is_one_second() {
    assert_eq!(POLL_INTERVAL, Duration::from_secs(1));
}

// @spec accueil.montrer-au-lancement.sans-ecoute-du-clavier
#[test]
fn without_accessibility_at_launch_nothing_is_started_nor_remembered() {
    let (watch, effects) = PermissionWatch::at_launch(MICROPHONE_ONLY, second(0));

    assert_eq!(effects, vec![]);
    assert!(watch.reads_permissions());
    assert_eq!(watch.deadline(), Some(second(1)));
    assert_eq!(watch.permissions(), MICROPHONE_ONLY);
}

// @spec accueil.montrer-au-lancement.ecoute-du-clavier-si-accordee
// @spec accueil.nouvelle-version.retenir-au-lancement
#[test]
fn accessibility_granted_at_launch_is_remembered_and_starts_the_keyboard_once() {
    let (mut watch, effects) = PermissionWatch::at_launch(ACCESSIBILITY_ONLY, second(0));

    assert_eq!(
        effects,
        vec![
            WatchEffect::RememberAccessibility,
            WatchEffect::StartKeyboard
        ]
    );
    assert!(watch.reads_permissions());
    watch.keyboard_outcome(true, millis(10));
    let later = poll_until(&mut watch, ACCESSIBILITY_ONLY, second(60));
    assert_eq!(later, vec![]);
    assert!(watch.reads_permissions());
}

// @spec accueil.suivre.limite-de-deux-secondes
#[test]
fn a_grant_just_after_a_poll_is_seen_at_the_next_one_within_two_seconds() {
    let (mut watch, _) = PermissionWatch::at_launch(MICROPHONE_ONLY, second(0));
    assert_eq!(poll_until(&mut watch, MICROPHONE_ONLY, second(10)), vec![]);
    assert_eq!(watch.deadline(), Some(second(11)));

    // macOS la dit accordée juste après l'interrogation de 10 s.
    let effects = poll_until(&mut watch, ALL_GRANTED, second(12));

    assert_eq!(effects.first(), Some(&WatchEffect::Show));
    assert_eq!(watch.permissions(), ALL_GRANTED);
}

// @spec accueil.suivre.accorde-dans-macos
// @spec accueil.nouvelle-version.retenir
#[test]
fn accessibility_seen_granted_shows_then_remembers_then_starts_the_keyboard() {
    let (mut watch, _) = PermissionWatch::at_launch(MICROPHONE_ONLY, second(0));

    let effects = watch.poll(ALL_GRANTED, second(1));

    assert_eq!(
        effects,
        vec![
            WatchEffect::Show,
            WatchEffect::RememberAccessibility,
            WatchEffect::StartKeyboard
        ]
    );
}

// @spec accueil.suivre.une-ligne-a-la-fois
#[test]
fn only_a_change_is_shown_and_a_microphone_grant_starts_nothing() {
    let refused = permissions(PermissionState::Refused, AccessibilityState::NotGranted);
    let (mut watch, _) = PermissionWatch::at_launch(refused, second(0));

    assert_eq!(watch.poll(refused, second(1)), vec![]);
    assert_eq!(
        watch.poll(MICROPHONE_ONLY, second(2)),
        vec![WatchEffect::Show]
    );
    assert_eq!(watch.poll(MICROPHONE_ONLY, second(3)), vec![]);
    assert_eq!(watch.permissions(), MICROPHONE_ONLY);
    assert!(watch.reads_permissions());
}

// @spec accueil.suivre.arrete-quand-tout-est-accorde
#[test]
fn polling_stops_at_the_first_poll_that_sees_both_granted() {
    let (mut watch, _) = PermissionWatch::at_launch(MICROPHONE_ONLY, second(0));
    assert!(watch.reads_permissions());

    watch.poll(ALL_GRANTED, second(1));

    assert!(!watch.reads_permissions());
    watch.keyboard_outcome(true, millis(1_010));
    assert_eq!(watch.deadline(), None);
    assert_eq!(poll_until(&mut watch, ALL_GRANTED, second(61)), vec![]);
}

// @spec accueil.suivre.sans-interrogation-si-tout-accorde
#[test]
fn both_granted_at_launch_never_polls() {
    let (mut watch, effects) = PermissionWatch::at_launch(ALL_GRANTED, second(0));

    assert_eq!(
        effects,
        vec![
            WatchEffect::RememberAccessibility,
            WatchEffect::StartKeyboard
        ]
    );
    assert!(!watch.reads_permissions());
    assert_eq!(watch.deadline(), None);
    watch.keyboard_outcome(true, millis(10));
    assert!(!watch.reads_permissions());
    assert_eq!(watch.deadline(), None);
}

// @spec accueil.suivre.ecoute-du-clavier-une-seule-fois
// @spec accueil.nouvelle-version.retenir-une-seule-fois
#[test]
fn the_keyboard_is_started_and_the_grant_remembered_only_once() {
    let (mut watch, _) = PermissionWatch::at_launch(NOTHING_GRANTED, second(0));
    let mut effects = poll_until(&mut watch, ACCESSIBILITY_ONLY, second(1));
    assert_eq!(count(&effects, WatchEffect::StartKeyboard), 1);

    // Une seconde demande tant que la réponse n'est pas revenue : rien.
    effects.extend(watch.tick(second(2)));
    effects.extend(watch.poll(ACCESSIBILITY_ONLY, second(2)));
    watch.keyboard_outcome(true, millis(2_010));
    effects.extend(poll_until(&mut watch, ACCESSIBILITY_ONLY, second(30)));
    effects.extend(poll_until(&mut watch, ALL_GRANTED, second(61)));
    // Accueil rouvert : une lecture du moment.
    effects.extend(watch.poll(ALL_GRANTED, second(62)));

    assert_eq!(count(&effects, WatchEffect::StartKeyboard), 1);
    assert_eq!(count(&effects, WatchEffect::RememberAccessibility), 1);
}

// @spec accueil.suivre.ecoute-du-clavier-reessayee
#[test]
fn a_failed_start_is_retried_each_second_without_reading_the_permissions_again() {
    let (mut watch, _) = PermissionWatch::at_launch(MICROPHONE_ONLY, second(0));
    watch.poll(ALL_GRANTED, second(1));
    assert!(!watch.reads_permissions());

    watch.keyboard_outcome(false, millis(1_010));

    assert_eq!(watch.deadline(), Some(millis(2_010)));
    assert!(!watch.reads_permissions());
    assert_eq!(watch.tick(millis(2_010)), vec![WatchEffect::StartKeyboard]);
    assert_eq!(watch.deadline(), None);
    watch.keyboard_outcome(true, millis(2_020));
    assert_eq!(watch.deadline(), None);
    assert_eq!(watch.tick(millis(3_020)), vec![]);
}

// @spec accueil.conclure.pret-meme-si-l-ecoute-du-clavier-echoue
#[test]
fn the_grant_is_shown_at_once_and_the_start_is_retried_one_then_two_seconds_after_the_first_failure()
 {
    let (mut watch, _) = PermissionWatch::at_launch(MICROPHONE_ONLY, second(0));
    let seen = watch.poll(ALL_GRANTED, second(1));
    assert_eq!(seen.first(), Some(&WatchEffect::Show));

    watch.keyboard_outcome(false, second(1));
    let mut starts = Vec::new();
    for _ in 0..2 {
        let due = watch.deadline().expect("une mise en route à refaire");
        starts.push(due);
        assert_eq!(watch.tick(due), vec![WatchEffect::StartKeyboard]);
        let succeeds = starts.len() == 2;
        watch.keyboard_outcome(succeeds, due);
    }

    assert_eq!(starts, vec![second(2), second(3)]);
    assert_eq!(watch.deadline(), None);
}

// @spec accueil.guider.micro-refuse-a-la-demande
// @spec accueil.suivre.micro-accorde-a-la-demande
#[test]
fn the_microphone_answer_is_shown_and_starts_nothing() {
    let (mut refusing, _) = PermissionWatch::at_launch(NOTHING_GRANTED, second(0));
    let (mut granting, _) = PermissionWatch::at_launch(NOTHING_GRANTED, second(0));

    let refused = refusing.microphone_answered(PermissionState::Refused, millis(500));
    let granted = granting.microphone_answered(PermissionState::Granted, millis(500));

    assert_eq!(refused, vec![WatchEffect::Show]);
    assert_eq!(
        refusing.permissions(),
        permissions(PermissionState::Refused, AccessibilityState::NotGranted)
    );
    assert_eq!(granted, vec![WatchEffect::Show]);
    assert_eq!(granting.permissions().microphone, PermissionState::Granted);
    assert!(granting.reads_permissions());
    assert_eq!(
        refusing.microphone_answered(PermissionState::Refused, second(1)),
        vec![]
    );
}

#[test]
fn a_microphone_grant_that_completes_both_stops_polling() {
    let (mut watch, _) = PermissionWatch::at_launch(ACCESSIBILITY_ONLY, second(0));
    watch.keyboard_outcome(true, millis(10));

    let effects = watch.microphone_answered(PermissionState::Granted, millis(500));

    assert_eq!(effects, vec![WatchEffect::Show]);
    assert!(!watch.reads_permissions());
    assert_eq!(watch.deadline(), None);
}
