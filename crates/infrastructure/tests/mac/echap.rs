//! Niveau 3 : Échap pendant une dictée, avec le vrai `vox-clavier` et des événements simulés par `vox-simulateur`
//! vers l'application cible. Le raccourci de dictée et la dictée sont assemblés comme dans l'application
//! (`WatchShortcut` → `DictationRequests` → `Dictate`) ; le moteur de dictée est un faux programme `/bin/sh` qui suit le
//! contrat de `vox-moteur`, l'écrivain et l'affichage sont des faux qui transmettent ce qu'ils reçoivent au test.

use crate::assemblee::{Assembled, ON_SCREEN, Shown, engine_fixing};
use crate::support::{Line, Simulator, line};
use crate::tap;
use application::ports::{SecureInputState, TextWriter, WriteDone};
use domain::dictation::PanelView;
use domain::writing::{SecureInput, TextToWrite, WriteOutcome};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

/// Temps laissé à une dictée qui s'arrêterait à tort après Échap.
const NOTHING_HAPPENS: Duration = Duration::from_millis(500);

/// Écrivain qui transmet chaque texte au test, puis annonce la fin de l'écriture.
struct RecordingWriter(Sender<String>);

impl TextWriter for RecordingWriter {
    fn write(&self, text: TextToWrite, done: WriteDone) {
        self.0.send(text.into_string()).expect("le test écoute");
        done(WriteOutcome::Written);
    }

    /// Cet écrivain répond aussitôt : aucune de ses écritures ne peut expirer.
    fn stop_expired(&self) {
        panic!("ordre d'arrêt inattendu : l'écriture a déjà répondu");
    }
}

/// Saisie sécurisée jamais active.
struct NoSecureInput;

impl SecureInputState for NoSecureInput {
    fn read(&self) -> SecureInput {
        SecureInput::Inactive
    }
}

/// Le raccourci de dictée et la dictée assemblés, le faux moteur fixant « Bonjour. » ; rend aussi les textes écrits.
fn assembled() -> (Assembled, Receiver<String>) {
    let (written, texts) = channel();
    let (dictation, _) = Assembled::start(
        engine_fixing("Bonjour."),
        |_| Box::new(RecordingWriter(written)),
        Box::new(NoSecureInput),
    );
    (dictation, texts)
}

// @spec dictee.arreter.echap-n-annule-pas
// @rule dictee.pas-d-annulation
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn escape_during_a_dictation_changes_nothing_and_the_next_tap_writes_the_text() {
    let (dictation, texts) = assembled();
    let mut simulator = Simulator::start();
    simulator.play(&tap(54, "cmd-right"));
    assert_eq!(
        dictation.toggles.recv_timeout(ON_SCREEN),
        Ok(()),
        "dictée demandée"
    );
    dictation.wait_for(&Shown::Panel(PanelView::Listening), ON_SCREEN);

    simulator.play(&[
        line("presser", 53, &[]),
        Line::wait(50),
        line("relacher", 53, &[]),
    ]);

    // Attente bornée sans événement qui la clôt : l'écoute du clavier ne signale aucune touche hors raccourci, et un
    // Échap qui arrêterait la dictée écrirait le même texte que l'appui suivant ; seule l'attente sépare les deux.
    assert!(
        texts.recv_timeout(NOTHING_HAPPENS).is_err(),
        "rien n'est écrit après Échap"
    );
    let after_escape: Vec<Shown> = dictation.shown.try_iter().collect();
    assert!(
        !after_escape.contains(&Shown::Panel(PanelView::Hidden)),
        "la dictée continue : {after_escape:?}"
    );
    assert!(
        dictation.toggles.try_recv().is_err(),
        "Échap n'est pas une demande"
    );

    simulator.play(&tap(54, "cmd-right"));

    assert_eq!(texts.recv_timeout(ON_SCREEN), Ok("Bonjour. ".to_owned()));
    simulator.finish();
}
