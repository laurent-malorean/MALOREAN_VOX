//! Démarrer et arrêter une dictée (règles `raccourci.bascule`, `dictee.une-seule-a-la-fois`,
//! `dictee.tout-arret-ecrit`, `dictee.pas-d-annulation`).

use crate::support::{
    at, event, french, listening, listening_with_bonjour, preparing, started, to_write,
    toggle_then_end,
};
use domain::dictation::{
    Beep, Dictation, DictationState, Effect, EndCause, EngineEvent, IconState, PanelView, Request,
    SessionId,
};
use domain::writing::WriteOutcome;

/// Les effets d'un arrêt demandé sans rien à écrire.
fn requested_stop_without_text(session: SessionId) -> Vec<Effect> {
    vec![
        Effect::StopEngine(session),
        Effect::Show(PanelView::Hidden),
        Effect::Icon(IconState::Idle),
        Effect::Beep(Beep::End),
        Effect::Ended(EndCause::Requested),
    ]
}

// @rule raccourci.bascule
#[test]
fn the_dictation_shortcut_starts_a_dictation_when_there_is_none() {
    let mut dictation = Dictation::new();

    let step = dictation.request(Request::Toggle, at(0), &french());

    let session = SessionId(1);
    assert_eq!(
        step,
        vec![
            Effect::Show(PanelView::Starting),
            Effect::Icon(IconState::Dictating),
            Effect::StartEngine(session, french()),
        ]
    );
    assert_eq!(
        dictation.state(),
        &DictationState::Starting {
            language: french(),
            session,
            since: at(0)
        }
    );
}

#[test]
fn start_from_the_menu_starts_a_dictation_when_there_is_none() {
    let mut dictation = Dictation::new();

    let step = dictation.request(Request::Start, at(0), &french());

    assert_eq!(
        step,
        vec![
            Effect::Show(PanelView::Starting),
            Effect::Icon(IconState::Dictating),
            Effect::StartEngine(SessionId(1), french()),
        ]
    );
}

#[test]
fn stop_from_the_menu_without_a_dictation_does_nothing() {
    let mut dictation = Dictation::new();

    assert!(
        dictation
            .request(Request::Stop, at(0), &french())
            .is_empty()
    );
    assert_eq!(dictation.state(), &DictationState::Idle);
    assert_eq!(dictation.deadline(), None);
}

// @spec dictee.demarrer.une-seule
// @rule dictee.une-seule-a-la-fois
#[test]
fn a_second_start_request_by_the_shortcut_stops_the_dictation_instead_of_starting_another() {
    let (mut dictation, session) = listening(at(0));

    let step = dictation.request(Request::Toggle, at(5), &french());

    assert!(
        !step
            .iter()
            .any(|effect| matches!(effect, Effect::StartEngine(..)))
    );
    assert_eq!(
        step,
        vec![
            Effect::StopEngine(session),
            Effect::Show(PanelView::Hidden),
            Effect::Beep(Beep::End),
            Effect::Ended(EndCause::Requested),
        ]
    );
    assert!(matches!(
        dictation.state(),
        DictationState::Finishing { .. }
    ));
    let ended = event(&mut dictation, session, EngineEvent::Ended, at(6));
    assert_eq!(ended, vec![Effect::Icon(IconState::Idle)]);
    assert_eq!(dictation.state(), &DictationState::Idle);
}

// @rule dictee.une-seule-a-la-fois
#[test]
fn start_from_the_menu_during_a_dictation_is_ignored() {
    for (mut dictation, _) in [started(at(0)), preparing(at(0)), listening(at(0))] {
        let before = dictation.state().clone();

        assert!(
            dictation
                .request(Request::Start, at(1), &french())
                .is_empty()
        );
        assert_eq!(dictation.state(), &before);
    }
}

#[test]
fn each_new_dictation_has_a_new_session_number() {
    let (mut dictation, first) = listening(at(0));
    toggle_then_end(&mut dictation, first, at(1));

    let step = dictation.request(Request::Toggle, at(2), &french());

    let second = SessionId(first.0 + 1);
    assert!(step.contains(&Effect::StartEngine(second, french())));
    assert_eq!(
        dictation.state(),
        &DictationState::Starting {
            language: french(),
            session: second,
            since: at(2)
        }
    );
}

// @rule dictee.tout-arret-ecrit
#[test]
fn stopping_by_the_shortcut_writes_the_recognized_text() {
    let (mut dictation, session) = listening_with_bonjour(at(0));

    let step = toggle_then_end(&mut dictation, session, at(5));

    assert_eq!(
        step,
        vec![
            Effect::StopEngine(session),
            Effect::Show(PanelView::Hidden),
            Effect::Beep(Beep::End),
            Effect::Ended(EndCause::Requested),
            Effect::Write(session, to_write("Bonjour. ")),
        ]
    );
    assert_eq!(
        dictation.state(),
        &DictationState::Writing {
            language: french(),
            session,
            after: None,
            since: at(5),
        }
    );
    // Seule échéance pendant l'écriture : son délai de 30 s (dictee.ecrire.frappe-sans-reponse).
    assert_eq!(dictation.deadline(), Some(at(35)));
}

