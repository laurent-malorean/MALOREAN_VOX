//! « Quitter » et « Réglages… » dans le menu de l'icône : ce que la dictée décide selon son état (exigence
//! `menu.proposer`, exception « Quitter » de la règle `dictee.tout-arret-ecrit`). Appui des critères
//! `menu.proposer.*` du niveau 2, prouvés par le cas d'usage.

use crate::support::{
    at, event, french, listening_with_bonjour, preparing, started, to_write, toggle_then_end,
};
use domain::dictation::{
    Dictation, DictationState, Effect, EngineEvent, Notice, PanelView, Request, SessionId,
};
use domain::writing::{WRITE_TIMEOUT, WriteOutcome};

/// Une dictée en écriture de « Bonjour. » depuis `now`, arrêtée par le raccourci de dictée.
fn writing(now: domain::time::Moment) -> (Dictation, SessionId) {
    let (mut dictation, session) = listening_with_bonjour(now);
    let step = toggle_then_end(&mut dictation, session, now);
    assert!(step.contains(&Effect::Write(session, to_write("Bonjour. "))));
    (dictation, session)
}

#[test]
fn quit_at_rest_leads_to_quitting_without_any_effect() {
    let mut dictation = Dictation::new();

    let step = dictation.request(Request::Quit, at(0), &french());

    assert_eq!(step, vec![]);
    assert_eq!(dictation.state(), &DictationState::Quitting);
    assert_eq!(dictation.deadline(), None);
}

#[test]
fn quit_at_rest_hides_the_notice_shown_and_forgets_its_deadline() {
    let (mut dictation, session) = started(at(0));
    let step = dictation.launch_failed(session, at(1));
    assert!(step.contains(&Effect::Show(PanelView::Notice(Notice::DictationStopped))));

    let step = dictation.request(Request::Quit, at(2), &french());

    assert_eq!(step, vec![Effect::Show(PanelView::Hidden)]);
    assert_eq!(dictation.state(), &DictationState::Quitting);
    assert_eq!(dictation.deadline(), None);
    assert_eq!(dictation.tick(at(10)), vec![]);
}

#[test]
fn quit_while_starting_stops_the_engine_and_hides_the_panel_only() {
    let (mut dictation, session) = started(at(0));

    let step = dictation.request(Request::Quit, at(1), &french());

    assert_eq!(
        step,
        vec![Effect::StopEngine(session), Effect::Show(PanelView::Hidden)]
    );
    assert_eq!(dictation.state(), &DictationState::Quitting);
    assert_eq!(dictation.deadline(), None);
}

#[test]
fn quit_while_preparing_stops_the_engine_and_hides_the_panel_only() {
    let (mut dictation, session) = preparing(at(0));

    let step = dictation.request(Request::Quit, at(1), &french());

    assert_eq!(
        step,
        vec![Effect::StopEngine(session), Effect::Show(PanelView::Hidden)]
    );
    assert_eq!(dictation.state(), &DictationState::Quitting);
}

// @rule dictee.tout-arret-ecrit
#[test]
fn quit_while_listening_writes_nothing_and_plays_no_beep() {
    let (mut dictation, session) = listening_with_bonjour(at(0));

    let step = dictation.request(Request::Quit, at(1), &french());

    assert_eq!(
        step,
        vec![Effect::StopEngine(session), Effect::Show(PanelView::Hidden)]
    );
    assert_eq!(dictation.state(), &DictationState::Quitting);
    assert_eq!(dictation.deadline(), None);
}

#[test]
fn after_quit_while_listening_the_engine_signals_are_ignored() {
    let (mut dictation, session) = listening_with_bonjour(at(0));
    dictation.request(Request::Quit, at(1), &french());

    let fixed = event(
        &mut dictation,
        session,
        EngineEvent::Fixed("à tous".to_owned()),
        at(1),
    );
    let ended = event(&mut dictation, session, EngineEvent::Ended, at(1));

    assert_eq!(fixed, vec![]);
    assert_eq!(ended, vec![]);
    assert_eq!(dictation.state(), &DictationState::Quitting);
}

#[test]
fn quit_while_writing_waits_for_the_end_of_the_writing() {
    let (mut dictation, session) = writing(at(0));

    let step = dictation.request(Request::Quit, at(1), &french());

    assert_eq!(step, vec![]);
    assert_eq!(
        dictation.state(),
        &DictationState::WritingBeforeQuit {
            session,
            since: at(0)
        }
    );
    assert_eq!(dictation.deadline(), Some(at(0).after(WRITE_TIMEOUT)));
    assert_eq!(dictation.engines_finished(), vec![]);
}

#[test]
fn the_end_of_the_writing_before_quit_leads_to_quitting_without_notice_nor_icon() {
    let (mut dictation, session) = writing(at(0));
    dictation.request(Request::Quit, at(1), &french());

    let other = dictation.written(SessionId(session.0 + 1), WriteOutcome::Written, at(2));
    assert_eq!(other, vec![]);
    assert_eq!(
        dictation.state(),
        &DictationState::WritingBeforeQuit {
            session,
            since: at(0)
        },
        "la réponse d'une autre écriture est ignorée"
    );
    let step = dictation.written(session, WriteOutcome::Failed, at(3));

    assert_eq!(step, vec![]);
    assert_eq!(dictation.state(), &DictationState::Quitting);
}

