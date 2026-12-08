//! Fin de l'écriture : le message montré se décide par le résultat de l'écriture ; une écriture sans réponse échoue
//! au bout de `WRITE_TIMEOUT` ; une réponse arrivée ensuite est ignorée. Appuis de niveau 1 des critères de niveau 2.

use domain::dictation::{
    Dictation, DictationState, Effect, EngineEvent, EngineSignal, IconState, Notice, PanelView,
    Request, SessionId, Step,
};
use domain::settings::DictationLanguage;
use domain::time::Moment;
use domain::writing::{STOP_CONFIRM_TIMEOUT, TextToWrite, WRITE_TIMEOUT, WriteOutcome};
use std::time::Duration;

/// La langue de dictée `fr-FR`.
fn french() -> DictationLanguage {
    DictationLanguage("fr-FR".to_owned())
}

/// L'instant `millis` millisecondes.
fn at_ms(millis: u64) -> Moment {
    Moment::from_millis(millis)
}

/// Une dictée en écoute depuis 0 dont le texte fixé est « Bonjour. ».
fn listening_with_bonjour() -> (Dictation, SessionId) {
    let mut dictation = Dictation::new();
    let session = dictation
        .request(Request::Toggle, at_ms(0), &french())
        .iter()
        .find_map(|effect| match effect {
            Effect::StartEngine(session, _) => Some(*session),
            _ => None,
        })
        .expect("le raccourci de dictée lance le moteur de dictée");
    for event in [
        EngineEvent::Listening,
        EngineEvent::Fixed("Bonjour.".to_owned()),
    ] {
        dictation.engine(session, EngineSignal::Event(event), at_ms(0));
    }
    (dictation, session)
}

/// Une dictée en écriture depuis 5 s, arrêtée par l'utilisateur ; le moteur de dictée a fini aussitôt.
fn writing_after_a_request() -> (Dictation, SessionId) {
    let (mut dictation, session) = listening_with_bonjour();
    dictation.request(Request::Toggle, at_ms(5_000), &french());
    dictation.engine(
        session,
        EngineSignal::Event(EngineEvent::Ended),
        at_ms(5_000),
    );
    (dictation, session)
}

/// Une dictée en écriture depuis 5 s, arrêtée par le moteur de dictée (événement « échec »).
fn writing_after_the_engine_stopped() -> (Dictation, SessionId) {
    let (mut dictation, session) = listening_with_bonjour();
    dictation.engine(
        session,
        EngineSignal::Event(EngineEvent::Failed),
        at_ms(5_000),
    );
    (dictation, session)
}

/// Le message, puis l'icône au repos : le retour au repos avec `notice`.
fn back_to_idle_with(notice: Notice) -> Step {
    vec![
        Effect::Show(PanelView::Notice(notice)),
        Effect::Icon(IconState::Idle),
    ]
}

/// L'ordre d'arrêt de l'écriture expirée, puis le retour au repos avec `notice`.
fn expired_with(notice: Notice) -> Step {
    let mut step = vec![Effect::StopExpiredWrite];
    step.extend(back_to_idle_with(notice));
    step
}

#[test]
fn the_writing_starts_when_the_dictation_stops() {
    let (dictation, session) = writing_after_a_request();

    assert_eq!(
        dictation.state(),
        &DictationState::Writing {
            language: french(),
            session,
            after: None,
            since: at_ms(5_000),
        }
    );
}

#[test]
fn a_written_text_returns_to_idle_without_any_message() {
    let (mut dictation, session) = writing_after_a_request();

    let step = dictation.written(session, WriteOutcome::Written, at_ms(6_000));

    assert_eq!(step, vec![Effect::Icon(IconState::Idle)]);
    assert_eq!(dictation.state(), &DictationState::Idle);
    assert_eq!(dictation.deadline(), None);
}

