//! Ports vers le système, implémentés par les adaptateurs.

use domain::dictation::{Beep, EngineSignal, IconState, MicLevel, PanelView, SessionId};
use domain::keyboard::KeyboardEvent;
use domain::permission::{PermissionState, Permissions};
use domain::settings::{DictationLanguage, MicrophoneId, Settings};
use domain::welcome::SystemSettingsPage;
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

/// Port des réglages (lecture seule ici).
pub trait SettingsStore {
    /// Les réglages présents.
    fn load(&self) -> Settings;
}

/// Port du catalogue des micros.
pub trait MicrophoneCatalog {
    /// Les micros branchés.
    fn connected(&self) -> Vec<MicrophoneId>;
}
