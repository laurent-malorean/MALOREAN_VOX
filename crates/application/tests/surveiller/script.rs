//! Un clavier écrit d'avance pour le choix du raccourci de dictée : le script d'une session mêle les gestes au clavier
//! et les demandes du contrôle « Raccourci », et une fausse écoute du clavier les pose dans la file du raccourci, dans
//! l'ordre. Partagé par les tests de la surveillance du raccourci et ceux de la dictée.

use application::ports::{KeyboardEvents, KeyboardSignal, KeyboardUnavailable};
use application::shortcut_requests::ShortcutRequests;
use domain::keyboard::{Key, KeyAction, KeyTime, KeyboardEvent, PressedModifiers, SidedModifier};
use std::sync::mpsc::{Receiver, Sender, channel};

/// Un pas du script d'une session : un signal de l'écoute du clavier, ou une demande du contrôle « Raccourci ».
#[derive(Debug, Clone, Copy)]
pub(crate) enum Step {
    Key(KeyboardSignal),
    Begin(KeyTime),
    Cancel,
    Restore,
}

/// Fausse écoute du clavier pour le choix du raccourci : à son premier démarrage, pose dans la file du raccourci,
/// dans l'ordre, chaque pas du script (signaux du clavier et demandes des Réglages mêlés), puis l'arrêt de l'écoute ;
/// elle ne redémarre plus ensuite. Les signaux passent par `ShortcutRequests::keyboard`, comme ceux d'une vraie
/// écoute ; le canal rendu reste ouvert et vide, pour que rien d'autre n'arrive dans la file.
#[derive(Debug)]
pub(crate) struct ScriptedKeyboard {
    script: Option<Vec<Step>>,
    requests: ShortcutRequests,
    open: Vec<Sender<KeyboardSignal>>,
}

impl ScriptedKeyboard {
    pub(crate) const fn new(script: Vec<Step>, requests: ShortcutRequests) -> Self {
        Self {
            script: Some(script),
            requests,
            open: Vec::new(),
        }
    }
}

impl KeyboardEvents for ScriptedKeyboard {
    fn start(&mut self) -> Result<Receiver<KeyboardSignal>, KeyboardUnavailable> {
        let script = self.script.take().ok_or(KeyboardUnavailable)?;
        for step in script {
            match step {
                Step::Key(signal) => self.requests.keyboard(signal),
                Step::Begin(since) => self.requests.begin_capture(since),
                Step::Cancel => self.requests.cancel_capture(),
                Step::Restore => self.requests.restore_default(),
            }
        }
        self.requests.keyboard(KeyboardSignal::Stopped);
        let (sender, receiver) = channel();
        self.open.push(sender);
        Ok(receiver)
    }
}

pub(crate) const fn at(ms: u64) -> KeyTime {
    KeyTime::from_nanos(ms * 1_000_000)
}

/// Le script d'une session : gestes au clavier, qui tiennent les modificateurs enfoncés comme l'écoute du clavier
/// (modificateurs après l'événement), et demandes du contrôle « Raccourci ».
#[derive(Debug)]
pub(crate) struct Script {
    pub(crate) steps: Vec<Step>,
    pressed: PressedModifiers,
}

impl Script {
    pub(crate) const fn new() -> Self {
        Self {
            steps: Vec::new(),
            pressed: PressedModifiers::NONE,
        }
    }

    /// Clic sur le contrôle « Raccourci » à l'heure `ms` (même base de temps que le clavier).
    pub(crate) fn begin(mut self, ms: u64) -> Self {
        self.steps.push(Step::Begin(at(ms)));
        self
    }

    /// Second clic, clic ailleurs, perte du premier plan ou fermeture des Réglages.
    pub(crate) fn cancel(mut self) -> Self {
        self.steps.push(Step::Cancel);
        self
    }

    /// « Rétablir le raccourci par défaut ».
    pub(crate) fn restore(mut self) -> Self {
        self.steps.push(Step::Restore);
        self
    }

    pub(crate) fn send(mut self, key: Key, action: KeyAction, ms: u64) -> Self {
        self.steps
            .push(Step::Key(KeyboardSignal::Event(KeyboardEvent {
                key,
                action,
                modifiers: self.pressed,
                at: at(ms),
            })));
        self
    }

    pub(crate) fn press_modifier(mut self, modifier: SidedModifier, ms: u64) -> Self {
        self.pressed = self.pressed.with(modifier);
        self.send(Key::Modifier(modifier), KeyAction::Press, ms)
    }

    pub(crate) fn release_modifier(mut self, modifier: SidedModifier, ms: u64) -> Self {
        self.pressed = self.pressed.without(modifier);
        self.send(Key::Modifier(modifier), KeyAction::Release, ms)
    }

    /// Tapotement de 100 ms d'une touche de modificateur.
    pub(crate) fn tap(self, modifier: SidedModifier, ms: u64) -> Self {
        self.press_modifier(modifier, ms)
            .release_modifier(modifier, ms + 100)
    }

    /// `modifiers` pressés juste avant, puis `key` pressée à l'heure `ms` et relâchée, puis les modificateurs relâchés.
    pub(crate) fn chord(self, modifiers: &[SidedModifier], key: Key, ms: u64) -> Self {
        let mut script = self;
        for (index, modifier) in (0..).zip(modifiers) {
            script = script.press_modifier(*modifier, ms - 40 + index);
        }
        script = script
            .send(key, KeyAction::Press, ms)
            .send(key, KeyAction::Release, ms + 50);
        for (index, modifier) in (0..).zip(modifiers) {
            script = script.release_modifier(*modifier, ms + 60 + index);
        }
        script
    }

    /// Une touche pressée seule à l'heure `ms`.
    pub(crate) fn key(self, key: Key, ms: u64) -> Self {
        self.chord(&[], key, ms)
    }

    /// `modifiers` pressés ensemble à l'heure `ms`, maintenus `held_ms`, puis relâchés sans autre touche.
    pub(crate) fn hold_together(self, modifiers: &[SidedModifier], ms: u64, held_ms: u64) -> Self {
        let mut script = self;
        for modifier in modifiers {
            script = script.press_modifier(*modifier, ms);
        }
        for modifier in modifiers {
            script = script.release_modifier(*modifier, ms + held_ms);
        }
        script
    }
}
