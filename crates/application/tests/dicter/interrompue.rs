//! Écriture interrompue (`dictee.ecrire-vers-la-destination`) : l'écrivain rend « écriture interrompue » quand
//! l'application au premier plan a changé pendant la frappe ; la dictée revient au repos avec son propre message,
//! l'écriture n'est jamais rejouée, et « Quitter » n'est pas bloqué.

use crate::support::{BONJOUR, BONJOUR_WRITTEN, Rig};
use domain::dictation::{EngineEvent, IconState, Notice, PanelView};
use domain::writing::WriteOutcome;

const INTERRUPTED: PanelView = PanelView::Notice(Notice::WriteInterrupted);
const FAILED: PanelView = PanelView::Notice(Notice::WriteFailed);

/// Les messages montrés jusqu'ici, dans l'ordre.
fn notices(rig: &Rig) -> Vec<PanelView> {
    rig.display
        .panels()
        .into_iter()
        .filter(|view| matches!(view, PanelView::Notice(_)))
        .collect()
}

// @spec dictee.ecrire-vers-la-destination.message
#[test]
fn an_interrupted_writing_is_tried_once_shows_its_message_for_three_seconds_and_a_new_dictation_writes_its_own_text()
 {
    let mut rig = Rig::new();
    rig.writer.interrupts();
    rig.listening_with(BONJOUR);

    rig.tap_and_end();

    assert_eq!(rig.writer.texts(), vec![BONJOUR_WRITTEN], "une seule fois");
    assert_eq!(
        rig.display.icon(),
        IconState::Idle,
        "au repos dès le message"
    );
    assert_eq!(rig.display.panel(), INTERRUPTED);
    rig.at_ms(2_900);
    assert_eq!(rig.display.panel(), INTERRUPTED, "visible à 2,9 s");
    rig.at_ms(3_000);
    assert_eq!(rig.display.panel(), PanelView::Hidden, "disparu à 3 s");

    rig.listening_with("Merci.");
    rig.tap_and_end();

    assert_eq!(rig.engine.launches(), 2, "une nouvelle dictée démarre");
    assert_eq!(
        rig.writer.texts(),
        vec![BONJOUR_WRITTEN, "Merci. "],
        "jamais rejouée : la seconde écriture ne contient que son propre texte"
    );
}

// @spec dictee.ecrire-vers-la-destination.apres-arret-du-moteur
#[test]
fn an_interrupted_writing_after_the_engine_stop_shows_only_its_own_message() {
    let mut rig = Rig::new();
    rig.writer.interrupts();
    rig.listening_with(BONJOUR);

    rig.sends(EngineEvent::Failed);

    assert_eq!(notices(&rig), vec![INTERRUPTED]);
    assert_eq!(rig.display.icon(), IconState::Idle);
}

// @spec dictee.ecrire-vers-la-destination.reponse-tardive
#[test]
fn an_interruption_answered_at_twenty_nine_point_nine_seconds_shows_its_message_and_no_timeout_follows()
 {
    let mut rig = Rig::new();
    rig.writer.slow();
    rig.listening_with(BONJOUR);
    rig.tap_and_end();

    rig.clock.set_ms(29_900);
    rig.writer.answer(WriteOutcome::Interrupted);
    rig.pump();

    assert_eq!(rig.display.icon(), IconState::Idle);
    assert_eq!(rig.display.panel(), INTERRUPTED);
    rig.at_ms(30_000);
    rig.at_ms(31_000);
    assert_eq!(notices(&rig), vec![INTERRUPTED], "aucun message de délai");
    assert!(rig.writer.stops_ms().is_empty(), "jamais expirée");
}

// @spec dictee.ecrire-vers-la-destination.reponse-tardive
#[test]
fn an_interruption_answered_at_thirty_one_seconds_is_ignored_after_the_timeout() {
    let mut rig = Rig::new();
    rig.writer.slow();
    rig.listening_with(BONJOUR);
    rig.tap_and_end();
    rig.at_ms(30_000);
    assert_eq!(rig.display.icon(), IconState::Idle);
    assert_eq!(rig.display.panel(), FAILED);
    let before = rig.display.log();
    let deadline = rig.dictate.deadline();

    rig.clock.set_ms(31_000);
    rig.writer.answer(WriteOutcome::Interrupted);
    rig.pump();

    assert_eq!(rig.display.log(), before, "aucun second message");
    assert_eq!(rig.dictate.deadline(), deadline, "l'état ne change pas");
    assert_eq!(notices(&rig), vec![FAILED]);
}

// @spec dictee.ecrire-vers-la-destination.avant-quitter
#[test]
fn an_interrupted_writing_before_quit_is_tried_once_then_the_application_quits_once_without_message()
 {
    let mut rig = Rig::new();
    rig.writer.interrupts();
    rig.listening_with(BONJOUR);
    rig.tap();
    rig.menu_quit();
    assert_eq!(rig.display.quits(), 0, "pas avant l'écriture");

    rig.sends(EngineEvent::Ended);

    assert_eq!(rig.writer.texts(), vec![BONJOUR_WRITTEN], "une seule fois");
    assert_eq!(rig.display.quits(), 1, "une seule fois");
    assert!(
        notices(&rig).is_empty(),
        "sans message : {:?}",
        notices(&rig)
    );
}
