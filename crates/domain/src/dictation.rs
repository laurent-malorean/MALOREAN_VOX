//! Dictée : texte reconnu, parole (règle `dictee.silence-arrete`) et niveau du micro.

/// Le texte reconnu d'une dictée : les textes fixés, dans l'ordre, suivis du texte provisoire en cours, fixé tel quel
/// à l'arrêt. Rien n'est normalisé : chaque morceau est gardé point de code pour point de code.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RecognizedText {
    fixed_text: Vec<String>,
    provisional_text: String,
}

impl RecognizedText {
    /// Ajoute un texte fixé : il remplace le texte provisoire en cours.
    pub fn add_fixed(&mut self, text: String) {
        self.fixed_text.push(text);
        self.provisional_text.clear();
    }

    /// Remplace le texte provisoire en cours (un texte vide l'efface).
    pub fn set_provisional(&mut self, text: String) {
        self.provisional_text = text;
    }

    /// Le texte reconnu : les morceaux non vides, joints par une espace ajoutée seulement si aucun des deux n'en a une
    /// à la jonction. Seule implémentation de la jonction.
    #[must_use]
    pub fn text(&self) -> String {
        let mut text = String::new();
        let pieces = self
            .fixed_text
            .iter()
            .chain(std::iter::once(&self.provisional_text));
        for piece in pieces.filter(|piece| !piece.is_empty()) {
            if text.chars().next_back().is_some_and(|c| !c.is_whitespace())
                && piece.chars().next().is_some_and(|c| !c.is_whitespace())
            {
                text.push(' ');
            }
            text.push_str(piece);
        }
        text
    }

    /// Vrai si le texte reconnu n'a que des espaces (ou rien) : il n'y a alors rien à écrire.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        !is_speech(&self.text())
    }
}

/// Vrai si le texte contient autre chose que des espaces : seul un tel texte compte comme parole (règle
/// `dictee.silence-arrete`). Seule implémentation.
#[must_use]
pub fn is_speech(text: &str) -> bool {
    text.chars().any(|c| !c.is_whitespace())
}

/// Niveau du micro, de 0 (aucun son) à 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MicLevel(f32);

impl MicLevel {
    /// Aucun son.
    pub const ZERO: Self = Self(0.0);

    /// Le niveau `value`, ramené à la borne la plus proche hors de 0 à 1 ; un nombre illisible (`NaN`) vaut 0.
    #[must_use]
    pub const fn new(value: f32) -> Self {
        if value.is_nan() {
            Self::ZERO
        } else {
            Self(value.clamp(0.0, 1.0))
        }
    }

    /// La valeur, de 0 à 1.
    #[must_use]
    pub const fn value(self) -> f32 {
        self.0
    }
}
