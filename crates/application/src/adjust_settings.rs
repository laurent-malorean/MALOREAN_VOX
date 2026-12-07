//! Cas d'usage `AdjustSettings` : charge les réglages au lancement, les tient en mémoire, applique et enregistre chaque
//! changement fait dans les Réglages, et donne le contenu des Réglages. Partagé (`Arc`) entre les fils qui l'appellent ;
//! réglages, accès au fichier, port du fichier et affichage sont sous un seul verrou : un changement « lit l'état, le
//! change, écrit le fichier entier, montre le résultat » sans interruption. Le catalogue des langues de dictée est lu
//! dès le lancement sur un fil à part, une seule lecture à la fois.

use crate::dictation_requests::{DictationInput, Feedback, post};
use crate::launch_at_login::LaunchAtLoginRequests;
use crate::ports::{
    Clock, DictationLanguageCatalog, LaunchAtLoginView, MicrophoneCatalog, SettingsControl,
    SettingsDisplay, SettingsStore, SettingsView, ShortcutControlState, ShortcutControlView,
    ShortcutNotice, SystemShortcutCatalog,
};
use crate::welcome_requests::WelcomeFeedback;
use domain::dictation::Request;
use domain::settings::{
    Beeps, DictationLanguage, LoadedSettings, Microphone, MicrophoneChoice, MicrophoneId,
    MicrophoneOptions, SetAsideName, Settings, SettingsFileFate, TranscribableLanguage,
    effective_dictation_language, microphone_options, microphone_to_open,
};
use domain::shortcut::{DictationShortcut, SystemShortcut, effective_dictation_shortcut};
use domain::welcome::AccessibilityHistory;
use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;

/// Les ports dont ont besoin les réglages.
pub struct SettingsPorts {
    /// Fichier des réglages.
    pub store: Box<dyn SettingsStore + Send>,
    /// Horloge (heure locale, pour mettre de côté un fichier illisible).
    pub clock: Box<dyn Clock + Send>,
    /// Catalogue des langues de dictée.
    pub languages: Box<dyn DictationLanguageCatalog + Send + Sync>,
    /// Catalogue des micros.
    pub microphones: Box<dyn MicrophoneCatalog + Send + Sync>,
    /// Catalogue des raccourcis de macOS.
    pub system_shortcuts: Box<dyn SystemShortcutCatalog + Send>,
    /// Affichage des Réglages.
    pub display: Box<dyn SettingsDisplay + Send>,
    /// Demandes au lancement à l'ouverture de session (relire l'état que dit macOS à chaque ouverture).
    pub launch_at_login: LaunchAtLoginRequests,
    /// Retour vers la file de la dictée (« Ouvrir l'accueil ») ; il ne garde pas la file ouverte.
    pub dictation: Feedback,
    /// Retour vers la file de l'accueil (conclusion à remettre à jour) ; il ne garde pas la file ouverte.
    pub welcome: WelcomeFeedback,
}

impl fmt::Debug for SettingsPorts {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SettingsPorts").finish_non_exhaustive()
    }
}

/// Droit d'écrire le fichier des réglages pendant ce lancement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileAccess {
    /// Chaque changement est écrit.
    Writable,
    /// Le fichier n'est jamais écrit pendant ce lancement (illisible et pas mis de côté, ou lecture refusée).
    Blocked,
}

/// Ce qu'a fait le chargement des réglages.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadReport {
    /// Le sort du fichier décidé à sa lecture.
    pub file: SettingsFileFate,
    /// Le nom sous lequel le fichier illisible a été mis de côté.
    pub set_aside: Option<SetAsideName>,
    /// Le droit d'écrire le fichier pendant ce lancement.
    pub access: FileAccess,
}

/// Ce que reçoit la prochaine dictée, lu une fois à son démarrage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NextDictation {
    /// La langue de dictée en vigueur.
    pub language: DictationLanguage,
    /// Le micro à ouvrir ; aucun : celui de macOS.
    pub microphone: Option<MicrophoneId>,
}

