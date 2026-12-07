//! Propriétés de la machine d'états sur des suites quelconques d'entrées : au plus une dictée, au plus une écriture
//! par dictée, aucun effet pour une dictée qui n'est pas celle en cours.

use crate::support::at_ms;
use domain::dictation::{
    Dictation, DictationState, Effect, EngineEvent, EngineSignal, MicLevel, Request, SessionId,
};
use domain::writing::WriteOutcome;
use proptest::prelude::*;
use std::collections::HashMap;

#[derive(Debug, Clone)]
enum Input {
    Request(Request),
    Engine(u64, EngineSignal),
    LaunchFailed(u64),
    Written(u64, WriteOutcome),
    Tick,
}

fn signal() -> impl Strategy<Value = EngineSignal> {
    let event = prop_oneof![
        Just(EngineEvent::Preparing),
        Just(EngineEvent::PreparationFailed),
        Just(EngineEvent::NoMicrophone),
        Just(EngineEvent::Listening),
        prop_oneof![Just(""), Just("  "), Just("bonjour"), Just("Merci.")]
            .prop_map(|t| EngineEvent::Provisional(t.to_owned())),
        prop_oneof![Just(""), Just("  "), Just("Bonjour."), Just("à tous")]
            .prop_map(|t| EngineEvent::Fixed(t.to_owned())),
        (0.0_f32..1.0).prop_map(|v| EngineEvent::Level(MicLevel::new(v))),
        Just(EngineEvent::Failed),
        Just(EngineEvent::Ended),
    ];
    prop_oneof![9 => event.prop_map(EngineSignal::Event), 1 => Just(EngineSignal::Closed)]
}

fn input() -> impl Strategy<Value = Input> {
    prop_oneof![
        prop_oneof![
            Just(Request::Toggle),
            Just(Request::Start),
            Just(Request::Stop)
        ]
        .prop_map(Input::Request),
        (0_u64..4, signal()).prop_map(|(session, signal)| Input::Engine(session, signal)),
        (0_u64..4).prop_map(Input::LaunchFailed),
        (
            0_u64..4,
            prop_oneof![
                Just(WriteOutcome::Written),
                Just(WriteOutcome::SecureInput),
                Just(WriteOutcome::Failed)
            ]
        )
            .prop_map(|(session, outcome)| Input::Written(session, outcome)),
        Just(Input::Tick),
    ]
}

proptest! {
    // @rule dictee.une-seule-a-la-fois
    // @rule dictee.tout-arret-ecrit
    #[test]
    fn whatever_the_inputs_one_dictation_at_most_and_one_writing_per_dictation(
        inputs in prop::collection::vec((input(), 0_u64..40_000), 1..60)
    ) {
        let mut dictation = Dictation::new();
        let mut now = 0;
        let mut writes: HashMap<SessionId, usize> = HashMap::new();
        for (input, advance) in inputs {
            now += advance;
            let before = dictation.state().clone();
            let current = before.session();
            let (step, addressed) = match input {
                Input::Request(request) => (dictation.request(request, at_ms(now)), None),
                Input::Engine(session, signal) => {
                    (dictation.engine(SessionId(session), signal, at_ms(now)), Some(session))
                }
                Input::LaunchFailed(session) => {
                    (dictation.launch_failed(SessionId(session), at_ms(now)), Some(session))
                }
                Input::Written(session, outcome) => {
                    (dictation.written(SessionId(session), outcome, at_ms(now)), Some(session))
                }
                Input::Tick => (dictation.tick(at_ms(now)), None),
            };
            if let Some(session) = addressed && current != Some(SessionId(session)) {
                prop_assert!(step.is_empty(), "{session} n'est pas la dictée en cours : {step:?}");
                prop_assert_eq!(dictation.state(), &before);
            }
            for effect in &step {
                match effect {
                    Effect::StartEngine(_) => {
                        prop_assert_eq!(&before, &DictationState::Idle, "une dictée démarre pendant une autre");
                    }
                    Effect::Write(session, text) => {
                        prop_assert!(!text.as_str().trim().is_empty());
                        let count = writes.entry(*session).or_default();
                        *count += 1;
                        prop_assert_eq!(*count, 1, "deux écritures pour {:?}", session);
                    }
                    _ => {}
                }
            }
        }
    }
}
