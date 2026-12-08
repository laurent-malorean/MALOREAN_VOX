//! Banc d'essai du cas d'usage `Dictate` : le cas d'usage, sa file d'entrée et tous ses faux ports. Chaque geste du
//! test passe par la file, puis la file est vidée dans `handle`, dans l'ordre.

use crate::fakes::{
    FakeBeeps, FakeClock, FakeDisplay, FakeEngine, FakePermissions, FakeSecureInput, FakeWriter,
};
use crate::faux_reglages::Mac;
use application::adjust_settings::AdjustSettings;
use application::dictate::{Dictate, DictationPorts};
use application::dictation_requests::{DictationInput, DictationRequests};
use application::ports::DictationToggle;
use domain::dictation::{EngineEvent, EngineSignal};
use domain::settings::Beeps;
use std::sync::Arc;
use std::sync::mpsc::Receiver;

/// Le texte fixé du jeu de données nominal.
pub(crate) const BONJOUR: &str = "Bonjour.";

/// Ce que reçoit l'écrivain pour le texte fixé « Bonjour. » : le texte suivi d'une espace (`dictee.ecrire.espace-finale`).
pub(crate) const BONJOUR_WRITTEN: &str = "Bonjour. ";

#[derive(Debug)]
pub(crate) struct Rig {
    pub(crate) dictate: Dictate,
    pub(crate) requests: DictationRequests,
    pub(crate) inputs: Receiver<DictationInput>,
    pub(crate) clock: FakeClock,
    pub(crate) engine: FakeEngine,
    pub(crate) writer: FakeWriter,
    pub(crate) secure_input: FakeSecureInput,
    pub(crate) beeps: FakeBeeps,
    pub(crate) display: FakeDisplay,
    pub(crate) permissions: FakePermissions,
    /// Les réglages en vigueur, chargés du Mac du test.
    pub(crate) settings: Arc<AdjustSettings>,
    /// Le Mac du test : fichier des réglages, catalogues des langues et des micros, affichage des Réglages.
    pub(crate) mac: Mac,
}

impl Rig {
    /// Autorisations accordées, aucun fichier des réglages (bips désactivés, micro de macOS, Mac en `fr-FR`), horloge
    /// à 0.
    pub(crate) fn new() -> Self {
        Self::on(Mac::without_file())
    }

    /// Autorisations accordées, réglages chargés de `mac`, horloge à 0.
    pub(crate) fn on(mut mac: Mac) -> Self {
        let clock = FakeClock::default();
        let engine = FakeEngine::new(clock.clone());
        let writer = FakeWriter::default();
        let secure_input = FakeSecureInput::default();
        let beeps = FakeBeeps::default();
        let display = FakeDisplay::default();
        let permissions = FakePermissions::default();
        let (requests, inputs) = DictationRequests::channel();
        mac.dictation = requests.feedback();
        let (settings, _) = mac.launch();
        let ports = DictationPorts {
            transcriber: Box::new(engine.clone()),
            writer: Box::new(writer.clone()),
            secure_input: Box::new(secure_input.clone()),
            beeps: Box::new(beeps.clone()),
            display: Box::new(display.clone()),
            permissions: Box::new(permissions.clone()),
            settings: Arc::clone(&settings),
            clock: Box::new(clock.clone()),
        };
        let dictate = Dictate::new(ports, requests.feedback());
        Self {
            dictate,
            requests,
            inputs,
            clock,
            engine,
            writer,
            secure_input,
            beeps,
            display,
            permissions,
            settings,
            mac,
        }
    }

    pub(crate) fn with_beeps(self) -> Self {
        self.settings.set_beeps(Beeps::On);
        self
    }

    /// Traite tout ce qui attend dans la file.
    pub(crate) fn pump(&mut self) {
        while let Ok(input) = self.inputs.try_recv() {
            self.dictate.handle(input);
        }
    }

    /// L'utilisateur tapote le raccourci de dictée.
    pub(crate) fn tap(&mut self) {
        self.requests.toggle();
        self.pump();
    }

    /// L'utilisateur tapote le raccourci de dictée pour arrêter la dictée en écoute, puis le moteur de dictée envoie
    /// « fin » : la fin de l'écoute est finie (`dictee.finir-la-transcription`).
    pub(crate) fn tap_and_end(&mut self) {
        self.tap();
        self.sends(EngineEvent::Ended);
    }

    /// L'utilisateur choisit « Démarrer la dictée » dans le menu de l'icône.
    pub(crate) fn menu_start(&mut self) {
        self.requests.start();
        self.pump();
    }

    /// L'utilisateur choisit « Arrêter la dictée » dans le menu de l'icône.
    pub(crate) fn menu_stop(&mut self) {
        self.requests.stop();
        self.pump();
    }

    /// L'utilisateur choisit « Réglages… » dans le menu de l'icône.
    pub(crate) fn menu_settings(&mut self) {
        self.requests.open_settings();
        self.pump();
    }

    /// L'utilisateur choisit « Accueil » dans le menu de l'icône.
    pub(crate) fn menu_welcome(&mut self) {
        self.requests.open_welcome();
        self.pump();
    }

    /// L'utilisateur choisit « Quitter » dans le menu de l'icône.
    pub(crate) fn menu_quit(&mut self) {
        self.requests.quit();
        self.pump();
    }

    /// Le moteur de dictée du dernier lancement envoie `event`.
    pub(crate) fn sends(&mut self, event: EngineEvent) {
        self.engine.send(EngineSignal::Event(event));
        self.pump();
    }

    /// Le programme du moteur de dictée du dernier lancement se termine sans « fin ».
    pub(crate) fn closes(&mut self) {
        self.engine.send(EngineSignal::Closed);
        self.pump();
    }

    /// Le moteur de dictée du dernier lancement envoie le texte provisoire `text`.
    pub(crate) fn sends_provisional(&mut self, text: &str) {
        self.sends(EngineEvent::Provisional(text.to_owned()));
    }

    /// L'horloge atteint `ms` millisecondes.
    pub(crate) fn at_ms(&mut self, ms: u64) {
        self.clock.set_ms(ms);
        self.dictate.handle(DictationInput::Tick);
        self.pump();
    }

    /// Une dictée démarrée par le raccourci de dictée, en écoute.
    pub(crate) fn listening(&mut self) {
        self.tap();
        self.sends(EngineEvent::Listening);
    }

    /// Une dictée démarrée par le raccourci de dictée, en préparation de la langue.
    pub(crate) fn preparing(&mut self) {
        self.tap();
        self.sends(EngineEvent::Preparing);
    }

    /// Une dictée en écoute dont le texte fixé est `text`.
    pub(crate) fn listening_with(&mut self, text: &str) {
        self.listening();
        self.sends(EngineEvent::Fixed(text.to_owned()));
    }
}