// @spec dictee.refuser-en-saisie-securisee.mot-de-passe
#[test]
fn a_writing_refused_by_secure_input_shows_its_message_for_three_seconds() {
    let (mut dictation, session) = writing_after_a_request();

    let step = dictation.written(session, WriteOutcome::SecureInput, at_ms(6_000));

    assert_eq!(step, back_to_idle_with(Notice::SecureInputRefused));
    assert_eq!(dictation.state(), &DictationState::Idle);
    assert_eq!(dictation.deadline(), Some(at_ms(9_000)));
}

// @spec dictee.ecrire.echec-de-la-frappe
#[test]
fn a_failed_writing_shows_its_message() {
    let (mut dictation, session) = writing_after_a_request();

    let step = dictation.written(session, WriteOutcome::Failed, at_ms(6_000));

    assert_eq!(step, back_to_idle_with(Notice::WriteFailed));
    assert_eq!(dictation.state(), &DictationState::Idle);
}

// @spec dictee.ecrire.echec-de-la-frappe-apres-arret-du-moteur
#[test]
fn a_failed_writing_replaces_the_message_of_the_engine_stop() {
    let (mut dictation, session) = writing_after_the_engine_stopped();

    let step = dictation.written(session, WriteOutcome::Failed, at_ms(6_000));

    assert_eq!(step, back_to_idle_with(Notice::WriteFailed));
}

// @spec dictee.refuser-en-saisie-securisee.apres-arret-du-moteur
#[test]
fn a_writing_refused_by_secure_input_replaces_the_message_of_the_engine_stop() {
    let (mut dictation, session) = writing_after_the_engine_stopped();

    let step = dictation.written(session, WriteOutcome::SecureInput, at_ms(6_000));

    assert_eq!(step, back_to_idle_with(Notice::SecureInputRefused));
}

#[test]
fn a_written_text_after_the_engine_stop_keeps_its_message() {
    let (mut dictation, session) = writing_after_the_engine_stopped();

    let step = dictation.written(session, WriteOutcome::Written, at_ms(6_000));

    assert_eq!(step, back_to_idle_with(Notice::DictationStopped));
}

#[test]
fn the_writing_timeout_is_thirty_seconds() {
    assert_eq!(WRITE_TIMEOUT, Duration::from_secs(30));
}

// @spec dictee.ecrire.frappe-sans-reponse
#[test]
fn a_writing_without_answer_fails_after_thirty_seconds_and_a_late_answer_is_ignored() {
    let (mut dictation, session) = writing_after_a_request();
    assert_eq!(dictation.deadline(), Some(at_ms(35_000)));

    assert!(dictation.tick(at_ms(34_900)).is_empty());
    assert!(matches!(dictation.state(), DictationState::Writing { .. }));

    let step = dictation.tick(at_ms(35_000));

    assert_eq!(step, expired_with(Notice::WriteFailed));
    assert_eq!(dictation.state(), &DictationState::Idle);
    assert_eq!(dictation.deadline(), Some(at_ms(38_000)));

    assert!(
        dictation
            .written(session, WriteOutcome::Written, at_ms(36_000))
            .is_empty()
    );
    assert_eq!(dictation.state(), &DictationState::Idle);
    assert_eq!(dictation.deadline(), Some(at_ms(38_000)));
}

#[test]
fn a_writing_without_answer_after_the_engine_stop_fails_with_the_write_message_only() {
    let (mut dictation, _) = writing_after_the_engine_stopped();

    let step = dictation.tick(at_ms(35_000));

    assert_eq!(step, expired_with(Notice::WriteFailed));
}

