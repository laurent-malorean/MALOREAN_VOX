//! Le fil de l'accueil (`Welcome::run`) : il interroge macOS à chaque échéance tant qu'une autorisation manque, attend
//! ensuite les demandes sans échéance, et se termine quand sa file se ferme.

use crate::fakes::{LONGEST_WAIT, WelcomeShown};
use crate::support::{ALL_GRANTED, Bench, MICROPHONE_ONLY};
use application::shortcut_requests::ShortcutInput;
use application::welcome::WelcomePorts;
use domain::welcome::{PermissionRow, RowState, WelcomeButton};
use std::sync::Arc;
use std::sync::mpsc::channel;
use std::thread;

// @spec accueil.suivre.accorde-dans-macos
// @spec accueil.suivre.arrete-quand-tout-est-accorde
#[test]
fn the_welcome_thread_polls_until_all_is_granted_then_stops_polling_and_ends_with_its_queue() {
    let bench = Bench::new(MICROPHONE_ONLY);
    bench.clock.advance_on_each_read_ms(1_000);
    let parts = bench.launch().into_thread_parts();
    let bench = parts.bench.clone();
    let (ended, finished) = channel();
    let welcome = parts.welcome;
    let inputs = parts.inputs;
    thread::spawn(move || {
        welcome.run(inputs);
        ended.send(()).expect("le test attend la fin du fil");
    });

    bench.permissions.wait_for_reads(3);
    bench.permissions.set(ALL_GRANTED);
    let ShortcutInput::StartListening(done) = parts
        .shortcut_inputs
        .recv_timeout(LONGEST_WAIT)
        .expect("mise en route demandée")
    else {
        panic!("seule une mise en route est attendue");
    };
    done(Ok(()));
    bench.display.wait_for_shows(1);
    parts
        .requests
        .press(WelcomeButton::OpenAccessibilitySettings);
    let reads = bench.permissions.reads();
    drop(parts.requests);

    assert_eq!(
        finished.recv_timeout(LONGEST_WAIT),
        Ok(()),
        "le fil se termine"
    );
    assert_eq!(
        bench.permissions.reads(),
        reads,
        "plus aucune interrogation"
    );
    assert_eq!(bench.opener.pages(), Vec::new(), "bouton retiré par la vue");
    let WelcomeShown::Show(view) = bench.display.log()[1] else {
        panic!("une mise à jour attendue");
    };
    assert_eq!(
        view.accessibility,
        PermissionRow {
            state: RowState::Granted,
            button: None,
        }
    );
}

#[test]
fn the_use_case_and_its_ports_can_be_printed_for_debugging() {
    let bench = Bench::new(MICROPHONE_ONLY);
    let rig = bench.launch();
    let ports = WelcomePorts {
        permissions: Box::new(bench.permissions.clone()),
        requester: Box::new(bench.requester.clone()),
        opener: Box::new(bench.opener.clone()),
        display: Box::new(bench.display.clone()),
        clock: Box::new(bench.clock.clone()),
        settings: Arc::clone(&rig.settings),
        shortcut: rig.shortcut.clone(),
    };

    assert_eq!(format!("{ports:?}"), "WelcomePorts { .. }");
    let printed = format!("{:?}", rig.welcome);
    assert!(
        printed.starts_with("Welcome { watch: PermissionWatch"),
        "{printed}"
    );
    assert!(printed.contains("microphone: Idle"), "{printed}");
}
