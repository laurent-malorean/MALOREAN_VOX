//! Contrat de `vox-clavier`, source unique que le programme Swift suit : messages de sa sortie standard (une ligne
//! JSON par message), commandes de son entrée standard (une ligne JSON par commande, UTF-8), réponse de
//! `vox-clavier secure-input`. Les champs inconnus sont tolérés ; tout le reste doit avoir le bon type.
//! Réservée aux tests : `vox-clavier event-time <ns>` écrit un seul message `key` (pression de ⌘ droite à l'heure
//! `<ns>`, par le chemin de l'écoute) puis quitte (code 0) ; code 2, sans rien écrire, si l'heure manque ou est
//! illisible.

use domain::writing::{SecureInput, WriteOutcome};
use serde::{Deserialize, Serialize};

/// Un message de `vox-clavier`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum KeyMessage {
    /// L'écoute du clavier est installée et active ; écrit une fois, avant tout autre message.
    Ready,
    /// Un événement d'une touche.
    Key(KeyFields),
    /// Fin d'une commande `type` : sa seule réponse finale, sauf si elle a été arrêtée avant (`stopped`).
    Typed {
        /// Le numéro de la commande.
        id: u64,
        /// Le résultat de la frappe.
        outcome: TypedOutcome,
    },
    /// Confirmation de l'arrêt d'une commande `type` par une commande `stop` : elle n'a jamais commencé, ou sa frappe
    /// s'est arrêtée avant le morceau suivant. Seule réponse finale de cette commande, à la place de `typed`.
    Stopped {
        /// Le numéro de la commande arrêtée.
        id: u64,
    },
}

/// Le résultat d'une frappe, tel que l'écrit `vox-clavier`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TypedOutcome {
    /// Le texte a été tapé en entier.
    Written,
    /// La saisie sécurisée a arrêté la frappe.
    SecureInput,
    /// Un événement n'a pas pu être créé, ou la destination n'a pas pu être lue au début de l'écriture.
    Failed,
    /// L'application au premier plan a changé, ou n'a plus pu être lue, pendant la frappe : le reste du texte est
    /// perdu.
    Interrupted,
}

impl From<TypedOutcome> for WriteOutcome {
    fn from(outcome: TypedOutcome) -> Self {
        match outcome {
            TypedOutcome::Written => Self::Written,
            TypedOutcome::SecureInput => Self::SecureInput,
            TypedOutcome::Failed => Self::Failed,
            TypedOutcome::Interrupted => Self::Interrupted,
        }
    }
}

/// Une commande à `vox-clavier`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum KeyCommand {
    /// Taper `text` tel quel.
    Type {
        /// Numéro de la commande, de 1 en montant ; repris par la réponse `typed`.
        id: u64,
        /// Le texte à taper.
        text: String,
    },
    /// Arrêter la commande `type` de ce numéro : elle ne commence jamais, ou sa frappe s'arrête avant le morceau
    /// suivant ; réponse `stopped`. Numéro jamais reçu ou commande déjà finie : ignorée, sans réponse.
    Stop {
        /// Numéro de la commande `type` à arrêter.
        id: u64,
    },
}

/// La réponse de `vox-clavier secure-input` : une ligne, puis fin du programme.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum SecureInputMessage {
    /// L'état de la saisie sécurisée.
    SecureInput {
        /// Vrai si la saisie sécurisée est active.
        active: bool,
    },
}

impl From<SecureInputMessage> for SecureInput {
    fn from(message: SecureInputMessage) -> Self {
        let SecureInputMessage::SecureInput { active } = message;
        if active { Self::Active } else { Self::Inactive }
    }
}

/// Les champs d'un événement d'une touche.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyFields {
    /// Ce que fait la touche.
    pub action: KeyMessageAction,
    /// Code de touche virtuel de macOS, de 0 à 127.
    pub code: u8,
    /// Le caractère que donne la touche sans modificateur dans la disposition du clavier en cours, s'il y en a un.
    pub character: Option<String>,
    /// Les modificateurs enfoncés après l'événement, et les indicateurs du verrouillage des majuscules et de Fn.
    pub flags: Vec<KeyFlag>,
    /// Heure de l'événement, en nanosecondes depuis le démarrage du Mac.
    pub time_ns: u64,
}

/// Ce que fait la touche.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum KeyMessageAction {
    /// Pression.
    Down,
    /// Relâchement.
    Up,
    /// Répétition d'une touche maintenue.
    Repeat,
}

/// Un indicateur de modificateur d'un événement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum KeyFlag {
    /// ⌘ gauche.
    CmdLeft,
    /// ⌘ droite.
    CmdRight,
    /// ⌥ gauche.
    OptionLeft,
    /// ⌥ droite.
    OptionRight,
    /// ⌃ gauche.
    ControlLeft,
    /// ⌃ droite.
    ControlRight,
    /// ⇧ gauche.
    ShiftLeft,
    /// ⇧ droite.
    ShiftRight,
    /// Verrouillage des majuscules : jamais un modificateur du raccourci de dictée.
    CapsLock,
    /// Touche Fn : jamais un modificateur du raccourci de dictée.
    Fn,
}

/// La réponse de `vox-clavier system-shortcuts` : une ligne, puis fin du programme.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum SystemShortcutsMessage {
    /// Le catalogue des raccourcis de macOS (`CopySymbolicHotKeys`).
    SystemShortcuts {
        /// Les raccourcis, actifs ou non ; absent si le catalogue n'a pas pu être lu.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        shortcuts: Option<Vec<SystemShortcutFields>>,
        /// Vrai si le catalogue n'a pas pu être lu.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        error: Option<bool>,
    },
}

/// Un raccourci de macOS, dans la réponse de `vox-clavier system-shortcuts`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SystemShortcutFields {
    /// Code de touche virtuel de macOS ; au-delà de 127, le raccourci n'a pas de touche.
    pub code: u32,
    /// Le caractère que donne la touche sans modificateur dans la disposition du clavier en cours, s'il y en a un.
    pub character: Option<String>,
    /// Ses modificateurs, sans côté.
    pub flags: Vec<ShortcutFlag>,
    /// Actif dans macOS.
    pub enabled: bool,
}

/// Un modificateur d'un raccourci de macOS, sans côté (le catalogue n'en distingue pas).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ShortcutFlag {
    /// ⌘
    Cmd,
    /// ⌥
    Option,
    /// ⌃
    Control,
    /// ⇧
    Shift,
}
