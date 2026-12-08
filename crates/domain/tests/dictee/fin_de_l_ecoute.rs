//! Fin de l'écoute (règle `dictee.arret-attend-la-transcription`) : après un arrêt demandé (raccourci, menu, silence),
//! le texte reconnu s'écrit quand le moteur de dictée a fini de transcrire, au plus 2 s après l'ordre d'arrêt.

use crate::support::{
    at, at_ms, english, event, french, listening, listening_with_bonjour, preparing, started,
    to_write,
};
use domain::dictation::{
    Beep, Dictation, DictationState, Effect, EndCause, EngineEvent, EngineSignal,
    FINISHING_TIMEOUT, IconState, MicLevel, Notice, PanelView, Request, SessionId,
};
use domain::writing::WriteOutcome;

/// Une dictée en écoute depuis 0 dont le texte fixé est « Bonjour. », arrêtée par le raccourci à `stopped` secondes.
fn stopped_at(stopped: u64) -> (Dictation, SessionId) {
    let (mut dictation, session) = listening_with_bonjour(at(0));
    dictation.request(Request::Toggle, at(stopped), &french());
    (dictation, session)
}

/// Les effets d'un arrêt demandé en écoute : ordre d'arrêt, panneau caché, bip de fin ; ni écriture ni retour au repos.
fn stop_order(session: SessionId, cause: EndCause) -> Vec<Effect> {
    vec![
        Effect::StopEngine(session),
        Effect::Show(PanelView::Hidden),
        Effect::Beep(Beep::End),
        Effect::Ended(cause),
    ]
}

// @spec dictee.finir-la-transcription.attend-la-fin
// @spec dictee.arreter.raccourci
// @rule dictee.arret-attend-la-transcription
#[test]
fn the_stop_order_goes_out_at_once_and_the_text_is_written_at_the_end_event() {
    let (mut dictation, session) = listening_with_bonjour(at(0));

    let stop = dictation.request(Request::Toggle, at(5), &french());

    assert_eq!(stop, stop_order(session, EndCause::Requested));
    assert_eq!(
        dictation.state(),
        &DictationState::Finishing {
            session,
            text: {
                let mut text = domain::dictation::RecognizedText::default();
                text.add_fixed("Bonjour.".to_owned());
                text
            },
            stopped_at: at(5),
            cause: EndCause::Requested,
            quit_after: false,
            language: french(),
        }
    );
    let fixed = event(
        &mut dictation,
        session,
        EngineEvent::Fixed("À tous.".to_owned()),
        at(6),
    );
    assert_eq!(fixed, vec![], "rien n'est écrit avant « fin »");
    let ended = event(&mut dictation, session, EngineEvent::Ended, at(7));

    assert_eq!(
        ended,
        vec![Effect::Write(session, to_write("Bonjour. À tous. "))],
        "l'écriture seule : ni bip, ni panneau"
    );
    assert_eq!(
        dictation.state(),
        &DictationState::Writing {
            session,
            after: None,
            since: at(7),
            language: french(),
        }
    );
    assert_eq!(
        dictation.written(session, WriteOutcome::Written, at(8)),
        vec![Effect::Icon(IconState::Idle)]
    );
}

// @spec dictee.arreter.menu
#[test]
fn stopping_from_the_menu_also_waits_for_the_end_event() {
    let (mut dictation, session) = listening_with_bonjour(at(0));

    let stop = dictation.request(Request::Stop, at(5), &french());
    let ended = event(&mut dictation, session, EngineEvent::Ended, at(5));

    assert_eq!(stop, stop_order(session, EndCause::Requested));
    assert_eq!(ended, vec![Effect::Write(session, to_write("Bonjour. "))]);
}

// @spec dictee.finir-la-transcription.provisoire-puis-programme-termine
#[test]
fn a_provisional_text_then_the_closed_output_is_written_without_message() {
    let (mut dictation, session) = stopped_at(5);
    event(
        &mut dictation,
        session,
        EngineEvent::Provisional("à tous".to_owned()),
        at(6),
    );

    let closed = dictation.engine(session, EngineSignal::Closed, at(7));

    assert_eq!(
        closed,
        vec![Effect::Write(session, to_write("Bonjour. à tous "))]
    );
    assert!(!closed.iter().any(|e| matches!(e, Effect::Show(_))));
}

