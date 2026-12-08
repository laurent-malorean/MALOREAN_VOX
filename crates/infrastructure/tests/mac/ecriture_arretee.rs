//! Niveau 3 : l'arrêt d'une écriture par le vrai `vox-clavier` (`dictee.arreter-une-ecriture-expiree`), son registre
//! des commandes (numéros, ordres d'arrêt), et la fin du programme pendant la frappe (`dictee.ecrire`). La plupart des
//! critères pilotent `vox-clavier` par ses commandes brutes (`RawTypist`) : les réponses du contrat se lisent telles
//! quelles, et les commandes mal formées s'écrivent. L'écoute intacte passe par le lien de l'application (`Typist`),
//! la fin du programme pendant la frappe par la dictée assemblée (`assemblee`).

use crate::assemblee::{Shown, WRITING_LIMIT};
use crate::ecriture::{long_text, notice, real_dictation};
use crate::support::{Line, RawTypist, Simulator, TypingObserver, Typist, collect_events};
use crate::{tap, toggles};
use application::ports::Clock;
use domain::dictation::{IconState, Notice};
use domain::shortcut::DEFAULT_SHORTCUT;
use domain::writing::{STOP_CONFIRM_TIMEOUT, WriteOutcome};
use infrastructure::system_clock::SystemClock;
use serde_json::{Value, json};
use std::process::Command;
use std::time::Duration;

fn typed(id: u64, outcome: &str) -> Value {
    json!({"type": "typed", "id": id, "outcome": outcome})
}

fn stopped(id: u64) -> Value {
    json!({"type": "stopped", "id": id})
}

/// `got` est un début non vide de `whole`, plus court que lui.
fn assert_strict_beginning(got: &str, whole: &str) {
    assert!(!got.is_empty(), "le premier morceau a été reçu");
    assert!(
        whole.starts_with(got),
        "un début du texte, dans l'ordre ({} caractères)",
        got.chars().count()
    );
    assert!(got.len() < whole.len(), "plus court que le texte entier");
}

// @spec dictee.arreter-une-ecriture-expiree.pas-commencee
// @rule ecriture.jamais-apres-expiration
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn a_writing_stopped_before_it_began_is_never_typed() {
    let text = long_text();
    let mut simulator = Simulator::with_target("texte");
    let mut typist = RawTypist::start();
    typist.send_type(1, &text);
    typist.send_type(2, "Merci.");
    typist.send_stop(2);

    assert_eq!(typist.reply(), stopped(2), "arrêt de la deuxième confirmé");
    assert_eq!(typist.reply(), typed(1, "written"), "fin de la première");
    assert_eq!(
        typist.reply_within(Duration::from_secs(1)),
        None,
        "aucune autre réponse"
    );
    let report = simulator.report();
    simulator.finish();
    assert_eq!(report.texte, format!("{text} "), "la première seule");
    assert!(!report.recues.contains("Merci"), "jamais « Merci. »");
}

// @spec dictee.arreter-une-ecriture-expiree.en-cours
// @rule ecriture.jamais-apres-expiration
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn a_writing_stopped_while_typing_stops_before_its_next_chunk() {
    let text = long_text();
    let observer = TypingObserver::start();
    let mut simulator = Simulator::with_target("texte");
    let mut typist = RawTypist::start();
    typist.send_type(1, &text);
    observer.wait_first_key();
    typist.send_stop(1);

    assert_eq!(typist.reply(), stopped(1), "arrêt confirmé");
    assert_eq!(typist.reply_within(Duration::from_secs(1)), None);
    let at_one_second = simulator.report();
    assert_eq!(typist.reply_within(Duration::from_secs(2)), None);
    let at_three_seconds = simulator.report();
    simulator.finish();
    assert_strict_beginning(&at_one_second.texte, &format!("{text} "));
    assert_eq!(
        at_three_seconds.texte, at_one_second.texte,
        "plus rien entre 1 s et 3 s après la confirmation"
    );
}

// @spec dictee.arreter-une-ecriture-expiree.deja-finie
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn a_stop_order_for_a_finished_writing_types_nothing_and_gets_no_reply() {
    let mut simulator = Simulator::with_target("texte");
    let mut typist = RawTypist::start();
    typist.send_type(1, "Bonjour.");
    assert_eq!(typist.reply(), typed(1, "written"));

    typist.send_stop(1);

    assert_eq!(
        typist.reply_within(Duration::from_secs(2)),
        None,
        "aucune autre réponse"
    );
    let report = simulator.report();
    simulator.finish();
    assert_eq!(report.recues, "Bonjour. ", "rien de frappé en plus");
}

// @spec dictee.arreter-une-ecriture-expiree.numero-deja-recu
// @rule ecriture.jamais-apres-expiration
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn a_number_already_received_is_never_typed() {
    let mut simulator = Simulator::with_target("texte");
    let mut typist = RawTypist::start();
    typist.send_type(3, "Bonjour.");
    assert_eq!(typist.reply(), typed(3, "written"));

    typist.send_type(3, "Bonjour.");
    typist.send_type(3, "Merci.");
    typist.send_type(2, "Salut.");
    // Témoin : une écriture de numéro plus grand, envoyée après les trois ; sa réponse vient seule.
    typist.send_type(4, "Fin.");

    assert_eq!(
        typist.reply(),
        typed(4, "written"),
        "aucune réponse pour 3, 3 et 2"
    );
    let report = simulator.report();
    simulator.finish();
    assert_eq!(
        report.recues, "Bonjour. Fin. ",
        "« Bonjour. » une seule fois"
    );
}