/// Lire le catalogue des langues de dictée : à chaque fois, ou seulement s'il n'a jamais été lu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LanguageReading {
    Again,
    IfNeverRead,
}

/// Le sort d'un changement de réglage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveOutcome {
    /// Appliqué et enregistré.
    Saved,
    /// Valeur égale : rien n'a changé, rien n'est écrit.
    Unchanged,
    /// Appliqué pour ce lancement, mais pas enregistré.
    NotSaved,
}

struct State {
    settings: Settings,
    access: FileAccess,
    store: Box<dyn SettingsStore + Send>,
    display: Box<dyn SettingsDisplay + Send>,
    /// La dernière liste lue des langues de dictée ; aucune tant que le catalogue n'a jamais été lu.
    languages: Option<Vec<TranscribableLanguage>>,
    microphones: Vec<Microphone>,
}

/// Le cas d'usage des réglages.
pub struct AdjustSettings {
    state: Mutex<State>,
    /// Pris pendant toute lecture du catalogue des langues de dictée : une seule lecture à la fois. Toujours pris
    /// avant `state`, jamais après.
    language_reading: Mutex<()>,
    language_catalog: Box<dyn DictationLanguageCatalog + Send + Sync>,
    microphone_catalog: Box<dyn MicrophoneCatalog + Send + Sync>,
    preferred_languages: Vec<String>,
    taken: Vec<SystemShortcut>,
    launch_at_login: LaunchAtLoginRequests,
    dictation: Feedback,
    welcome: WelcomeFeedback,
}

impl fmt::Debug for AdjustSettings {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AdjustSettings")
            .field("settings", &self.current())
            .finish_non_exhaustive()
    }
}

impl AdjustSettings {
    /// Charge les réglages au lancement. `preferred_languages` : les langues préférées du Mac, dans l'ordre.
    ///
    /// Le fichier est lu une fois ; un fichier illisible est mis de côté sous l'heure locale (règle
    /// `reglages.illisibles-mis-de-cote`) ; s'il ne peut pas l'être, ou si sa lecture est refusée, il n'est jamais
    /// écrit pendant ce lancement. Le raccourci choisi ne s'applique que si macOS ne le prend pas (règle
    /// `raccourci.pas-celui-de-macos`) ; un catalogue des raccourcis de macOS illisible ne prend rien. Le catalogue des
    /// langues de dictée est lu ensuite sur un fil à part : le chargement ne l'attend pas.
    #[must_use]
    pub fn load(ports: SettingsPorts, preferred_languages: Vec<String>) -> (Arc<Self>, LoadReport) {
        let SettingsPorts {
            mut store,
            clock,
            languages,
            microphones,
            system_shortcuts,
            display,
            launch_at_login,
            dictation,
            welcome,
        } = ports;
        let LoadedSettings { settings, file } = LoadedSettings::from_read(store.read());
        let set_aside = match file {
            SettingsFileFate::SetAside => clock.local_now().and_then(|at| store.set_aside(at).ok()),
            SettingsFileFate::Missing | SettingsFileFate::Kept | SettingsFileFate::Untouchable => {
                None
            }
        };
        let access = match file {
            SettingsFileFate::Missing | SettingsFileFate::Kept => FileAccess::Writable,
            SettingsFileFate::SetAside if set_aside.is_some() => FileAccess::Writable,
            SettingsFileFate::SetAside | SettingsFileFate::Untouchable => FileAccess::Blocked,
        };
        let adjust = Self {
            state: Mutex::new(State {
                settings,
                access,
                store,
                display,
                languages: None,
                microphones: Vec::new(),
            }),
            language_reading: Mutex::new(()),
            language_catalog: languages,
            microphone_catalog: microphones,
            preferred_languages,
            taken: system_shortcuts.read().unwrap_or_default(),
            launch_at_login,
            dictation,
            welcome,
        };
        let report = LoadReport {
            file,
            set_aside,
            access,
        };
        let adjust = Arc::new(adjust);
        let reader = Arc::clone(&adjust);
        thread::spawn(move || reader.read_languages(LanguageReading::IfNeverRead));
        (adjust, report)
    }

