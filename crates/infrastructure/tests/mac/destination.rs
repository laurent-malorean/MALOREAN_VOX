//! Niveau 3 : la destination d'une écriture (`dictee.ecrire-vers-la-destination`) et la saisie sécurisée relue
//! pendant la frappe (`dictee.refuser-en-saisie-securisee`), par le vrai `vox-clavier` vers l'application cible. La
//! dictée est assemblée (`assemblee`) : le message montré vient du vrai chemin, de la réponse de `vox-clavier` jusqu'au
//! cas d'usage. Les lectures de l'application au premier plan et de la saisie sécurisée sont remplacées, quand le
//! critère le dit, par les coutures de test de `vox-clavier` (`--test-frontmost-from`, `--test-secure-input-from`),
//! qui ne peuvent que restreindre la frappe.

use crate::assemblee::{Assembled, Shown, WRITING_LIMIT, engine_fixing, engine_fixing_in_turn};
use crate::ecriture::long_text;
use crate::support::{Report, Simulator, TypingObserver, keyboard_with, line, record_measure};
use application::ports::Clock;
use domain::dictation::{IconState, Notice, PanelView};
use infrastructure::engine::swift_transcriber::SwiftTranscriber;
use infrastructure::keyboard::swift_secure_input::SwiftSecureInput;
use infrastructure::system_clock::SystemClock;

/// La dictée assemblée avec l'écrivain et la saisie sécurisée réels, `vox-clavier` lancé avec les arguments de test
/// `args`, le moteur `engine`.
fn dictation_with(args: &[&str], engine: SwiftTranscriber) -> Assembled {
    Assembled::start_with(
        keyboard_with(args),
        engine,
        |keyboard| Box::new(keyboard.text_writer()),
        Box::new(SwiftSecureInput::vox_clavier()),
    )
    .0
}

/// Les messages montrés dans le panneau d'écoute, dans l'ordre.
fn notices(shown: &[Shown]) -> Vec<Notice> {
    shown
        .iter()
        .filter_map(|shown| match shown {
            Shown::Panel(PanelView::Notice(notice)) => Some(*notice),
            _ => None,
        })
        .collect()
}

/// Une dictée qui fixe `recognized` s'arrête, `vox-clavier` lancé avec `args`, l'application cible « texte » au
/// premier plan : son relevé et ce qui a été montré jusqu'au retour au repos.
fn dictated_with(args: &[&str], recognized: &str) -> (Report, Vec<Shown>) {
    let mut simulator = Simulator::with_target("texte");
    let dictation = dictation_with(args, engine_fixing(recognized));
    dictation.start_listening();
    let clock = SystemClock::new();
    let started = clock.now();
    let shown = dictation.stop_and_wait_idle();
    record_measure(
        "frappe-sure-durees.txt",
        &format!(
            "{} caractères : {} ms de l'arrêt au repos",
            recognized.chars().count(),
            clock.now().since(started).as_millis()
        ),
    );
    let report = simulator.report();
    simulator.finish();
    (report, shown)
}

/// Texte de `n` caractères du plan de base (une unité UTF-16 chacun), des chiffres qui se suivent.
fn basic_text(n: usize) -> String {
    "0123456789".chars().cycle().take(n).collect()
}

/// Les `n` premiers caractères de `text`.
fn first_chars(text: &str, n: usize) -> String {
    text.chars().take(n).collect()
}

/// `got` est un début de `whole` plus court que lui (« un début du texte seulement »).
pub(crate) fn assert_strict_beginning(got: &str, whole: &str, what: &str) {
    assert!(
        whole.starts_with(got),
        "{what} : un début du texte, dans l'ordre ({} caractères reçus)",
        got.chars().count()
    );
    assert!(
        got.len() < whole.len(),
        "{what} : plus court que le texte entier"
    );
}

// @spec dictee.ecrire-vers-la-destination.sans-changement
// @rule ecriture.jamais-hors-de-la-destination
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn a_writing_without_any_change_of_application_reaches_the_target_whole_without_message() {
    let text = long_text();
    let (report, shown) = dictated_with(&[], &text);
    assert_eq!(report.texte, format!("{text} "), "les 2 000 caractères");
    assert_eq!(notices(&shown), Vec::<Notice>::new(), "aucun message");
}