// @rule dictee.tout-arret-ecrit
#[test]
fn stopping_from_the_menu_writes_the_recognized_text_with_the_provisional_text() {
    let (mut dictation, session) = listening_with_bonjour(at(0));
    event(
        &mut dictation,
        session,
        EngineEvent::Provisional("à tous".to_owned()),
        at(1),
    );

    let step = dictation.request(Request::Stop, at(5), &french());
    let ended = event(&mut dictation, session, EngineEvent::Ended, at(5));

    assert!(
        !step
            .iter()
            .any(|effect| matches!(effect, Effect::Write(..)))
    );
    assert_eq!(
        ended,
        vec![Effect::Write(session, to_write("Bonjour. à tous "))]
    );
}

#[test]
fn the_icon_returns_to_idle_once_the_text_is_written() {
    let (mut dictation, session) = listening_with_bonjour(at(0));
    toggle_then_end(&mut dictation, session, at(5));

    let step = dictation.written(session, WriteOutcome::Written, at(6));

    assert_eq!(step, vec![Effect::Icon(IconState::Idle)]);
    assert_eq!(dictation.state(), &DictationState::Idle);
    assert_eq!(dictation.deadline(), None);
}

#[test]
fn the_end_of_another_writing_is_ignored() {
    let (mut dictation, session) = listening_with_bonjour(at(0));
    toggle_then_end(&mut dictation, session, at(5));
    let before = dictation.state().clone();

    assert!(
        dictation
            .written(SessionId(session.0 + 1), WriteOutcome::Written, at(6))
            .is_empty()
    );
    assert_eq!(dictation.state(), &before);
}

#[test]
fn the_end_of_a_writing_outside_the_writing_is_ignored() {
    let (mut dictation, session) = listening_with_bonjour(at(0));
    let before = dictation.state().clone();

    assert!(
        dictation
            .written(session, WriteOutcome::Written, at(6))
            .is_empty()
    );
    assert_eq!(dictation.state(), &before);
}

// @rule dictee.pas-d-annulation
#[test]
fn every_request_during_the_writing_is_ignored() {
    let (mut dictation, session) = listening_with_bonjour(at(0));
    toggle_then_end(&mut dictation, session, at(5));

    for request in [Request::Toggle, Request::Start, Request::Stop] {
        assert!(dictation.request(request, at(6), &french()).is_empty());
        assert_eq!(
            dictation.state(),
            &DictationState::Writing {
                language: french(),
                session,
                after: None,
                since: at(5),
            }
        );
    }
}

// @spec dictee.arreter.pendant-la-preparation
#[test]
fn stopping_during_the_language_preparation_writes_nothing_and_ends_the_dictation() {
    let (mut dictation, session) = preparing(at(0));

    let step = dictation.request(Request::Toggle, at(5), &french());

    assert_eq!(step, requested_stop_without_text(session));
    assert_eq!(dictation.state(), &DictationState::Idle);
}

#[test]
fn stopping_while_starting_writes_nothing_and_ends_the_dictation() {
    let (mut dictation, session) = started(at(0));

    let step = dictation.request(Request::Toggle, at_300_ms(), &french());

    assert_eq!(step, requested_stop_without_text(session));
    assert_eq!(dictation.state(), &DictationState::Idle);
}

fn at_300_ms() -> domain::time::Moment {
    crate::support::at_ms(300)
}

#[test]
fn stopping_with_spaces_only_writes_nothing() {
    let (mut dictation, session) = listening(at(0));
    event(
        &mut dictation,
        session,
        EngineEvent::Fixed("  ".to_owned()),
        at(1),
    );

    let step = toggle_then_end(&mut dictation, session, at(5));

    assert_eq!(
        step,
        vec![
            Effect::StopEngine(session),
            Effect::Show(PanelView::Hidden),
            Effect::Beep(Beep::End),
            Effect::Ended(EndCause::Requested),
            Effect::Icon(IconState::Idle),
        ]
    );
}

#[test]
fn only_a_toggle_or_a_start_at_rest_starts_a_dictation() {
    let idle = Dictation::new();
    assert!(idle.starts(Request::Toggle));
    assert!(idle.starts(Request::Start));
    assert!(!idle.starts(Request::Stop));

    let (dictation, _) = listening(at(0));
    assert!(!dictation.starts(Request::Toggle));
    assert!(!dictation.starts(Request::Start));
}
