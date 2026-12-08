//! Propriétés de la machine d'états sur des suites quelconques d'entrées : au plus une dictée, au plus une écriture
//! par dictée, aucun effet pour une dictée qui n'est pas celle en cours ; après « Quitter », aucune dictée ne démarre,
//! rien n'est écrit et la fin de l'application n'est demandée qu'une fois ; la langue d'une dictée est celle de la
//! demande qui l'a démarrée et ne change pas pendant celle-ci.

use crate::support::{at_ms, french, language_of};
use domain::dictation::{
    Dictation, DictationState, Effect, EngineEvent, EngineSignal, MicLevel, PanelView, Request,
    SessionId, Step,
};
use domain::settings::DictationLanguage;
use domain::writing::WriteOutcome;
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;
use std::collections::HashMap;

#[derive(Debug, Clone)]
enum Input {
    Request(Request, DictationLanguage),
    Engine(u64, EngineSignal),
    LaunchFailed(u64),
    Written(u64, WriteOutcome),
    Tick,
    EnginesFinished,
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
            Just(Request::Stop),
            Just(Request::OpenSettings),
            Just(Request::OpenWelcome),
            Just(Request::Quit)
        ]
        .prop_flat_map(|request| {
            prop_oneof![Just("fr-FR"), Just("en-US"), Just("de-DE")].prop_map(move |language| {
                Input::Request(request, DictationLanguage(language.to_owned()))
            })
        }),
        (0_u64..4, signal()).prop_map(|(session, signal)| Input::Engine(session, signal)),
        (0_u64..4).prop_map(Input::LaunchFailed),
        (
            0_u64..4,
            prop_oneof![
                Just(WriteOutcome::Written),
                Just(WriteOutcome::SecureInput),
                Just(WriteOutcome::Failed),
                Just(WriteOutcome::Interrupted)
            ]
        )
            .prop_map(|(session, outcome)| Input::Written(session, outcome)),
        Just(Input::Tick),
        Just(Input::EnginesFinished),
    ]
}

/// Les effets d'une entrée, et le numéro de dictée auquel elle s'adresse s'il y en a un.
fn apply(dictation: &mut Dictation, input: Input, now: u64) -> (Step, Option<u64>) {
    match input {
        Input::Request(request, language) => {
            (dictation.request(request, at_ms(now), &language), None)
        }
        Input::Engine(session, signal) => (
            dictation.engine(SessionId(session), signal, at_ms(now)),
            Some(session),
        ),
        Input::LaunchFailed(session) => (
            dictation.launch_failed(SessionId(session), at_ms(now)),
            Some(session),
        ),
        Input::Written(session, outcome) => (
            dictation.written(SessionId(session), outcome, at_ms(now)),
            Some(session),
        ),
        Input::Tick => (dictation.tick(at_ms(now)), None),
        Input::EnginesFinished => (dictation.engines_finished(), None),
    }
}

proptest! {
    // Graines de ce fichier seulement, à côté de lui (`proprietes.regressions`) : les fichiers de propriétés des
    // autres dossiers portent le même nom et partageaient sinon un seul fichier de graines.
    #![proptest_config(ProptestConfig {
        failure_persistence: Some(Box::new(FileFailurePersistence::WithSource("regressions"))),
        ..ProptestConfig::default()
    })]

    // @rule dictee.une-seule-a-la-fois
    // @rule dictee.tout-arret-ecrit
    // @rule langue-de-dictee.fixe-pendant-la-dictee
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
            let requested = match &input {
                Input::Request(_, language) => Some(language.clone()),
                _ => None,
            };
            let (step, addressed) = apply(&mut dictation, input, now);
            // L'écriture avant de quitter ne porte plus de langue (le texte est déjà parti) : ce n'est pas un changement.
            if current.is_some() && dictation.state().session() == current
                && !matches!(dictation.state(), DictationState::WritingBeforeQuit { .. })
            {
                prop_assert_eq!(language_of(dictation.state()), language_of(&before), "langue changée pendant la dictée");
            }
            if let Some(session) = addressed && current != Some(SessionId(session)) {
                prop_assert!(step.is_empty(), "{session} n'est pas la dictée en cours : {step:?}");
                prop_assert_eq!(dictation.state(), &before);
            }
            for effect in &step {
                match effect {
                    Effect::StartEngine(_, language) => {
                        prop_assert_eq!(&before, &DictationState::Idle, "une dictée démarre pendant une autre");
                        prop_assert_eq!(Some(language), requested.as_ref(), "langue autre que celle de la demande");
                        prop_assert_eq!(language_of(dictation.state()), Some(language.clone()));
                    }
                    Effect::Write(session, text) => {
                        prop_assert!(!text.as_str().trim().is_empty());
                        let count = writes.entry(*session).or_default();
                        *count += 1;
                        prop_assert_eq!(*count, 1, "deux écritures pour {:?}", session);
                    }
                    // Seule une écriture en attente expire, et elle n'est plus attendue ensuite
                    // (`ecriture.jamais-apres-expiration`).
                    Effect::StopExpiredWrite => {
                        prop_assert!(
                            matches!(before, DictationState::Writing { .. } | DictationState::WritingBeforeQuit { .. }),
                            "ordre d'arrêt hors écriture : {:?}", before
                        );
                        prop_assert!(
                            !matches!(dictation.state(), DictationState::Writing { .. } | DictationState::WritingBeforeQuit { .. }),
                            "l'écriture expirée est encore attendue"
                        );
                    }
                    _ => {}
                }
            }
        }
    }

    // @rule dictee.tout-arret-ecrit
    // @rule dictee.une-seule-a-la-fois
    #[test]
    fn after_quit_no_dictation_starts_nothing_is_written_and_the_end_is_asked_once(
        before_quit in prop::collection::vec((input(), 0_u64..40_000), 0..30),
        after_quit in prop::collection::vec((input(), 0_u64..40_000), 1..60)
    ) {
        let mut dictation = Dictation::new();
        let mut now = 0;
        for (input, advance) in before_quit {
            now += advance;
            apply(&mut dictation, input, now);
        }
        // Seule la fin de l'écoute en cours écrit encore après « Quitter » (`dictee.finir-la-transcription`).
        let finishing = matches!(dictation.state(), DictationState::Finishing { .. });
        let mut steps = dictation.request(Request::Quit, at_ms(now), &french());
        for (input, advance) in after_quit {
            now += advance;
            steps.extend(apply(&mut dictation, input, now).0);
        }
        for effect in &steps {
            prop_assert!(
                !matches!(
                    effect,
                    Effect::StartEngine(..)
                        | Effect::Beep(_)
                        | Effect::Show(PanelView::Notice(_))
                        | Effect::Icon(_)
                        | Effect::OpenSettings
                        | Effect::OpenWelcome
                ),
                "{:?} après « Quitter »", effect
            );
        }
        let writes = steps.iter().filter(|effect| matches!(effect, Effect::Write(..))).count();
        prop_assert!(writes <= usize::from(finishing), "{} écritures après « Quitter »", writes);
        let quits = steps.iter().filter(|effect| **effect == Effect::QuitApplication).count();
        prop_assert!(quits <= 1, "fin de l'application demandée {} fois", quits);
        if quits == 1 {
            prop_assert_eq!(dictation.state(), &DictationState::Quit);
        }
    }
}
