//! Le menu de l'icône (`menu.proposer`) : « Démarrer la dictée » ou « Arrêter la dictée », « Réglages… »,
//! « Accueil » et « Quitter », choisis par la file de la dictée et jugés par le domaine à l'arrivée.

use crate::fakes::{
    FakeBeeps, FakeClock, FakeDisplay, FakeEngine, FakePermissions, FakeSecureInput, FakeWriter,
};
use crate::faux_reglages::Mac;
use crate::support::{BONJOUR, BONJOUR_WRITTEN, Rig};
use application::dictate::{Dictate, DictationPorts};
use application::dictation_requests::DictationRequests;
use application::ports::DictationToggle;
use domain::dictation::{EngineEvent, EngineSignal, IconState, PanelView};
use domain::permission::{AccessibilityState, PermissionState};
use std::sync::mpsc::channel;
use std::thread;
use std::time::Duration;

// Au niveau 2, seul le premier élément du menu dépend du cas d'usage (par l'aspect de l'icône) : « Réglages… »,
// « Accueil » et « Quitter » sont fixes et prouvés par le menu réel (tests AppKit de l'icône et niveau 4).
const AT_REST: &str = "Démarrer la dictée";
const WHILE_DICTATING: &str = "Arrêter la dictée";

/// Aucun message n'est apparu dans le panneau d'écoute.
fn no_notice(display: &FakeDisplay) -> bool {
    !display
        .panels()
        .iter()
        .any(|view| matches!(view, PanelView::Notice(_)))
}

// @spec menu.proposer.repos
#[test]
fn at_rest_the_menu_offers_start_settings_welcome_and_quit() {
    let mut rig = Rig::new();
    assert_eq!(rig.display.menu_item(), AT_REST);

    rig.listening_with(BONJOUR);
    rig.tap_and_end();

    assert_eq!(
        rig.display.menu_item(),
        AT_REST,
        "de retour au repos après une dictée"
    );
}

// @spec menu.proposer.pendant-la-dictee
#[test]
fn while_listening_only_the_first_item_changes_to_stop() {
    let mut rig = Rig::new();

    rig.listening();

    assert_eq!(rig.display.menu_item(), WHILE_DICTATING);
}

// @spec menu.proposer.arreter-pendant-le-demarrage
#[test]
fn stop_from_the_menu_while_starting_writes_nothing_and_returns_to_rest() {
    let mut rig = Rig::new();
    rig.tap();
    assert_eq!(rig.display.menu_item(), WHILE_DICTATING);

    rig.menu_stop();

    assert_eq!(rig.engine.stops_ms(0), vec![0]);
    assert!(rig.writer.texts().is_empty());
    assert!(no_notice(&rig.display));
    assert_eq!(rig.display.icon(), IconState::Idle);
    assert_eq!(rig.display.menu_item(), AT_REST);
}

// @spec menu.proposer.arreter-perime
#[test]
fn a_stale_stop_after_the_silence_starts_no_dictation() {
    let mut rig = Rig::new();
    rig.listening_with(BONJOUR);
    rig.at_ms(30_000);
    rig.sends(EngineEvent::Ended);
    assert_eq!(
        rig.writer.texts(),
        vec![BONJOUR_WRITTEN],
        "arrêt par le silence"
    );

    rig.menu_stop();

    assert_eq!(rig.engine.launches(), 1);
    assert_eq!(rig.writer.texts(), vec![BONJOUR_WRITTEN]);
    assert_eq!(rig.display.icon(), IconState::Idle);
    assert_eq!(rig.display.menu_item(), AT_REST);
}

// @spec menu.proposer.demarrer-perime
#[test]
fn a_stale_start_while_listening_is_ignored() {
    let mut rig = Rig::new();
    rig.listening();

    rig.menu_start();

    assert_eq!(rig.engine.launches(), 1);
    assert!(rig.engine.stops_ms(0).is_empty());
    assert!(rig.writer.texts().is_empty());
    assert_eq!(rig.display.icon(), IconState::Dictating);
}

