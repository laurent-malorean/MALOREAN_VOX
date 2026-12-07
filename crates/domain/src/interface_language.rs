//! Langue de l'interface : celle du Mac, l'anglais sinon (exigence `interface.parler-la-langue-du-mac`).

/// La langue dans laquelle l'application parle à l'utilisateur (ontologie : « Langue de l'interface »). Ce n'est pas
/// la langue de dictée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InterfaceLanguage {
    /// Allemand.
    German,
    /// Anglais.
    English,
    /// Espagnol.
    Spanish,
    /// Français.
    French,
    /// Italien.
    Italian,
    /// Portugais du Brésil.
    BrazilianPortuguese,
}

impl InterfaceLanguage {
    /// Les six langues de l'interface.
    pub const ALL: [Self; 6] = [
        Self::German,
        Self::English,
        Self::Spanish,
        Self::French,
        Self::Italian,
        Self::BrazilianPortuguese,
    ];

    /// L'identifiant de la langue (celui du dossier de son catalogue).
    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::German => "de",
            Self::English => "en",
            Self::Spanish => "es",
            Self::French => "fr",
            Self::Italian => "it",
            Self::BrazilianPortuguese => "pt-BR",
        }
    }

    /// La langue d'identifiant `tag` (exactement celui de `tag()`).
    #[must_use]
    pub fn from_tag(tag: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|language| language.tag() == tag)
    }

    /// La langue de l'interface pour ces langues préférées du Mac, dans l'ordre : la première des six, l'anglais
    /// sinon. Seule implémentation du choix. Un identifiant illisible ou d'une autre langue est sauté.
    #[must_use]
    pub fn from_preferred_languages(preferred: &[&str]) -> Self {
        preferred
            .iter()
            .find_map(|identifier| Self::of_preferred(identifier))
            .unwrap_or(Self::English)
    }

    /// La langue de l'interface pour un identifiant de langue du Mac (`fr-FR`, `pt_PT`, ` it-IT `…), si c'est l'une
    /// des six. Les blancs autour sont retirés, `_` vaut `-`, la casse est ignorée ; seule la première partie compte
    /// (l'écriture et la région ne comptent pas). Tout portugais est le portugais du Brésil. Un identifiant illisible
    /// (vide, `??`…) n'est aucune des six.
    fn of_preferred(identifier: &str) -> Option<Self> {
        let language = identifier.trim().split(['-', '_']).next()?;
        match language.to_ascii_lowercase().as_str() {
            "de" => Some(Self::German),
            "en" => Some(Self::English),
            "es" => Some(Self::Spanish),
            "fr" => Some(Self::French),
            "it" => Some(Self::Italian),
            "pt" => Some(Self::BrazilianPortuguese),
            _ => None,
        }
    }
}
