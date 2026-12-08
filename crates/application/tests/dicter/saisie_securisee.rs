//! Refuser en saisie sécurisée (`dictee.refuser-en-saisie-securisee`, règle `ecriture.refusee-en-saisie-securisee`) :
//! l'état est lu à l'arrêt, juste avant la frappe ; actif ou illisible, l'écrivain n'est jamais appelé et le message de
//! la saisie sécurisée apparaît.

use crate::support::{BONJOUR, BONJOUR_WRITTEN, Rig};
use domain::dictation::{Beep, EngineEvent, IconState, Notice, PanelView};
use domain::writing::SecureInput;

/// Les messages montrés, dans l'ordre.
fn notices(rig: &Rig) -> Vec<Notice> {
    rig.display
        .panels()
        .into_iter()
        .filter_map(|view| match view {
            PanelView::Notice(notice) => Some(notice),
            _ => None,
        })
        .collect()
}

/// Vérifie le refus : rien remis à l'écrivain, dictée au repos, seul message celui de la saisie sécurisée, montré.
fn assert_refused(rig: &Rig) {
    assert!(rig.writer.texts().is_empty(), "rien n'est écrit");
    assert_eq!(rig.display.icon(), IconState::Idle);
    assert_eq!(notices(rig), vec![Notice::SecureInputRefused]);
    assert_eq!(
        rig.display.panel(),
        PanelView::Notice(Notice::SecureInputRefused)
    );
}

// @spec dictee.refuser-en-saisie-securisee.mot-de-passe
// @rule ecriture.refusee-en-saisie-securisee
#[test]
fn with_secure_input_active_nothing_is_written_and_its_message_appears() {
    let mut rig = Rig::new();
    rig.secure_input.set(SecureInput::Active);
    rig.listening_with(BONJOUR);

    rig.tap_and_end();

    assert_refused(&rig);
}

// @spec dictee.refuser-en-saisie-securisee.levee-avant-l-arret
#[test]
fn secure_input_lifted_before_the_stop_lets_the_text_be_written() {
    let mut rig = Rig::new();
    rig.secure_input.set(SecureInput::Active);
    rig.listening_with(BONJOUR);
    rig.secure_input.set(SecureInput::Inactive);

    rig.tap_and_end();

    assert_eq!(rig.writer.texts(), vec![BONJOUR_WRITTEN]);
    assert!(notices(&rig).is_empty(), "aucun message");
    assert_eq!(rig.display.icon(), IconState::Idle);
}

// @spec dictee.refuser-en-saisie-securisee.texte-vide
#[test]
fn with_secure_input_active_and_no_text_nothing_is_written_and_no_message_appears() {
    let mut rig = Rig::new();
    rig.secure_input.set(SecureInput::Active);
    rig.listening();

    rig.tap_and_end();

    assert!(rig.writer.texts().is_empty());
    assert!(notices(&rig).is_empty(), "aucun message");
    assert_eq!(rig.display.panel(), PanelView::Hidden);
    assert_eq!(rig.display.icon(), IconState::Idle);
}

// @spec dictee.refuser-en-saisie-securisee.activee-pendant-l-ecoute
#[test]
fn secure_input_turned_on_during_the_listening_is_read_at_the_stop() {
    let mut rig = Rig::new();
    rig.listening_with(BONJOUR);
    rig.secure_input.set(SecureInput::Active);
    assert_eq!(rig.secure_input.reads(), 0, "rien n'est lu avant l'arrêt");

    rig.tap_and_end();

    assert_eq!(rig.secure_input.reads(), 1, "lu une fois, à l'arrêt");
    assert_refused(&rig);
}

// @spec dictee.refuser-en-saisie-securisee.message-trois-secondes
#[test]
fn the_secure_input_message_lasts_three_seconds_and_the_dictation_is_idle_at_once() {
    let mut rig = Rig::new();
    rig.secure_input.set(SecureInput::Active);
    rig.listening_with(BONJOUR);

    rig.tap_and_end();

    assert_eq!(
        rig.display.icon(),
        IconState::Idle,
        "au repos dès le message"
    );
    rig.at_ms(2_900);
    assert_eq!(
        rig.display.panel(),
        PanelView::Notice(Notice::SecureInputRefused)
    );
    rig.at_ms(3_000);
    assert_eq!(rig.display.panel(), PanelView::Hidden);
}

// @spec dictee.refuser-en-saisie-securisee.apres-arret-du-moteur
#[test]
fn with_secure_input_active_an_engine_stop_shows_only_the_secure_input_message() {
    let mut rig = Rig::new();
    rig.secure_input.set(SecureInput::Active);
    rig.listening_with(BONJOUR);

    rig.sends(EngineEvent::Failed);

    assert_refused(&rig);
}

// @spec dictee.refuser-en-saisie-securisee.etat-illisible
#[test]
fn an_unreadable_secure_input_state_refuses_like_an_active_one() {
    let mut rig = Rig::new();
    rig.secure_input.set(SecureInput::Unreadable);
    rig.listening_with(BONJOUR);

    rig.tap_and_end();

    assert_refused(&rig);
}

// @spec dictee.biper.saisie-securisee
#[test]
fn with_secure_input_active_the_end_beep_follows_the_start_one() {
    let mut rig = Rig::new().with_beeps();
    rig.secure_input.set(SecureInput::Active);
    rig.listening_with(BONJOUR);

    rig.tap_and_end();

    assert!(rig.writer.texts().is_empty(), "rien n'est écrit");
    assert_eq!(rig.beeps.played(), vec![Beep::Start, Beep::End]);
}
