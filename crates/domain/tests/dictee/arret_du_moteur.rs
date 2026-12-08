//! Événements du moteur de dictée : préparation, écoute, niveau, arrêts du moteur, délais du démarrage et du message.

use crate::support::{
    at, at_ms, event, french, is_listening, listening, listening_with_bonjour, preparing, started,
    to_write, toggle_then_end,
};
use domain::dictation::{
    Beep, Dictation, DictationState, Effect, EndCause, EngineEvent, EngineSignal, IconState,
    MicLevel, Notice, PanelView, Request, SessionId,
};
use domain::settings::MicrophoneId;
use domain::writing::WriteOutcome;

/// Les effets d'un arrêt avant l'écoute ou sans texte, avec ce message et ce bip.
fn stop_without_text(
    session: SessionId,
    notice: Notice,
    beep: bool,
    cause: EndCause,
) -> Vec<Effect> {
    let mut effects = vec![
        Effect::StopEngine(session),
        Effect::Show(PanelView::Notice(notice)),
        Effect::Icon(IconState::Idle),
    ];
    if beep {
        effects.push(Effect::Beep(Beep::End));
    }
    effects.push(Effect::Ended(cause));
    effects
}

#[test]
fn the_end_causes_say_which_notice_and_which_beep_follow() {
    assert_eq!(EndCause::Requested.notice(), None);
    assert_eq!(EndCause::Silence.notice(), None);
    assert_eq!(
        EndCause::EngineStopped.notice(),
        Some(Notice::DictationStopped)
    );
    assert_eq!(EndCause::NoMicrophone.notice(), Some(Notice::NoMicrophone));
    assert_eq!(
        EndCause::PreparationFailed.notice(),
        Some(Notice::PreparationFailed)
    );
    for cause in [
        EndCause::Requested,
        EndCause::Silence,
        EndCause::EngineStopped,
        EndCause::NoMicrophone,
    ] {
        assert!(cause.end_beep(), "{cause:?}");
    }
    assert!(!EndCause::PreparationFailed.end_beep());
}

#[test]
fn the_preparation_is_shown_once_even_if_announced_twice() {
    let (mut dictation, session) = started(at(0));

    let first = event(&mut dictation, session, EngineEvent::Preparing, at(1));
    let second = event(&mut dictation, session, EngineEvent::Preparing, at(2));

    assert_eq!(first, vec![Effect::Show(PanelView::Preparing)]);
    assert!(second.is_empty());
    assert_eq!(
        dictation.state(),
        &DictationState::Preparing {
            session,
            language: french()
        }
    );
}

#[test]
fn the_listening_shows_the_indicator_and_plays_the_start_beep() {
    for (mut dictation, session) in [started(at(0)), preparing(at(0))] {
        let step = event(&mut dictation, session, EngineEvent::Listening, at(3));

        assert_eq!(
            step,
            vec![
                Effect::Show(PanelView::Listening),
                Effect::Beep(Beep::Start)
            ]
        );
        assert_eq!(
            dictation.state(),
            &DictationState::Listening {
                language: french(),
                session,
                text: domain::dictation::RecognizedText::default(),
                level: MicLevel::ZERO,
                last_speech: at(3),
            }
        );
    }
}

#[test]
fn a_second_listening_announcement_changes_nothing() {
    let (mut dictation, session) = listening(at(0));

    assert!(event(&mut dictation, session, EngineEvent::Listening, at(5)).is_empty());
    assert!(event(&mut dictation, session, EngineEvent::Preparing, at(5)).is_empty());
    assert_eq!(dictation.deadline(), Some(at(30)));
}

#[test]
fn the_microphone_level_is_shown_during_the_listening_only() {
    let (mut dictation, session) = started(at(0));
    assert!(
        event(
            &mut dictation,
            session,
            EngineEvent::Level(MicLevel::new(0.4)),
            at(1)
        )
        .is_empty()
    );
    event(&mut dictation, session, EngineEvent::Listening, at(1));

    let step = event(
        &mut dictation,
        session,
        EngineEvent::Level(MicLevel::new(0.4)),
        at(2),
    );

    assert_eq!(step, vec![Effect::Level(MicLevel::new(0.4))]);
    let DictationState::Listening { level, .. } = dictation.state() else {
        panic!("la dictée est en écoute");
    };
    assert_eq!(*level, MicLevel::new(0.4));
}

