//! Écrire le texte reconnu (`dictee.ecrire`, `dictee.rien-si-vide`) : ce que reçoit le faux écrivain, une seule
//! écriture par dictée, jamais rejouée ; échec ou absence de réponse de l'écrivain.

use crate::fakes::Shown;
use crate::support::{BONJOUR, BONJOUR_WRITTEN, Rig};
use domain::dictation::{EngineEvent, IconState, Notice, PanelView};
use domain::time::Moment;
use domain::writing::WriteOutcome;

/// Ce que reçoit le faux écrivain quand une dictée s'arrête par le raccourci de dictée après avoir reçu `fixed`, puis
/// `provisional` s'il y en a un.
fn received_for(fixed: &str, provisional: Option<&str>) -> Vec<String> {
    let mut rig = Rig::new();
    rig.listening();
    if !fixed.is_empty() {
        rig.sends(EngineEvent::Fixed(fixed.to_owned()));
    }
    if let Some(provisional) = provisional {
        rig.sends_provisional(provisional);
    }
    rig.tap_and_end();
    rig.writer.texts()
}

/// Vérifie que la dictée est revenue au repos : icône au repos, panneau d'écoute caché, aucun message.
fn assert_idle_without_message(rig: &Rig) {
    assert_eq!(rig.display.icon(), IconState::Idle);
    assert_eq!(rig.display.panel(), PanelView::Hidden);
    assert!(
        !rig.display
            .panels()
            .iter()
            .any(|view| matches!(view, PanelView::Notice(_))),
        "aucun message : {:?}",
        rig.display.panels()
    );
}

// @spec dictee.ecrire.espace-finale
// @rule ecriture.espace-finale
// @rule ecriture.toujours-envoyee
#[test]
fn two_successive_dictations_give_one_space_between_and_one_at_the_end() {
    let mut rig = Rig::new();
    rig.listening_with(BONJOUR);
    rig.tap_and_end();
    rig.listening_with("Merci.");
    rig.tap_and_end();

    assert_eq!(rig.writer.texts(), vec!["Bonjour. ", "Merci. "]);
    assert_eq!(rig.writer.texts().concat(), "Bonjour. Merci. ");
}

// @spec dictee.ecrire.sans-espace-au-debut
#[test]
fn the_writer_receives_no_space_at_the_start() {
    let received = received_for("  Bonjour.", None);

    assert_eq!(received, vec![BONJOUR_WRITTEN]);
    assert_eq!(received[0].chars().count(), 9);
}

// @spec dictee.ecrire.espace-finale-deja-la
#[test]
fn the_writer_receives_one_space_at_the_end_when_the_text_already_has_one() {
    let received = received_for("", Some("Bonjour. "));

    assert_eq!(received, vec![BONJOUR_WRITTEN]);
    assert_eq!(received[0].chars().count(), 9);
}

// @spec dictee.ecrire.retour-a-la-ligne
#[test]
fn the_writer_receives_a_line_break_as_a_space() {
    assert_eq!(
        received_for("Ligne un.\nLigne deux.", None),
        vec!["Ligne un. Ligne deux. "]
    );
}

// @spec dictee.ecrire.retours-a-la-ligne-groupes
#[test]
fn the_writer_receives_one_space_for_each_run_of_line_breaks_and_tabs() {
    for separators in ["\n\n", "\r\n", "\r", "\u{2028}", "\u{2029}", " \n ", "\t"] {
        let received = received_for(&format!("a{separators}b"), None);

        assert_eq!(received, vec!["a b "], "séparateurs {separators:?}");
    }
    assert_eq!(received_for("a  b", None), vec!["a  b "]);
}

// @spec dictee.ecrire.retour-a-la-ligne-aux-bords
#[test]
fn the_writer_receives_no_space_for_a_line_break_at_either_end() {
    for fixed in ["\nBonjour.", "Bonjour.\n"] {
        let received = received_for(fixed, None);

        assert_eq!(received, vec![BONJOUR_WRITTEN], "{fixed:?}");
        assert_eq!(received[0].chars().count(), 9);
    }
}

// @spec dictee.ecrire.retour-a-la-ligne-a-la-jonction
#[test]
fn the_writer_receives_one_space_at_the_junction_after_a_line_break() {
    assert_eq!(
        received_for("Bonjour.\n", Some("Merci.")),
        vec!["Bonjour. Merci. "]
    );
}

