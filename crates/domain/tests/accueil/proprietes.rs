//! Propriétés de l'accueil, sur des autorisations, des raccourcis et des suites d'événements faits au hasard.

use domain::permission::{AccessibilityState, PermissionState, Permissions, may_dictate};
use domain::shortcut::DictationShortcut;
use domain::time::Moment;
use domain::welcome::{
    AccessibilityHistory, Conclusion, NewVersionNotice, PermissionWatch, RowState, WatchEffect,
    welcome_view,
};
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;

fn permissions() -> impl Strategy<Value = Permissions> {
    (
        prop_oneof![
            Just(PermissionState::NeverAsked),
            Just(PermissionState::Refused),
            Just(PermissionState::Granted),
        ],
        prop_oneof![
            Just(AccessibilityState::NotGranted),
            Just(AccessibilityState::Granted),
        ],
    )
        .prop_map(|(microphone, accessibility)| Permissions {
            microphone,
            accessibility,
        })
}

fn history() -> impl Strategy<Value = AccessibilityHistory> {
    prop_oneof![
        Just(AccessibilityHistory::NeverGranted),
        Just(AccessibilityHistory::GrantedBefore),
    ]
}

fn shortcut() -> impl Strategy<Value = DictationShortcut> {
    prop_oneof![
        Just("Cmd droite"),
        Just("Option gauche"),
        Just("F5"),
        Just("Ctrl+Shift+D"),
        Just("Ctrl+Option+Shift+Cmd+F5"),
    ]
    .prop_map(|text| DictationShortcut::from_stored(text).expect(text))
}

/// Ce qui peut arriver au suivi : une interrogation, une échéance, une réponse du micro, une issue de mise en route.
#[derive(Debug, Clone)]
enum Event {
    Poll(Permissions),
    Tick,
    MicrophoneAnswered(PermissionState),
    KeyboardOutcome(bool),
}

fn event() -> impl Strategy<Value = Event> {
    prop_oneof![
        permissions().prop_map(Event::Poll),
        Just(Event::Tick),
        prop_oneof![
            Just(PermissionState::Refused),
            Just(PermissionState::Granted)
        ]
        .prop_map(Event::MicrophoneAnswered),
        any::<bool>().prop_map(Event::KeyboardOutcome),
    ]
}

proptest! {
    // Graines de ce fichier seulement, à côté de lui (`proprietes.regressions`) : les fichiers de propriétés des
    // autres dossiers portent le même nom et partageaient sinon un seul fichier de graines.
    #![proptest_config(ProptestConfig {
        failure_persistence: Some(Box::new(FileFailurePersistence::WithSource("regressions"))),
        ..ProptestConfig::default()
    })]

    #[test]
    fn the_view_follows_the_permissions(
        permissions in permissions(),
        history in history(),
        shortcut in shortcut(),
    ) {
        let view = welcome_view(&permissions, history, &shortcut);

        for row in [view.microphone, view.accessibility] {
            prop_assert_eq!(row.state == RowState::Granted, row.button.is_none());
        }
        prop_assert_eq!(view.conclusion == Conclusion::Empty, !may_dictate(&permissions));
        prop_assert_eq!(
            view.new_version == NewVersionNotice::Shown,
            history == AccessibilityHistory::GrantedBefore
                && permissions.accessibility == AccessibilityState::NotGranted
        );
    }

    // `StartKeyboard` jamais deux fois sans échec rapporté entre les deux ; `RememberAccessibility` au plus une fois ;
    // aucune lecture des autorisations une fois les deux vues accordées.
    #[test]
    fn the_keyboard_is_started_once_per_failure_and_the_grant_remembered_once(
        at_launch in permissions(),
        events in prop::collection::vec(event(), 0..40),
    ) {
        let (mut watch, mut effects) = PermissionWatch::at_launch(at_launch, Moment::from_millis(0));
        let mut remembered = 0;
        let mut starts_since_failure = 0;
        let mut both_seen = may_dictate(&at_launch);
        for (step, event) in events.into_iter().enumerate() {
            let now = Moment::from_millis(500 * (step as u64 + 1));
            for effect in &effects {
                match effect {
                    WatchEffect::StartKeyboard => starts_since_failure += 1,
                    WatchEffect::RememberAccessibility => remembered += 1,
                    WatchEffect::Show => {}
                }
            }
            prop_assert!(starts_since_failure <= 1);
            prop_assert!(remembered <= 1);
            prop_assert_eq!(watch.reads_permissions(), !both_seen);
            effects = match event {
                // Le cas d'usage ne lit plus les autorisations une fois les deux vues accordées.
                Event::Poll(_) if !watch.reads_permissions() => Vec::new(),
                Event::Poll(permissions) => {
                    both_seen = may_dictate(&permissions);
                    watch.poll(permissions, now)
                }
                Event::Tick => watch.tick(now),
                Event::MicrophoneAnswered(answer) => {
                    let effects = watch.microphone_answered(answer, now);
                    both_seen = may_dictate(&watch.permissions());
                    effects
                }
                Event::KeyboardOutcome(started) => {
                    if starts_since_failure == 1 && !started {
                        starts_since_failure = 0;
                    }
                    watch.keyboard_outcome(started, now);
                    Vec::new()
                }
            };
        }
    }
}
