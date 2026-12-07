//! Faux ports du cas d'usage : horloge qui avance sans attendre, écoute du clavier qui rejoue des sessions écrites
//! d'avance, port de la dictée qui compte les demandes de bascule.

use application::ports::{
    Clock, DictationToggle, KeyboardEvents, KeyboardSignal, KeyboardUnavailable, Moment,
};
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

/// Fausse horloge : `wait` avance l'heure aussitôt et note la durée.
#[derive(Debug, Clone, Default)]
pub(crate) struct FakeClock {
    now_ms: Rc<Cell<u64>>,
    waits_ms: Rc<RefCell<Vec<u64>>>,
}

impl FakeClock {
    pub(crate) fn advance_ms(&self, ms: u64) {
        self.now_ms.set(self.now_ms.get() + ms);
    }

    pub(crate) fn waits_ms(&self) -> Vec<u64> {
        self.waits_ms.borrow().clone()
    }
}

impl Clock for FakeClock {
    fn now(&self) -> Moment {
        Moment::from_millis(self.now_ms.get())
    }

    fn wait(&self, duration: Duration) {
        let ms = u64::try_from(duration.as_millis()).expect("durée raisonnable");
        self.waits_ms.borrow_mut().push(ms);
        self.advance_ms(ms);
    }

    fn local_now(&self) -> Option<domain::settings::LocalDateTime> {
        panic!("la surveillance du raccourci ne lit jamais l'heure locale")
    }
}

/// Une session de l'écoute du clavier : elle ne démarre pas, ou elle transmet des signaux puis le canal se ferme.
#[derive(Debug, Clone)]
pub(crate) enum Session {
    Unavailable,
    /// `lasts_ms` : durée de la session, ajoutée à l'horloge au démarrage.
    Runs {
        signals: Vec<KeyboardSignal>,
        lasts_ms: u64,
    },
}

/// Fausse écoute du clavier : rejoue les sessions dans l'ordre, puis s'arrête aussitôt après chaque lancement.
#[derive(Debug, Clone)]
pub(crate) struct FakeKeyboard {
    sessions: Rc<RefCell<VecDeque<Session>>>,
    started_at_ms: Rc<RefCell<Vec<u64>>>,
    clock: FakeClock,
}

impl FakeKeyboard {
    pub(crate) fn new(sessions: Vec<Session>, clock: FakeClock) -> Self {
        Self {
            sessions: Rc::new(RefCell::new(sessions.into())),
            started_at_ms: Rc::default(),
            clock,
        }
    }

    pub(crate) fn started_at_ms(&self) -> Vec<u64> {
        self.started_at_ms.borrow().clone()
    }
}

impl KeyboardEvents for FakeKeyboard {
    fn start(&mut self) -> Result<Receiver<KeyboardSignal>, KeyboardUnavailable> {
        self.started_at_ms
            .borrow_mut()
            .push(self.clock.now().as_millis());
        let session = self
            .sessions
            .borrow_mut()
            .pop_front()
            .unwrap_or(Session::Runs {
                signals: vec![KeyboardSignal::Stopped],
                lasts_ms: 0,
            });
        match session {
            Session::Unavailable => Err(KeyboardUnavailable),
            Session::Runs { signals, lasts_ms } => {
                self.clock.advance_ms(lasts_ms);
                let (sender, receiver) = channel();
                for signal in signals {
                    sender.send(signal).expect("canal ouvert");
                }
                Ok(receiver)
            }
        }
    }
}

/// Faux port de la dictée : compte les demandes de bascule.
#[derive(Debug, Clone, Default)]
pub(crate) struct FakeToggle {
    count: Rc<Cell<usize>>,
}

impl FakeToggle {
    pub(crate) fn count(&self) -> usize {
        self.count.get()
    }
}

impl DictationToggle for FakeToggle {
    fn toggle(&self) {
        self.count.set(self.count.get() + 1);
    }
}
