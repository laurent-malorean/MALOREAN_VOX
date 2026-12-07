//! `SystemPermissionRequester` : la réponse de macOS à la demande d'accès au micro, traduite dans les mots du
//! domaine. La demande réelle n'est faite que sur un Mac où le micro est déjà accordé : macOS répond alors sans rien
//! montrer. `WorkspaceSystemSettings` n'est jamais appelé ici : il ouvrirait les Réglages système du Mac de
//! développement (vérification réelle : plan de test, « Première installation réelle », « Micro refusé réel »).

use application::ports::{PermissionRequester, PermissionsSource};
use domain::permission::PermissionState;
use macos::permissions::{SystemPermissionRequester, SystemPermissions, microphone_answer};
use std::sync::mpsc;
use std::time::Duration;

/// Durée maximale d'attente de la réponse de macOS, quand il répond sans montrer de demande.
const ANSWER_TIMEOUT: Duration = Duration::from_secs(5);

#[test]
fn an_access_given_by_the_user_is_granted() {
    assert_eq!(microphone_answer(true), PermissionState::Granted);
}

#[test]
fn an_access_declined_by_the_user_is_refused() {
    assert_eq!(microphone_answer(false), PermissionState::Refused);
}

#[test]
#[ignore = "mac: autorisation micro du lanceur de tests ; sans elle, macOS montrerait sa demande"]
fn the_request_on_a_mac_where_the_microphone_is_granted_answers_granted_without_asking() {
    // Précondition : sans l'accord, la demande montrerait la fenêtre de macOS ; le test échoue alors sans rien demander.
    assert_eq!(
        SystemPermissions.current().microphone,
        PermissionState::Granted,
        "le micro doit être accordé au lanceur de tests"
    );
    let (sender, answers) = mpsc::channel();

    SystemPermissionRequester.ask_microphone(Box::new(move |answer| {
        sender.send(answer).expect("le test attend la réponse");
    }));

    assert_eq!(
        answers.recv_timeout(ANSWER_TIMEOUT),
        Ok(PermissionState::Granted)
    );
    assert_eq!(
        answers.recv_timeout(Duration::from_millis(200)),
        Err(mpsc::RecvTimeoutError::Disconnected),
        "la réponse n'arrive qu'une fois"
    );
}