// @spec dictee.ecrire-vers-la-destination.illisible-au-debut
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn a_destination_unreadable_at_the_start_types_nothing_and_shows_the_write_message() {
    let (report, shown) = dictated_with(&["--test-frontmost-from", "0:unreadable"], "Bonjour.");
    assert_eq!(report.recues, "", "l'application cible ne reçoit rien");
    assert_eq!(notices(&shown), vec![Notice::WriteFailed]);
}

// @spec dictee.ecrire-vers-la-destination.illisible-pendant-l-ecriture
// @rule ecriture.jamais-hors-de-la-destination
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn a_destination_unreadable_from_the_third_chunk_stops_after_forty_characters() {
    let text = basic_text(100);
    let (report, shown) = dictated_with(&["--test-frontmost-from", "3:unreadable"], &text);
    assert_eq!(
        report.texte,
        first_chars(&text, 40),
        "les deux premiers morceaux"
    );
    assert_eq!(report.recues, first_chars(&text, 40), "rien d'autre");
    assert_eq!(notices(&shown), vec![Notice::WriteInterrupted]);
}

// @spec dictee.ecrire-vers-la-destination.changement-avant-le-premier-morceau
// @rule ecriture.jamais-hors-de-la-destination
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn another_application_before_the_first_chunk_types_nothing_and_shows_the_interrupted_message() {
    let (report, shown) = dictated_with(&["--test-frontmost-from", "1:other"], "Bonjour.");
    assert_eq!(report.recues, "", "aucun caractère");
    assert_eq!(
        notices(&shown),
        vec![Notice::WriteInterrupted],
        "« Écriture interrompue », pas « Le texte n'a pas pu être écrit. »"
    );
}

// @spec dictee.ecrire-vers-la-destination.limite-d-un-morceau
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn a_destination_unreadable_from_the_second_chunk_stops_exactly_at_the_chunk_limit() {
    let args = ["--test-frontmost-from", "2:unreadable"];
    let nineteen = basic_text(19);
    let (report, shown) = dictated_with(&args, &nineteen);
    assert_eq!(report.texte, format!("{nineteen} "), "un seul morceau");
    assert_eq!(notices(&shown), Vec::<Notice>::new(), "aucun message");

    let twenty = basic_text(20);
    let (report, shown) = dictated_with(&args, &twenty);
    assert_eq!(report.texte, twenty, "les 20 premiers caractères");
    assert_eq!(report.recues, twenty, "rien d'autre");
    assert_eq!(notices(&shown), vec![Notice::WriteInterrupted]);
}

// @spec dictee.ecrire-vers-la-destination.interruption-sans-emoji-coupe
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn an_interruption_at_every_chunk_never_cuts_an_emoji() {
    let pattern = format!("{}😀", "a".repeat(19));
    let text = pattern.repeat(5);
    for recognized in [text.clone(), format!("a{text}")] {
        let written = format!("{recognized} ");
        let mut before = String::new();
        let mut whole = false;
        // Chaque morceau fait au plus 20 unités UTF-16 : le texte écrit en compte au plus autant que de morceaux.
        for k in 1..=written.encode_utf16().count() + 1 {
            let from = format!("{k}:unreadable");
            let (report, shown) = dictated_with(&["--test-frontmost-from", &from], &recognized);
            let got = report.texte;
            assert!(
                !got.contains('\u{fffd}'),
                "k = {k} : aucun caractère de remplacement"
            );
            assert!(
                written.starts_with(&got),
                "k = {k} : un début exact du texte écrit : {got:?}"
            );
            if k == 1 {
                assert_eq!(got, "", "k = 1 : rien avant le premier morceau");
            } else {
                let added = got.encode_utf16().count() - before.encode_utf16().count();
                assert!(
                    (1..=20).contains(&added),
                    "k = {k} : un morceau de plus, de 20 unités au plus ({added})"
                );
            }
            if got == written {
                assert_eq!(
                    notices(&shown),
                    Vec::<Notice>::new(),
                    "k = {k} : après le dernier morceau, aucun message"
                );
                whole = true;
                break;
            }
            assert_eq!(notices(&shown), vec![Notice::WriteInterrupted], "k = {k}");
            before = got;
        }
        assert!(
            whole,
            "le texte entier, une fois k après le dernier morceau"
        );
    }
}

