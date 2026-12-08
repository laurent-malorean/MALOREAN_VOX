//! Entrée « Accueil » du menu de l'icône : l'accueil est demandé sans toucher la dictée ; ignoré après « Quitter ».
//! Appui de niveau 1 des critères `menu.proposer.accueil*`, prouvés par le cas d'usage.

use crate::support::{
    at, french, listening_with_bonjour, preparing, started, to_write, toggle_then_end,
};
use domain::dictation::{Dictation, DictationState, Effect, Request};

// @spec menu.proposer.accueil
#[test]
fn choosing_welcome_at_rest_asks_for_the_welcome_and_changes_nothing_else() {
    let mut dictation = Dictation::new();

    assert!(!dictation.starts(Request::OpenWelcome));
    let step = dictation.request(Request::OpenWelcome, at(0), &french());

    assert_eq!(step, vec![Effect::OpenWelcome]);
    assert_eq!(dictation.state(), &DictationState::Idle);
    assert_eq!(dictation.deadline(), None);
}

// @spec menu.proposer.accueil-pendant-la-dictee
#[test]
fn choosing_welcome_during_a_dictation_or_the_writing_leaves_the_dictation_unchanged() {
    let (starting, _) = started(at(0));
    let (preparing, _) = preparing(at(0));
    let (listening, _) = listening_with_bonjour(at(0));
    let (mut writing, writing_session) = listening_with_bonjour(at(0));
    let stop = toggle_then_end(&mut writing, writing_session, at(0));
    assert!(
        stop.iter()
            .any(|effect| matches!(effect, Effect::Write(..)))
    );
    for mut dictation in [starting, preparing, listening, writing] {
        let before = dictation.state().clone();
        let deadline = dictation.deadline();

        assert!(!dictation.starts(Request::OpenWelcome));
        let step = dictation.request(Request::OpenWelcome, at(1), &french());

        assert_eq!(step, vec![Effect::OpenWelcome], "{before:?}");
        assert_eq!(dictation.state(), &before);
        assert_eq!(dictation.deadline(), deadline);
    }
}

#[test]
fn choosing_welcome_twice_asks_twice_and_the_dictation_goes_on() {
    let (mut dictation, session) = listening_with_bonjour(at(0));

    let first = dictation.request(Request::OpenWelcome, at(1), &french());
    let second = dictation.request(Request::OpenWelcome, at(1), &french());
    let stop = toggle_then_end(&mut dictation, session, at(2));

    assert_eq!([first, second].concat(), vec![Effect::OpenWelcome; 2]);
    assert!(stop.contains(&Effect::Write(session, to_write("Bonjour. "))));
}

// @spec menu.proposer.accueil-apres-quitter
#[test]
fn choosing_welcome_after_quit_asks_for_nothing() {
    let (mut dictation, _) = listening_with_bonjour(at(0));
    dictation.request(Request::Quit, at(1), &french());

    let step = dictation.request(Request::OpenWelcome, at(2), &french());

    assert_eq!(step, vec![]);
    assert!(!dictation.starts(Request::OpenWelcome));
}
