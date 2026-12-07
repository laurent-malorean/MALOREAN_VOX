//! Ce que le domaine sait d'un événement du clavier : la touche, ce qu'elle fait, les modificateurs enfoncés après
//! l'événement et son heure. Le verrouillage des majuscules et la touche Fn n'y sont pas représentables : ce ne sont
//! jamais des modificateurs du raccourci de dictée.

use std::time::Duration;

/// Marque des frappes simulées par l'application (`eventSourceUserData` des événements tapés par `vox-clavier`) :
/// l'écoute du clavier ne les rapporte jamais, et la fenêtre des Réglages ne les laisse agir que sur un champ de texte.
/// « VOXC » en ASCII ; aucune autre source d'événements connue ne la porte.
pub const SYNTHETIC_KEY_TAG: i64 = 0x564F_5843;

/// Un des quatre modificateurs, sans côté.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Modifier {
    /// ⌘
    Command,
    /// ⌥
    Option,
    /// ⌃
    Control,
    /// ⇧
    Shift,
}

impl Modifier {
    /// Les quatre modificateurs.
    pub const ALL: [Self; 4] = [Self::Command, Self::Option, Self::Control, Self::Shift];

    const fn bit(self) -> u8 {
        match self {
            Self::Command => 1,
            Self::Option => 2,
            Self::Control => 4,
            Self::Shift => 8,
        }
    }
}

/// Côté d'une touche de modificateur.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Side {
    /// Côté gauche du clavier.
    Left,
    /// Côté droit du clavier.
    Right,
}

/// Une des huit touches de modificateur : un modificateur et son côté.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SidedModifier {
    /// Le modificateur.
    pub modifier: Modifier,
    /// Son côté.
    pub side: Side,
}

impl SidedModifier {
    const fn bit(self) -> u8 {
        let unsided = self.modifier.bit();
        match self.side {
            Side::Left => unsided,
            Side::Right => unsided << 4,
        }
    }
}

/// Ensemble de modificateurs sans côté.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Modifiers(u8);

impl Modifiers {
    /// Aucun modificateur.
    pub const NONE: Self = Self(0);

    /// Cet ensemble, plus `modifier`.
    #[must_use]
    pub const fn with(self, modifier: Modifier) -> Self {
        Self(self.0 | modifier.bit())
    }

    /// Vrai si `modifier` est dans l'ensemble.
    #[must_use]
    pub const fn contains(self, modifier: Modifier) -> bool {
        self.0 & modifier.bit() != 0
    }

    /// Les modificateurs de cet ensemble et de `other`.
    #[must_use]
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}

/// Ensemble des touches de modificateur enfoncées, avec leur côté.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct PressedModifiers(u8);

impl PressedModifiers {
    /// Aucune touche de modificateur enfoncée.
    pub const NONE: Self = Self(0);

    /// Cet ensemble, plus `modifier`.
    #[must_use]
    pub const fn with(self, modifier: SidedModifier) -> Self {
        Self(self.0 | modifier.bit())
    }

    /// Cet ensemble, sans `modifier`.
    #[must_use]
    pub const fn without(self, modifier: SidedModifier) -> Self {
        Self(self.0 & !modifier.bit())
    }

    /// Les modificateurs enfoncés, sans leur côté.
    #[must_use]
    pub const fn unsided(self) -> Modifiers {
        Modifiers((self.0 | (self.0 >> 4)) & 0x0F)
    }
}

/// Touche de fonction F1 à F19.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FunctionKey(u8);

impl FunctionKey {
    /// La touche F`number`, pour `number` de 1 à 19 ; rien sinon.
    #[must_use]
    pub const fn new(number: u8) -> Option<Self> {
        if number >= 1 && number <= 19 {
            Some(Self(number))
        } else {
            None
        }
    }

    /// Son numéro.
    #[must_use]
    pub const fn number(self) -> u8 {
        self.0
    }
}

/// Touche qui ne donne pas de caractère mais porte un nom.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NamedKey {
    /// Retour.
    Return,
    /// Tab.
    Tab,
    /// Espace.
    Space,
    /// Échap.
    Escape,
    /// Suppr.
    Delete,
    /// Flèche gauche.
    LeftArrow,
    /// Flèche droite.
    RightArrow,
    /// Flèche haut.
    UpArrow,
    /// Flèche bas.
    DownArrow,
}

/// Le caractère que donne une touche dans la disposition du clavier en cours, sans modificateur. « D » et « d » sont
/// la même touche : seule règle de comparaison des touches de combinaison.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct KeyCharacter(char);

impl KeyCharacter {
    /// Le caractère, mis en minuscule quand sa minuscule est un seul caractère.
    #[must_use]
    pub fn new(character: char) -> Self {
        let mut lower = character.to_lowercase();
        match (lower.next(), lower.next()) {
            (Some(single), None) => Self(single),
            _ => Self(character),
        }
    }

    /// Le caractère.
    #[must_use]
    pub const fn character(self) -> char {
        self.0
    }
}

/// Une touche du clavier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Key {
    /// Touche de modificateur.
    Modifier(SidedModifier),
    /// Touche de fonction.
    Function(FunctionKey),
    /// Touche nommée.
    Named(NamedKey),
    /// Touche qui donne un caractère.
    Character(KeyCharacter),
    /// Touche sans caractère ni nom : jamais un raccourci, mais une « autre touche » pendant un tapotement.
    Unknown,
}

/// Ce que fait la touche.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum KeyAction {
    /// Pression.
    Press,
    /// Relâchement.
    Release,
    /// Répétition d'une touche maintenue.
    Repeat,
}

/// Heure d'un événement du clavier, en nanosecondes depuis le démarrage du Mac.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct KeyTime(u64);

impl KeyTime {
    /// L'heure `nanos`.
    #[must_use]
    pub const fn from_nanos(nanos: u64) -> Self {
        Self(nanos)
    }

    /// L'écart depuis `earlier` ; rien si `earlier` est plus tard.
    #[must_use]
    pub fn since(self, earlier: Self) -> Option<Duration> {
        self.0.checked_sub(earlier.0).map(Duration::from_nanos)
    }
}

/// Un événement du clavier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyboardEvent {
    /// La touche.
    pub key: Key,
    /// Ce qu'elle fait.
    pub action: KeyAction,
    /// Les touches de modificateur enfoncées après l'événement.
    pub modifiers: PressedModifiers,
    /// L'heure de l'événement.
    pub at: KeyTime,
}
