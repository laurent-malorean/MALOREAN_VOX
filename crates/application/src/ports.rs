//! Ports vers le système, implémentés par les adaptateurs.

use domain::dictation::{Beep, EngineSignal, IconState, MicLevel, PanelView, SessionId};
use domain::keyboard::KeyboardEvent;
use domain::permission::{PermissionState, Permissions};
use domain::settings::{
    Beeps, DictationLanguage, LaunchAtLogin, LocalDateTime, LoginItemStatus, Microphone,
    MicrophoneId, MicrophoneOptions, SetAsideName, Settings, SettingsRead, TranscribableLanguage,
};
use domain::shortcut::{DictationShortcut, ShortcutRefusal, SystemShortcut};
use domain::welcome::{PermissionsSection, SystemSettingsPage, WelcomeView};
use domain::writing::{SecureInput, TextToWrite, WriteOutcome};
use std::sync::mpsc::Receiver;
use std::time::Duration;

/// Ce que transmet l'écoute du clavier : un événement, ou son arrêt. Un seul canal garde l'ordre entre les derniers
/// événements et l'arrêt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyboardSignal {
    /// Un événement du clavier.
    Event(KeyboardEvent),
    /// L'écoute du clavier s'est arrêtée.
    Stopped,
}

/// L'écoute du clavier n'a pas pu démarrer (programme absent, autorisation accessibilité absente, arrêt avant d'être
/// prêt).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyboardUnavailable;

/// Port de l'écoute du clavier : les événements du clavier de tout le Mac.
pub trait KeyboardEvents {
    /// Démarre l'écoute du clavier et rend le canal de ses signaux.
    ///
    /// # Errors
    /// `KeyboardUnavailable` si l'écoute du clavier ne démarre pas.
    fn start(&mut self) -> Result<Receiver<KeyboardSignal>, KeyboardUnavailable>;
}

/// Port de la dictée : reçoit les demandes de bascule. Ne doit pas bloquer.
pub trait DictationToggle {
    /// Demande de bascule de la dictée.
    fn toggle(&self);
}

pub use domain::time::Moment;

/// Port de l'horloge : seul moyen de lire l'heure et d'attendre.
pub trait Clock {
    /// L'instant présent.
    fn now(&self) -> Moment;
    /// Attend `duration`.
    fn wait(&self, duration: Duration);
    /// L'heure locale du Mac, à la seconde ; `None` si elle ne peut pas être lue.
    fn local_now(&self) -> Option<LocalDateTime>;
}

/// Ce que demande une dictée au moteur de dictée.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineRequest {
    /// La dictée : chaque signal du moteur de dictée lancé pour elle porte ce numéro.
    pub session: SessionId,
    /// Langue de dictée ; `None` : celle du Mac.
    pub language: Option<DictationLanguage>,
    /// Micro à ouvrir ; `None` : le micro par défaut de macOS.
    pub microphone: Option<MicrophoneId>,
}

/// Reçoit les signaux du moteur de dictée, depuis n'importe quel fil ; ne bloque pas.
pub type EngineSink = Box<dyn FnMut(EngineSignal) + Send>;

/// Le moteur de dictée n'a pas pu être lancé (programme absent ou impossible à lancer).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EngineUnavailable;

/// Un lancement du moteur de dictée.
pub trait EngineSession {
    /// Ordre d'arrêt.
    fn stop(&self);
    /// Fin forcée ; sans effet sur un programme déjà terminé.
    fn kill(&self);
    /// Vrai si le programme est terminé.
    fn is_finished(&self) -> bool;
}

/// Port du moteur de dictée.
pub trait Transcriber {
    /// Lance le moteur de dictée ; ses signaux arrivent dans `sink`.
    ///
    /// # Errors
    /// `EngineUnavailable` si le programme ne peut pas être lancé.
    fn start(
        &mut self,
        request: EngineRequest,
        sink: EngineSink,
    ) -> Result<Box<dyn EngineSession + Send>, EngineUnavailable>;
}

/// À appeler une fois l'écriture finie, avec son résultat, depuis n'importe quel fil.
pub type WriteDone = Box<dyn FnOnce(WriteOutcome) + Send>;

/// Port de l'écrivain : écrit le texte prêt à être tapé dans le champ actif. Ne bloque jamais : la fin de l'écriture
/// est annoncée par `done`, appelé au plus une fois. Ne rend `WriteOutcome::SecureInput` que s'il a constaté
/// lui-même la saisie sécurisée.
pub trait TextWriter {
    /// Écrit `text`, puis appelle `done` avec le résultat.
    fn write(&self, text: TextToWrite, done: WriteDone);

    /// Arrête l'écriture remise par le dernier `write` si elle n'a pas encore rendu son résultat ; sans effet sinon.
    /// Ne bloque jamais. Après cet appel, `done` de cette écriture n'est plus jamais appelé (règle
    /// `ecriture.jamais-apres-expiration`).
    fn stop_expired(&self);
}

