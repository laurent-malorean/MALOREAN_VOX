//! Le raccourci de dictée : sa reconnaissance à partir des événements du clavier, le choix d'un raccourci dans le
//! contrôle « Raccourci » (attente d'un geste, formes et refus), la règle `raccourci.pas-celui-de-macos` et son
//! écriture dans le fichier des réglages.

use crate::keyboard::{
    FunctionKey, Key, KeyAction, KeyCharacter, KeyTime, KeyboardEvent, Modifier, Modifiers,
    NamedKey, PressedModifiers, Side, SidedModifier,
};
use std::time::Duration;

/// Durée maximale d'un tapotement, en millisecondes (règle `tapotement.limite`).
pub const TAP_LIMIT_MS: u64 = 500;

/// Touche seule : une touche de modificateur prise seule comme raccourci de dictée, déclenchée par un tapotement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tap(pub SidedModifier);

/// Le raccourci de dictée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DictationShortcut {
    /// Touche seule.
    Tap(Tap),
    /// Touche de fonction, seule ou avec des modificateurs.
    FunctionKey {
        /// La touche.
        key: FunctionKey,
        /// Ses modificateurs exacts, sans côté.
        modifiers: Modifiers,
    },
    /// Combinaison : une autre touche avec des modificateurs.
    Combination {
        /// La touche.
        key: CombinationKey,
        /// Ses modificateurs exacts, sans côté.
        modifiers: Modifiers,
    },
}

/// Touche d'une combinaison.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CombinationKey {
    /// Touche reconnue par le caractère qu'elle donne.
    Character(KeyCharacter),
    /// Touche nommée.
    Named(NamedKey),
}

impl CombinationKey {
    const fn key(self) -> Key {
        match self {
            Self::Character(character) => Key::Character(character),
            Self::Named(named) => Key::Named(named),
        }
    }
}

/// Raccourci de dictée par défaut : « ⌘ droite » tapoté.
pub const DEFAULT_SHORTCUT: DictationShortcut = DictationShortcut::Tap(Tap(SidedModifier {
    modifier: Modifier::Command,
    side: Side::Right,
}));

/// Ce que donne un événement du clavier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Recognition {
    /// La dictée bascule.
    Toggle,
    /// Rien ne se déclenche.
    Nothing,
}

/// Reconnaît le tapotement d'une touche seule (règle `tapotement.limite`) : presser puis relâcher la touche en
/// `TAP_LIMIT_MS` au plus, sans aucune autre touche entre les deux. Le tapotement se décide au relâchement.
#[derive(Debug)]
pub struct TapDetector {
    key: SidedModifier,
    state: TapState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TapState {
    Idle,
    Pressed { since: KeyTime },
}

impl TapDetector {
    /// Un détecteur du tapotement de `tap`.
    #[must_use]
    pub const fn new(tap: Tap) -> Self {
        Self {
            key: tap.0,
            state: TapState::Idle,
        }
    }

    /// Ce que donne `event`.
    pub fn on_event(&mut self, event: &KeyboardEvent) -> Recognition {
        let is_key = event.key == Key::Modifier(self.key);
        match (self.state, event.action) {
            (_, KeyAction::Press)
                if is_key && event.modifiers == PressedModifiers::NONE.with(self.key) =>
            {
                self.state = TapState::Pressed { since: event.at };
                Recognition::Nothing
            }
            (TapState::Pressed { since }, KeyAction::Release) if is_key => {
                self.state = TapState::Idle;
                let limit = Duration::from_millis(TAP_LIMIT_MS);
                match event.at.since(since) {
                    Some(held) if held <= limit => Recognition::Toggle,
                    _ => Recognition::Nothing,
                }
            }
            (_, KeyAction::Press | KeyAction::Repeat) => {
                self.state = TapState::Idle;
                Recognition::Nothing
            }
            (_, KeyAction::Release) => Recognition::Nothing,
        }
    }

    /// Oublie une pression vue.
    pub const fn reset(&mut self) {
        self.state = TapState::Idle;
    }
}

/// Reconnaît le raccourci de dictée dans la suite des événements du clavier. Une touche seule passe par son
/// `TapDetector` ; une touche de fonction ou une combinaison bascule à la pression de sa touche avec exactement ses
/// modificateurs, jamais à une répétition (règle `raccourci.une-pression-une-bascule`).
#[derive(Debug)]
pub struct ShortcutDetector {
    detector: Detector,
}

#[derive(Debug)]
enum Detector {
    Tap(TapDetector),
    Press { key: Key, modifiers: Modifiers },
}

impl ShortcutDetector {
    /// Un détecteur du raccourci `shortcut`.
    #[must_use]
    pub const fn new(shortcut: DictationShortcut) -> Self {
        let detector = match shortcut {
            DictationShortcut::Tap(tap) => Detector::Tap(TapDetector::new(tap)),
            DictationShortcut::FunctionKey { key, modifiers } => Detector::Press {
                key: Key::Function(key),
                modifiers,
            },
            DictationShortcut::Combination { key, modifiers } => Detector::Press {
                key: key.key(),
                modifiers,
            },
        };
        Self { detector }
    }

