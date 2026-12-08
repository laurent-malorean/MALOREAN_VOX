//! `KeyboardLink` : arrêt d'une écriture expirée. Barrière des écritures, écritures retenues, confirmation, fin
//! forcée du lancement muet. Faux programme qui frappe (entrée en mémoire), heures données par le test.

use crate::support::{
    ChannelInput, channel_input, done, ending, next_line, no_ending, no_outcome, nothing_sent,
    outcome,
};
use application::ports::Moment;
use domain::writing::WriteOutcome;
use infrastructure::keyboard::link::{
    Ended, Generation, KeyboardLink, MAX_COMMAND_BYTES, StopOrder,
};
use std::io::{self, Write};
use std::sync::mpsc::Receiver;

/// Heure de l'ordre d'arrêt : 30 s après le début de l'écriture « Bonjour. ».
const EXPIRED_AT: u64 = 30_000;

fn at(millis: u64) -> Moment {
    Moment::from_millis(millis)
}

fn type_line(id: u64, text: &str) -> String {
    format!("{{\"type\":\"type\",\"id\":{id},\"text\":\"{text}\"}}\n")
}

fn stop_line(id: u64) -> String {
    format!("{{\"type\":\"stop\",\"id\":{id}}}\n")
}

/// Un lancement attaché, l'écriture « Bonjour. » (n° 1) envoyée puis expirée : son ordre d'arrêt est parti.
struct Expired {
    link: KeyboardLink,
    generation: Generation,
    received: Receiver<Vec<u8>>,
    bonjour: Receiver<WriteOutcome>,
}

fn expired_bonjour() -> Expired {
    expired_bonjour_with(no_ending())
}

fn expired_bonjour_with(end: impl FnOnce() + Send + 'static) -> Expired {
    let link = KeyboardLink::default();
    let (input, received) = channel_input();
    let generation = link.attach(input, end);
    let (writing, bonjour) = done();
    link.type_text("Bonjour. ", writing);
    assert_eq!(next_line(&received), type_line(1, "Bonjour. "));
    assert_eq!(link.stop_expired(at(EXPIRED_AT)), StopOrder::Sent);
    assert_eq!(next_line(&received), stop_line(1), "l'ordre d'arrêt part");
    Expired {
        link,
        generation,
        received,
        bonjour,
    }
}

// @spec dictee.arreter-une-ecriture-expiree.nouvelle-ecriture-attend
// @rule ecriture.jamais-apres-expiration
#[test]
fn a_new_writing_waits_for_the_confirmation_of_the_stop_then_leaves_once_with_a_greater_number() {
    let expired = expired_bonjour();
    let (writing, merci) = done();
    expired.link.type_text("Merci. ", writing);
    assert!(
        nothing_sent(&expired.received),
        "« Merci. » attend la confirmation"
    );
    assert!(no_outcome(&merci), "« Merci. » attend, sans échec");

    expired.link.stopped(expired.generation, 1);

    assert_eq!(next_line(&expired.received), type_line(2, "Merci. "));
    assert!(nothing_sent(&expired.received), "une seule fois");
    expired
        .link
        .complete(expired.generation, 2, WriteOutcome::Written);
    assert_eq!(outcome(&merci), WriteOutcome::Written);
    assert!(
        no_outcome(&expired.bonjour),
        "l'écriture expirée ne rend plus jamais rien"
    );
}

