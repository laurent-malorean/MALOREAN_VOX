//! `KeyboardLink` : lien partagé entre l'écoute du clavier (`SwiftKeyboard`, qui lance `vox-clavier` et lit ses
//! réponses) et l'écrivain (`SwiftTextWriter`, qui lui envoie les commandes `type`). Chaque lancement de
//! `vox-clavier` a sa génération : la fin d'un lancement ne fait échouer que ses propres écritures en attente.
//! Les commandes partent sur un fil d'envoi propre au lancement : celui qui écrit n'attend jamais un tuyau plein.
//! Barrière des écritures (`WriteGate`, règle `ecriture.jamais-apres-expiration`) : après l'ordre d'arrêt d'une
//! écriture expirée, aucune écriture ne part tant que l'arrêt n'est pas confirmé ou que son lancement n'est pas
//! terminé ; les écritures suivantes sont retenues, dans l'ordre, puis envoyées une fois chacune. Le texte n'est
//! gardé que dans la commande en cours d'envoi, ou dans une écriture retenue jusqu'à son envoi ou son expiration.

use crate::keyboard::contract::KeyCommand;
use application::ports::{Moment, WriteDone};
use domain::writing::{STOP_CONFIRM_TIMEOUT, WriteOutcome};
use std::collections::{HashMap, VecDeque};
use std::io::Write;
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard, Weak};
use std::thread;

/// Longueur maximale d'une ligne de commande, en octets, fin de ligne non comprise (1 Mio).
pub const MAX_COMMAND_BYTES: usize = 1 << 20;

/// Numéro d'un lancement de `vox-clavier`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Generation(u64);

/// Une ligne confiée au fil d'envoi, fin de ligne comprise, avec le numéro de l'écriture qu'elle envoie (`None` pour
/// un ordre d'arrêt : un ordre que le tuyau refuse ne fait rien échouer, et ne vaut jamais confirmation).
type Outgoing = (Option<u64>, Vec<u8>);

/// Fin forcée d'un lancement : termine son programme.
type End = Box<dyn FnOnce() + Send>;

/// Ce qu'a fait l'ordre d'arrêt de la dernière écriture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StopOrder {
    /// Elle était envoyée et attendait sa réponse : l'ordre `stop` est parti, la barrière est fermée jusqu'à sa
    /// confirmation ou la fin forcée de son lancement, `STOP_CONFIRM_TIMEOUT` plus tard.
    Sent,
    /// Elle était retenue : elle est retirée et ne part jamais.
    Dropped,
    /// Elle avait déjà rendu son résultat, ou son lancement n'est plus attaché : rien n'est envoyé.
    Nothing,
}

/// Ce qu'a fait la fin forcée du lancement d'une écriture expirée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ended {
    /// Arrêt non confirmé à temps : le lancement est détaché et son programme terminé de force. Les écritures
    /// retenues attendent le lancement suivant.
    Killed,
    /// Le délai de confirmation n'est pas encore échu : rien n'est fait.
    NotYet,
    /// Aucun arrêt n'attend de confirmation, ou son lancement n'est plus attaché : rien à terminer.
    AlreadySettled,
}

/// Barrière des écritures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WriteGate {
    /// Les écritures partent dès qu'un lancement est attaché ; sans lancement, elles échouent aussitôt.
    Open,
    /// L'ordre d'arrêt de l'écriture `id` du lancement `generation` est parti : toute écriture est retenue. Sans
    /// confirmation à `kill_at`, le lancement est terminé de force.
    Stopping {
        generation: Generation,
        id: u64,
        kill_at: Moment,
    },
    /// Le lancement de l'écriture expirée a été terminé, de force ou seul : toute écriture est retenue jusqu'au
    /// lancement suivant.
    Relaunching,
}

/// La dernière écriture remise au lien : celle que vise l'ordre d'arrêt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Latest {
    /// Retenue, avec son rang parmi les retenues ; toujours encore retenue (`open` la remplace par `Sent` quand elle
    /// part).
    Held(u64),
    /// Envoyée, avec son numéro de commande.
    Sent(u64),
}

/// Lien entre l'écoute du clavier et l'écrivain.
#[derive(Debug, Clone, Default)]
pub struct KeyboardLink {
    shared: Arc<Mutex<LinkState>>,
}

/// Une écriture envoyée, qui attend la réponse de son lancement.
struct Pending {
    generation: Generation,
    done: WriteDone,
}

/// Une écriture retenue par la barrière.
struct Held {
    rank: u64,
    text: String,
    done: WriteDone,
}

/// L'entrée du lancement attaché.
struct Attached {
    generation: Generation,
    sender: Sender<Outgoing>,
    end: End,
}

struct LinkState {
    /// Dernière génération donnée.
    generation: u64,
    /// Entrée du lancement en cours, s'il y en a un.
    input: Option<Attached>,
    /// Dernier numéro de commande donné.
    last_id: u64,
    pending: HashMap<u64, Pending>,
    gate: WriteGate,
    held: VecDeque<Held>,
    /// Dernier rang donné à une écriture retenue.
    last_rank: u64,
    latest: Option<Latest>,
}

