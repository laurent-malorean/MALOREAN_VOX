//! Réglages de l'utilisateur : ce qui est lu du fichier des réglages et ce qui y est écrit, valeurs par défaut,
//! langue de dictée par défaut, liste des micros, lancement à l'ouverture de session, nom d'un fichier mis de côté.
//! Le domaine ne lit pas de JSON : l'adaptateur du fichier lui passe les champs connus (`SettingsRead`).

use crate::shortcut::DictationShortcut;
use crate::welcome::AccessibilityHistory;

/// Taille maximale d'un fichier des réglages lisible, en octets (1 Mo) ; au-delà, il est illisible.
pub const SETTINGS_FILE_MAX_BYTES: u64 = 1_000_000;

/// Nombre de noms essayés pour mettre de côté un fichier des réglages illisible (sans suffixe, puis `-2` à `-99`).
pub const SETTINGS_SET_ASIDE_ATTEMPTS: u8 = 99;

/// Identifiant d'un micro, donné par macOS.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MicrophoneId(pub String);

/// Un micro : son identifiant et son nom, tels que macOS les donne.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Microphone {
    /// Identifiant, seul à compter pour reconnaître le micro.
    pub id: MicrophoneId,
    /// Nom, pour l'affichage seulement.
    pub name: String,
}

/// Réglage des bips.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Beeps {
    /// Un bip au début de l'écoute et à chaque fin de dictée.
    On,
    /// Aucun bip (réglage par défaut).
    #[default]
    Off,
}

/// Micro choisi dans les Réglages.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum MicrophoneChoice {
    /// Le micro par défaut de macOS, ouvert par le moteur de dictée sans identifiant.
    #[default]
    MacDefault,
    /// Un micro choisi, gardé même débranché, avec son nom pour l'afficher débranché.
    Chosen(Microphone),
}

/// Langue de dictée (identifiant exact, casse comprise, par exemple `fr-FR`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DictationLanguage(pub String);

impl DictationLanguage {
    /// Langue de dictée faute de mieux : aucune langue préférée du Mac n'est transcrite.
    pub const FALLBACK: &'static str = "en-US";
    /// Nom de `FALLBACK` dans sa propre langue, pour la liste des Réglages quand macOS ne la propose pas.
    pub const FALLBACK_NAME: &'static str = "English (United States)";
}

/// Une langue que macOS sait transcrire, avec son nom affiché.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TranscribableLanguage {
    /// La langue.
    pub language: DictationLanguage,
    /// Son nom dans sa propre langue (« Français (France) »).
    pub name: String,
}

/// Les choix de l'utilisateur.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Settings {
    /// Bips de début et de fin.
    pub beeps: Beeps,
    /// Raccourci de dictée choisi ; `None` tant que l'utilisateur n'a rien choisi (« ⌘ droite » s'applique).
    pub dictation_shortcut: Option<DictationShortcut>,
    /// Micro choisi.
    pub microphone: MicrophoneChoice,
    /// Langue de dictée choisie ; `None` tant que l'utilisateur n'a rien choisi (jamais un défaut).
    pub dictation_language: Option<DictationLanguage>,
    /// « Déjà autorisé » : jamais effacé, jamais écrit à faux.
    pub accessibility_history: AccessibilityHistory,
}

/// Valeur d'un champ connu du fichier des réglages, telle que l'adaptateur l'a lue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoredValue {
    /// Un booléen.
    Bool(bool),
    /// Un texte.
    Text(String),
    /// Un micro : un objet avec un identifiant et un nom, tous deux textes (en boîte : la valeur la plus grosse,
    /// sans quoi chaque champ lu pèserait deux textes).
    Microphone(Box<Microphone>),
    /// Toute autre valeur (nombre, liste, objet d'une autre forme, `null`).
    Other,
}

/// Les champs connus d'un fichier des réglages lisible ; `None` : champ absent. Les champs inconnus restent à
/// l'adaptateur du fichier, qui les garde tels quels.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StoredFields {
    /// `"beeps"`.
    pub beeps: Option<StoredValue>,
    /// `"dictation_language"`.
    pub dictation_language: Option<StoredValue>,
    /// `"microphone"`.
    pub microphone: Option<StoredValue>,
    /// `"dictation_shortcut"` (décodé par `DictationShortcut::from_stored`).
    pub dictation_shortcut: Option<StoredValue>,
    /// `"accessibility_granted_before"` : seule la valeur `true` compte (« déjà autorisé »).
    pub accessibility_granted_before: Option<StoredValue>,
}