/// Une dictée du texte long vers l'application cible A, pendant laquelle `during` agit dès que la frappe a commencé ;
/// rend ce qui a été montré jusqu'au retour au repos.
fn long_dictation_while(
    simulator: &mut Simulator,
    dictation: &Assembled,
    during: impl FnOnce(&mut Simulator),
) -> Vec<Shown> {
    let observer = TypingObserver::start();
    dictation.start_listening();
    dictation.requests.stop();
    observer.wait_first_key();
    during(simulator);
    dictation.wait_for(&Shown::Icon(IconState::Idle), WRITING_LIMIT)
}

// @spec dictee.ecrire-vers-la-destination.meme-nom-autre-processus
// @rule ecriture.jamais-hors-de-la-destination
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn another_process_of_the_same_application_stops_the_writing() {
    let text = long_text();
    let written = format!("{text} ");
    let mut simulator = Simulator::with_target("texte");
    let a2 = simulator.open_reported_target("texte", "A2");
    simulator.activate_target(0);
    let dictation = dictation_with(&[], engine_fixing(&text));

    let shown = long_dictation_while(&mut simulator, &dictation, |simulator| {
        simulator.activate_target(1);
    });

    let in_a2 = simulator.report_of(a2);
    simulator.activate_target(0);
    let in_a1 = simulator.report();
    simulator.finish();
    record_measure(
        "frappe-sure-quantites.txt",
        &format!(
            "quantité reçue par A2 (même nom, autre processus) : {} caractères ; A1 : {} caractères",
            in_a2.recues.chars().count(),
            in_a1.texte.chars().count()
        ),
    );
    assert_eq!(notices(&shown), vec![Notice::WriteInterrupted]);
    assert_strict_beginning(&in_a1.texte, &written, "A1");
    assert_strict_beginning(
        &format!("{}{}", in_a1.texte, in_a2.texte),
        &written,
        "A1 puis A2",
    );
}

// @spec dictee.ecrire-vers-la-destination.destination-fermee
// @rule ecriture.jamais-hors-de-la-destination
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn a_destination_closed_during_the_writing_stops_it_and_the_next_writing_reaches_b_whole() {
    let text = long_text();
    let written = format!("{text} ");
    let mut simulator = Simulator::with_target("texte");
    let b = simulator.open_reported_target("texte", "B");
    simulator.activate_target(0);
    let dictation = dictation_with(&[], engine_fixing(&text));

    let shown = long_dictation_while(&mut simulator, &dictation, |simulator| {
        simulator.terminate_target(0);
    });

    simulator.activate_target(1);
    let in_b = simulator.report_of(b.clone());
    record_measure(
        "frappe-sure-quantites.txt",
        &format!(
            "quantité reçue par B (destination fermée) : {} caractères",
            in_b.recues.chars().count()
        ),
    );
    assert_eq!(notices(&shown), vec![Notice::WriteInterrupted]);
    assert!(
        in_b.texte.chars().count() < text.chars().count() && written.contains(&in_b.texte),
        "B ne reçoit jamais la suite du texte : {} caractères",
        in_b.texte.chars().count()
    );

    dictation.start_listening();
    let next = dictation.stop_and_wait_idle();
    let after = simulator.report_of(b);
    simulator.finish();
    assert_eq!(notices(&next), Vec::<Notice>::new(), "aucun message");
    assert_eq!(
        after.texte,
        format!("{}{written}", in_b.texte),
        "l'écriture suivante, en entier"
    );
    assert!(
        dictation.keyboard_started.try_recv().is_err(),
        "le programme qui frappe n'a pas été relancé"
    );
}

