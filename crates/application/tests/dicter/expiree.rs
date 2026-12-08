//! Arrêt d'une écriture expirée (`dictee.arreter-une-ecriture-expiree`), côté cas d'usage : à 30 s sans réponse,
//! l'écrivain reçoit l'ordre d'arrêt de l'écriture, une seule fois ; une écriture qui a répondu avant n'en reçoit
//! jamais.

use crate::support::{BONJOUR, BONJOUR_WRITTEN, Rig};
use domain::dictation::{IconState, Notice, PanelView};
use domain::writing::WriteOutcome;

// @spec dictee.arreter-une-ecriture-expiree.ordre-d-arret
#[test]
fn a_silent_writer_receives_the_stop_order_once_at_thirty_seconds_and_its_confirmation_changes_nothing()
 {
    let mut rig = Rig::new();
    rig.writer.slow();
    rig.listening_with(BONJOUR);
    rig.tap_and_end();

    rig.at_ms(29_900);
    assert!(rig.writer.stops_ms().is_empty(), "pas à 29,9 s");

    rig.at_ms(30_000);

    assert_eq!(rig.writer.stops_ms(), vec![30_000]);
    assert_eq!(rig.display.icon(), IconState::Idle);
    assert_eq!(rig.display.panel(), PanelView::Notice(Notice::WriteFailed));
    rig.at_ms(31_000);
    rig.at_ms(33_000);
    rig.at_ms(60_000);
    assert_eq!(rig.writer.stops_ms(), vec![30_000], "une seule fois");

    let before = rig.display.log();
    rig.clock.set_ms(61_000);
    rig.writer.answer(WriteOutcome::Written);
    rig.pump();

    assert_eq!(rig.display.log(), before, "la confirmation ne montre rien");
    assert_eq!(rig.dictate.deadline(), None, "l'état ne change pas");
}

// @spec dictee.arreter-une-ecriture-expiree.reponse-avant-expiration
#[test]
fn a_writing_answered_before_thirty_seconds_never_receives_the_stop_order_and_the_next_one_goes_at_once()
 {
    for outcome in [
        WriteOutcome::Written,
        WriteOutcome::SecureInput,
        WriteOutcome::Failed,
        WriteOutcome::Interrupted,
    ] {
        let mut rig = Rig::new();
        rig.writer.slow();
        rig.listening_with(BONJOUR);
        rig.tap_and_end();

        rig.clock.set_ms(29_900);
        rig.writer.answer(outcome);
        rig.pump();
        for ms in [30_000, 31_000, 35_000, 40_000] {
            rig.at_ms(ms);
        }

        assert!(rig.writer.stops_ms().is_empty(), "{outcome:?}");

        rig.listening_with("Merci.");
        rig.tap_and_end();

        assert_eq!(
            rig.writer.texts(),
            vec![BONJOUR_WRITTEN, "Merci. "],
            "{outcome:?} : l'écriture suivante part sans attendre"
        );
    }
}

// @spec dictee.arreter-une-ecriture-expiree.reponse-ancienne-ignoree
#[test]
fn a_reply_about_the_expired_writing_leaves_the_writing_of_the_next_dictation_going() {
    for outcome in [
        WriteOutcome::Written,
        WriteOutcome::SecureInput,
        WriteOutcome::Failed,
        WriteOutcome::Interrupted,
    ] {
        let mut rig = Rig::new();
        rig.writer.slow();
        rig.listening_with(BONJOUR);
        rig.tap_and_end();
        rig.at_ms(30_000);
        assert_eq!(rig.writer.stops_ms(), vec![30_000], "« Bonjour. » arrêtée");
        rig.at_ms(33_000);
        rig.listening_with("Merci.");
        rig.tap_and_end();
        assert_eq!(rig.writer.texts(), vec![BONJOUR_WRITTEN, "Merci. "]);
        assert_eq!(
            rig.display.icon(),
            IconState::Dictating,
            "« Merci. » en cours"
        );
        let before = rig.display.log();
        let deadline = rig.dictate.deadline();

        rig.writer.answer_oldest(outcome);
        rig.pump();

        assert_eq!(
            rig.display.icon(),
            IconState::Dictating,
            "{outcome:?} : la dictée reste en écriture"
        );
        assert_eq!(rig.display.log(), before, "{outcome:?} : aucun message");
        assert_eq!(
            rig.dictate.deadline(),
            deadline,
            "{outcome:?} : l'état ne change pas"
        );

        rig.writer.answer(WriteOutcome::Written);
        rig.pump();
        assert_eq!(
            rig.display.icon(),
            IconState::Idle,
            "{outcome:?} : la fin de « Merci. » finit la dictée"
        );
        assert_eq!(
            rig.display.panel(),
            PanelView::Hidden,
            "{outcome:?} : « Merci. » écrite, sans message"
        );
    }
}