/// Ce que l'adaptateur a trouvé en lisant le fichier des réglages.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingsRead {
    /// Aucun fichier (ni, parfois, de dossier).
    Missing,
    /// Fichier présent que l'application n'a pas le droit de lire.
    Inaccessible,
    /// Fichier illisible : vide, tronqué, pas du JSON, JSON qui n'est pas un objet, pas de l'UTF-8, trop gros.
    Unreadable,
    /// Fichier lisible : ses champs connus.
    Readable(StoredFields),
}

/// Ce qu'il advient du fichier des réglages après sa lecture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsFileFate {
    /// Aucun fichier : il sera créé au premier enregistrement.
    Missing,
    /// Fichier lisible, gardé à sa place.
    Kept,
    /// Fichier illisible, à mettre de côté sans jamais le réécrire (règle `reglages.illisibles-mis-de-cote`).
    SetAside,
    /// Fichier que l'application n'a pas le droit de lire : jamais touché pendant ce lancement.
    Untouchable,
}

/// Réglages chargés au lancement et sort du fichier des réglages.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadedSettings {
    /// Les réglages en vigueur.
    pub settings: Settings,
    /// Le sort du fichier.
    pub file: SettingsFileFate,
}

impl LoadedSettings {
    /// Les réglages tirés de `read` : valeurs par défaut sans fichier lisible (règle
    /// `reglages.illisibles-mis-de-cote`) ; sinon champ par champ, un champ absent ou mal formé prenant seul sa
    /// valeur par défaut. Seule implémentation de cette décision.
    #[must_use]
    pub fn from_read(read: SettingsRead) -> Self {
        let (settings, file) = match read {
            SettingsRead::Missing => (Settings::default(), SettingsFileFate::Missing),
            SettingsRead::Inaccessible => (Settings::default(), SettingsFileFate::Untouchable),
            SettingsRead::Unreadable => (Settings::default(), SettingsFileFate::SetAside),
            SettingsRead::Readable(fields) => {
                (Settings::from_fields(fields), SettingsFileFate::Kept)
            }
        };
        Self { settings, file }
    }
}

impl Settings {
    fn from_fields(fields: StoredFields) -> Self {
        let beeps = match fields.beeps {
            Some(StoredValue::Bool(true)) => Beeps::On,
            _ => Beeps::Off,
        };
        let dictation_language = match fields.dictation_language {
            Some(StoredValue::Text(id)) if !id.is_empty() => Some(DictationLanguage(id)),
            _ => None,
        };
        let dictation_shortcut = match fields.dictation_shortcut {
            Some(StoredValue::Text(text)) => DictationShortcut::from_stored(&text),
            _ => None,
        };
        let microphone = match fields.microphone {
            Some(StoredValue::Microphone(microphone)) if !microphone.id.0.is_empty() => {
                MicrophoneChoice::Chosen(*microphone)
            }
            _ => MicrophoneChoice::MacDefault,
        };
        Self {
            beeps,
            dictation_shortcut,
            microphone,
            dictation_language,
            accessibility_history: match fields.accessibility_granted_before {
                Some(StoredValue::Bool(true)) => AccessibilityHistory::GrantedBefore,
                _ => AccessibilityHistory::NeverGranted,
            },
        }
    }

    /// Les champs à écrire dans le fichier des réglages : un champ absent pour ce que l'utilisateur n'a pas choisi, et
    /// pour « jamais autorisé » (seul `true` s'écrit pour « déjà autorisé »).
    #[must_use]
    pub fn stored_fields(&self) -> StoredFields {
        StoredFields {
            beeps: Some(StoredValue::Bool(self.beeps == Beeps::On)),
            dictation_language: self
                .dictation_language
                .as_ref()
                .map(|language| StoredValue::Text(language.0.clone())),
            microphone: match &self.microphone {
                MicrophoneChoice::MacDefault => None,
                MicrophoneChoice::Chosen(microphone) => {
                    Some(StoredValue::Microphone(Box::new(microphone.clone())))
                }
            },
            dictation_shortcut: self
                .dictation_shortcut
                .map(|shortcut| StoredValue::Text(shortcut.to_stored())),
            accessibility_granted_before: match self.accessibility_history {
                AccessibilityHistory::GrantedBefore => Some(StoredValue::Bool(true)),
                AccessibilityHistory::NeverGranted => None,
            },
        }
    }
}

