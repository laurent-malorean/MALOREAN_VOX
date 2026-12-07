//! Textes de l'interface, dans les six langues (catalogues Fluent `locales/<langue>/vox.ftl`, inclus dans le
//! binaire). Chaque texte est une phrase complète du catalogue : aucune concaténation.

use fluent_bundle::{FluentBundle, FluentResource};
use std::fmt;
use unic_langid::LanguageIdentifier;

/// La langue de l'interface : celle du Mac, l'anglais sinon (ontologie).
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

    /// Le catalogue Fluent de la langue.
    #[must_use]
    pub const fn catalog(self) -> &'static str {
        match self {
            Self::German => include_str!("../locales/de/vox.ftl"),
            Self::English => include_str!("../locales/en/vox.ftl"),
            Self::Spanish => include_str!("../locales/es/vox.ftl"),
            Self::French => include_str!("../locales/fr/vox.ftl"),
            Self::Italian => include_str!("../locales/it/vox.ftl"),
            Self::BrazilianPortuguese => include_str!("../locales/pt-BR/vox.ftl"),
        }
    }

    /// La langue de l'interface pour une langue préférée du Mac (`fr-FR`, `pt-BR`…), si elle est disponible. Le
    /// portugais n'est disponible que du Brésil : `pt` seul est le portugais du Brésil pour macOS, `pt-PT` ne l'est
    /// pas.
    fn of_preferred(preferred: &str) -> Option<Self> {
        let id: LanguageIdentifier = preferred.parse().ok()?;
        match id.language.as_str() {
            "de" => Some(Self::German),
            "en" => Some(Self::English),
            "es" => Some(Self::Spanish),
            "fr" => Some(Self::French),
            "it" => Some(Self::Italian),
            "pt" => match id.region.as_ref().map(|region| region.as_str()) {
                None | Some("BR") => Some(Self::BrazilianPortuguese),
                Some(_) => None,
            },
            _ => None,
        }
    }
}

/// La langue de l'interface pour ces langues préférées du Mac (dans l'ordre) : la première disponible, l'anglais
/// sinon.
#[must_use]
pub fn pick_language(preferred: &[&str]) -> InterfaceLanguage {
    preferred
        .iter()
        .find_map(|language| InterfaceLanguage::of_preferred(language))
        .unwrap_or(InterfaceLanguage::English)
}

/// Un texte de l'interface.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextKey {
    /// Nom de la fenêtre « Panneau d'écoute ».
    ListeningPanel,
    /// Nom du « Voyant d'écoute ».
    ListeningIndicator,
    /// Nom du « Niveau du micro ».
    MicLevel,
    /// Nom du « Message ».
    Message,
    /// « Préparation de la langue… »
    Preparing,
    /// « Impossible de préparer la langue : vérifiez la connexion. »
    PreparationFailed,
    /// « La dictée s'est arrêtée. »
    DictationStopped,
    /// « Aucun micro disponible. »
    NoMicrophone,
    /// « Champ de mot de passe : rien n'a été écrit. »
    SecureInputRefused,
    /// « Le texte n'a pas pu être écrit. »
    WriteFailed,
    /// Description de l'icône au repos.
    IconIdle,
    /// Description de l'icône pendant une dictée.
    IconDictating,
    /// « Démarrer la dictée »
    MenuStart,
    /// « Arrêter la dictée »
    MenuStop,
}

impl TextKey {
    /// Tous les textes.
    pub const ALL: [Self; 14] = [
        Self::ListeningPanel,
        Self::ListeningIndicator,
        Self::MicLevel,
        Self::Message,
        Self::Preparing,
        Self::PreparationFailed,
        Self::DictationStopped,
        Self::NoMicrophone,
        Self::SecureInputRefused,
        Self::WriteFailed,
        Self::IconIdle,
        Self::IconDictating,
        Self::MenuStart,
        Self::MenuStop,
    ];