// @spec menu.proposer.demarrage-refuse
#[test]
fn a_refused_start_from_the_menu_opens_the_welcome_and_keeps_the_menu() {
    let mut rig = Rig::new();
    rig.permissions
        .set(PermissionState::Refused, AccessibilityState::Granted);

    rig.menu_start();

    assert_eq!(rig.engine.launches(), 0);
    assert_eq!(rig.display.welcomes(), 1);
    assert!(rig.display.icons().is_empty(), "l'icône reste au repos");
    assert_eq!(rig.display.menu_item(), AT_REST);
}

// @spec menu.proposer.reglages
#[test]
fn settings_at_rest_asks_once_for_the_settings_and_starts_nothing() {
    let mut rig = Rig::new();

    rig.menu_settings();

    assert_eq!(rig.display.settings_opened(), 1);
    assert_eq!(rig.engine.launches(), 0);
    assert_eq!(rig.dictate.deadline(), None, "aucune dictée en cours");
}

// @spec menu.proposer.reglages-pendant-la-dictee
#[test]
fn settings_while_listening_keeps_the_dictation_which_still_writes_once() {
    let mut rig = Rig::new();
    rig.listening_with(BONJOUR);

    rig.menu_settings();

    assert_eq!(rig.display.settings_opened(), 1);
    assert!(rig.engine.stops_ms(0).is_empty());
    assert!(rig.writer.texts().is_empty());
    assert_eq!(rig.display.menu_item(), WHILE_DICTATING);

    rig.tap_and_end();

    assert_eq!(rig.writer.texts(), vec![BONJOUR_WRITTEN]);
}

// @spec menu.proposer.reglages-sans-autorisation
#[test]
fn settings_without_permissions_does_not_open_the_welcome() {
    let mut rig = Rig::new();
    rig.permissions
        .set(PermissionState::Refused, AccessibilityState::NotGranted);

    rig.menu_settings();

    assert_eq!(rig.display.settings_opened(), 1);
    assert_eq!(rig.display.welcomes(), 0);
}

// @spec menu.proposer.accueil
#[test]
fn welcome_at_rest_asks_once_for_the_welcome_and_starts_nothing() {
    let mut rig = Rig::new();

    rig.menu_welcome();

    assert_eq!(rig.display.welcomes(), 1);
    assert_eq!(rig.display.settings_opened(), 0);
    assert_eq!(rig.engine.launches(), 0);
    assert_eq!(rig.dictate.deadline(), None, "aucune dictée en cours");
}

// @spec menu.proposer.accueil-apres-quitter
#[test]
fn welcome_100_ms_after_quit_opens_nothing_and_the_application_ends() {
    let mut rig = Rig::new();
    rig.listening_with(BONJOUR);
    rig.menu_quit();
    assert_eq!(rig.display.quits(), 1);

    rig.at_ms(100);
    rig.menu_welcome();

    assert_eq!(rig.display.welcomes(), 0);
    assert_eq!(rig.display.quits(), 1);
    assert!(rig.writer.texts().is_empty());
}

// @spec menu.proposer.quitter-au-repos
#[test]
fn quit_at_rest_asks_for_the_end_of_the_application_without_any_engine() {
    let mut rig = Rig::new();

    rig.menu_quit();

    assert_eq!(rig.display.quits(), 1);
    assert_eq!(rig.engine.launches(), 0);
    assert!(rig.writer.texts().is_empty());
}

// @spec menu.proposer.quitter-pendant-la-dictee
#[test]
fn quit_while_listening_stops_the_engine_writes_nothing_and_ends_the_application() {
    let mut rig = Rig::new();
    rig.listening_with(BONJOUR);

    rig.menu_quit();

    assert_eq!(rig.engine.stops_ms(0), vec![0]);
    assert!(rig.writer.texts().is_empty());
    assert_eq!(rig.display.quits(), 1);
}