// @spec dictee.finir-la-transcription.delai
#[test]
fn nothing_arrives_the_text_known_at_two_seconds_is_written() {
    let (mut dictation, session) = stopped_at(10);
    event(
        &mut dictation,
        session,
        EngineEvent::Provisional("à tous".to_owned()),
        at(11),
    );
    assert_eq!(dictation.deadline(), Some(at(10).after(FINISHING_TIMEOUT)));
    assert_eq!(dictation.deadline(), Some(at(12)));

    let before = dictation.tick(at_ms(11_999));
    let due = dictation.tick(at(12));

    assert_eq!(before, vec![]);
    assert_eq!(
        due,
        vec![Effect::Write(session, to_write("Bonjour. à tous "))]
    );
    assert!(matches!(dictation.state(), DictationState::Writing { .. }));
}

// @spec dictee.finir-la-transcription.delai-limite
#[test]
fn a_text_arrived_just_before_the_delay_counts() {
    let (mut dictation, session) = stopped_at(10);

    let late = event(
        &mut dictation,
        session,
        EngineEvent::Provisional("à tous".to_owned()),
        at_ms(11_900),
    );
    let before = dictation.tick(at_ms(11_900));
    let due = dictation.tick(at(12));

    assert_eq!(late, vec![]);
    assert_eq!(before, vec![]);
    assert_eq!(
        due,
        vec![Effect::Write(session, to_write("Bonjour. à tous "))]
    );
}

// @spec dictee.finir-la-transcription.silence
// @spec dictee.arreter-au-silence.trente-secondes
#[test]
fn the_silence_stop_waits_for_the_end_event_too() {
    let (mut dictation, session) = listening(at(0));
    event(
        &mut dictation,
        session,
        EngineEvent::Fixed("Bonjour.".to_owned()),
        at(0),
    );

    let silence = dictation.tick(at(30));
    let early = dictation.tick(at_ms(30_500));
    let ended = event(&mut dictation, session, EngineEvent::Ended, at(31));

    assert_eq!(silence, stop_order(session, EndCause::Silence));
    assert_eq!(early, vec![], "rien n'est écrit avant « fin »");
    assert_eq!(ended, vec![Effect::Write(session, to_write("Bonjour. "))]);
}

// @spec dictee.finir-la-transcription.vide
#[test]
fn without_any_text_the_end_event_returns_to_rest_without_message() {
    let (mut dictation, session) = listening(at(0));
    dictation.request(Request::Toggle, at(5), &french());

    let ended = event(&mut dictation, session, EngineEvent::Ended, at(6));

    assert_eq!(ended, vec![Effect::Icon(IconState::Idle)]);
    assert_eq!(dictation.state(), &DictationState::Idle);
    assert_eq!(dictation.deadline(), None);
}

// @spec dictee.finir-la-transcription.vide
#[test]
fn a_text_of_spaces_only_is_not_written_either() {
    let (mut dictation, session) = listening(at(0));
    dictation.request(Request::Toggle, at(5), &french());
    event(
        &mut dictation,
        session,
        EngineEvent::Fixed("  ".to_owned()),
        at(5),
    );

    let ended = event(&mut dictation, session, EngineEvent::Ended, at(6));

    assert_eq!(ended, vec![Effect::Icon(IconState::Idle)]);
}