// @spec dictee.ecrire-vers-la-destination.nouvelle-destination-a-chaque-ecriture
// @rule ecriture.vers-le-champ-actif-a-l-arret
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn each_writing_reads_its_own_destination() {
    let text = long_text();
    let mut simulator = Simulator::with_target("texte");
    let b = simulator.open_reported_target("texte", "B");
    simulator.activate_target(0);
    let dictation = dictation_with(&[], engine_fixing_in_turn("Bonjour.", &text));

    dictation.start_listening();
    let first = dictation.stop_and_wait_idle();
    simulator.activate_target(1);
    dictation.start_listening();
    let second = dictation.stop_and_wait_idle();

    let in_b = simulator.report_of(b);
    simulator.activate_target(0);
    let in_a = simulator.report();
    simulator.finish();
    assert_eq!(
        in_a.texte, "Bonjour. ",
        "A : la première écriture, rien de plus"
    );
    assert_eq!(in_b.texte, format!("{text} "), "B : les 2 000 caractères");
    assert_eq!(notices(&first), Vec::<Notice>::new(), "aucun message");
    assert_eq!(notices(&second), Vec::<Notice>::new(), "aucun message");
}

// @spec dictee.ecrire-vers-la-destination.changement-de-champ
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn a_change_of_field_in_the_same_application_does_not_stop_the_writing() {
    let text = long_text();
    let mut simulator = Simulator::with_target("deux-textes");
    let dictation = dictation_with(&[], engine_fixing(&text));

    let shown = long_dictation_while(&mut simulator, &dictation, |simulator| {
        simulator.play(&[line("presser", 48, &[]), line("relacher", 48, &[])]);
    });

    let report = simulator.report();
    simulator.finish();
    assert_eq!(notices(&shown), Vec::<Notice>::new(), "aucun message");
    assert_eq!(report.champs.len(), 2, "deux champs");
    assert!(
        !report.champs[0].is_empty() && !report.champs[1].is_empty(),
        "le focus a changé de champ pendant l'écriture : {:?}",
        report
            .champs
            .iter()
            .map(|c| c.chars().count())
            .collect::<Vec<_>>()
    );
    assert_eq!(
        report.champs.concat(),
        format!("{text} "),
        "bout à bout, dans l'ordre"
    );
}

// @spec dictee.refuser-en-saisie-securisee.apparue-pendant-la-frappe
// @rule ecriture.refusee-en-saisie-securisee
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn a_secure_input_appearing_at_the_third_chunk_stops_after_forty_characters() {
    let text = basic_text(100);
    let (report, shown) = dictated_with(&["--test-secure-input-from", "3:active"], &text);
    assert_eq!(
        report.texte,
        first_chars(&text, 40),
        "les deux premiers morceaux"
    );
    assert_eq!(report.recues, first_chars(&text, 40), "rien d'autre");
    assert_eq!(notices(&shown), vec![Notice::SecureInputRefused]);
}

// @spec dictee.refuser-en-saisie-securisee.illisible-pendant-la-frappe
// @rule ecriture.refusee-en-saisie-securisee
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn a_secure_input_unreadable_at_the_third_chunk_counts_as_active() {
    let text = basic_text(100);
    let (report, shown) = dictated_with(&["--test-secure-input-from", "3:unreadable"], &text);
    assert_eq!(
        report.texte,
        first_chars(&text, 40),
        "les deux premiers morceaux"
    );
    assert_eq!(report.recues, first_chars(&text, 40), "rien d'autre");
    assert_eq!(notices(&shown), vec![Notice::SecureInputRefused]);
}

// @spec dictee.refuser-en-saisie-securisee.avant-le-changement-d-application
// @rule ecriture.refusee-en-saisie-securisee
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn the_secure_input_is_read_before_the_application_in_front() {
    let text = basic_text(100);
    let (report, shown) = dictated_with(
        &[
            "--test-secure-input-from",
            "3:active",
            "--test-frontmost-from",
            "3:other",
        ],
        &text,
    );
    assert_eq!(
        report.texte,
        first_chars(&text, 40),
        "les deux premiers morceaux"
    );
    assert_eq!(report.recues, first_chars(&text, 40), "rien d'autre");
    assert_eq!(
        notices(&shown),
        vec![Notice::SecureInputRefused],
        "« Champ de mot de passe », pas « Écriture interrompue »"
    );
}