// @spec menu.proposer.quitter-pendant-le-demarrage
#[test]
fn quit_while_starting_or_preparing_stops_the_engine_silently() {
    for preparing in [false, true] {
        let mut rig = Rig::new().with_beeps();
        if preparing {
            rig.preparing();
        } else {
            rig.tap();
        }
        let beeps_before = rig.beeps.played();

        rig.menu_quit();

        assert_eq!(rig.engine.stops_ms(0), vec![0], "préparation : {preparing}");
        assert!(rig.writer.texts().is_empty());
        assert_eq!(rig.beeps.played(), beeps_before, "aucun bip");
        assert!(no_notice(&rig.display));
        assert_eq!(rig.display.quits(), 1);
    }
}

// @spec menu.proposer.quitter-sans-bip-ni-message
#[test]
fn quit_while_listening_plays_no_end_beep_and_shows_no_message() {
    let mut rig = Rig::new().with_beeps();
    rig.listening_with(BONJOUR);
    let beeps_before = rig.beeps.played();

    rig.menu_quit();

    assert_eq!(rig.beeps.played(), beeps_before, "aucun bip de fin");
    assert!(no_notice(&rig.display));
    assert_eq!(rig.display.panel(), PanelView::Hidden);
    assert!(rig.writer.texts().is_empty());
    assert_eq!(rig.display.quits(), 1);
}

/// Le fil de la dictée tourne seul ; l'horloge avance d'une seconde à chaque lecture, donc il n'attend en vrai qu'une
/// seconde au plus avant l'échéance de la fin forcée.
// @spec menu.proposer.quitter-moteur-qui-ne-s-arrete-pas
#[test]
fn quit_with_an_engine_that_never_stops_kills_it_within_two_seconds_and_ends_the_loop() {
    let mut rig = Rig::new();
    rig.engine.ignores_stop();
    rig.listening_with(BONJOUR);
    rig.clock.advance_on_each_read_ms(1_000);
    let Rig {
        dictate,
        requests,
        inputs,
        engine,
        writer,
        display,
        ..
    } = rig;
    let (ended, thread_ended) = channel();
    let thread = thread::spawn(move || {
        dictate.run(inputs);
        ended.send(()).expect("le test attend la fin du fil");
    });

    requests.quit();

    thread_ended
        .recv_timeout(Duration::from_secs(5))
        .expect("le fil de la dictée se termine sans attendre le moteur de dictée");
    thread.join().expect("fil de la dictée sans panique");
    let stopped_at = engine.stops_ms(0)[0];
    let killed_at = engine.killed_at_ms(0).expect("moteur de dictée tué");
    assert!(
        killed_at - stopped_at <= 2_000,
        "tué {} ms après le choix",
        killed_at - stopped_at
    );
    assert!(writer.texts().is_empty());
    assert_eq!(display.quits(), 1);
    drop(requests);
}

// @spec menu.proposer.quitter-pendant-l-ecriture
#[test]
fn quit_during_a_slow_writing_lets_it_finish_once_then_ends_the_application() {
    let mut rig = Rig::new();
    rig.writer.slow();
    let text = format!("{}.", "a".repeat(1_999));
    rig.listening_with(&text);
    rig.tap_and_end();

    rig.menu_quit();

    assert_eq!(rig.display.quits(), 0, "l'écriture n'est pas finie");
    rig.writer.finish();
    rig.pump();
    rig.tap();

    let texts = rig.writer.texts();
    assert_eq!(texts, vec![format!("{text} ")]);
    assert_eq!(texts[0].trim_end().chars().count(), 2_000);
    assert_eq!(rig.display.quits(), 1);
    assert_eq!(rig.engine.launches(), 1, "aucune nouvelle dictée");
}

// @spec menu.proposer.quitter-pendant-l-ecriture-sans-reponse
#[test]
fn quit_during_a_silent_writing_ends_the_application_at_the_writing_timeout() {
    let mut rig = Rig::new();
    rig.writer.slow();
    rig.listening_with(BONJOUR);
    rig.tap_and_end();
    rig.at_ms(1_000);
    rig.menu_quit();

    rig.at_ms(29_999);
    assert_eq!(rig.display.quits(), 0);
    rig.at_ms(30_000);

    assert_eq!(rig.display.quits(), 1);
    assert_eq!(rig.writer.texts(), vec![BONJOUR_WRITTEN]);
}