/// Port de l'état de la saisie sécurisée, lu à l'arrêt, juste avant la frappe. Rend en une seconde au plus ; un état
/// qui ne peut pas être lu est `SecureInput::Unreadable`, jamais une erreur.
pub trait SecureInputState {
    /// L'état présent de la saisie sécurisée.
    fn read(&self) -> SecureInput;
}

/// Le bip n'a pas pu être joué.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BeepUnavailable;

/// Port du lecteur de sons.
pub trait BeepPlayer {
    /// Joue `beep`.
    ///
    /// # Errors
    /// `BeepUnavailable` si le son ne peut pas être joué.
    fn play(&self, beep: Beep) -> Result<(), BeepUnavailable>;
}

/// Port de l'affichage de la dictée : panneau d'écoute, icône de la barre des menus (et son menu), accueil, Réglages,
/// fin de l'application. Ne bloque jamais ; l'ordre des appels est gardé.
pub trait DictationDisplay {
    /// Change ce que montre le panneau d'écoute.
    fn show_panel(&self, view: PanelView);
    /// Montre le niveau du micro.
    fn show_level(&self, level: MicLevel);
    /// Change l'aspect de l'icône (et le libellé du menu, qui s'en déduit).
    fn show_icon(&self, state: IconState);
    /// Ouvre l'accueil.
    fn open_welcome(&self);
    /// Ouvre les Réglages (« Réglages… » dans le menu de l'icône).
    fn open_settings(&self);
    /// Termine l'application (« Quitter » dans le menu de l'icône), une fois les moteurs de dictée finis.
    fn quit_application(&self);
}

/// Port de l'état des autorisations, lu à chaque demande de démarrage, jamais gardé.
pub trait PermissionsSource {
    /// L'état présent des autorisations.
    fn current(&self) -> Permissions;
}

/// Reçoit la réponse de macOS à la demande d'accès au micro : `Granted` ou `Refused`, jamais `NeverAsked`. Appelée
/// au plus une fois, depuis n'importe quel fil.
pub type MicrophoneAnswer = Box<dyn FnOnce(PermissionState) + Send>;

/// Port de la demande d'accès au micro (bouton « Autoriser le micro » de l'accueil). Ne bloque jamais : la réponse
/// de l'utilisateur arrive par `done`, au plus une fois.
pub trait PermissionRequester {
    /// Demande l'accès au micro, puis appelle `done` avec la réponse.
    fn ask_microphone(&self, done: MicrophoneAnswer);
}

/// La page des Réglages système n'a pas pu être ouverte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SystemSettingsUnavailable;

/// Port de l'ouverture des Réglages système, sur la page où accorder une autorisation.
pub trait SystemSettingsOpener {
    /// Ouvre `page` des Réglages système.
    ///
    /// # Errors
    /// `SystemSettingsUnavailable` si macOS refuse d'ouvrir la page.
    fn open(&self, page: SystemSettingsPage) -> Result<(), SystemSettingsUnavailable>;
}

/// Port de l'affichage de la fenêtre d'accueil. Ne bloque jamais ; l'ordre des appels est gardé.
pub trait WelcomeDisplay {
    /// Ouvre l'accueil (crée la fenêtre la première fois, sinon la ramène devant), active l'application et montre
    /// `view`.
    fn open(&self, view: WelcomeView);
    /// Montre `view` dans l'accueil s'il est visible, sinon rien ; n'active jamais l'application et ne ramène jamais
    /// la fenêtre devant.
    fn show(&self, view: WelcomeView);
}

/// Le fichier des réglages n'a pas pu être écrit ou mis de côté (droits, disque, nom libre introuvable).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SettingsFileError;

/// Port du fichier des réglages.
pub trait SettingsStore {
    /// Lit le fichier des réglages.
    fn read(&mut self) -> SettingsRead;
    /// Met de côté le fichier lu illisible, sous un nom tiré de `at` qui n'existe pas encore.
    ///
    /// # Errors
    /// `SettingsFileError` si le fichier ne peut pas être mis de côté : il reste alors à sa place, intact.
    fn set_aside(&mut self, at: LocalDateTime) -> Result<SetAsideName, SettingsFileError>;
    /// Écrit le fichier des réglages en entier.
    ///
    /// # Errors
    /// `SettingsFileError` si le fichier ne peut pas être écrit : l'ancien fichier reste entier.
    fn write(&mut self, settings: &Settings) -> Result<(), SettingsFileError>;
}

/// Port du catalogue des micros.
pub trait MicrophoneCatalog {
    /// Les micros branchés, dans l'ordre de macOS.
    fn connected(&self) -> Vec<Microphone>;
}

/// Port du catalogue des langues de dictée.
pub trait DictationLanguageCatalog {
    /// Les langues que macOS sait transcrire ; vide si le catalogue ne peut pas être lu.
    fn transcribable(&self) -> Vec<TranscribableLanguage>;
}