// @spec dictee.arreter-une-ecriture-expiree.programme-muet
// @rule ecriture.jamais-apres-expiration
#[test]
fn a_silent_program_is_ended_at_two_seconds_and_the_waiting_writing_goes_only_to_the_next_launch() {
    let (end, ended) = ending();
    let expired = expired_bonjour_with(end);
    let (writing, merci) = done();
    expired.link.type_text("Merci. ", writing);

    assert_eq!(
        expired.link.end_unconfirmed(at(EXPIRED_AT + 1_900)),
        Ended::NotYet
    );
    assert!(ended.try_recv().is_err(), "pas de fin forcée à 1,9 s");
    assert_eq!(
        expired.link.end_unconfirmed(at(EXPIRED_AT + 2_000)),
        Ended::Killed
    );
    assert_eq!(ended.try_recv(), Ok(()), "fin forcée à 2 s");
    assert_eq!(
        expired.link.end_unconfirmed(at(EXPIRED_AT + 3_000)),
        Ended::AlreadySettled
    );
    assert!(ended.try_recv().is_err(), "une seule fin forcée");
    expired.link.stopped(expired.generation, 1);
    assert!(
        nothing_sent(&expired.received),
        "rien ne part vers le lancement condamné, même après une confirmation tardive"
    );
    expired.link.fail_generation(expired.generation);
    assert!(
        no_outcome(&merci),
        "la fin du lancement condamné ne fait pas échouer « Merci. »"
    );

    let (next_input, next_received) = channel_input();
    let next = expired.link.attach(next_input, no_ending());

    assert_eq!(next_line(&next_received), type_line(2, "Merci. "));
    assert!(
        nothing_sent(&next_received),
        "« Merci. » une seule fois, « Bonjour. » jamais"
    );
    expired.link.complete(next, 2, WriteOutcome::Written);
    assert_eq!(outcome(&merci), WriteOutcome::Written);
}

// @spec dictee.arreter-une-ecriture-expiree.reponse-ancienne-ignoree
#[test]
fn a_reply_about_the_expired_writing_leaves_the_next_writing_going() {
    let expired = expired_bonjour();
    expired.link.stopped(expired.generation, 1);
    let (writing, merci) = done();
    expired.link.type_text("Merci. ", writing);
    assert_eq!(next_line(&expired.received), type_line(2, "Merci. "));

    expired
        .link
        .complete(expired.generation, 1, WriteOutcome::Written);
    expired
        .link
        .complete(expired.generation, 1, WriteOutcome::Failed);
    expired.link.stopped(expired.generation, 1);

    assert!(no_outcome(&merci), "« Merci. » continue");
    assert!(nothing_sent(&expired.received), "aucun ordre d'arrêt");
    expired
        .link
        .complete(expired.generation, 2, WriteOutcome::Written);
    assert_eq!(outcome(&merci), WriteOutcome::Written);
}

// @spec dictee.arreter-une-ecriture-expiree.reponse-ancienne-ignoree
#[test]
fn a_reply_or_the_end_of_the_ended_launch_leaves_the_writing_of_the_next_launch_going() {
    let expired = expired_bonjour();
    assert_eq!(
        expired.link.end_unconfirmed(at(EXPIRED_AT + 2_000)),
        Ended::Killed
    );
    let (next_input, next_received) = channel_input();
    let next = expired.link.attach(next_input, no_ending());
    let (writing, merci) = done();
    expired.link.type_text("Merci. ", writing);
    assert_eq!(next_line(&next_received), type_line(2, "Merci. "));

    expired.link.stopped(expired.generation, 1);
    expired
        .link
        .complete(expired.generation, 1, WriteOutcome::Failed);
    expired.link.fail_generation(expired.generation);

    assert!(no_outcome(&merci), "« Merci. » continue");
    assert!(nothing_sent(&next_received), "aucun ordre d'arrêt");
    expired.link.complete(next, 2, WriteOutcome::Written);
    assert_eq!(outcome(&merci), WriteOutcome::Written);
}

// @spec dictee.arreter-une-ecriture-expiree.confirmation-en-double
#[test]
fn of_two_answers_about_the_expired_writing_only_the_first_counts() {
    type Answer = fn(&KeyboardLink, Generation);
    let confirm: Answer = |link, generation| link.stopped(generation, 1);
    let finish: Answer = |link, generation| link.complete(generation, 1, WriteOutcome::Written);
    for (case, first, second) in [
        ("confirmation puis fin", confirm, finish),
        ("fin puis confirmation", finish, confirm),
        ("deux confirmations", confirm, confirm),
    ] {
        let (end, ended) = ending();
        let expired = expired_bonjour_with(end);
        let (writing, merci) = done();
        expired.link.type_text("Merci. ", writing);

        first(&expired.link, expired.generation);
        assert_eq!(
            next_line(&expired.received),
            type_line(2, "Merci. "),
            "{case}"
        );
        second(&expired.link, expired.generation);

        assert!(
            nothing_sent(&expired.received),
            "{case} : pas d'envoi de plus"
        );
        assert!(no_outcome(&merci), "{case} : « Merci. » continue");
        assert!(no_outcome(&expired.bonjour), "{case} : aucun message");
        assert_eq!(
            expired.link.end_unconfirmed(at(EXPIRED_AT + 2_000)),
            Ended::AlreadySettled,
            "{case} : l'arrêt est réglé"
        );
        assert!(ended.try_recv().is_err(), "{case} : aucune fin forcée");
        let (next, salut) = done();
        expired
            .link
            .complete(expired.generation, 2, WriteOutcome::Written);
        expired.link.type_text("Salut. ", next);
        assert_eq!(
            next_line(&expired.received),
            type_line(3, "Salut. "),
            "{case} : l'écriture suivante part aussitôt"
        );
        assert_eq!(outcome(&merci), WriteOutcome::Written, "{case}");
        assert!(no_outcome(&salut), "{case}");
    }
}