impl Default for LinkState {
    fn default() -> Self {
        Self {
            generation: 0,
            input: None,
            last_id: 0,
            pending: HashMap::new(),
            gate: WriteGate::Open,
            held: VecDeque::new(),
            last_rank: 0,
            latest: None,
        }
    }
}

impl std::fmt::Debug for LinkState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LinkState")
            .field("generation", &self.generation)
            .field("attached", &self.input.as_ref().map(|a| a.generation))
            .field("last_id", &self.last_id)
            .field("pending", &self.pending.len())
            .field("gate", &self.gate)
            .field("held", &self.held.len())
            .finish_non_exhaustive()
    }
}

impl LinkState {
    /// Confie la commande `type` de `text` au lancement attaché ; rend son numéro, ou `done` si elle ne peut pas
    /// partir.
    fn send_type(&mut self, text: &str, done: WriteDone) -> Result<u64, WriteDone> {
        let Some(attached) = self.input.as_ref() else {
            return Err(done);
        };
        let generation = attached.generation;
        let id = self.last_id + 1;
        let command = KeyCommand::Type {
            id,
            text: text.to_owned(),
        };
        let Some(line) = command_line(&command) else {
            return Err(done);
        };
        if attached.sender.send((Some(id), line)).is_err() {
            return Err(done);
        }
        self.last_id = id;
        self.pending.insert(id, Pending { generation, done });
        Ok(id)
    }

    /// Barrière ouverte : envoie les écritures retenues, dans l'ordre ; rend la fin de celles qui n'ont pas pu
    /// partir.
    fn open(&mut self) -> Vec<WriteDone> {
        self.gate = WriteGate::Open;
        let mut failed = Vec::new();
        while let Some(held) = self.held.pop_front() {
            let sent = self.send_type(&held.text, held.done);
            if self.latest == Some(Latest::Held(held.rank)) {
                self.latest = sent.as_ref().ok().map(|id| Latest::Sent(*id));
            }
            if let Err(done) = sent {
                failed.push(done);
            }
        }
        failed
    }

    /// Vrai si l'arrêt en cours attend la confirmation de l'écriture `id` du lancement `generation`.
    fn stops(&self, generation: Generation, id: u64) -> bool {
        matches!(self.gate, WriteGate::Stopping { generation: g, id: i, .. } if g == generation && i == id)
    }
}

impl KeyboardLink {
    /// Rattache l'entrée d'un nouveau lancement, avec sa fin forcée ; rend sa génération. L'entrée précédente est
    /// détachée. La barrière s'ouvre : les écritures retenues partent vers ce lancement.
    pub fn attach(
        &self,
        input: impl Write + Send + 'static,
        end: impl FnOnce() + Send + 'static,
    ) -> Generation {
        let (generation, failed) = {
            let mut state = self.state();
            state.generation += 1;
            let generation = Generation(state.generation);
            let (sender, outgoing) = channel::<Outgoing>();
            let link = Arc::downgrade(&self.shared);
            thread::spawn(move || send_commands(input, &outgoing, &link, generation));
            state.input = Some(Attached {
                generation,
                sender,
                end: Box::new(end),
            });
            (generation, state.open())
        };
        fail_all(failed);
        generation
    }

    /// Détache l'entrée du lancement en cours : elle se ferme une fois les commandes déjà confiées envoyées.
    pub fn detach(&self) {
        self.state().input = None;
    }

    /// Envoie la commande `type` de `text` au lancement en cours ; `done` reçoit le résultat. Pendant l'arrêt d'une
    /// écriture expirée, l'écriture est retenue jusqu'à l'ouverture de la barrière. Sans lancement attaché, ou pour
    /// une commande de plus de `MAX_COMMAND_BYTES`, `done` reçoit aussitôt `Failed`, et rien n'est envoyé.
    pub fn type_text(&self, text: &str, done: WriteDone) {
        let refused = {
            let mut state = self.state();
            state.latest = None;
            if state.gate == WriteGate::Open {
                match state.send_type(text, done) {
                    Ok(id) => {
                        state.latest = Some(Latest::Sent(id));
                        None
                    }
                    Err(done) => Some(done),
                }
            } else {
                state.last_rank += 1;
                let rank = state.last_rank;
                state.held.push_back(Held {
                    rank,
                    text: text.to_owned(),
                    done,
                });
                state.latest = Some(Latest::Held(rank));
                None
            }
        };
        if let Some(done) = refused {
            done(WriteOutcome::Failed);
        }
    }