    /// Lit le catalogue des langues de dictée et garde la liste, une seule lecture à la fois. `IfNeverRead` : une
    /// lecture déjà faite (ou finie pendant l'attente) suffit.
    fn read_languages(&self, reading: LanguageReading) {
        let _one_at_a_time = self
            .language_reading
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if reading == LanguageReading::Again || self.state().languages.is_none() {
            let languages = self.language_catalog.transcribable();
            self.state().languages = Some(languages);
        }
    }

    /// Ce que reçoit la dictée qui démarre : la langue de dictée en vigueur (le catalogue lu au lancement, attendu
    /// s'il est encore en cours) et le micro à ouvrir (le catalogue des micros n'est lu que si un micro est choisi).
    #[must_use]
    pub fn next_dictation(&self) -> NextDictation {
        self.read_languages(LanguageReading::IfNeverRead);
        let (language, choice) = {
            let state = self.state();
            let languages = state.languages.as_deref().unwrap_or_default();
            (
                self.dictation_language(&state.settings, languages),
                state.settings.microphone.clone(),
            )
        };
        let microphone = match choice {
            MicrophoneChoice::MacDefault => None,
            chosen @ MicrophoneChoice::Chosen(_) => {
                let connected: Vec<MicrophoneId> = self
                    .microphone_catalog
                    .connected()
                    .into_iter()
                    .map(|microphone| microphone.id)
                    .collect();
                microphone_to_open(&chosen, &connected)
            }
        };
        NextDictation {
            language,
            microphone,
        }
    }