#[test]
fn a_writing_before_quit_without_answer_leads_to_quitting_at_its_deadline() {
    let (mut dictation, session) = writing(at(0));
    dictation.request(Request::Quit, at(1), &french());

    let before = dictation.tick(at(29));
    assert_eq!(
        dictation.state(),
        &DictationState::WritingBeforeQuit {
            session,
            since: at(0)
        }
    );
    let step = dictation.tick(at(0).after(WRITE_TIMEOUT));

    assert_eq!(before, vec![]);
    assert_eq!(
        step,
        vec![Effect::StopExpiredWrite],
        "ordre d'arrêt, sans message"
    );
    assert_eq!(dictation.state(), &DictationState::Quitting);
    assert_eq!(
        dictation.written(session, WriteOutcome::Written, at(31)),
        vec![]
    );
}

#[test]
fn engine_signals_during_the_writing_before_quit_are_ignored() {
    let (mut dictation, session) = writing(at(0));
    dictation.request(Request::Quit, at(1), &french());

    let step = event(&mut dictation, session, EngineEvent::Ended, at(2));

    assert_eq!(step, vec![]);
    assert!(matches!(
        dictation.state(),
        DictationState::WritingBeforeQuit { .. }
    ));
}

#[test]
fn every_request_after_quit_is_ignored() {
    for state in [quitting_from_writing(), quitting_from_rest(), quit()] {
        let mut dictation = state;
        let before = dictation.state().clone();
        for request in [
            Request::Toggle,
            Request::Start,
            Request::Stop,
            Request::OpenSettings,
            Request::OpenWelcome,
            Request::Quit,
        ] {
            assert!(
                !dictation.starts(request),
                "{request:?} démarre après « Quitter »"
            );
            assert_eq!(
                dictation.request(request, at(5), &french()),
                vec![],
                "{request:?}"
            );
            assert_eq!(dictation.state(), &before, "{request:?}");
        }
    }
}

fn quitting_from_writing() -> Dictation {
    let (mut dictation, _) = writing(at(0));
    dictation.request(Request::Quit, at(1), &french());
    dictation
}

fn quitting_from_rest() -> Dictation {
    let mut dictation = Dictation::new();
    dictation.request(Request::Quit, at(0), &french());
    dictation
}

fn quit() -> Dictation {
    let mut dictation = quitting_from_rest();
    dictation.engines_finished();
    dictation
}

#[test]
fn engines_finished_while_quitting_asks_once_for_the_end_of_the_application() {
    let mut dictation = quitting_from_rest();

    let first = dictation.engines_finished();
    let second = dictation.engines_finished();

    assert_eq!(first, vec![Effect::QuitApplication]);
    assert_eq!(dictation.state(), &DictationState::Quit);
    assert_eq!(second, vec![]);
    assert_eq!(dictation.state(), &DictationState::Quit);
    assert_eq!(dictation.deadline(), None);
}

#[test]
fn engines_finished_in_any_other_state_does_nothing() {
    let (starting, _) = started(at(0));
    let (preparing, _) = preparing(at(0));
    let (listening, _) = listening_with_bonjour(at(0));
    let (writing, _) = writing(at(0));
    for mut dictation in [
        Dictation::new(),
        starting,
        preparing,
        listening,
        writing,
        quitting_from_writing(),
    ] {
        let before = dictation.state().clone();

        assert_eq!(dictation.engines_finished(), vec![]);
        assert_eq!(dictation.state(), &before);
    }
}

#[test]
fn the_icon_is_never_changed_by_quit() {
    let (mut dictation, session) = writing(at(0));
    let mut steps = vec![dictation.request(Request::Quit, at(1), &french())];
    steps.push(dictation.written(session, WriteOutcome::Written, at(2)));
    steps.push(dictation.engines_finished());
    steps.push(dictation.tick(at(60)));

    assert_eq!(
        steps.concat(),
        vec![Effect::QuitApplication],
        "aucun bip, message, lancement, écriture ni icône"
    );
}

#[test]
fn open_settings_at_rest_asks_for_the_settings_and_changes_nothing_else() {
    let mut dictation = Dictation::new();

    assert!(!dictation.starts(Request::OpenSettings));
    let step = dictation.request(Request::OpenSettings, at(0), &french());

    assert_eq!(step, vec![Effect::OpenSettings]);
    assert_eq!(dictation.state(), &DictationState::Idle);
}

#[test]
fn open_settings_during_a_dictation_or_the_writing_leaves_the_dictation_unchanged() {
    let (starting, _) = started(at(0));
    let (preparing, _) = preparing(at(0));
    let (listening, _) = listening_with_bonjour(at(0));
    let (writing, _) = writing(at(0));
    for mut dictation in [starting, preparing, listening, writing] {
        let before = dictation.state().clone();

        assert!(!dictation.starts(Request::OpenSettings));
        let step = dictation.request(Request::OpenSettings, at(1), &french());

        assert_eq!(step, vec![Effect::OpenSettings]);
        assert_eq!(dictation.state(), &before);
    }
}
