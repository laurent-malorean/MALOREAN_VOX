//! Messages de `vox-clavier` (sortie standard, une ligne JSON par message) : source unique du contrat, que le
//! programme Swift suit. Les champs inconnus sont tolérés ; tout le reste doit avoir le bon type.

use serde::{Deserialize, Serialize};

/// Un message de `vox-clavier`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum KeyMessage {
    /// L'écoute du clavier est installée et active ; écrit une fois, avant tout autre message.
    Ready,
    /// Un événement d'une touche.
    Key(KeyFields),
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