// @spec dictee.finir-la-transcription.demandes-pendant-la-fin
// @spec dictee.finir-la-transcription.raccourci-et-menu-ignores
#[test]
fn during_the_end_of_the_listening_a_quit_is_deferred_and_the_other_requests_are_ignored() {
    let (mut dictation, session) = stopped_at(5);

    let ignored: Vec<_> = [Request::Toggle, Request::Stop, Request::Start]
        .into_iter()
        .map(|request| dictation.request(request, at(6), &french()))
        .collect();
    let quit = dictation.request(Request::Quit, at(6), &french());
    let after_quit: Vec<_> = [
        Request::Toggle,
        Request::Stop,
        Request::Start,
        Request::Quit,
    ]
    .into_iter()
    .map(|request| dictation.request(request, at(6), &french()))
    .collect();
    let ended = event(&mut dictation, session, EngineEvent::Ended, at(7));

    assert_eq!(ignored, vec![vec![], vec![], vec![]]);
    assert_eq!(quit, vec![], "pas de bip, pas de message, pas d'arrêt");
    assert_eq!(after_quit, vec![vec![], vec![], vec![], vec![]]);
    assert_eq!(ended, vec![Effect::Write(session, to_write("Bonjour. "))]);
    assert_eq!(
        dictation.state(),
        &DictationState::WritingBeforeQuit {
            session,
            since: at(7)
        }
    );
    assert_eq!(dictation.engines_finished(), vec![]);
    assert_eq!(
        dictation.written(session, WriteOutcome::Written, at(8)),
        vec![]
    );
    assert_eq!(dictation.engines_finished(), vec![Effect::QuitApplication]);
    assert_eq!(dictation.engines_finished(), vec![]);
}

// @spec dictee.finir-la-transcription.reglages-honores
#[test]
fn the_settings_are_opened_during_the_end_of_the_listening_without_changing_it() {
    let (mut dictation, session) = stopped_at(5);
    let before = dictation.state().clone();

    let open = dictation.request(Request::OpenSettings, at(6), &french());
    let welcome = dictation.request(Request::OpenWelcome, at(6), &french());

    assert_eq!(open, vec![Effect::OpenSettings]);
    assert_eq!(welcome, vec![Effect::OpenWelcome]);
    assert_eq!(dictation.state(), &before);
    assert_eq!(dictation.deadline(), Some(at(7)));
    let ended = event(&mut dictation, session, EngineEvent::Ended, at(6));
    assert_eq!(ended, vec![Effect::Write(session, to_write("Bonjour. "))]);
}

// @spec dictee.finir-la-transcription.quitter-moteur-muet
#[test]
fn a_quit_during_a_mute_engine_waits_for_the_delay_then_writes_then_quits_once() {
    let (mut dictation, session) = stopped_at(10);

    let quit = dictation.request(Request::Quit, at_ms(10_500), &french());
    let early = dictation.tick(at_ms(11_999));
    let due = dictation.tick(at(12));
    let written = dictation.written(session, WriteOutcome::Written, at_ms(12_100));
    let finished = dictation.engines_finished();
    let again = dictation.engines_finished();

    assert_eq!(quit, vec![]);
    assert_eq!(early, vec![], "rien ne se passe avant 12 s");
    assert_eq!(due, vec![Effect::Write(session, to_write("Bonjour. "))]);
    assert_eq!(written, vec![], "sans message ni icône");
    assert_eq!(finished, vec![Effect::QuitApplication]);
    assert_eq!(again, vec![]);
    assert_eq!(dictation.state(), &DictationState::Quit);
}

// @spec dictee.finir-la-transcription.quitter-texte-vide
#[test]
fn a_quit_without_any_text_ends_the_application_after_the_end_event_and_writes_nothing() {
    let (mut dictation, session) = listening(at(0));
    dictation.request(Request::Toggle, at(5), &french());
    dictation.request(Request::Quit, at(6), &french());

    let ended = event(&mut dictation, session, EngineEvent::Ended, at(7));

    assert_eq!(ended, vec![], "ni écriture, ni message, ni icône");
    assert_eq!(dictation.state(), &DictationState::Quitting);
    assert_eq!(dictation.engines_finished(), vec![Effect::QuitApplication]);
}