#[test]
fn texts_and_microphone_before_the_listening_are_ignored() {
    let (mut dictation, session) = preparing(at(0));
    for ignored in [
        EngineEvent::Fixed("Vieux.".to_owned()),
        EngineEvent::Provisional("vieux".to_owned()),
        EngineEvent::MicrophoneOpened(MicrophoneId("micro-usb-1".to_owned())),
    ] {
        assert!(event(&mut dictation, session, ignored, at(1)).is_empty());
    }
    event(&mut dictation, session, EngineEvent::Listening, at(2));
    assert!(
        event(
            &mut dictation,
            session,
            EngineEvent::MicrophoneOpened(MicrophoneId("micro-usb-1".to_owned())),
            at(3)
        )
        .is_empty()
    );

    let step = dictation.request(Request::Toggle, at(4), &french());

    assert!(
        !step
            .iter()
            .any(|effect| matches!(effect, Effect::Write(..)))
    );
}

// @rule dictee.tout-arret-ecrit
#[test]
fn an_engine_failure_during_the_listening_writes_the_text_then_shows_the_notice_for_three_seconds()
{
    let (mut dictation, session) = listening_with_bonjour(at(0));

    let step = event(&mut dictation, session, EngineEvent::Failed, at(5));

    assert_eq!(
        step,
        vec![
            Effect::StopEngine(session),
            Effect::Show(PanelView::Hidden),
            Effect::Beep(Beep::End),
            Effect::Write(session, to_write("Bonjour. ")),
            Effect::Ended(EndCause::EngineStopped),
        ]
    );
    assert_eq!(
        dictation.state(),
        &DictationState::Writing {
            language: french(),
            session,
            after: Some(Notice::DictationStopped),
            since: at(5),
        }
    );

    let written = dictation.written(session, WriteOutcome::Written, at(6));

    assert_eq!(
        written,
        vec![
            Effect::Show(PanelView::Notice(Notice::DictationStopped)),
            Effect::Icon(IconState::Idle),
        ]
    );
    assert_eq!(dictation.deadline(), Some(at(9)));
    assert!(dictation.tick(at_ms(8_900)).is_empty());
    assert_eq!(dictation.tick(at(9)), vec![Effect::Show(PanelView::Hidden)]);
    assert_eq!(dictation.deadline(), None);
    assert!(dictation.tick(at(20)).is_empty());
}

#[test]
fn every_engine_stop_during_the_listening_is_an_engine_stop() {
    for signal in [
        EngineSignal::Event(EngineEvent::Failed),
        EngineSignal::Event(EngineEvent::Ended),
        EngineSignal::Event(EngineEvent::PreparationFailed),
        EngineSignal::Event(EngineEvent::NoMicrophone),
        EngineSignal::Closed,
    ] {
        let (mut dictation, session) = listening(at(0));

        let step = dictation.engine(session, signal.clone(), at(5));

        assert_eq!(
            step,
            stop_without_text(
                session,
                Notice::DictationStopped,
                true,
                EndCause::EngineStopped
            ),
            "{signal:?}"
        );
        assert_eq!(dictation.state(), &DictationState::Idle);
        assert_eq!(dictation.deadline(), Some(at(8)));
    }
}

#[test]
fn an_engine_stop_before_the_listening_shows_that_the_dictation_stopped() {
    for signal in [
        EngineSignal::Event(EngineEvent::Failed),
        EngineSignal::Event(EngineEvent::Ended),
        EngineSignal::Closed,
    ] {
        for (mut dictation, session) in [started(at(0)), preparing(at(0))] {
            let step = dictation.engine(session, signal.clone(), at(1));

            assert_eq!(
                step,
                stop_without_text(
                    session,
                    Notice::DictationStopped,
                    true,
                    EndCause::EngineStopped
                ),
                "{signal:?}"
            );
            assert_eq!(dictation.state(), &DictationState::Idle);
        }
    }
}

#[test]
fn no_microphone_before_the_listening_shows_its_notice_with_the_end_beep() {
    for (mut dictation, session) in [started(at(0)), preparing(at(0))] {
        let step = event(&mut dictation, session, EngineEvent::NoMicrophone, at(1));

        assert_eq!(
            step,
            stop_without_text(session, Notice::NoMicrophone, true, EndCause::NoMicrophone)
        );
        assert_eq!(dictation.state(), &DictationState::Idle);
    }
}

#[test]
fn a_preparation_failure_before_the_listening_shows_its_notice_without_beep() {
    for (mut dictation, session) in [started(at(0)), preparing(at(0))] {
        let step = event(
            &mut dictation,
            session,
            EngineEvent::PreparationFailed,
            at(1),
        );

        assert_eq!(
            step,
            stop_without_text(
                session,
                Notice::PreparationFailed,
                false,
                EndCause::PreparationFailed
            )
        );
        assert_eq!(dictation.state(), &DictationState::Idle);
    }
}