    /// Ce que donne `event`.
    pub fn on_event(&mut self, event: &KeyboardEvent) -> Recognition {
        match &mut self.detector {
            Detector::Tap(tap) => tap.on_event(event),
            Detector::Press { key, modifiers }
                if event.action == KeyAction::Press
                    && event.key == *key
                    && event.modifiers.unsided() == *modifiers =>
            {
                Recognition::Toggle
            }
            Detector::Press { .. } => Recognition::Nothing,
        }
    }

    /// Oublie une pression vue avant un arrêt de l'écoute du clavier.
    pub const fn reset(&mut self) {
        if let Detector::Tap(tap) = &mut self.detector {
            tap.reset();
        }
    }
}

/// Numéro de la dernière touche de fonction qui peut servir de raccourci de dictée : F13 à F19 sont refusées.
const LAST_FUNCTION_KEY: u8 = 12;

/// Pourquoi un geste ne devient pas le raccourci de dictée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShortcutRefusal {
    /// Une lettre ou un chiffre sans ⌘ ni ⌃ : il taperait du texte.
    TypesText,
    /// Échap, Espace, Retour, Tab ou une flèche sans ⌘ ni ⌃.
    SpecialKeyAlone,
    /// Aucune des trois formes : deux modificateurs tapotés ensemble, Suppr seule, F13 à F19, ponctuation seule…
    NotAShortcut,
    /// Raccourci déjà pris par macOS (règle `raccourci.pas-celui-de-macos`).
    TakenByMacos,
}

impl DictationShortcut {
    /// Le raccourci de dictée que forme la touche `key` pressée avec exactement `modifiers` (pour une touche seule :
    /// aucun autre modificateur), ou son refus. Seule implémentation des trois formes et des refus de forme.
    ///
    /// # Errors
    ///
    /// Le refus du geste, s'il n'a aucune des trois formes.
    pub fn from_gesture(key: Key, modifiers: Modifiers) -> Result<Self, ShortcutRefusal> {
        let command_or_control =
            modifiers.contains(Modifier::Command) || modifiers.contains(Modifier::Control);
        match key {
            Key::Modifier(modifier) if modifiers == Modifiers::NONE => Ok(Self::Tap(Tap(modifier))),
            Key::Function(function) if function.number() <= LAST_FUNCTION_KEY => {
                Ok(Self::FunctionKey {
                    key: function,
                    modifiers,
                })
            }
            Key::Modifier(_) | Key::Function(_) | Key::Unknown => {
                Err(ShortcutRefusal::NotAShortcut)
            }
            Key::Named(named) if command_or_control => Ok(Self::Combination {
                key: CombinationKey::Named(named),
                modifiers,
            }),
            Key::Character(character) if command_or_control => Ok(Self::Combination {
                key: CombinationKey::Character(character),
                modifiers,
            }),
            Key::Named(NamedKey::Delete) => Err(ShortcutRefusal::NotAShortcut),
            Key::Named(_) => Err(ShortcutRefusal::SpecialKeyAlone),
            Key::Character(character) if character.character().is_alphanumeric() => {
                Err(ShortcutRefusal::TypesText)
            }
            Key::Character(_) => Err(ShortcutRefusal::NotAShortcut),
        }
    }

    /// Le texte du raccourci dans le fichier des réglages : `Cmd droite` pour une touche seule ; sinon les
    /// modificateurs dans l'ordre `Ctrl`, `Option`, `Shift`, `Cmd`, joints par `+`, puis la touche (`F5`,
    /// `Ctrl+Shift+D`, `Cmd+,`, `Ctrl+Return`).
    #[must_use]
    pub fn to_stored(&self) -> String {
        match *self {
            Self::Tap(Tap(SidedModifier { modifier, side })) => {
                format!("{} {}", modifier_name(modifier), side_name(side))
            }
            Self::FunctionKey { key, modifiers } => {
                with_modifiers(modifiers, &format!("F{}", key.number()))
            }
            Self::Combination {
                key: CombinationKey::Named(named),
                modifiers,
            } => with_modifiers(modifiers, named_key_name(named)),
            Self::Combination {
                key: CombinationKey::Character(character),
                modifiers,
            } => with_modifiers(modifiers, &stored_character(character).to_string()),
        }
    }

