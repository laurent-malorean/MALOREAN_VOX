//! Saisie sécurisée : seul un état lu et inactif permet d'écrire.

use domain::writing::{SecureInput, WriteOutcome};

// @rule ecriture.refusee-en-saisie-securisee
#[test]
fn only_an_inactive_secure_input_allows_writing() {
    assert!(SecureInput::Inactive.allows_writing());
    assert!(!SecureInput::Active.allows_writing());
    assert!(!SecureInput::Unreadable.allows_writing());
}

#[test]
fn the_four_outcomes_of_a_writing_are_distinct() {
    let outcomes = [
        WriteOutcome::Written,
        WriteOutcome::SecureInput,
        WriteOutcome::Failed,
        WriteOutcome::Interrupted,
    ];
    for (i, a) in outcomes.iter().enumerate() {
        for (j, b) in outcomes.iter().enumerate() {
            assert_eq!(a == b, i == j);
        }
    }
}