    /// Arrête la dernière écriture remise, expirée à `now`, si elle n'a pas rendu son résultat. Retenue : retirée.
    /// Envoyée à son lancement encore attaché : l'ordre `stop` part après sa commande, et la barrière se ferme.
    /// Dans tous les cas, sa fin n'est plus jamais appelée.
    pub fn stop_expired(&self, now: Moment) -> StopOrder {
        let mut state = self.state();
        match state.latest.take() {
            Some(Latest::Held(rank)) => {
                state.held.retain(|held| held.rank != rank);
                StopOrder::Dropped
            }
            Some(Latest::Sent(id)) => {
                let Some(pending) = state.pending.remove(&id) else {
                    return StopOrder::Nothing;
                };
                let Some(attached) = state
                    .input
                    .as_ref()
                    .filter(|attached| attached.generation == pending.generation)
                else {
                    return StopOrder::Nothing;
                };
                // Fil d'envoi déjà fini : l'ordre ne part pas, et la fin forcée terminera le lancement.
                command_line(&KeyCommand::Stop { id })
                    .and_then(|line| attached.sender.send((None, line)).ok());
                state.gate = WriteGate::Stopping {
                    generation: pending.generation,
                    id,
                    kill_at: now.after(STOP_CONFIRM_TIMEOUT),
                };
                StopOrder::Sent
            }
            None => StopOrder::Nothing,
        }
    }

    /// Réponse `stopped` du lancement `generation` à la commande `id`. Confirmation de l'arrêt en cours : la barrière
    /// s'ouvre. Toute autre confirmation ne change rien.
    pub fn stopped(&self, generation: Generation, id: u64) {
        let failed = {
            let mut state = self.state();
            if state.stops(generation, id) {
                state.open()
            } else {
                Vec::new()
            }
        };
        fail_all(failed);
    }

    /// Réponse `typed` du lancement `generation` à la commande `id`. La fin de l'écriture dont l'arrêt est en cours
    /// vaut confirmation. Une réponse à une commande inconnue, déjà rendue, ou d'un autre lancement ne change rien.
    pub fn complete(&self, generation: Generation, id: u64, outcome: WriteOutcome) {
        let (pending, failed) = {
            let mut state = self.state();
            if state.stops(generation, id) {
                (None, state.open())
            } else {
                let pending = match state.pending.get(&id) {
                    Some(pending) if pending.generation == generation => state.pending.remove(&id),
                    _ => None,
                };
                (pending, Vec::new())
            }
        };
        if let Some(pending) = pending {
            (pending.done)(outcome);
        }
        fail_all(failed);
    }

    /// À `now`, termine de force le lancement dont l'arrêt n'est pas confirmé `STOP_CONFIRM_TIMEOUT` après l'ordre :
    /// il est détaché, puis son programme est terminé, hors du verrou. Une confirmation arrivée ensuite est ignorée.
    pub fn end_unconfirmed(&self, now: Moment) -> Ended {
        let end = {
            let mut state = self.state();
            let WriteGate::Stopping { kill_at, .. } = state.gate else {
                return Ended::AlreadySettled;
            };
            if now < kill_at {
                return Ended::NotYet;
            }
            state.gate = WriteGate::Relaunching;
            // Pendant `Stopping`, le lancement attaché est toujours celui de l'écriture expirée, ou aucun :
            // `stop_expired` ne ferme la barrière que pour le lancement attaché, `attach` la rouvre toujours, et
            // `detach`, `fail_generation` ou cette fin ne font que le détacher. Le lancement pris ici est donc le sien.
            let Some(attached) = state.input.take() else {
                return Ended::AlreadySettled;
            };
            attached.end
        };
        end();
        Ended::Killed
    }

    /// Fin du lancement `generation` : chacune de ses écritures en attente échoue ; s'il était attaché, il est
    /// détaché, et les écritures suivantes échouent aussitôt, sauf pendant l'arrêt d'une de ses écritures : elles
    /// sont alors retenues pour le lancement suivant.
    pub fn fail_generation(&self, generation: Generation) {
        let failed: Vec<Pending> = {
            let mut state = self.state();
            if state
                .input
                .as_ref()
                .is_some_and(|a| a.generation == generation)
            {
                state.input = None;
            }
            if matches!(state.gate, WriteGate::Stopping { generation: g, .. } if g == generation) {
                state.gate = WriteGate::Relaunching;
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

/// Fait échouer les écritures qui n'ont pas pu partir.
fn fail_all(failed: Vec<WriteDone>) {
    for done in failed {
        done(WriteOutcome::Failed);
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

/// Fil d'envoi d'un lancement : écrit chaque ligne reçue, dans l'ordre ; une commande `type` que le tuyau refuse
/// échoue. Finit quand le lancement est détaché, ce qui ferme son entrée.
fn send_commands(
    mut input: impl Write,
    outgoing: &std::sync::mpsc::Receiver<Outgoing>,
    link: &Weak<Mutex<LinkState>>,
    generation: Generation,
) {
    for (id, line) in outgoing {
        if input.write_all(&line).and_then(|()| input.flush()).is_err()
            && let Some(id) = id
            && let Some(shared) = link.upgrade()
        {
            KeyboardLink { shared }.complete(generation, id, WriteOutcome::Failed);
        }
    }
}