// @spec menu.proposer.quitter-puis-raccourci
#[test]
fn a_tap_100_ms_after_quit_starts_no_dictation() {
    let mut rig = Rig::new();
    rig.engine.ignores_stop();
    rig.listening_with(BONJOUR);
    rig.menu_quit();
    assert_eq!(rig.display.quits(), 0, "le moteur de dictée vit encore");

    rig.at_ms(100);
    rig.tap();

    assert_eq!(rig.engine.launches(), 1);
    assert!(rig.writer.texts().is_empty());
}

// @spec menu.proposer.quitter-et-fin-du-moteur-simultanes
#[test]
fn quit_and_the_engine_end_are_handled_in_their_order_of_arrival() {
    let mut quit_first = Rig::new();
    quit_first.listening_with(BONJOUR);
    quit_first.requests.quit();
    quit_first
        .engine
        .send(EngineSignal::Event(EngineEvent::Ended));
    quit_first.pump();

    assert!(quit_first.writer.texts().is_empty());
    assert_eq!(quit_first.display.quits(), 1);

    let mut end_first = Rig::new();
    end_first.writer.slow();
    end_first.listening_with(BONJOUR);
    end_first
        .engine
        .send(EngineSignal::Event(EngineEvent::Ended));
    end_first.requests.quit();
    end_first.pump();

    assert_eq!(end_first.writer.texts(), vec![BONJOUR_WRITTEN]);
    assert_eq!(end_first.display.quits(), 0, "l'écriture n'est pas finie");
    end_first.writer.finish();
    end_first.pump();
    assert_eq!(end_first.writer.texts(), vec![BONJOUR_WRITTEN]);
    assert_eq!(end_first.display.quits(), 1);
}

// @spec menu.proposer.quitter-sans-autorisation
#[test]
fn quit_without_permissions_does_not_open_the_welcome() {
    let mut rig = Rig::new();
    rig.permissions
        .set(PermissionState::Refused, AccessibilityState::NotGranted);

    rig.menu_quit();

    assert_eq!(rig.display.quits(), 1);
    assert_eq!(rig.display.welcomes(), 0);
    assert_eq!(rig.engine.launches(), 0);
}

#[test]
fn quit_asks_once_for_the_end_even_when_chosen_twice() {
    let mut rig = Rig::new();

    rig.menu_quit();
    rig.menu_quit();
    rig.at_ms(60_000);

    assert_eq!(rig.display.quits(), 1);
}

/// Au repos, sans moteur de dictée et la file encore ouverte, le fil rend la main dès « Quitter ».
#[test]
fn the_dictation_thread_ends_after_quit_while_the_queue_is_still_open() {
    let clock = FakeClock::default();
    let display = FakeDisplay::default();
    let (requests, inputs) = DictationRequests::channel();
    let ports = DictationPorts {
        transcriber: Box::new(FakeEngine::new(clock.clone())),
        writer: Box::new(FakeWriter::default()),
        secure_input: Box::new(FakeSecureInput::default()),
        beeps: Box::new(FakeBeeps::default()),
        display: Box::new(display.clone()),
        permissions: Box::new(FakePermissions::default()),
        settings: Mac::without_file().launch().0,
        clock: Box::new(clock),
    };
    let dictate = Dictate::new(ports, requests.feedback());
    let (ended, thread_ended) = channel();
    let thread = thread::spawn(move || {
        dictate.run(inputs);
        ended.send(()).expect("le test attend la fin du fil");
    });

    requests.quit();

    display.wait_for_quit();
    thread_ended
        .recv_timeout(Duration::from_secs(5))
        .expect("le fil de la dictée rend la main après « Quitter »");
    thread.join().expect("fil de la dictée sans panique");
    requests.toggle();
}