// @spec dictee.arreter-une-ecriture-expiree.reponse-avant-expiration
#[test]
fn a_writing_that_answered_before_thirty_seconds_gets_no_stop_order_and_the_next_one_leaves_at_once()
 {
    for answer in [
        WriteOutcome::Written,
        WriteOutcome::SecureInput,
        WriteOutcome::Failed,
        WriteOutcome::Interrupted,
    ] {
        let link = KeyboardLink::default();
        let (input, received) = channel_input();
        let generation = link.attach(input, no_ending());
        let (writing, bonjour) = done();
        link.type_text("Bonjour. ", writing);
        assert_eq!(next_line(&received), type_line(1, "Bonjour. "));
        link.complete(generation, 1, answer);
        assert_eq!(outcome(&bonjour), answer);

        assert_eq!(
            link.stop_expired(at(EXPIRED_AT)),
            StopOrder::Nothing,
            "{answer:?}"
        );

        let (next, _merci) = done();
        link.type_text("Merci. ", next);
        assert_eq!(
            next_line(&received),
            type_line(2, "Merci. "),
            "{answer:?} : aucun ordre d'arrêt, « Merci. » part aussitôt"
        );
    }
}

// @spec dictee.arreter-une-ecriture-expiree.deja-finie
#[test]
fn the_end_of_the_expired_writing_received_after_its_stop_order_is_its_confirmation() {
    let expired = expired_bonjour();
    let (writing, merci) = done();
    expired.link.type_text("Merci. ", writing);

    expired
        .link
        .complete(expired.generation, 1, WriteOutcome::Written);

    assert_eq!(next_line(&expired.received), type_line(2, "Merci. "));
    assert!(
        no_outcome(&expired.bonjour),
        "la fin de l'écriture expirée n'est plus rendue"
    );
    assert!(no_outcome(&merci));
}

// @spec dictee.arreter-une-ecriture-expiree.relance-epuisee
#[test]
fn without_a_new_launch_the_waiting_writing_never_leaves_even_after_a_late_confirmation() {
    let (end, ended) = ending();
    let expired = expired_bonjour_with(end);
    let (writing, merci) = done();
    expired.link.type_text("Merci. ", writing);
    assert_eq!(
        expired.link.end_unconfirmed(at(EXPIRED_AT + 2_000)),
        Ended::Killed
    );
    assert_eq!(ended.try_recv(), Ok(()));
    expired.link.fail_generation(expired.generation);

    // Aucune relance (épuisée, ou ratée) : « Merci. » expire à ses propres 30 s.
    assert_eq!(
        expired.link.stop_expired(at(EXPIRED_AT + 40_000)),
        StopOrder::Dropped
    );
    expired.link.stopped(expired.generation, 1);
    let (next_input, next_received) = channel_input();
    expired.link.attach(next_input, no_ending());

    assert!(
        nothing_sent(&expired.received),
        "rien vers le lancement terminé"
    );
    assert!(
        nothing_sent(&next_received),
        "ni « Bonjour. » ni « Merci. » vers un lancement suivant"
    );
    assert!(
        no_outcome(&merci),
        "« Merci. » ne rend plus rien : son échec est celui de son délai"
    );
}