/// La langue de dictée par défaut : la première langue préférée du Mac que macOS sait transcrire, exacte ou, pour
/// une variante, la plus proche de la même langue ; à défaut, `en-US`.
#[must_use]
pub fn default_dictation_language(
    preferred: &[&str],
    transcribable: &[DictationLanguage],
) -> DictationLanguage {
    preferred
        .iter()
        .find_map(|wanted| closest_language(wanted, transcribable))
        .unwrap_or_else(|| DictationLanguage(DictationLanguage::FALLBACK.to_owned()))
}

/// La langue de dictée transcrite la plus proche de `wanted` : elle-même, sinon, dans la même langue (première partie
/// de l'identifiant, casse ignorée), celle dont la région est la langue en majuscules, puis `en-US` pour l'anglais,
/// puis la première par ordre des identifiants.
fn closest_language(
    wanted: &str,
    transcribable: &[DictationLanguage],
) -> Option<DictationLanguage> {
    if let Some(exact) = transcribable.iter().find(|language| language.0 == wanted) {
        return Some(exact.clone());
    }
    let base = primary_subtag(wanted).to_lowercase();
    let mut same_language: Vec<&DictationLanguage> = transcribable
        .iter()
        .filter(|language| primary_subtag(&language.0).eq_ignore_ascii_case(&base))
        .collect();
    same_language.sort_by(|a, b| a.0.cmp(&b.0));
    let own_region = format!("{base}-{}", base.to_uppercase());
    same_language
        .iter()
        .find(|language| language.0 == own_region)
        .or_else(|| {
            same_language
                .iter()
                .find(|language| language.0 == DictationLanguage::FALLBACK)
        })
        .or_else(|| same_language.first())
        .map(|language| (*language).clone())
}

fn primary_subtag(identifier: &str) -> &str {
    identifier.split(['-', '_']).next().unwrap_or(identifier)
}

/// La langue de la prochaine dictée : la langue choisie si macOS sait la transcrire (identifiant exact), sinon la
/// langue par défaut. Le choix lui-même n'est jamais remplacé.
#[must_use]
pub fn effective_dictation_language(
    choice: Option<&DictationLanguage>,
    preferred: &[&str],
    transcribable: &[DictationLanguage],
) -> DictationLanguage {
    match choice {
        Some(chosen) if transcribable.contains(chosen) => chosen.clone(),
        _ => default_dictation_language(preferred, transcribable),
    }
}

/// Le micro à donner au moteur de dictée : le micro choisi s'il est branché ; sinon `None`,
/// et le moteur de dictée ouvre le micro de macOS. Seule implémentation de ce remplacement.
#[must_use]
pub fn microphone_to_open(
    choice: &MicrophoneChoice,
    connected: &[MicrophoneId],
) -> Option<MicrophoneId> {
    match choice {
        MicrophoneChoice::Chosen(chosen) if connected.contains(&chosen.id) => {
            Some(chosen.id.clone())
        }
        MicrophoneChoice::Chosen(_) | MicrophoneChoice::MacDefault => None,
    }
}

/// Libellé d'un micro dans la liste des Réglages.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum MicrophoneLabel {
    /// « Micro de macOS ».
    MacDefault,
    /// Le nom tel quel.
    Named(String),
    /// Le nom suivi de son rang parmi les micros de même nom (« Micro USB (2) »), à partir du deuxième.
    Numbered(String, usize),
    /// Le nom d'un micro choisi débranché (« Micro USB (débranché) »).
    Disconnected(String),
}

/// Un élément de la liste des micros.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MicrophoneEntry {
    /// Le choix que fait cet élément.
    pub choice: MicrophoneChoice,
    /// Son libellé.
    pub label: MicrophoneLabel,
}

