//! Arrêt au silence (règle `dictee.silence-arrete`) : seul un texte qui contient autre chose que des espaces relance
//! le délai de 30 s, qui ne court que pendant l'écoute.

use crate::support::{at, at_ms, event, french, is_listening, listening, preparing, to_write};
use domain::dictation::{
    Beep, DictationState, Effect, EndCause, EngineEvent, IconState, MicLevel, PanelView,
};

/// Les effets d'un arrêt au silence : ordre d'arrêt, panneau caché, bip de fin ; la fin de l'écoute commence
/// (`dictee.finir-la-transcription.silence`).
fn silent_stop(session: domain::dictation::SessionId) -> Vec<Effect> {
    vec![
        Effect::StopEngine(session),
        Effect::Show(PanelView::Hidden),
        Effect::Beep(Beep::End),
        Effect::Ended(EndCause::Silence),
    ]
}

// @spec dictee.arreter-au-silence.trente-secondes
// @rule dictee.silence-arrete
// @rule dictee.tout-arret-ecrit
#[test]
fn thirty_seconds_after_the_last_text_the_dictation_stops_and_writes() {
    let (mut dictation, session) = listening(at(0));
    event(
        &mut dictation,
        session,
        EngineEvent::Fixed("Bonjour.".to_owned()),
        at(10),
    );
    assert_eq!(dictation.deadline(), Some(at(40)));

    let step = dictation.tick(at(40));

    assert_eq!(step, silent_stop(session));
    let ended = event(&mut dictation, session, EngineEvent::Ended, at(41));
    assert_eq!(ended, vec![Effect::Write(session, to_write("Bonjour. "))]);
    assert_eq!(
        dictation.state(),
        &DictationState::Writing {
            language: french(),
            session,
            after: None,
            since: at(41),
        }
    );
}

// @spec dictee.arreter-au-silence.niveau-ne-compte-pas
#[test]
fn microphone_levels_do_not_delay_the_silence_stop() {
    let (mut dictation, session) = listening(at(0));
    for millis in [5_000, 15_000, 29_900] {
        event(
            &mut dictation,
            session,
            EngineEvent::Level(MicLevel::new(0.8)),
            at_ms(millis),
        );
    }

    let step = dictation.tick(at(30));

    assert_eq!(step, silent_stop(session));
    assert!(matches!(
        dictation.state(),
        DictationState::Finishing { .. }
    ));
}

// @spec dictee.arreter-au-silence.vingt-neuf-secondes
#[test]
fn twenty_nine_seconds_and_nine_tenths_after_the_last_text_the_dictation_still_listens() {
    let (mut dictation, session) = listening(at(0));
    event(
        &mut dictation,
        session,
        EngineEvent::Fixed("Bonjour.".to_owned()),
        at(1),
    );
    assert!(dictation.tick(at(30)).is_empty());

    let step = dictation.tick(at_ms(30_900));

    assert!(step.is_empty());
    assert!(is_listening(&dictation));
}

// @spec dictee.arreter-au-silence.parole-relance-le-delai
#[test]
fn a_provisional_text_restarts_the_silence_delay() {
    let (mut dictation, session) = listening(at(0));
    event(
        &mut dictation,
        session,
        EngineEvent::Provisional("bonjour".to_owned()),
        at(20),
    );

    assert!(dictation.tick(at(49)).is_empty());
    assert!(is_listening(&dictation));
    let step = dictation.tick(at(50));
    let ended = event(&mut dictation, session, EngineEvent::Ended, at(50));

    assert!(step.contains(&Effect::Ended(EndCause::Silence)));
    assert_eq!(ended, vec![Effect::Write(session, to_write("bonjour "))]);
}

// @spec dictee.arreter-au-silence.texte-fixe-relance-le-delai
#[test]
fn a_fixed_text_restarts_the_silence_delay() {
    let (mut dictation, session) = listening(at(0));
    event(
        &mut dictation,
        session,
        EngineEvent::Fixed("Bonjour.".to_owned()),
        at(20),
    );

    assert!(dictation.tick(at(49)).is_empty());
    assert!(is_listening(&dictation));
    let step = dictation.tick(at(50));
    let ended = event(&mut dictation, session, EngineEvent::Ended, at(50));

    assert!(step.contains(&Effect::Ended(EndCause::Silence)));
    assert_eq!(ended, vec![Effect::Write(session, to_write("Bonjour. "))]);
}

// @spec dictee.arreter-au-silence.texte-vide-ne-compte-pas
#[test]
fn an_empty_provisional_text_does_not_restart_the_silence_delay() {
    let (mut dictation, session) = listening(at(0));
    event(
        &mut dictation,
        session,
        EngineEvent::Provisional(String::new()),
        at(20),
    );

    let step = dictation.tick(at(30));

    assert_eq!(step, silent_stop(session));
}

// @spec dictee.arreter-au-silence.espaces-ne-comptent-pas
#[test]
fn a_text_of_spaces_only_does_not_restart_the_silence_delay() {
    let (mut dictation, session) = listening(at(0));
    event(
        &mut dictation,
        session,
        EngineEvent::Provisional("   ".to_owned()),
        at(20),
    );

    let step = dictation.tick(at(30));

    assert_eq!(step, silent_stop(session));
}

// @spec dictee.arreter-au-silence.sans-aucune-parole
#[test]
fn without_any_speech_the_dictation_stops_at_thirty_seconds_writes_nothing_and_shows_no_notice() {
    let (mut dictation, session) = listening(at(0));
    assert!(dictation.tick(at_ms(29_999)).is_empty());

    let step = dictation.tick(at(30));

    assert_eq!(step, silent_stop(session));
    assert_eq!(
        dictation.deadline(),
        Some(at(32)),
        "la fin de l'écoute dure 2 s"
    );
    let ended = event(&mut dictation, session, EngineEvent::Ended, at(31));
    assert_eq!(ended, vec![Effect::Icon(IconState::Idle)]);
    assert_eq!(dictation.state(), &DictationState::Idle);
    assert_eq!(dictation.deadline(), None);
}

// @spec dictee.montrer-la-preparation.silence-ne-compte-pas
#[test]
fn the_language_preparation_does_not_count_as_silence() {
    let (mut dictation, session) = preparing(at(0));
    assert_eq!(dictation.deadline(), None);

    let step = dictation.tick(at(60));

    assert!(step.is_empty());
    assert_eq!(
        dictation.state(),
        &DictationState::Preparing {
            session,
            language: french()
        }
    );
    event(&mut dictation, session, EngineEvent::Listening, at(60));
    assert_eq!(dictation.deadline(), Some(at(90)));
}