// @spec dictee.arreter-une-ecriture-expiree.relance-epuisee
#[test]
fn a_waiting_writing_that_expires_is_dropped_and_never_sent() {
    let expired = expired_bonjour();
    let (writing, merci) = done();
    expired.link.type_text("Merci. ", writing);
    assert_eq!(
        expired.link.stop_expired(at(EXPIRED_AT + 30_000)),
        StopOrder::Dropped
    );

    expired.link.stopped(expired.generation, 1);

    assert!(nothing_sent(&expired.received), "« Merci. » ne part jamais");
    assert!(no_outcome(&merci));
}

#[test]
fn a_launch_that_ends_during_the_stop_lets_the_waiting_writing_go_to_the_next_launch() {
    let expired = expired_bonjour();
    let (writing, merci) = done();
    expired.link.type_text("Merci. ", writing);

    expired.link.fail_generation(expired.generation);

    assert!(no_outcome(&merci), "« Merci. » attend la relance");
    assert_eq!(
        expired.link.end_unconfirmed(at(EXPIRED_AT + 2_000)),
        Ended::AlreadySettled
    );
    let (next_input, next_received) = channel_input();
    expired.link.attach(next_input, no_ending());
    assert_eq!(next_line(&next_received), type_line(2, "Merci. "));
}

#[test]
fn an_expired_writing_already_failed_with_its_launch_gets_no_stop_order() {
    let link = KeyboardLink::default();
    let (input, received) = channel_input();
    let generation = link.attach(input, no_ending());
    let (writing, bonjour) = done();
    link.type_text("Bonjour. ", writing);
    assert_eq!(next_line(&received), type_line(1, "Bonjour. "));
    link.fail_generation(generation);
    assert_eq!(outcome(&bonjour), WriteOutcome::Failed);

    assert_eq!(link.stop_expired(at(EXPIRED_AT)), StopOrder::Nothing);
    assert_eq!(
        link.end_unconfirmed(at(EXPIRED_AT + 2_000)),
        Ended::AlreadySettled
    );
}

#[test]
fn an_expired_writing_of_a_detached_launch_is_forgotten_without_stop_order() {
    let link = KeyboardLink::default();
    let (old_input, old_received) = channel_input();
    link.attach(old_input, no_ending());
    let (writing, bonjour) = done();
    link.type_text("Bonjour. ", writing);
    assert_eq!(next_line(&old_received), type_line(1, "Bonjour. "));
    let (new_input, new_received) = channel_input();
    let new = link.attach(new_input, no_ending());

    assert_eq!(link.stop_expired(at(EXPIRED_AT)), StopOrder::Nothing);

    assert!(nothing_sent(&new_received), "aucun ordre d'arrêt");
    let (next, merci) = done();
    link.type_text("Merci. ", next);
    assert_eq!(next_line(&new_received), type_line(2, "Merci. "));
    link.complete(new, 2, WriteOutcome::Written);
    assert_eq!(outcome(&merci), WriteOutcome::Written);
    assert!(no_outcome(&bonjour), "l'écriture expirée ne rend plus rien");
}

/// Entrée qui accepte la première ligne puis refuse tout.
#[derive(Debug)]
struct RefusesAfterFirst(Option<ChannelInput>);

