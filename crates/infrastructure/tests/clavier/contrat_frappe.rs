//! Contrat de la frappe de `vox-clavier` : commande `type`, réponse `typed`, réponse de `secure-input`.

use domain::writing::{SecureInput, WriteOutcome};
use infrastructure::bounded_lines::json_message;
use infrastructure::keyboard::contract::{
    KeyCommand, KeyMessage, SecureInputMessage, TypedOutcome,
};

#[test]
fn the_type_command_carries_its_number_and_the_text_unescaped() {
    let command = KeyCommand::Type {
        id: 7,
        text: "Ça « va » 🎉 \"oui\" ".to_owned(),
    };
    assert_eq!(
        serde_json::to_string(&command).expect("écrite"),
        r#"{"type":"type","id":7,"text":"Ça « va » 🎉 \"oui\" "}"#
    );
}

#[test]
fn each_typed_reply_gives_its_outcome() {
    for (word, outcome) in [
        ("written", WriteOutcome::Written),
        ("secure-input", WriteOutcome::SecureInput),
        ("failed", WriteOutcome::Failed),
        // @spec dictee.ecrire-vers-la-destination.message
        ("interrupted", WriteOutcome::Interrupted),
    ] {
        let line = format!(r#"{{"type":"typed","id":3,"outcome":"{word}"}}"#);
        let message: KeyMessage = json_message(line.as_bytes()).expect("lisible");
        let KeyMessage::Typed { id, outcome: typed } = message else {
            panic!("réponse `typed` attendue : {message:?}");
        };
        assert_eq!(id, 3);
        assert_eq!(WriteOutcome::from(typed), outcome, "{word}");
    }
}

#[test]
fn a_typed_reply_with_a_wrong_field_is_illegible() {
    for line in [
        r#"{"type":"typed","id":3,"outcome":"done"}"#,
        r#"{"type":"typed","id":"3","outcome":"written"}"#,
        r#"{"type":"typed","id":-1,"outcome":"written"}"#,
        r#"{"type":"typed","id":1.5,"outcome":"written"}"#,
        r#"{"type":"typed","outcome":"written"}"#,
        r#"{"type":"typed","id":3}"#,
        r#"["typed",3,"written"]"#,
    ] {
        assert_eq!(json_message::<KeyMessage>(line.as_bytes()), None, "{line}");
    }
}

#[test]
fn the_typed_outcome_words_are_those_of_the_contract() {
    for (outcome, word) in [
        (TypedOutcome::Written, "\"written\""),
        (TypedOutcome::SecureInput, "\"secure-input\""),
        (TypedOutcome::Failed, "\"failed\""),
        (TypedOutcome::Interrupted, "\"interrupted\""),
    ] {
        assert_eq!(serde_json::to_string(&outcome).expect("écrit"), word);
    }
}

#[test]
fn the_secure_input_reply_gives_active_or_inactive() {
    let active: SecureInputMessage =
        json_message(br#"{"type":"secure-input","active":true}"#).expect("lisible");
    let inactive: SecureInputMessage =
        json_message(br#"{"type":"secure-input","active":false}"#).expect("lisible");
    assert_eq!(SecureInput::from(active), SecureInput::Active);
    assert_eq!(SecureInput::from(inactive), SecureInput::Inactive);
}

#[test]
fn a_secure_input_reply_with_a_wrong_field_is_illegible() {
    for line in [
        r#"{"type":"secure-input","active":"true"}"#,
        r#"{"type":"secure-input","active":1}"#,
        r#"{"type":"secure-input"}"#,
        r#"{"type":"secure_input","active":true}"#,
        r#"{"active":true}"#,
        r#"["secure-input",true]"#,
    ] {
        assert_eq!(
            json_message::<SecureInputMessage>(line.as_bytes()),
            None,
            "{line}"
        );
    }
}

// @spec dictee.arreter-une-ecriture-expiree.ordre-d-arret
#[test]
fn the_stop_order_carries_only_the_number_of_the_writing() {
    let command = KeyCommand::Stop { id: 7 };
    assert_eq!(
        serde_json::to_string(&command).expect("écrit"),
        r#"{"type":"stop","id":7}"#
    );
}

// @spec dictee.arreter-une-ecriture-expiree.deja-finie
#[test]
fn the_stopped_reply_gives_the_number_of_the_stopped_writing() {
    let message: KeyMessage = json_message(br#"{"type":"stopped","id":4}"#).expect("lisible");
    assert_eq!(message, KeyMessage::Stopped { id: 4 });
}

// @spec dictee.arreter-une-ecriture-expiree.reponse-illisible
#[test]
fn a_stopped_reply_without_a_whole_positive_number_is_illegible() {
    for line in [
        r#"{"type":"stopped"}"#,
        r#"{"type":"stopped","id":"4"}"#,
        r#"{"type":"stopped","id":-4}"#,
        r#"{"type":"stopped","id":4.5}"#,
        r#"{"type":"stopped","id":null}"#,
        r#"["stopped",4]"#,
    ] {
        assert_eq!(json_message::<KeyMessage>(line.as_bytes()), None, "{line}");
    }
}