// @spec dictee.finir-la-transcription.autre-dictee-ignoree
#[test]
fn what_comes_from_another_dictation_is_ignored_during_the_end_of_the_listening() {
    let (mut dictation, session) = stopped_at(5);
    let before = dictation.state().clone();
    let other = SessionId(session.0 + 1);

    let fixed = event(
        &mut dictation,
        other,
        EngineEvent::Fixed("Merci.".to_owned()),
        at(6),
    );
    let ended = event(&mut dictation, other, EngineEvent::Ended, at(6));
    let closed = dictation.engine(other, EngineSignal::Closed, at(6));

    assert_eq!(fixed, vec![]);
    assert_eq!(ended, vec![]);
    assert_eq!(closed, vec![]);
    assert_eq!(dictation.state(), &before);
}

// @spec dictee.finir-la-transcription.pas-d-attente-avant-l-ecoute
#[test]
fn stopping_before_the_listening_does_not_wait_for_anything() {
    for (mut dictation, session) in [started(at(0)), preparing(at(0))] {
        let stop = dictation.request(Request::Toggle, at(1), &french());

        assert_eq!(
            stop,
            vec![
                Effect::StopEngine(session),
                Effect::Show(PanelView::Hidden),
                Effect::Icon(IconState::Idle),
                Effect::Beep(Beep::End),
                Effect::Ended(EndCause::Requested),
            ]
        );
        assert_eq!(dictation.state(), &DictationState::Idle);
        assert_eq!(dictation.deadline(), None);
    }
}

// @spec dictee.finir-la-transcription.echec-du-moteur
#[test]
fn a_failure_of_the_engine_writes_at_once_without_message() {
    let (mut dictation, session) = stopped_at(5);

    let failed = event(&mut dictation, session, EngineEvent::Failed, at(6));

    assert_eq!(failed, vec![Effect::Write(session, to_write("Bonjour. "))]);
    assert_eq!(
        dictation.state(),
        &DictationState::Writing {
            session,
            after: None,
            since: at(6),
            language: french(),
        }
    );
}

// @spec dictee.finir-la-transcription.fin-et-delai-simultanes
#[test]
fn the_end_event_and_the_delay_at_the_same_instant_write_once_in_either_order() {
    let (mut tick_first, session) = stopped_at(10);
    let (mut event_first, _) = stopped_at(10);

    let mut writes = tick_first.tick(at(12));
    writes.extend(event(&mut tick_first, session, EngineEvent::Ended, at(12)));
    let mut other_order = event(&mut event_first, session, EngineEvent::Ended, at(12));
    other_order.extend(event_first.tick(at(12)));

    let expected = vec![Effect::Write(session, to_write("Bonjour. "))];
    assert_eq!(writes, expected);
    assert_eq!(other_order, expected);
}

// @rule dictee.arret-attend-la-transcription
#[test]
fn what_the_engine_sends_after_the_delay_is_ignored() {
    let (mut dictation, session) = stopped_at(10);
    dictation.tick(at(12));

    let fixed = event(
        &mut dictation,
        session,
        EngineEvent::Fixed("Merci.".to_owned()),
        at_ms(12_500),
    );
    let ended = event(&mut dictation, session, EngineEvent::Ended, at_ms(12_500));

    assert_eq!(fixed, vec![]);
    assert_eq!(ended, vec![]);
    assert!(matches!(dictation.state(), DictationState::Writing { .. }));
}

// @spec dictee.finir-la-transcription.evenements-sans-effet
#[test]
fn levels_preparation_and_other_events_change_nothing_until_the_end() {
    let (mut dictation, session) = stopped_at(5);
    let before = dictation.state().clone();

    for ignored in [
        EngineEvent::Level(MicLevel::new(0.5)),
        EngineEvent::Preparing,
        EngineEvent::NoMicrophone,
        EngineEvent::PreparationFailed,
        EngineEvent::Listening,
    ] {
        let step = event(&mut dictation, session, ignored.clone(), at(6));
        assert_eq!(step, vec![], "{ignored:?}");
        assert_eq!(dictation.state(), &before, "{ignored:?}");
    }
    let ended = event(&mut dictation, session, EngineEvent::Ended, at(6));

    assert_eq!(ended, vec![Effect::Write(session, to_write("Bonjour. "))]);
}