impl Write for RefusesAfterFirst {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        match self.0.take() {
            Some(mut first) => first.write(bytes),
            None => Err(io::Error::from(io::ErrorKind::BrokenPipe)),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn a_stop_order_the_pipe_refuses_is_no_confirmation_and_the_launch_is_ended_at_two_seconds() {
    let link = KeyboardLink::default();
    let (input, received) = channel_input();
    let (end, ended) = ending();
    link.attach(RefusesAfterFirst(Some(input)), end);
    let (writing, _bonjour) = done();
    link.type_text("Bonjour. ", writing);
    assert_eq!(next_line(&received), type_line(1, "Bonjour. "));
    assert_eq!(link.stop_expired(at(EXPIRED_AT)), StopOrder::Sent);
    let (next, merci) = done();
    link.type_text("Merci. ", next);

    assert!(
        no_outcome(&merci),
        "« Merci. » attend toujours : sans ordre écrit, pas de confirmation"
    );
    assert_eq!(link.end_unconfirmed(at(EXPIRED_AT + 2_000)), Ended::Killed);
    assert_eq!(ended.try_recv(), Ok(()));
}

#[test]
fn the_debug_view_shows_the_gate_and_never_the_held_text() {
    let expired = expired_bonjour();
    let (writing, _merci) = done();
    expired.link.type_text("Mot secret dicté. ", writing);
    let view = format!("{:?}", expired.link);
    assert!(view.contains("Stopping"), "{view}");
    assert!(view.contains("held: 1"), "{view}");
    assert!(
        !view.contains("secret"),
        "le texte n'apparaît jamais : {view}"
    );
}

#[test]
fn a_launch_detached_during_the_stop_is_not_ended_again_and_the_waiting_writing_goes_to_the_next_launch()
 {
    let (end, ended) = ending();
    let expired = expired_bonjour_with(end);
    let (writing, merci) = done();
    expired.link.type_text("Merci. ", writing);
    expired.link.detach();

    assert_eq!(
        expired.link.end_unconfirmed(at(EXPIRED_AT + 2_000)),
        Ended::AlreadySettled
    );

    assert!(
        ended.try_recv().is_err(),
        "un lancement détaché n'est pas terminé par le lien"
    );
    expired.link.stopped(expired.generation, 1);
    assert!(
        nothing_sent(&expired.received),
        "rien vers le lancement détaché"
    );
    assert!(no_outcome(&merci), "« Merci. » attend la relance");
    let (next_input, next_received) = channel_input();
    expired.link.attach(next_input, no_ending());
    assert_eq!(next_line(&next_received), type_line(2, "Merci. "));
}

#[test]
fn a_waiting_writing_too_long_to_send_fails_when_the_gate_opens_and_sends_nothing() {
    let expired = expired_bonjour();
    let (writing, too_long) = done();
    expired
        .link
        .type_text(&"a".repeat(MAX_COMMAND_BYTES + 1), writing);

    expired.link.stopped(expired.generation, 1);

    assert_eq!(outcome(&too_long), WriteOutcome::Failed);
    assert!(nothing_sent(&expired.received));
    assert_eq!(
        expired.link.stop_expired(at(EXPIRED_AT + 30_000)),
        StopOrder::Nothing,
        "une écriture déjà rendue n'a pas d'ordre d'arrêt"
    );
}

#[test]
fn writings_held_during_the_stop_leave_in_their_order_of_arrival() {
    let expired = expired_bonjour();
    let (merci, merci_outcome) = done();
    let (salut, salut_outcome) = done();
    expired.link.type_text("Merci. ", merci);
    expired.link.type_text("Salut. ", salut);

    expired.link.stopped(expired.generation, 1);

    assert_eq!(next_line(&expired.received), type_line(2, "Merci. "));
    assert_eq!(next_line(&expired.received), type_line(3, "Salut. "));
    assert_eq!(
        expired.link.stop_expired(at(EXPIRED_AT + 30_000)),
        StopOrder::Sent,
        "l'ordre d'arrêt vise la dernière écriture remise"
    );
    assert_eq!(next_line(&expired.received), stop_line(3));
    expired
        .link
        .complete(expired.generation, 2, WriteOutcome::Written);
    assert_eq!(outcome(&merci_outcome), WriteOutcome::Written);
    assert!(no_outcome(&salut_outcome));
}

#[test]
fn the_end_of_an_older_launch_does_not_open_the_gate() {
    let link = KeyboardLink::default();
    let (old_input, _old_received) = channel_input();
    let old = link.attach(old_input, no_ending());
    let (input, received) = channel_input();
    let generation = link.attach(input, no_ending());
    let (bonjour, _bonjour_outcome) = done();
    link.type_text("Bonjour. ", bonjour);
    assert_eq!(next_line(&received), type_line(1, "Bonjour. "));
    assert_eq!(link.stop_expired(at(EXPIRED_AT)), StopOrder::Sent);
    assert_eq!(next_line(&received), stop_line(1));
    let (merci, _merci_outcome) = done();
    link.type_text("Merci. ", merci);

    link.fail_generation(old);

    assert!(nothing_sent(&received), "« Merci. » attend toujours");
    link.stopped(generation, 1);
    assert_eq!(next_line(&received), type_line(2, "Merci. "));
}
