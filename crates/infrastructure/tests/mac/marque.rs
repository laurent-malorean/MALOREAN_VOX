//! Niveau 3 : la marque des frappes simulées (plan technique du changement `reglages`, « Risques » et étape 9). Une
//! frappe de `vox-clavier` porte `SYNTHETIC_KEY_TAG` jusqu'à AppKit (relevé de l'application cible) et n'apparaît
//! jamais dans l'écoute du clavier ; une pression simulée sans marque y apparaît.

use crate::support::{Line, Simulator, collect_events};
use application::ports::{KeyboardEvents, TextWriter};
use domain::keyboard::{Key, KeyAction, KeyCharacter, SYNTHETIC_KEY_TAG};
use domain::writing::{TextToWrite, WriteOutcome};
use infrastructure::keyboard::swift_keyboard::SwiftKeyboard;
use std::sync::mpsc::channel;
use std::time::Duration;

/// Texte tapé en plusieurs morceaux (20 unités UTF-16 au plus chacun), accents compris.
const DICTATED: &str = "Bonjour à tous. Ceci s'écrit en plusieurs morceaux.";

#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn a_typed_text_carries_the_mark_up_to_appkit_and_is_not_heard_while_an_unmarked_key_is() {
    let mut keyboard = SwiftKeyboard::vox_clavier();
    let writer = keyboard.text_writer();
    let signals = keyboard
        .start()
        .expect("vox-clavier prêt (autorisation accessibilité du lanceur de tests)");
    let mut simulator = Simulator::with_target("texte");

    let (sender, outcome) = channel();
    writer.write(
        TextToWrite::from_recognized(DICTATED).expect("texte non vide"),
        Box::new(move |result| {
            sender.send(result).ok();
        }),
    );
    assert_eq!(
        outcome.recv_timeout(Duration::from_secs(30)),
        Ok(WriteOutcome::Written)
    );
    let heard_while_typing = collect_events(&signals);
    simulator.play(&[
        Line::character("presser", 'a', &[]),
        Line::character("relacher", 'a', &[]),
    ]);
    let heard_after = collect_events(&signals);
    let report = simulator.report();
    simulator.finish();

    assert_eq!(
        heard_while_typing,
        vec![],
        "aucune frappe marquée dans l'écoute du clavier"
    );
    let a = Key::Character(KeyCharacter::new('a'));
    assert_eq!(
        heard_after
            .iter()
            .map(|e| (e.key, e.action))
            .collect::<Vec<_>>(),
        vec![(a, KeyAction::Press), (a, KeyAction::Release)],
        "la pression sans marque est entendue"
    );
    assert_eq!(report.texte, format!("{DICTATED} a"));
    let (last, typed) = report.marques.split_last().expect("frappes reçues");
    assert!(typed.len() >= 2, "plusieurs morceaux tapés : {typed:?}");
    assert!(
        typed.iter().all(|mark| *mark == SYNTHETIC_KEY_TAG),
        "chaque morceau tapé arrive marqué à AppKit : {typed:?}"
    );
    assert_eq!(
        *last, 0,
        "la pression simulée sans marque arrive sans marque"
    );
}