// @spec dictee.finir-la-transcription.provisoire-remplace-pendant-la-fin
#[test]
fn the_texts_received_during_the_end_follow_the_rules_of_the_listening() {
    let (mut dictation, session) = stopped_at(5);
    event(
        &mut dictation,
        session,
        EngineEvent::Provisional("à tout".to_owned()),
        at(6),
    );
    event(
        &mut dictation,
        session,
        EngineEvent::Fixed("À tous.".to_owned()),
        at(6),
    );

    let ended = event(&mut dictation, session, EngineEvent::Ended, at(7));

    assert_eq!(
        ended,
        vec![Effect::Write(session, to_write("Bonjour. À tous. "))]
    );
}

// @spec dictee.finir-la-transcription.jonction-et-unicode
#[test]
fn the_join_and_the_unicode_are_kept_during_the_end_of_the_listening() {
    let (mut dictation, session) = stopped_at(5);
    event(
        &mut dictation,
        session,
        EngineEvent::Fixed("cafe\u{301} 😀".to_owned()),
        at(6),
    );

    let ended = event(&mut dictation, session, EngineEvent::Ended, at(7));

    let expected = "Bonjour. cafe\u{301} 😀 ";
    assert_eq!(ended, vec![Effect::Write(session, to_write(expected))]);
    let [Effect::Write(_, text)] = ended.as_slice() else {
        panic!("une seule écriture");
    };
    assert!(
        text.as_str().contains("e\u{301} 😀"),
        "rien n'est normalisé"
    );
}

// @spec dictee.finir-la-transcription.icone
#[test]
fn the_icon_stays_busy_during_the_end_of_the_listening() {
    let (mut dictation, session) = stopped_at(5);
    let silent = event(
        &mut dictation,
        session,
        EngineEvent::Fixed("Merci.".to_owned()),
        at(6),
    );

    assert!(!stop_order(session, EndCause::Requested).contains(&Effect::Icon(IconState::Idle)));
    assert_eq!(silent, vec![]);
    let ended = event(&mut dictation, session, EngineEvent::Ended, at(6));
    assert!(!ended.iter().any(|e| matches!(e, Effect::Icon(_))));
    assert_eq!(
        dictation.written(session, WriteOutcome::Written, at(7)),
        vec![Effect::Icon(IconState::Idle)]
    );
}

// @rule dictee.tout-arret-ecrit
#[test]
fn the_engine_stopping_by_itself_during_the_listening_still_writes_at_once_with_its_message() {
    let (mut dictation, session) = listening_with_bonjour(at(0));

    let failed = event(&mut dictation, session, EngineEvent::Failed, at(5));

    assert!(failed.contains(&Effect::Write(session, to_write("Bonjour. "))));
    assert!(!matches!(
        dictation.state(),
        DictationState::Finishing { .. }
    ));
}

// @rule langue-de-dictee.fixe-pendant-la-dictee
#[test]
fn the_language_of_the_dictation_is_kept_by_the_end_of_the_listening_and_the_writing() {
    let mut dictation = Dictation::new();
    dictation.request(Request::Toggle, at(0), &english());
    event(&mut dictation, SessionId(1), EngineEvent::Listening, at(0));
    dictation.request(Request::Toggle, at(1), &french());

    assert!(matches!(
        dictation.state(),
        DictationState::Finishing { language, .. } if *language == english()
    ));
    event(
        &mut dictation,
        SessionId(1),
        EngineEvent::Fixed("Hi.".to_owned()),
        at(1),
    );
    event(&mut dictation, SessionId(1), EngineEvent::Ended, at(2));
    assert!(matches!(
        dictation.state(),
        DictationState::Writing { language, .. } if *language == english()
    ));
}

#[test]
fn no_notice_is_ever_shown_by_a_requested_stop() {
    let (mut dictation, session) = stopped_at(5);

    let mut steps = vec![event(&mut dictation, session, EngineEvent::Ended, at(6))];
    steps.push(dictation.written(session, WriteOutcome::Written, at(7)));

    assert!(
        !steps
            .concat()
            .iter()
            .any(|e| matches!(e, Effect::Show(PanelView::Notice(Notice::DictationStopped))))
    );
}