// @spec dictee.ecrire.caracteres-de-controle
#[test]
fn the_writer_never_receives_control_characters() {
    assert_eq!(received_for("a\u{0}b\u{1b}c\u{7f}d", None), vec!["abcd "]);
}

// @spec dictee.rien-si-vide.seulement-des-retours-a-la-ligne
#[test]
fn line_breaks_tabs_and_spaces_only_are_never_given_to_the_writer() {
    let mut rig = Rig::new();
    rig.listening_with("\n\n\t ");

    rig.tap_and_end();

    assert!(rig.writer.texts().is_empty());
    assert_idle_without_message(&rig);
}

// @spec dictee.rien-si-vide.ecrivain-jamais-appele
// @rule ecriture.rien-si-texte-vide
#[test]
fn without_any_recognized_text_the_writer_is_never_called() {
    let mut rig = Rig::new();
    rig.listening();

    rig.tap_and_end();

    assert!(rig.writer.texts().is_empty());
    assert_idle_without_message(&rig);
    assert_eq!(rig.dictate.deadline(), None, "aucune dictée en cours");
}

// @spec dictee.ecrire.echec-de-la-frappe
#[test]
fn a_failed_writing_is_tried_once_shows_its_message_and_a_new_dictation_can_start() {
    let mut rig = Rig::new();
    rig.writer.fails();
    rig.listening_with(BONJOUR);

    rig.tap_and_end();

    assert_eq!(rig.writer.texts(), vec![BONJOUR_WRITTEN], "une seule fois");
    assert_eq!(rig.display.icon(), IconState::Idle);
    assert_eq!(rig.display.panel(), PanelView::Notice(Notice::WriteFailed));

    rig.tap();

    assert_eq!(rig.engine.launches(), 2, "une nouvelle dictée démarre");
    assert_eq!(rig.writer.texts(), vec![BONJOUR_WRITTEN], "jamais rejouée");
}

// @spec dictee.ecrire.echec-de-la-frappe-apres-arret-du-moteur
#[test]
fn a_failed_writing_after_the_engine_stop_shows_only_its_own_message() {
    let mut rig = Rig::new();
    rig.writer.fails();
    rig.listening_with(BONJOUR);

    rig.sends(EngineEvent::Failed);

    let notices: Vec<PanelView> = rig
        .display
        .panels()
        .into_iter()
        .filter(|view| matches!(view, PanelView::Notice(_)))
        .collect();
    assert_eq!(notices, vec![PanelView::Notice(Notice::WriteFailed)]);
    assert_eq!(rig.display.icon(), IconState::Idle);
}

// @spec dictee.ecrire.frappe-sans-reponse
#[test]
fn a_silent_writer_fails_the_writing_at_thirty_seconds_and_its_late_answer_is_ignored() {
    let mut rig = Rig::new();
    rig.writer.slow();
    rig.listening_with(BONJOUR);
    rig.tap_and_end();
    assert_eq!(rig.writer.texts(), vec![BONJOUR_WRITTEN]);

    rig.at_ms(29_900);

    assert_eq!(
        rig.display.icon(),
        IconState::Dictating,
        "toujours en écriture"
    );
    assert_eq!(rig.display.panel(), PanelView::Hidden);

    rig.at_ms(30_000);

    assert_eq!(rig.display.icon(), IconState::Idle);
    assert_eq!(rig.display.panel(), PanelView::Notice(Notice::WriteFailed));
    let before = rig.display.log();

    rig.clock.set_ms(31_000);
    rig.writer.answer(WriteOutcome::Written);
    rig.pump();

    assert_eq!(rig.display.log(), before, "aucun second message");
    assert_eq!(rig.dictate.deadline(), Some(Moment::from_millis(33_000)));
}

// @spec dictee.ecrire.une-seule-frappe-par-dictee
#[test]
fn each_dictation_gives_the_writer_exactly_one_writing_in_one_block() {
    let mut rig = Rig::new();
    rig.listening_with(BONJOUR);
    rig.tap_and_end();
    rig.listening_with("Merci.");
    rig.tap_and_end();

    assert_eq!(rig.writer.texts(), vec![BONJOUR_WRITTEN, "Merci. "]);
    assert_eq!(
        rig.display
            .log()
            .iter()
            .filter(|shown| **shown == Shown::Icon(IconState::Idle))
            .count(),
        2,
        "deux dictées, chacune revenue au repos"
    );
}