    /// Le raccourci écrit `text` dans le fichier des réglages (modificateurs dans n'importe quel ordre, chacun une
    /// fois au plus) ; rien si le texte est mal formé ou si sa forme est refusée : il repasse par `from_gesture`.
    #[must_use]
    pub fn from_stored(text: &str) -> Option<Self> {
        if let Some(tap) = stored_tap(text) {
            return Self::from_gesture(Key::Modifier(tap), Modifiers::NONE).ok();
        }
        let mut modifiers = Modifiers::NONE;
        let mut rest = text;
        while let Some((name, after)) = rest.split_once('+') {
            let Some(modifier) = modifier_named(name) else {
                break;
            };
            if modifiers.contains(modifier) {
                return None;
            }
            modifiers = modifiers.with(modifier);
            rest = after;
        }
        Self::from_gesture(stored_key(rest)?, modifiers).ok()
    }
}

/// Ordre des modificateurs dans le fichier des réglages, celui d'Apple (⌃⌥⇧⌘).
const STORED_ORDER: [Modifier; 4] = [
    Modifier::Control,
    Modifier::Option,
    Modifier::Shift,
    Modifier::Command,
];

/// Les touches nommées, pour relire leur nom.
const NAMED_KEYS: [NamedKey; 9] = [
    NamedKey::Return,
    NamedKey::Tab,
    NamedKey::Space,
    NamedKey::Escape,
    NamedKey::Delete,
    NamedKey::LeftArrow,
    NamedKey::RightArrow,
    NamedKey::UpArrow,
    NamedKey::DownArrow,
];

const fn modifier_name(modifier: Modifier) -> &'static str {
    match modifier {
        Modifier::Control => "Ctrl",
        Modifier::Option => "Option",
        Modifier::Shift => "Shift",
        Modifier::Command => "Cmd",
    }
}

fn modifier_named(name: &str) -> Option<Modifier> {
    STORED_ORDER
        .into_iter()
        .find(|modifier| modifier_name(*modifier) == name)
}

const fn side_name(side: Side) -> &'static str {
    match side {
        Side::Left => "gauche",
        Side::Right => "droite",
    }
}

const fn named_key_name(key: NamedKey) -> &'static str {
    match key {
        NamedKey::Return => "Return",
        NamedKey::Tab => "Tab",
        NamedKey::Space => "Space",
        NamedKey::Escape => "Escape",
        NamedKey::Delete => "Delete",
        NamedKey::LeftArrow => "Left",
        NamedKey::RightArrow => "Right",
        NamedKey::UpArrow => "Up",
        NamedKey::DownArrow => "Down",
    }
}

fn with_modifiers(modifiers: Modifiers, key: &str) -> String {
    let mut text = String::new();
    for modifier in STORED_ORDER {
        if modifiers.contains(modifier) {
            text.push_str(modifier_name(modifier));
            text.push('+');
        }
    }
    text.push_str(key);
    text
}

/// Le caractère écrit, en capitale quand elle se relit comme la même touche (« D »).
fn stored_character(character: KeyCharacter) -> char {
    let mut upper = character.character().to_uppercase();
    match (upper.next(), upper.next()) {
        (Some(single), None) if KeyCharacter::new(single) == character => single,
        _ => character.character(),
    }
}

/// La touche seule écrite `<modificateur> gauche|droite`.
fn stored_tap(text: &str) -> Option<SidedModifier> {
    let (name, side) = text.split_once(' ')?;
    let side = match side {
        "gauche" => Side::Left,
        "droite" => Side::Right,
        _ => return None,
    };
    Some(SidedModifier {
        modifier: modifier_named(name)?,
        side,
    })
}

/// La touche écrite `token` : un nom de touche, `F1` à `F19`, ou un seul caractère.
fn stored_key(token: &str) -> Option<Key> {
    if let Some(named) = NAMED_KEYS
        .into_iter()
        .find(|named| named_key_name(*named) == token)
    {
        return Some(Key::Named(named));
    }
    if let Some(function) = token
        .strip_prefix('F')
        .and_then(|number| number.parse::<u8>().ok())
        .filter(|number| format!("F{number}") == token)
        .and_then(FunctionKey::new)
    {
        return Some(Key::Function(function));
    }
    let mut characters = token.chars();
    match (characters.next(), characters.next()) {
        (Some(single), None) => Some(Key::Character(KeyCharacter::new(single))),
        _ => None,
    }
}

/// Ce que donne un événement du clavier pendant l'attente d'un geste.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureStep {
    /// Pas encore de geste : l'attente continue.
    Pending,
    /// Un geste complet : le raccourci qu'il forme, ou son refus.
    Gesture(Result<DictationShortcut, ShortcutRefusal>),
}

