//! Choisir le raccourci de dictée pendant une dictée (`raccourci.choisir.pendant-la-dictee`) : la surveillance du
//! raccourci, reliée aux Réglages, pose ses bascules dans la vraie file de la dictée, vidée ensuite par `Dictate`.

use crate::fakes::FakeClock;
use crate::faux_reglages::Mac;
use crate::script::{Script, ScriptedKeyboard};
use crate::support::{BONJOUR, BONJOUR_WRITTEN, Rig};
use application::adjust_settings::AdjustSettings;
use application::shortcut_requests::ShortcutRequests;
use application::watch_shortcut::{ShortcutChoice, WatchShortcut};
use domain::dictation::EngineEvent;
use domain::keyboard::{FunctionKey, Key, Modifier, Side, SidedModifier};
use std::sync::Arc;

const CMD_RIGHT: SidedModifier = SidedModifier {
    modifier: Modifier::Command,
    side: Side::Right,
};

fn f5() -> Key {
    Key::Function(FunctionKey::new(5).expect("F5"))
}

/// Fait passer `script` par la surveillance du raccourci reliée aux Réglages de `mac`, puis traite la file de la
/// dictée.
fn watch(rig: &mut Rig, mac: &Mac, settings: &Arc<AdjustSettings>, script: Script) {
    let (requests, inputs) = ShortcutRequests::channel();
    let keyboard = ScriptedKeyboard::new(script.steps, requests.clone());
    let choice = ShortcutChoice {
        settings: Arc::clone(settings),
        system_shortcuts: Box::new(mac.system_shortcuts.clone()),
        display: Box::new(mac.display.clone()),
        requests,
        inputs,
    };
    let watch =
        WatchShortcut::choosing(choice, keyboard, rig.requests.clone(), FakeClock::default());
    watch.requests().start_listening(Box::new(|outcome| {
        assert_eq!(outcome, Ok(()), "écoute du clavier mise en route");
    }));
    watch.run();
    rig.pump();
}

// @spec raccourci.choisir.pendant-la-dictee
#[test]
fn f5_chosen_during_a_dictation_does_not_stop_it_and_the_next_f5_writes_the_text() {
    let mut rig = Rig::new();
    rig.listening_with(BONJOUR);
    let mac = Mac::without_file();
    let (settings, _) = mac.launch();

    watch(
        &mut rig,
        &mac,
        &settings,
        Script::new()
            .begin(1_000)
            .key(f5(), 2_000)
            .tap(CMD_RIGHT, 3_000),
    );
    assert!(
        rig.engine.stops_ms(0).is_empty(),
        "ni le choix de F5 ni ⌘ droite n'arrêtent la dictée"
    );
    assert!(rig.writer.texts().is_empty());

    watch(&mut rig, &mac, &settings, Script::new().key(f5(), 4_000));
    rig.sends(EngineEvent::Ended);
    assert_eq!(rig.writer.texts(), vec![BONJOUR_WRITTEN]);
    assert_eq!(rig.engine.launches(), 1, "aucune autre dictée ne démarre");
}
