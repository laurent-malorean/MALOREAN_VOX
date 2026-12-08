//! Langue de dictée : fixée au démarrage de la dictée, portée par son état et jamais relue (règle
//! `langue-de-dictee.fixe-pendant-la-dictee`).

use crate::support::{at, english, event, french, language_of, to_write};
use domain::dictation::{Dictation, Effect, EngineEvent, Request, SessionId};
use domain::writing::WriteOutcome;

// @spec reglages.choisir-la-langue-de-dictee.pendant-la-dictee
// @rule langue-de-dictee.fixe-pendant-la-dictee
#[test]
fn a_language_chosen_during_a_dictation_waits_for_the_next_one() {
    let mut dictation = Dictation::new();
    let step = dictation.request(Request::Toggle, at(0), &french());
    assert!(step.contains(&Effect::StartEngine(SessionId(1), french())));
    let session = SessionId(1);

    // L'utilisateur choisit `en-US` : chaque demande suivante porte désormais cette langue.
    event(&mut dictation, session, EngineEvent::Preparing, at(1));
    assert_eq!(language_of(dictation.state()), Some(french()));
    dictation.request(Request::OpenSettings, at(1), &english());
    event(&mut dictation, session, EngineEvent::Listening, at(2));
    assert_eq!(language_of(dictation.state()), Some(french()));
    event(
        &mut dictation,
        session,
        EngineEvent::Fixed("Bonjour.".to_owned()),
        at(3),
    );
    dictation.request(Request::Toggle, at(4), &english());
    assert_eq!(language_of(dictation.state()), Some(french()));
    let stop = event(&mut dictation, session, EngineEvent::Ended, at(4));
    assert!(stop.contains(&Effect::Write(session, to_write("Bonjour. "))));
    assert_eq!(language_of(dictation.state()), Some(french()));
    dictation.written(session, WriteOutcome::Written, at(5));

    let next = dictation.request(Request::Toggle, at(6), &english());

    assert!(
        next.contains(&Effect::StartEngine(SessionId(2), english())),
        "{next:?}"
    );
    assert_eq!(language_of(dictation.state()), Some(english()));
}

// @rule langue-de-dictee.fixe-pendant-la-dictee
#[test]
fn a_request_that_starts_nothing_does_not_change_the_language_of_the_dictation() {
    let mut dictation = Dictation::new();
    dictation.request(Request::Start, at(0), &french());
    let before = dictation.state().clone();

    for request in [Request::Start, Request::OpenSettings, Request::OpenWelcome] {
        dictation.request(request, at(1), &english());
        assert_eq!(dictation.state(), &before, "{request:?}");
    }
}