#[test]
fn a_silent_engine_is_stopped_ten_seconds_after_the_start() {
    let (mut dictation, session) = started(at(0));
    assert_eq!(dictation.deadline(), Some(at(10)));
    assert!(dictation.tick(at_ms(9_900)).is_empty());
    assert!(matches!(dictation.state(), DictationState::Starting { .. }));

    let step = dictation.tick(at(10));

    assert_eq!(
        step,
        stop_without_text(
            session,
            Notice::DictationStopped,
            true,
            EndCause::EngineStopped
        )
    );
    assert!(event(&mut dictation, session, EngineEvent::Listening, at(11)).is_empty());
    assert_eq!(dictation.state(), &DictationState::Idle);
}

#[test]
fn an_announced_preparation_has_no_time_limit() {
    let (mut dictation, session) = started(at(0));
    event(&mut dictation, session, EngineEvent::Preparing, at(1));

    // Le silence de l'écoute (30 s après 0) ne compte plus ; le délai de l'écriture (30 s après 1) n'est pas atteint.
    assert!(dictation.tick(at(30)).is_empty());
    assert_eq!(
        dictation.state(),
        &DictationState::Preparing {
            session,
            language: french()
        }
    );
}

#[test]
fn an_engine_that_cannot_be_launched_is_an_engine_stop() {
    let (mut dictation, session) = started(at(0));

    let step = dictation.launch_failed(session, at(0));

    assert_eq!(
        step,
        stop_without_text(
            session,
            Notice::DictationStopped,
            true,
            EndCause::EngineStopped
        )
    );
    assert_eq!(dictation.state(), &DictationState::Idle);
}

#[test]
fn a_launch_failure_of_another_dictation_is_ignored() {
    let (mut dictation, session) = listening(at(0));
    let before = dictation.state().clone();

    assert!(
        dictation
            .launch_failed(SessionId(session.0 + 1), at(1))
            .is_empty()
    );
    assert!(dictation.launch_failed(session, at(1)).is_empty());
    assert_eq!(dictation.state(), &before);
}

#[test]
fn a_new_dictation_hides_the_notice() {
    let (mut dictation, session) = listening(at(0));
    event(&mut dictation, session, EngineEvent::Failed, at(1));

    let step = dictation.request(Request::Toggle, at(2), &french());

    assert_eq!(
        step,
        vec![
            Effect::Show(PanelView::Starting),
            Effect::Icon(IconState::Dictating),
            Effect::StartEngine(SessionId(session.0 + 1), french()),
        ]
    );
    assert_eq!(dictation.deadline(), Some(at(12)));
}

#[test]
fn events_of_an_older_dictation_are_ignored() {
    let (mut dictation, first) = listening_with_bonjour(at(0));
    toggle_then_end(&mut dictation, first, at(1));
    dictation.written(first, WriteOutcome::Written, at(2));
    dictation.request(Request::Toggle, at(3), &french());
    let second = SessionId(first.0 + 1);
    event(&mut dictation, second, EngineEvent::Listening, at(3));
    let before = dictation.state().clone();

    assert!(
        event(
            &mut dictation,
            first,
            EngineEvent::Fixed("Vieux.".to_owned()),
            at(4)
        )
        .is_empty()
    );
    assert!(event(&mut dictation, first, EngineEvent::Ended, at(4)).is_empty());
    assert!(
        dictation
            .engine(first, EngineSignal::Closed, at(4))
            .is_empty()
    );
    assert_eq!(dictation.state(), &before);

    let step = dictation.request(Request::Toggle, at(5), &french());
    assert!(
        !step
            .iter()
            .any(|effect| matches!(effect, Effect::Write(..)))
    );
}

#[test]
fn late_events_during_the_writing_are_ignored() {
    let (mut dictation, session) = listening_with_bonjour(at(0));
    toggle_then_end(&mut dictation, session, at(1));

    assert!(
        event(
            &mut dictation,
            session,
            EngineEvent::Fixed("Merci.".to_owned()),
            at(2)
        )
        .is_empty()
    );
    assert!(event(&mut dictation, session, EngineEvent::Ended, at(2)).is_empty());
    // Le silence de l'écoute (30 s après 0) ne compte plus ; le délai de l'écriture (30 s après 1) n'est pas atteint.
    assert!(dictation.tick(at(30)).is_empty());
    assert_eq!(
        dictation.state(),
        &DictationState::Writing {
            language: french(),
            session,
            after: None,
            since: at(1),
        }
    );
}

#[test]
fn engine_signals_without_a_dictation_are_ignored() {
    let mut dictation = Dictation::new();

    assert!(event(&mut dictation, SessionId(1), EngineEvent::Listening, at(1)).is_empty());
    assert!(dictation.launch_failed(SessionId(1), at(1)).is_empty());
    assert_eq!(dictation.state(), &DictationState::Idle);
    assert!(!is_listening(&dictation));
}