    /// « Ouvrir l'accueil » dans les Réglages : une demande dans la file de la dictée, qui ne touche pas la dictée en
    /// cours. Une file déjà fermée (application qui quitte) n'a plus personne pour l'ouvrir : la demande est abandonnée.
    pub fn open_welcome(&self) {
        if let Some(sender) = self.dictation.sender() {
            post(&sender, DictationInput::Request(Request::OpenWelcome));
        }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Les réglages en mémoire : les choix de l'utilisateur, appliqués même s'ils n'ont pas pu être enregistrés.
    #[must_use]
    pub fn current(&self) -> Settings {
        self.state().settings.clone()
    }

    /// Les bips en vigueur.
    #[must_use]
    pub fn beeps(&self) -> Beeps {
        self.state().settings.beeps
    }

    /// Le raccourci de dictée en vigueur : le choix, sauf s'il manque ou si macOS le prend ; alors « ⌘ droite ».
    #[must_use]
    pub fn effective_shortcut(&self) -> DictationShortcut {
        effective_dictation_shortcut(
            self.state().settings.dictation_shortcut.as_ref(),
            &self.taken,
        )
    }

    /// « Déjà autorisé » en mémoire : l'autorisation accessibilité a-t-elle déjà été vue accordée ?
    #[must_use]
    pub fn accessibility_history(&self) -> AccessibilityHistory {
        self.state().settings.accessibility_history
    }

    /// Retient « déjà autorisé » (appelé par l'accueil quand l'autorisation accessibilité est vue accordée) : en
    /// mémoire, puis dans le fichier entier s'il peut être écrit, sous le verrou des réglages, comme tout changement.
    /// Rien n'est montré, quel que soit le résultat ; déjà retenu, rien n'est écrit. Jamais effacé ensuite.
    pub fn remember_accessibility_granted(&self) -> SaveOutcome {
        apply(&mut self.state(), |settings| {
            settings.accessibility_history = AccessibilityHistory::GrantedBefore;
        })
    }

    /// Active ou désactive les bips.
    pub fn set_beeps(&self, beeps: Beeps) -> SaveOutcome {
        self.change(SettingsControl::Beeps, |settings| settings.beeps = beeps)
    }

    /// Choisit la langue de dictée ; elle vaut pour la prochaine dictée.
    pub fn choose_language(&self, language: DictationLanguage) -> SaveOutcome {
        self.change(SettingsControl::Language, |settings| {
            settings.dictation_language = Some(language);
        })
    }

    /// Choisit le micro ; il vaut pour la prochaine dictée.
    pub fn choose_microphone(&self, microphone: MicrophoneChoice) -> SaveOutcome {
        self.change(SettingsControl::Microphone, |settings| {
            settings.microphone = microphone;
        })
    }

    /// Le raccourci de dictée choisi dans le contrôle « Raccourci » (appelé par `WatchShortcut`, qui l'applique
    /// lui-même à la reconnaissance) : l'enregistre et montre le contrôle au repos avec ce raccourci, avec « Impossible
    /// d'enregistrer les réglages. » dessous s'il n'a pas pu être enregistré. Le même choix une seconde fois n'écrit
    /// rien et montre le contrôle sans message. Un raccourci qui change (enregistré ou non) fait remettre à jour la
    /// conclusion de l'accueil.
    pub fn shortcut_chosen(&self, shortcut: DictationShortcut) -> SaveOutcome {
        let mut state = self.state();
        let outcome = apply(&mut state, |settings| {
            settings.dictation_shortcut = Some(shortcut);
        });
        let notice = (outcome == SaveOutcome::NotSaved).then_some(ShortcutNotice::SaveFailed);
        state.display.show_shortcut_control(ShortcutControlView {
            shortcut,
            state: ShortcutControlState::Showing,
            notice,
        });
        drop(state);
        if outcome != SaveOutcome::Unchanged {
            self.welcome.refresh();
        }
        outcome
    }

    /// Applique un changement fait sous `control`, l'écrit si le fichier peut l'être, et montre le résultat sous ce
    /// seul contrôle. Un changement à valeur égale n'écrit et ne montre rien.
    fn change(&self, control: SettingsControl, edit: impl FnOnce(&mut Settings)) -> SaveOutcome {
        let mut state = self.state();
        let outcome = apply(&mut state, edit);
        match outcome {
            SaveOutcome::Saved => state.display.show_saved(control),
            SaveOutcome::NotSaved => state.display.show_save_failed(control),
            SaveOutcome::Unchanged => {}
        }
        outcome
    }

    /// Les Réglages viennent de s'ouvrir : relit les langues de dictée et les micros, puis montre tout le contenu,
    /// sans aucun message, et demande ensuite l'état du lancement à l'ouverture de session que dit macOS (montré
    /// après ce contenu). Les catalogues sont lus hors du verrou : la dictée n'attend pas leur réponse.
    pub fn opened(&self) {
        self.read_languages(LanguageReading::Again);
        let microphones = self.microphone_catalog.connected();
        let mut state = self.state();
        state.microphones = microphones;
        let view = self.view_of(&state);
        state.display.show_settings(view);
        self.launch_at_login.refresh();
    }

    /// Le contenu des Réglages, d'après les réglages en mémoire et les dernières listes lues.
    #[must_use]
    pub fn settings_view(&self) -> SettingsView {
        self.view_of(&self.state())
    }

    /// La liste des micros, relue à chaque ouverture du menu local « Micro ».
    #[must_use]
    pub fn microphone_options(&self) -> MicrophoneOptions {
        let microphones = self.microphone_catalog.connected();
        let mut state = self.state();
        state.microphones = microphones;
        microphone_options(&state.settings.microphone, &state.microphones)
    }

    fn view_of(&self, state: &State) -> SettingsView {
        let settings = &state.settings;
        let languages = state.languages.as_deref().unwrap_or_default();
        let language = self.dictation_language(settings, languages);
        SettingsView {
            shortcut: ShortcutControlView {
                shortcut: effective_dictation_shortcut(
                    settings.dictation_shortcut.as_ref(),
                    &self.taken,
                ),
                state: ShortcutControlState::Showing,
                notice: None,
            },
            languages: offered_languages(languages, &language),
            language,
            microphones: microphone_options(&settings.microphone, &state.microphones),
            beeps: settings.beeps,
            launch_at_login: LaunchAtLoginView {
                state: self.launch_at_login.last_state(),
                notice: None,
            },
        }
    }

    /// La langue de dictée en vigueur : le choix s'il est transcrit, sinon la langue par défaut du Mac.
    fn dictation_language(
        &self,
        settings: &Settings,
        transcribable: &[TranscribableLanguage],
    ) -> DictationLanguage {
        let preferred: Vec<&str> = self
            .preferred_languages
            .iter()
            .map(String::as_str)
            .collect();
        let transcribable: Vec<DictationLanguage> = transcribable
            .iter()
            .map(|known| known.language.clone())
            .collect();
        effective_dictation_language(
            settings.dictation_language.as_ref(),
            &preferred,
            &transcribable,
        )
    }
}

/// Applique `edit` aux réglages en mémoire (même si l'écriture échoue ensuite), puis écrit le fichier entier s'il peut
/// l'être et si la valeur a changé.
fn apply(state: &mut State, edit: impl FnOnce(&mut Settings)) -> SaveOutcome {
    let before = state.settings.clone();
    edit(&mut state.settings);
    if state.settings == before {
        return SaveOutcome::Unchanged;
    }
    let saved = match state.access {
        FileAccess::Writable => state.store.write(&state.settings).is_ok(),
        FileAccess::Blocked => false,
    };
    if saved {
        SaveOutcome::Saved
    } else {
        SaveOutcome::NotSaved
    }
}

/// Les langues proposées, par ordre alphabétique de leur nom (casse et accents ignorés) ; l'anglais par défaut y est ajouté
/// quand il est en vigueur sans que macOS le propose (catalogue vide).
fn offered_languages(
    transcribable: &[TranscribableLanguage],
    in_force: &DictationLanguage,
) -> Vec<TranscribableLanguage> {
    let mut offered = transcribable.to_vec();
    // Une langue en vigueur que macOS ne propose pas ne peut être que l'anglais par défaut : le choix du fichier ou la
    // langue du Mac ne sont gardés que s'ils sont transcrits (`default_dictation_language`).
    let missing = !offered.iter().any(|known| &known.language == in_force);
    if missing {
        offered.push(TranscribableLanguage {
            language: in_force.clone(),
            name: DictationLanguage::FALLBACK_NAME.to_owned(),
        });
    }
    offered.sort_by_key(|known| alphabetical_key(&known.name));
    offered
}

/// Lettres accentuées et lettre de base de chacune, en minuscules (alphabet latin).
const ACCENTED_LETTERS: [(&str, char); 19] = [
    ("àáâãäåāăą", 'a'),
    ("çćĉċč", 'c'),
    ("ďđ", 'd'),
    ("èéêëēĕėęě", 'e'),
    ("ĝğġģ", 'g'),
    ("ĥħ", 'h'),
    ("ìíîïĩīĭįı", 'i'),
    ("ĵ", 'j'),
    ("ķ", 'k'),
    ("ĺļľŀł", 'l'),
    ("ñńņňŉ", 'n'),
    ("òóôõöøōŏő", 'o'),
    ("ŕŗř", 'r'),
    ("śŝşšș", 's'),
    ("ţťŧț", 't'),
    ("ùúûüũūŭůűų", 'u'),
    ("ŵ", 'w'),
    ("ýÿŷ", 'y'),
    ("źżž", 'z'),
];

/// La clé de l'ordre alphabétique d'un nom : en minuscules, chaque lettre accentuée remplacée par sa lettre de base.
fn alphabetical_key(name: &str) -> String {
    name.to_lowercase()
        .chars()
        .map(|letter| {
            ACCENTED_LETTERS
                .iter()
                .find(|(accented, _)| accented.contains(letter))
                .map_or(letter, |&(_, base)| base)
        })
        .collect()
}
