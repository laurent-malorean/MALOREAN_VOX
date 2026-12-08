//! Écriture : le texte prêt à être tapé (règles `ecriture.espace-finale` et `ecriture.rien-si-texte-vide`), l'état de
//! la saisie sécurisée (règle `ecriture.refusee-en-saisie-securisee`) et le résultat d'une écriture.

use std::time::Duration;

/// Délai de l'écriture : sans réponse de l'écrivain, l'écriture a échoué.
pub const WRITE_TIMEOUT: Duration = Duration::from_secs(30);

/// Délai de confirmation de l'arrêt d'une écriture expirée : sans confirmation, le programme qui frappe est terminé
/// de force (règle `ecriture.jamais-apres-expiration`).
pub const STOP_CONFIRM_TIMEOUT: Duration = Duration::from_secs(2);

/// Texte prêt à être tapé : seul type que reçoit l'écrivain.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextToWrite(String);

impl TextToWrite {
    /// Prépare le texte reconnu pour la frappe ; `None` quand il n'y a rien à écrire. Seule implémentation des règles
    /// `ecriture.espace-finale` et `ecriture.rien-si-texte-vide`. Dans l'ordre : les caractères de contrôle qui ne sont
    /// pas des blancs sont retirés ; toute suite de blancs qui contient un séparateur (retour à la ligne, tabulation…)
    /// devient une seule espace, les autres restent telles quelles ; les blancs du début et de la fin sont retirés ;
    /// une espace est ajoutée à la fin. Rien d'autre ne change : aucune normalisation Unicode.
    #[must_use]
    pub fn from_recognized(recognized: &str) -> Option<Self> {
        let mut text = String::with_capacity(recognized.len() + 1);
        let mut blanks = String::new();
        let mut separated = false;
        for c in recognized.chars().filter(|c| !is_removed_control(*c)) {
            if c.is_whitespace() {
                blanks.push(c);
                separated |= is_separator(c);
                continue;
            }
            if !text.is_empty() {
                if separated {
                    text.push(' ');
                } else {
                    text.push_str(&blanks);
                }
            }
            blanks.clear();
            separated = false;
            text.push(c);
        }
        if text.is_empty() {
            return None;
        }
        text.push(' ');
        Some(Self(text))
    }

    /// Le texte à taper.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Le texte à taper, rendu.
    #[must_use]
    pub fn into_string(self) -> String {
        self.0
    }
}

/// Vrai pour un blanc qui sépare des lignes ou des colonnes : retour à la ligne, retour chariot, tabulations, saut de
/// page, U+0085, séparateurs de ligne et de paragraphe Unicode.
fn is_separator(c: char) -> bool {
    c.is_control() || matches!(c, '\u{2028}' | '\u{2029}')
}

/// Vrai pour un caractère de contrôle qui n'est pas un blanc (U+0000, U+001B, U+007F…) : il est retiré, sans espace à
/// sa place.
fn is_removed_control(c: char) -> bool {
    c.is_control() && !c.is_whitespace()
}

/// L'état de la saisie sécurisée de macOS, lu juste avant la frappe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecureInput {
    /// Un champ de mot de passe (ou un autre programme) bloque la frappe simulée.
    Active,
    /// Rien ne bloque la frappe simulée.
    Inactive,
    /// L'état n'a pas pu être lu.
    Unreadable,
}

impl SecureInput {
    /// Vrai si l'écriture est permise. Seule décision de la règle `ecriture.refusee-en-saisie-securisee`.
    #[must_use]
    pub fn allows_writing(self) -> bool {
        self == Self::Inactive
    }
}

/// Le résultat d'une écriture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WriteOutcome {
    /// Le texte a été tapé en entier.
    Written,
    /// La saisie sécurisée a empêché la frappe : rien, ou pas tout, n'a été tapé.
    SecureInput,
    /// La frappe a échoué ou n'a pas pu être envoyée.
    Failed,
    /// La frappe s'est arrêtée parce que l'application au premier plan n'était plus la destination ou ne pouvait pas
    /// être lue : une partie a pu être frappée, le reste est perdu (règle `ecriture.jamais-hors-de-la-destination`).
    Interrupted,
}