// @spec dictee.arreter-une-ecriture-expiree.ordre-d-arret-illisible
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn illegible_stop_orders_do_not_stop_the_writing() {
    let text = long_text();
    let observer = TypingObserver::start();
    let mut simulator = Simulator::with_target("texte");
    let mut typist = RawTypist::start();
    typist.send_type(1, &text);
    observer.wait_first_key();

    for order in [
        r#"{"type":"stop"}"#,
        r#"{"type":"stop","id":"1"}"#,
        r#"{"type":"stop","id":-1}"#,
        r#"{"type":"stop","id":1.5}"#,
        r#"{"type":"stop","id":1.0}"#,
        r#"{"type":"stop","id":true}"#,
        r#"{"type":"stop","id":99}"#,
    ] {
        typist.send(order);
    }

    assert_eq!(typist.reply(), typed(1, "written"), "fin de l'écriture");
    typist.send_type(2, "Merci.");
    assert_eq!(
        typist.reply(),
        typed(2, "written"),
        "le programme tourne toujours"
    );
    let report = simulator.report();
    simulator.finish();
    assert_eq!(report.texte, format!("{text} Merci. "));
}

// @spec dictee.arreter-une-ecriture-expiree.numero-apres-relance
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn the_numbers_start_again_with_each_launch() {
    let mut simulator = Simulator::with_target("texte");
    let mut first = RawTypist::start();
    first.send_type(5, "Salut.");
    assert_eq!(first.reply(), typed(5, "written"));
    first.kill();

    let mut second = RawTypist::start();
    second.send_type(1, "Bonjour.");

    assert_eq!(second.reply(), typed(1, "written"));
    let report = simulator.report();
    simulator.finish();
    assert_eq!(report.recues, "Salut. Bonjour. ");
}

// @spec dictee.arreter-une-ecriture-expiree.fermeture-de-l-application
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn closing_the_input_ends_the_program_and_the_typing_at_once() {
    let text = long_text();
    let observer = TypingObserver::start();
    let mut simulator = Simulator::with_target("texte");
    let mut typist = RawTypist::start();
    typist.send_type(1, &text);
    observer.wait_first_key();

    let ended = typist.close_and_wait_exit(Duration::from_secs(2));

    simulator.play(&[Line::wait(1_000)]);
    let at_one_second = simulator.report();
    simulator.play(&[Line::wait(2_000)]);
    let at_three_seconds = simulator.report();
    simulator.finish();
    assert!(ended.is_some(), "programme terminé en moins de 2 s");
    assert_strict_beginning(&at_one_second.texte, &format!("{text} "));
    assert_eq!(
        at_three_seconds.texte, at_one_second.texte,
        "aucune reprise entre 1 s et 3 s après la fin"
    );
}

// @spec dictee.arreter-une-ecriture-expiree.ecoute-intacte
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn a_confirmed_stop_keeps_the_program_and_its_listening() {
    let text = long_text();
    let observer = TypingObserver::start();
    let mut simulator = Simulator::with_target("texte");
    let typist = Typist::start();
    let process = typist.process_id();
    let _expired = typist.write(&text);
    observer.wait_first_key();

    typist.stop_expired();
    // L'écriture suivante attend la confirmation de l'arrêt ; sans elle, le programme serait terminé à 2 s et rien ne
    // la ferait partir (aucune relance ici).
    let next = typist.write("Merci.");

    assert_eq!(
        next.recv_timeout(STOP_CONFIRM_TIMEOUT),
        Ok(WriteOutcome::Written),
        "arrêt confirmé en moins de 2 s, puis « Merci. » écrit"
    );
    assert_eq!(
        typist.process_id(),
        process,
        "même programme, ni terminé ni relancé"
    );
    simulator.play(&tap(54, "cmd-right"));
    let events = collect_events(typist.signals());
    let report = simulator.report();
    simulator.finish();
    assert_eq!(
        toggles(DEFAULT_SHORTCUT, &events).len(),
        1,
        "le tapotement est vu : {events:?}"
    );
    let typed_text = report
        .texte
        .strip_suffix("Merci. ")
        .unwrap_or_else(|| panic!("« Merci. » en dernier : {:?}", report.texte));
    assert_strict_beginning(typed_text, &format!("{text} "));
}

// @spec dictee.ecrire.programme-du-clavier-termine-pendant-la-frappe
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn a_typing_program_killed_while_typing_never_types_the_rest() {
    let text = long_text();
    let observer = TypingObserver::start();
    let mut simulator = Simulator::with_target("texte");
    let (dictation, keyboard) = real_dictation(&text);
    dictation.start_listening();
    let clock = SystemClock::new();
    let started = clock.now();
    dictation.requests.stop();
    observer.wait_first_key();

    let killed = Command::new("kill")
        .args(["-9", &keyboard.to_string()])
        .status()
        .expect("kill");
    assert!(killed.success());

    let shown = dictation.wait_for(&Shown::Icon(IconState::Idle), WRITING_LIMIT);
    let idle_after = clock.now().since(started);
    let relaunched = dictation
        .keyboard_started
        .recv_timeout(Duration::from_secs(10))
        .expect("programme relancé");
    let at_relaunch = simulator.report();
    simulator.play(&[Line::wait(2_000)]);
    let later = simulator.report();
    assert!(
        shown.contains(&notice(Notice::WriteFailed)),
        "message « Le texte n'a pas pu être écrit. » : {shown:?}"
    );
    assert!(idle_after <= WRITING_LIMIT, "au repos au plus tard à 30 s");
    assert_ne!(relaunched, keyboard, "nouveau lancement");
    assert_strict_beginning(&at_relaunch.texte, &format!("{text} "));
    assert_eq!(later.texte, at_relaunch.texte, "jamais la suite");
    // L'application tourne toujours : une nouvelle dictée démarre.
    dictation.start_listening();
    simulator.finish();
}
