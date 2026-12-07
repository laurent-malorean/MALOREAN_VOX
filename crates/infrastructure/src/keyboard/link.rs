//! `KeyboardLink` : lien partagé entre l'écoute du clavier (`SwiftKeyboard`, qui lance `vox-clavier` et lit ses
//! réponses) et l'écrivain (`SwiftTextWriter`, qui lui envoie les commandes `type`). Chaque lancement de
//! `vox-clavier` a sa génération : la fin d'un lancement ne fait échouer que ses propres écritures en attente.
//! Les commandes partent sur un fil d'envoi propre au lancement : celui qui écrit n'attend jamais un tuyau plein.
//! Le texte n'est jamais gardé ailleurs que dans la commande en cours d'envoi.

use crate::keyboard::contract::KeyCommand;
use domain::writing::WriteOutcome;
use std::collections::HashMap;
use std::io::Write;
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard, Weak};
use std::thread;

/// À appeler une fois la frappe finie, avec son résultat, depuis n'importe quel fil.
pub type TypingDone = Box<dyn FnOnce(WriteOutcome) + Send>;

/// Longueur maximale d'une ligne de commande, en octets, fin de ligne non comprise (1 Mio).
pub const MAX_COMMAND_BYTES: usize = 1 << 20;

/// Numéro d'un lancement de `vox-clavier`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Generation(u64);

/// Une commande confiée au fil d'envoi : son numéro et sa ligne, fin de ligne comprise.
type Outgoing = (u64, Vec<u8>);

/// Lien entre l'écoute du clavier et l'écrivain.
#[derive(Debug, Clone, Default)]
pub struct KeyboardLink {
    shared: Arc<Mutex<LinkState>>,
}

/// Une écriture envoyée, qui attend la réponse de son lancement.
struct Pending {
    generation: Generation,
    done: TypingDone,
}

#[derive(Default)]
struct LinkState {
    /// Dernière génération donnée.
    generation: u64,
    /// Fil d'envoi du lancement en cours, s'il y en a un.
    input: Option<(Generation, Sender<Outgoing>)>,
    /// Dernier numéro de commande donné.
    last_id: u64,
    pending: HashMap<u64, Pending>,
}

impl std::fmt::Debug for LinkState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LinkState")
            .field("generation", &self.generation)
            .field("attached", &self.input.as_ref().map(|(g, _)| *g))
            .field("last_id", &self.last_id)
            .field("pending", &self.pending.len())
            .finish()
    }
}

impl KeyboardLink {
    /// Rattache l'entrée d'un nouveau lancement ; rend sa génération. L'entrée précédente est détachée.
    pub fn attach(&self, input: impl Write + Send + 'static) -> Generation {
        let mut state = self.state();
        state.generation += 1;
        let generation = Generation(state.generation);
        let (sender, outgoing) = channel::<Outgoing>();
        let link = Arc::downgrade(&self.shared);
        thread::spawn(move || send_commands(input, &outgoing, &link, generation));
        state.input = Some((generation, sender));
        generation
    }

    /// Détache l'entrée du lancement en cours : elle se ferme une fois les commandes déjà confiées envoyées.
    pub fn detach(&self) {
        self.state().input = None;
    }

    /// Envoie la commande `type` de `text` au lancement en cours ; `done` reçoit le résultat. Sans lancement
    /// attaché, ou pour une commande de plus de `MAX_COMMAND_BYTES`, `done` reçoit aussitôt `Failed`, et rien n'est
    /// envoyé.
    pub fn type_text(&self, text: &str, done: TypingDone) {
        if let Err(done) = self.submit(text, done) {
            done(WriteOutcome::Failed);
        }
    }

    /// Confie la commande au fil d'envoi ; rend `done` si elle ne peut pas partir.
    fn submit(&self, text: &str, done: TypingDone) -> Result<(), TypingDone> {
        let mut state = self.state();
        let Some((generation, sender)) = state.input.clone() else {
            return Err(done);
        };
        let id = state.last_id + 1;
        let command = KeyCommand::Type {
            id,
            text: text.to_owned(),
        };
        let Some(line) = command_line(&command) else {
            return Err(done);
        };
        if sender.send((id, line)).is_err() {
            return Err(done);
        }
        state.last_id = id;
        state.pending.insert(id, Pending { generation, done });
        Ok(())
    }

    /// Réponse `typed` du lancement `generation` à la commande `id`. Une réponse à une commande inconnue, déjà
    /// rendue, ou d'un autre lancement ne change rien.
    pub fn complete(&self, generation: Generation, id: u64, outcome: WriteOutcome) {
        let pending = {
            let mut state = self.state();
            match state.pending.get(&id) {
                Some(pending) if pending.generation == generation => state.pending.remove(&id),
                _ => None,
            }
        };
        if let Some(pending) = pending {
            (pending.done)(outcome);
        }
    }

    /// Fin du lancement `generation` : chacune de ses écritures en attente échoue ; s'il était attaché, il est
    /// détaché, et les écritures suivantes échouent aussitôt.
    pub fn fail_generation(&self, generation: Generation) {
        let failed: Vec<Pending> = {
            let mut state = self.state();
            if state.input.as_ref().is_some_and(|(g, _)| *g == generation) {
                state.input = None;
            }
            let ids: Vec<u64> = state
                .pending
                .iter()
                .filter(|(_, pending)| pending.generation == generation)
                .map(|(id, _)| *id)
                .collect();
            ids.iter()
                .filter_map(|id| state.pending.remove(id))
                .collect()
        };
        for pending in failed {
            (pending.done)(WriteOutcome::Failed);
        }
    }

    /// L'état partagé. Un fil qui a paniqué en le tenant n'a laissé que des numéros et des attentes, toujours
    /// cohérents entre deux instructions : l'état est repris tel quel.
    fn state(&self) -> MutexGuard<'_, LinkState> {
        self.shared
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

/// La ligne de la commande, fin de ligne comprise ; `None` au-delà de `MAX_COMMAND_BYTES`.
fn command_line(command: &KeyCommand) -> Option<Vec<u8>> {
    let mut line = serde_json::to_vec(command).ok()?;
    if line.len() > MAX_COMMAND_BYTES {
        return None;
    }
    line.push(b'\n');
    Some(line)
}

/// Fil d'envoi d'un lancement : écrit chaque commande reçue, dans l'ordre ; une commande que le tuyau refuse
/// échoue. Finit quand le lancement est détaché, ce qui ferme son entrée.
fn send_commands(
    mut input: impl Write,
    outgoing: &std::sync::mpsc::Receiver<Outgoing>,
    link: &Weak<Mutex<LinkState>>,
    generation: Generation,
) {
    for (id, line) in outgoing {
        if input.write_all(&line).and_then(|()| input.flush()).is_err()
            && let Some(shared) = link.upgrade()
        {
            KeyboardLink { shared }.complete(generation, id, WriteOutcome::Failed);
        }
    }
}
