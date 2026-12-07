//! Cas d'usage `WatchShortcut` : reconnaître le raccourci de dictée dans les événements du clavier de tout le Mac, et
//! envoyer une demande de bascule au port de la dictée pour chaque reconnaissance.

use crate::ports::{Clock, DictationToggle, KeyboardEvents, KeyboardSignal, Moment};
use domain::shortcut::{DictationShortcut, Recognition, ShortcutDetector};
use std::collections::VecDeque;
use std::time::Duration;

/// Attente avant de relancer l'écoute du clavier arrêtée.
pub const RESTART_DELAY: Duration = Duration::from_secs(1);
/// Relances permises dans la fenêtre glissante `RESTART_WINDOW`.
pub const MAX_RESTARTS_PER_WINDOW: usize = 3;
/// Fenêtre glissante des relances.
pub const RESTART_WINDOW: Duration = Duration::from_secs(60);

/// Fin de la surveillance du raccourci de dictée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WatchEnded {
    /// L'écoute du clavier s'est arrêtée trop souvent : elle n'est plus relancée.
    GaveUp {
        /// Relances dans la fenêtre au moment d'abandonner.
        restarts: usize,
    },
}

/// Surveille le raccourci de dictée.
#[derive(Debug)]
pub struct WatchShortcut<K, T, C> {
    detector: ShortcutDetector,
    keyboard: K,
    toggle: T,
    clock: C,
}

impl<K: KeyboardEvents, T: DictationToggle, C: Clock> WatchShortcut<K, T, C> {
    /// Surveille `shortcut` dans l'écoute du clavier `keyboard`.
    pub const fn new(shortcut: DictationShortcut, keyboard: K, toggle: T, clock: C) -> Self {
        Self {
            detector: ShortcutDetector::new(shortcut),
            keyboard,
            toggle,
            clock,
        }
    }

    /// Surveille jusqu'à l'abandon : chaque arrêt de l'écoute du clavier (ou échec de son démarrage) oublie la
    /// pression en cours et relance l'écoute après `RESTART_DELAY`, au plus `MAX_RESTARTS_PER_WINDOW` fois par
    /// `RESTART_WINDOW`.
    pub fn run(mut self) -> WatchEnded {
        let mut restarts: VecDeque<Moment> = VecDeque::new();
        loop {
            self.listen_until_stopped();
            self.detector.reset();
            let now = self.clock.now();
            restarts.retain(|at| now.since(*at) < RESTART_WINDOW);
            if restarts.len() >= MAX_RESTARTS_PER_WINDOW {
                return WatchEnded::GaveUp {
                    restarts: restarts.len(),
                };
            }
            self.clock.wait(RESTART_DELAY);
            restarts.push_back(self.clock.now());
        }
    }

    fn listen_until_stopped(&mut self) {
        let Ok(signals) = self.keyboard.start() else {
            return;
        };
        for signal in signals {
            match signal {
                KeyboardSignal::Event(event) => {
                    if self.detector.on_event(&event) == Recognition::Toggle {
                        self.toggle.toggle();
                    }
                }
                KeyboardSignal::Stopped => return,
            }
        }
    }
}
