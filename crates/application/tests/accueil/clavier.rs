//! La surveillance du raccourci réelle, sur son propre fil, reliée à l'accueil : elle lit la file du raccourci du banc,
//! met en route une fausse écoute du clavier qui rejoue des sessions écrites d'avance, et envoie ses bascules dans la
//! file de la dictée du banc.

use crate::fakes::{LONGEST_WAIT, Shared};
use crate::faux_dictee::FakeClock;
use crate::support::Rig;
use application::ports::{KeyboardEvents, KeyboardSignal, KeyboardUnavailable};
use application::watch_shortcut::{ShortcutChoice, WatchEnded, WatchShortcut};
use domain::keyboard::{
    Key, KeyAction, KeyTime, KeyboardEvent, Modifier, PressedModifiers, Side, SidedModifier,
};
use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, channel};
use std::thread;

/// Une session de la fausse écoute du clavier : elle ne démarre pas, ou elle transmet ces signaux puis s'arrête.
#[derive(Debug, Clone)]
pub(crate) enum Session {
    Unavailable,
    Runs(Vec<KeyboardSignal>),
}

#[derive(Debug, Default)]
struct KeyboardState {
    sessions: VecDeque<Session>,
    started_at_ms: Vec<u64>,
}

/// Fausse écoute du clavier, utilisable depuis un autre fil : rejoue les sessions dans l'ordre, puis ne démarre
/// plus ; note l'heure de l'horloge de l'accueil à chaque mise en route.
#[derive(Debug, Clone)]
pub(crate) struct FakeKeyboard {
    state: Shared<KeyboardState>,
    clock: FakeClock,
}

impl FakeKeyboard {
    /// Heures (horloge de l'accueil) des mises en route, relances comprises.
    pub(crate) fn started_at_ms(&self) -> Vec<u64> {
        self.state.with(|keyboard| keyboard.started_at_ms.clone())
    }
}

impl KeyboardEvents for FakeKeyboard {
    fn start(&mut self) -> Result<Receiver<KeyboardSignal>, KeyboardUnavailable> {
        let now = self.clock.now_ms();
        let session = self.state.with(|keyboard| {
            keyboard.started_at_ms.push(now);
            keyboard
                .sessions
                .pop_front()
                .unwrap_or(Session::Unavailable)
        });
        match session {
            Session::Unavailable => Err(KeyboardUnavailable),
            Session::Runs(signals) => {
                let (sender, receiver) = channel();
                for signal in signals {
                    sender.send(signal).expect("canal ouvert");
                }
                Ok(receiver)
            }
        }
    }
}

const CMD_RIGHT: SidedModifier = SidedModifier {
    modifier: Modifier::Command,
    side: Side::Right,
};

/// Un tapotement de 100 ms de ⌘ droite à l'heure `at_ms` du clavier.
pub(crate) fn tap_right_command(at_ms: u64) -> Vec<KeyboardSignal> {
    let event = |action, modifiers, ms: u64| {
        KeyboardSignal::Event(KeyboardEvent {
            key: Key::Modifier(CMD_RIGHT),
            action,
            modifiers,
            at: KeyTime::from_nanos(ms * 1_000_000),
        })
    };
    vec![
        event(
            KeyAction::Press,
            PressedModifiers::NONE.with(CMD_RIGHT),
            at_ms,
        ),
        event(KeyAction::Release, PressedModifiers::NONE, at_ms + 100),
    ]
}

/// La surveillance du raccourci qui tourne sur son propre fil.
#[derive(Debug)]
pub(crate) struct RunningWatch {
    pub(crate) keyboard: FakeKeyboard,
    ended: Receiver<WatchEnded>,
}

impl RunningWatch {
    /// Lance la surveillance du raccourci reliée aux réglages, à la file du raccourci et à la file de la dictée de
    /// `rig`, sur la fausse écoute du clavier qui rejoue `sessions`. Les relances après un arrêt échouent : elle
    /// abandonne après trois relances.
    pub(crate) fn start(rig: &mut Rig, sessions: Vec<Session>) -> Self {
        let keyboard = FakeKeyboard {
            state: Shared::default(),
            clock: rig.bench.clock.clone(),
        };
        keyboard
            .state
            .with(|state| state.sessions = sessions.into());
        let choice = ShortcutChoice {
            settings: Arc::clone(&rig.settings),
            system_shortcuts: Box::new(rig.bench.mac.system_shortcuts.clone()),
            display: Box::new(rig.bench.mac.display.clone()),
            requests: rig.shortcut.clone(),
            inputs: rig.take_shortcut_inputs(),
        };
        let watch = WatchShortcut::choosing(
            choice,
            keyboard.clone(),
            rig.dictation_requests.clone(),
            FakeClock::default(),
        );
        let (sender, ended) = channel();
        thread::spawn(move || {
            sender
                .send(watch.run())
                .expect("le test attend la fin de la surveillance");
        });
        Self { keyboard, ended }
    }

    /// Attend au plus `LONGEST_WAIT` que la surveillance abandonne l'écoute du clavier.
    pub(crate) fn wait_until_given_up(&self) {
        assert_eq!(
            self.ended.recv_timeout(LONGEST_WAIT),
            Ok(WatchEnded::GaveUp { restarts: 3 })
        );
    }
}