/// Le catalogue des raccourcis de macOS n'a pas pu être lu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CatalogUnavailable;

/// Port du catalogue des raccourcis de macOS.
pub trait SystemShortcutCatalog {
    /// Les raccourcis de macOS, actifs ou non.
    ///
    /// # Errors
    /// `CatalogUnavailable` si le catalogue ne peut pas être lu.
    fn read(&self) -> Result<Vec<SystemShortcut>, CatalogUnavailable>;
}

/// Un contrôle des Réglages sous lequel s'affiche le message d'un enregistrement impossible.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SettingsControl {
    /// Le contrôle « Raccourci ».
    Shortcut,
    /// Le menu local « Langue de dictée ».
    Language,
    /// Le menu local « Micro ».
    Microphone,
    /// La case « Bips au début et à la fin de la dictée ».
    Beeps,
}

/// État du contrôle « Raccourci ».
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShortcutControlState {
    /// Il montre le raccourci en vigueur.
    Showing,
    /// Il attend un geste.
    Waiting,
}

/// Message sous le contrôle « Raccourci ».
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShortcutNotice {
    /// Le geste est refusé.
    Refused(ShortcutRefusal),
    /// « Impossible d'enregistrer les réglages. »
    SaveFailed,
}

/// Ce que montre le contrôle « Raccourci ».
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShortcutControlView {
    /// Le raccourci de dictée en vigueur.
    pub shortcut: DictationShortcut,
    /// Attente d'un geste ou non.
    pub state: ShortcutControlState,
    /// Message dessous, s'il y en a un.
    pub notice: Option<ShortcutNotice>,
}

/// Message sous la case « Lancer à l'ouverture de session ».
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LaunchAtLoginNotice {
    /// « Impossible d'activer le lancement à l'ouverture de session. »
    EnableFailed,
    /// « Impossible de désactiver le lancement à l'ouverture de session. »
    DisableFailed,
}

/// Ce que montre la case « Lancer à l'ouverture de session ».
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LaunchAtLoginView {
    /// Cochée si macOS dit l'application inscrite.
    pub state: LaunchAtLogin,
    /// Message dessous, s'il y en a un.
    pub notice: Option<LaunchAtLoginNotice>,
}

/// Le contenu des Réglages, sans aucun message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsView {
    /// Le contrôle « Raccourci », au repos.
    pub shortcut: ShortcutControlView,
    /// Les langues de dictée proposées, par ordre alphabétique de leur nom.
    pub languages: Vec<TranscribableLanguage>,
    /// La langue de dictée en vigueur.
    pub language: DictationLanguage,
    /// La liste des micros et le micro choisi.
    pub microphones: MicrophoneOptions,
    /// Les bips.
    pub beeps: Beeps,
    /// La case « Lancer à l'ouverture de session », d'après le dernier état dit par macOS.
    pub launch_at_login: LaunchAtLoginView,
}

/// Port de l'affichage des Réglages. Ne bloque jamais ; l'ordre des appels est gardé ; sans effet si la fenêtre est
/// fermée.
pub trait SettingsDisplay {
    /// Montre tout le contenu des Réglages, sans aucun message.
    fn show_settings(&self, view: SettingsView);
    /// Montre le contrôle « Raccourci ».
    fn show_shortcut_control(&self, view: ShortcutControlView);
    /// Montre « Impossible d'enregistrer les réglages. » sous `control`.
    fn show_save_failed(&self, control: SettingsControl);
    /// Retire le message sous `control`, et sous lui seul, après un changement enregistré.
    fn show_saved(&self, control: SettingsControl);
    /// Montre la case « Lancer à l'ouverture de session » et le message dessous (retiré s'il n'y en a pas).
    fn show_launch_at_login(&self, view: LaunchAtLoginView);
    /// Montre la section « Autorisations » : l'état des deux autorisations, leurs boutons et le message de nouvelle
    /// version. Fenêtre fermée, la section est gardée pour la prochaine ouverture. N'active jamais l'application et
    /// ne ramène jamais la fenêtre devant.
    fn show_permissions(&self, section: PermissionsSection);
}

/// macOS a refusé l'inscription ou son retrait.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LaunchAtLoginRefused;

/// Port du service de lancement à l'ouverture de session de macOS. Ses appels peuvent durer : jamais sur le fil
/// principal.
pub trait LaunchAtLoginService {
    /// L'état de l'inscription de l'application, tel que macOS le dit maintenant.
    fn status(&self) -> LoginItemStatus;
    /// Inscrit l'application pour qu'elle démarre à l'ouverture de session.
    ///
    /// # Errors
    /// `LaunchAtLoginRefused` si macOS refuse l'inscription.
    fn register(&self) -> Result<(), LaunchAtLoginRefused>;
    /// Retire l'inscription de l'application.
    ///
    /// # Errors
    /// `LaunchAtLoginRefused` si macOS refuse le retrait.
    fn unregister(&self) -> Result<(), LaunchAtLoginRefused>;
}