/// La liste des micros des Réglages et l'élément choisi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MicrophoneOptions {
    /// « Micro de macOS », les micros branchés dans l'ordre de macOS, puis le micro choisi s'il est débranché.
    pub entries: Vec<MicrophoneEntry>,
    /// Rang de l'élément choisi dans `entries`.
    pub selected: usize,
}

/// La liste des micros proposée pour `choice` quand `connected` sont branchés. Seule implémentation de la
/// numérotation des noms identiques et de la mention « débranché ».
#[must_use]
pub fn microphone_options(
    choice: &MicrophoneChoice,
    connected: &[Microphone],
) -> MicrophoneOptions {
    let mut entries = vec![MicrophoneEntry {
        choice: MicrophoneChoice::MacDefault,
        label: MicrophoneLabel::MacDefault,
    }];
    for (index, microphone) in connected.iter().enumerate() {
        let rank = 1 + connected[..index]
            .iter()
            .filter(|earlier| earlier.name == microphone.name)
            .count();
        let label = if rank == 1 {
            MicrophoneLabel::Named(microphone.name.clone())
        } else {
            MicrophoneLabel::Numbered(microphone.name.clone(), rank)
        };
        entries.push(MicrophoneEntry {
            choice: MicrophoneChoice::Chosen(microphone.clone()),
            label,
        });
    }
    let selected = match choice {
        MicrophoneChoice::MacDefault => 0,
        MicrophoneChoice::Chosen(chosen) => {
            if let Some(index) = connected.iter().position(|m| m.id == chosen.id) {
                index + 1
            } else {
                entries.push(MicrophoneEntry {
                    choice: choice.clone(),
                    label: MicrophoneLabel::Disconnected(chosen.name.clone()),
                });
                entries.len() - 1
            }
        }
    };
    MicrophoneOptions { entries, selected }
}

/// Lancement à l'ouverture de session, tel que macOS le dit.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum LaunchAtLogin {
    /// L'application est inscrite : elle démarre à l'ouverture de session.
    On,
    /// Non inscrite (par défaut).
    #[default]
    Off,
}

/// État de l'inscription de l'application auprès de macOS.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoginItemStatus {
    /// Inscrite.
    Registered,
    /// Non inscrite.
    NotRegistered,
    /// Approbation demandée : l'utilisateur l'a désactivée dans les Réglages système.
    RequiresApproval,
    /// Introuvable pour macOS.
    NotFound,
}

impl LaunchAtLogin {
    /// Seule une application inscrite démarre à l'ouverture de session ; l'approbation demandée compte comme non
    /// inscrite.
    #[must_use]
    pub const fn from_status(status: LoginItemStatus) -> Self {
        match status {
            LoginItemStatus::Registered => Self::On,
            LoginItemStatus::NotRegistered
            | LoginItemStatus::RequiresApproval
            | LoginItemStatus::NotFound => Self::Off,
        }
    }
}

/// Heure locale du Mac, à la seconde.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalDateTime {
    /// Année.
    pub year: u16,
    /// Mois, de 1 à 12.
    pub month: u8,
    /// Jour, de 1 à 31.
    pub day: u8,
    /// Heure, de 0 à 23.
    pub hour: u8,
    /// Minute.
    pub minute: u8,
    /// Seconde.
    pub second: u8,
}

/// Nom d'un fichier des réglages mis de côté, dans le même dossier : `reglages.illisible-AAAAMMJJ-HHMMSS`, puis
/// `-2`, `-3`… si ce nom existe déjà.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetAsideName(String);

impl SetAsideName {
    /// Le nom de l'essai `attempt` (à partir de 1) pour une mise de côté à l'heure `at`.
    #[must_use]
    pub fn new(at: LocalDateTime, attempt: u8) -> Self {
        let LocalDateTime {
            year,
            month,
            day,
            hour,
            minute,
            second,
        } = at;
        let mut name = format!(
            "reglages.illisible-{year:04}{month:02}{day:02}-{hour:02}{minute:02}{second:02}"
        );
        if attempt > 1 {
            name.push_str(&format!("-{attempt}"));
        }
        Self(name)
    }

    /// Le nom du fichier.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