// @spec dictee.ecrire-vers-la-destination.message
#[test]
fn an_interrupted_writing_shows_its_message_for_three_seconds_then_a_new_dictation_writes_only_its_text()
 {
    let (mut dictation, session) = writing_after_a_request();

    let step = dictation.written(session, WriteOutcome::Interrupted, at_ms(6_000));

    assert_eq!(step, back_to_idle_with(Notice::WriteInterrupted));
    assert_eq!(dictation.state(), &DictationState::Idle);
    assert!(dictation.tick(at_ms(8_900)).is_empty(), "visible à 2,9 s");
    assert_eq!(
        dictation.tick(at_ms(9_000)),
        vec![Effect::Show(PanelView::Hidden)],
        "disparu à 3 s"
    );
    assert!(
        !step
            .iter()
            .any(|effect| matches!(effect, Effect::Write(..))),
        "jamais rejouée"
    );

    let next = dictation
        .request(Request::Toggle, at_ms(10_000), &french())
        .iter()
        .find_map(|effect| match effect {
            Effect::StartEngine(next, _) => Some(*next),
            _ => None,
        })
        .expect("une nouvelle dictée démarre");
    for event in [
        EngineEvent::Listening,
        EngineEvent::Fixed("Merci.".to_owned()),
    ] {
        dictation.engine(next, EngineSignal::Event(event), at_ms(10_000));
    }
    dictation.request(Request::Toggle, at_ms(11_000), &french());
    let written = dictation.engine(next, EngineSignal::Event(EngineEvent::Ended), at_ms(11_000));

    let writes: Vec<&Effect> = written
        .iter()
        .filter(|effect| matches!(effect, Effect::Write(..)))
        .collect();
    assert_eq!(
        writes,
        vec![&Effect::Write(
            next,
            TextToWrite::from_recognized("Merci.").expect("texte à écrire")
        )]
    );
}

// @spec dictee.ecrire-vers-la-destination.apres-arret-du-moteur
#[test]
fn an_interrupted_writing_replaces_the_message_of_the_engine_stop() {
    let (mut dictation, session) = writing_after_the_engine_stopped();

    let step = dictation.written(session, WriteOutcome::Interrupted, at_ms(6_000));

    assert_eq!(step, back_to_idle_with(Notice::WriteInterrupted));
}

// @spec dictee.arreter-une-ecriture-expiree.ordre-d-arret
#[test]
fn the_stop_order_of_an_expired_writing_is_given_once_at_thirty_seconds_and_not_before() {
    let (mut dictation, session) = writing_after_a_request();

    assert!(dictation.tick(at_ms(34_900)).is_empty(), "pas à 29,9 s");

    let step = dictation.tick(at_ms(35_000));

    assert_eq!(step, expired_with(Notice::WriteFailed));
    let later: Vec<Effect> = [35_000, 36_000, 38_000, 60_000]
        .into_iter()
        .flat_map(|ms| dictation.tick(at_ms(ms)))
        .collect();
    assert!(
        !later.contains(&Effect::StopExpiredWrite),
        "une seule fois : {later:?}"
    );
    assert!(
        dictation
            .written(session, WriteOutcome::Written, at_ms(36_000))
            .is_empty(),
        "la confirmation n'affiche rien"
    );
    assert_eq!(dictation.state(), &DictationState::Idle);
}

// @spec dictee.arreter-une-ecriture-expiree.reponse-avant-expiration
#[test]
fn a_writing_answered_before_thirty_seconds_is_never_stopped() {
    for outcome in [
        WriteOutcome::Written,
        WriteOutcome::SecureInput,
        WriteOutcome::Failed,
        WriteOutcome::Interrupted,
    ] {
        let (mut dictation, session) = writing_after_a_request();

        let mut steps = dictation.written(session, outcome, at_ms(34_900));
        for ms in [35_000, 40_000, 45_000] {
            steps.extend(dictation.tick(at_ms(ms)));
        }

        assert!(
            !steps.contains(&Effect::StopExpiredWrite),
            "{outcome:?} : {steps:?}"
        );
        assert_eq!(dictation.state(), &DictationState::Idle, "{outcome:?}");
    }
}

#[test]
fn the_stop_confirmation_delay_is_two_seconds() {
    assert_eq!(STOP_CONFIRM_TIMEOUT, Duration::from_secs(2));
}