    /// L'identifiant du texte dans les catalogues.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::ListeningPanel => "panneau-d-ecoute",
            Self::ListeningIndicator => "voyant-d-ecoute",
            Self::MicLevel => "niveau-du-micro",
            Self::Message => "message",
            Self::Preparing => "preparation-de-la-langue",
            Self::PreparationFailed => "message-preparation-impossible",
            Self::DictationStopped => "message-dictee-arretee",
            Self::NoMicrophone => "message-aucun-micro",
            Self::SecureInputRefused => "message-saisie-securisee",
            Self::WriteFailed => "message-ecriture-impossible",
            Self::IconIdle => "icone-repos",
            Self::IconDictating => "icone-dictee-en-cours",
            Self::MenuStart => "menu-demarrer-la-dictee",
            Self::MenuStop => "menu-arreter-la-dictee",
        }
    }

    /// Vrai pour un texte montré dans le panneau d'écoute (préparation de la langue et messages) : ceux qui doivent
    /// tenir en deux lignes.
    #[must_use]
    pub const fn is_panel_text(self) -> bool {
        matches!(
            self,
            Self::Preparing
                | Self::PreparationFailed
                | Self::DictationStopped
                | Self::NoMicrophone
                | Self::SecureInputRefused
                | Self::WriteFailed
        )
    }

    /// La place du texte dans `TextKey::ALL`.
    const fn index(self) -> usize {
        self as usize
    }
}

/// Un catalogue illisible ou incomplet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TextsError {
    /// Le catalogue n'est pas du Fluent valide.
    Unreadable(InterfaceLanguage),
    /// Un texte manque au catalogue (ou n'a pas de valeur).
    Missing(InterfaceLanguage, &'static str),
}

impl fmt::Display for TextsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreadable(language) => {
                write!(f, "catalogue illisible : {}", language.tag())
            }
            Self::Missing(language, id) => {
                write!(f, "texte « {id} » absent du catalogue {}", language.tag())
            }
        }
    }
}

impl std::error::Error for TextsError {}

/// Les textes d'une langue, tous lus et vérifiés à la construction.
#[derive(Debug, Clone)]
pub struct Texts {
    language: InterfaceLanguage,
    values: Vec<String>,
}

impl Texts {
    /// Les textes de `language`.
    ///
    /// # Errors
    /// `TextsError` si le catalogue est illisible ou s'il lui manque un texte.
    pub fn new(language: InterfaceLanguage) -> Result<Self, TextsError> {
        let resource = FluentResource::try_new(language.catalog().to_owned())
            .map_err(|_| TextsError::Unreadable(language))?;
        let tag: LanguageIdentifier = language
            .tag()
            .parse()
            .map_err(|_| TextsError::Unreadable(language))?;
        let mut bundle = FluentBundle::new(vec![tag]);
        // Aucun texte n'a de variable : pas de marques d'isolement autour des valeurs.
        bundle.set_use_isolating(false);
        bundle
            .add_resource(resource)
            .map_err(|_| TextsError::Unreadable(language))?;
        let values = TextKey::ALL
            .iter()
            .map(|key| {
                let missing = TextsError::Missing(language, key.id());
                let pattern = bundle
                    .get_message(key.id())
                    .and_then(|message| message.value())
                    .ok_or_else(|| missing.clone())?;
                let mut errors = Vec::new();
                let value = bundle.format_pattern(pattern, None, &mut errors);
                if errors.is_empty() {
                    Ok(value.into_owned())
                } else {
                    Err(missing)
                }
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self { language, values })
    }

    /// La langue de ces textes.
    #[must_use]
    pub const fn language(&self) -> InterfaceLanguage {
        self.language
    }

    /// Le texte `key`.
    #[must_use]
    pub fn get(&self, key: TextKey) -> &str {
        // `values` suit `TextKey::ALL`, rempli en entier par `new` : l'indice existe toujours.
        &self.values[key.index()]
    }
}

/// `text` allongé à `target` caractères au moins, par sa propre suite de mots répétée (largeur réaliste, coupures
/// aux espaces) ; jamais terminé par une espace. Sert aux tests de la place des traductions.
#[must_use]
pub fn lengthened(text: &str, target: usize) -> String {
    let mut long = text.to_owned();
    let mut count = text.chars().count();
    if count == 0 {
        return long;
    }
    let repeated = format!(" {text}");
    let mut filler = repeated.chars().cycle();
    while count < target || long.ends_with(' ') {
        // `repeated` n'est jamais vide : la suite cyclique ne finit pas.
        let Some(next) = filler.next() else { break };
        long.push(next);
        count += 1;
    }
    long
}

/// Le nombre de caractères de `text` allongé de 30 %, arrondi au caractère supérieur.
#[must_use]
pub const fn lengthened_by_30_percent(chars: usize) -> usize {
    (chars * 13).div_ceil(10)
}

impl InterfaceLanguage {
    /// La langue d'identifiant `tag` (exactement celui de `tag()`).
    #[must_use]
    pub fn from_tag(tag: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|language| language.tag() == tag)
    }
}

impl TextKey {
    /// Le texte d'identifiant `id` (exactement celui de `id()`).
    #[must_use]
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|key| key.id() == id)
    }
}