/// L'attente d'un geste du contrôle « Raccourci » : reconnaît dans les événements du clavier le geste qui deviendra le
/// raccourci de dictée. Une touche autre qu'un modificateur fait le geste à sa pression, avec les modificateurs
/// enfoncés ; des modificateurs pressés seuls font un geste à leur dernier relâchement, s'ils ont été tapotés
/// (`TAP_LIMIT_MS` au plus depuis la première pression) ; maintenus plus longtemps, ils ne font rien. Les événements
/// jusqu'à l'heure du début de l'attente (dont la pression qui l'a commencée) sont ignorés.
#[derive(Debug)]
pub struct ShortcutCapture {
    since: KeyTime,
    state: GestureState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GestureState {
    Empty,
    Modifiers {
        first: SidedModifier,
        pressed: PressedModifiers,
        involved: PressedModifiers,
        first_press: KeyTime,
    },
}

impl ShortcutCapture {
    /// Une attente commencée à l'heure `since`.
    #[must_use]
    pub const fn new(since: KeyTime) -> Self {
        Self {
            since,
            state: GestureState::Empty,
        }
    }

    /// Ce que donne `event`.
    pub fn on_event(&mut self, event: &KeyboardEvent) -> CaptureStep {
        if event.at <= self.since {
            return CaptureStep::Pending;
        }
        match (event.key, event.action) {
            (Key::Modifier(modifier), KeyAction::Press) => {
                self.state = match self.state {
                    GestureState::Empty => GestureState::Modifiers {
                        first: modifier,
                        pressed: PressedModifiers::NONE.with(modifier),
                        involved: PressedModifiers::NONE.with(modifier),
                        first_press: event.at,
                    },
                    GestureState::Modifiers {
                        first,
                        pressed,
                        involved,
                        first_press,
                    } => GestureState::Modifiers {
                        first,
                        pressed: pressed.with(modifier),
                        involved: involved.with(modifier),
                        first_press,
                    },
                };
                CaptureStep::Pending
            }
            (Key::Modifier(modifier), KeyAction::Release) => {
                self.modifier_released(modifier, event)
            }
            (key, KeyAction::Press) => {
                self.state = GestureState::Empty;
                CaptureStep::Gesture(DictationShortcut::from_gesture(
                    key,
                    event.modifiers.unsided(),
                ))
            }
            (_, KeyAction::Release | KeyAction::Repeat) => CaptureStep::Pending,
        }
    }

    fn modifier_released(&mut self, modifier: SidedModifier, event: &KeyboardEvent) -> CaptureStep {
        let GestureState::Modifiers {
            first,
            pressed,
            involved,
            first_press,
        } = self.state
        else {
            return CaptureStep::Pending;
        };
        let pressed = pressed.without(modifier);
        if pressed != PressedModifiers::NONE {
            self.state = GestureState::Modifiers {
                first,
                pressed,
                involved,
                first_press,
            };
            return CaptureStep::Pending;
        }
        self.state = GestureState::Empty;
        let limit = Duration::from_millis(TAP_LIMIT_MS);
        match event.at.since(first_press) {
            Some(held) if held <= limit => {
                let others = involved
                    .without(first)
                    .unsided()
                    .union(event.modifiers.unsided());
                CaptureStep::Gesture(DictationShortcut::from_gesture(
                    Key::Modifier(first),
                    others,
                ))
            }
            _ => CaptureStep::Pending,
        }
    }
}

/// Un raccourci de macOS, tel que son catalogue le donne.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SystemShortcut {
    /// La touche.
    pub key: Key,
    /// Ses modificateurs exacts.
    pub modifiers: Modifiers,
    /// Actif dans macOS ; un raccourci désactivé ne prend rien.
    pub enabled: bool,
}

/// Vrai si `shortcut` est un raccourci actif de macOS : même touche, exactement les mêmes modificateurs (règle
/// `raccourci.pas-celui-de-macos`). Une touche seule n'est jamais un raccourci de macOS.
#[must_use]
pub fn is_taken_by_macos(shortcut: &DictationShortcut, taken: &[SystemShortcut]) -> bool {
    let (key, modifiers) = match *shortcut {
        DictationShortcut::Tap(_) => return false,
        DictationShortcut::FunctionKey { key, modifiers } => (Key::Function(key), modifiers),
        DictationShortcut::Combination { key, modifiers } => (key.key(), modifiers),
    };
    taken
        .iter()
        .any(|system| system.enabled && system.key == key && system.modifiers == modifiers)
}

/// Le raccourci de dictée en vigueur : le choix de l'utilisateur, sauf s'il n'y en a pas ou si macOS le prend ;
/// alors « ⌘ droite ». Le choix lui-même n'est jamais remplacé.
#[must_use]
pub fn effective_dictation_shortcut(
    choice: Option<&DictationShortcut>,
    taken: &[SystemShortcut],
) -> DictationShortcut {
    match choice {
        Some(chosen) if !is_taken_by_macos(chosen, taken) => *chosen,
        _ => DEFAULT_SHORTCUT,
    }
}
