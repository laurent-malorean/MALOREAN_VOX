//! Textes de l'interface, dans les six langues (catalogues Fluent `locales/<langue>/vox.ftl`, inclus dans le
//! binaire). Chaque texte est une phrase complète du catalogue : aucune concaténation.

use domain::interface_language::InterfaceLanguage;
use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentResource};
use std::fmt;
use std::sync::Arc;
use unic_langid::LanguageIdentifier;

/// Le catalogue Fluent de `language`.
#[must_use]
pub const fn catalog(language: InterfaceLanguage) -> &'static str {
    match language {
        InterfaceLanguage::German => include_str!("../locales/de/vox.ftl"),
        InterfaceLanguage::English => include_str!("../locales/en/vox.ftl"),
        InterfaceLanguage::Spanish => include_str!("../locales/es/vox.ftl"),
        InterfaceLanguage::French => include_str!("../locales/fr/vox.ftl"),
        InterfaceLanguage::Italian => include_str!("../locales/it/vox.ftl"),
        InterfaceLanguage::BrazilianPortuguese => include_str!("../locales/pt-BR/vox.ftl"),
    }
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
    /// « Écriture interrompue : l'application a changé. »
    WriteInterrupted,
    /// Description de l'icône au repos.
    IconIdle,
    /// Description de l'icône pendant une dictée.
    IconDictating,
    /// « Démarrer la dictée »
    MenuStart,
    /// « Arrêter la dictée »
    MenuStop,
    /// « Réglages… »
    MenuSettings,
    /// « Accueil » (même texte que le titre de la fenêtre de l'accueil).
    MenuWelcome,
    /// « Quitter »
    MenuQuit,
    /// Titre et nom de la fenêtre « Accueil ».
    WelcomeWindowTitle,
    /// « Bienvenue dans MALOREAN_VOX »
    WelcomeTitle,
    /// « Micro : accordée. Pour entendre votre voix. »
    WelcomeMicrophoneGranted,
    /// « Micro : non accordée. Pour entendre votre voix. »
    WelcomeMicrophoneNotGranted,
    /// « Accessibilité : accordée. … »
    WelcomeAccessibilityGranted,
    /// « Accessibilité : non accordée. … »
    WelcomeAccessibilityNotGranted,
    /// « Autoriser le micro »
    WelcomeAllowMicrophone,
    /// « Ouvrir les réglages du micro »
    WelcomeOpenMicrophoneSettings,
    /// « Ouvrir les réglages d'accessibilité »
    WelcomeOpenAccessibilitySettings,
    /// « Nouvelle version : désactivez puis réactivez MALOREAN_VOX dans Accessibilité. »
    WelcomeNewVersion,
    /// « Tout est prêt : tapotez { $raccourci } pour dicter. » (touche seule).
    WelcomeConclusionTap,
    /// « Tout est prêt : pressez { $raccourci } pour dicter. » (touche de fonction, combinaison).
    WelcomeConclusionPress,
    /// Titre et nom de la fenêtre « Réglages ».
    SettingsTitle,
    /// « Raccourci » (libellé et nom du contrôle).
    SettingsShortcut,
    /// Aide d'accessibilité du contrôle « Raccourci ».
    SettingsShortcutHelp,
    /// « Pressez un raccourci… » (contrôle « Raccourci » en attente d'un geste).
    SettingsShortcutWaiting,
    /// « Rétablir le raccourci par défaut »
    SettingsRestoreShortcut,
    /// « Langue de dictée »
    SettingsLanguage,
    /// « Micro »
    SettingsMicrophone,
    /// « Micro de macOS »
    SettingsMacMicrophone,
    /// « { $micro } (débranché) »
    SettingsMicrophoneDisconnected,
    /// « { $micro } ({ $numero }) »
    SettingsMicrophoneNumbered,
    /// « Essai de la dictée »
    SettingsTryDictation,
    /// « Bips au début et à la fin de la dictée »
    SettingsBeeps,
    /// « Lancer à l'ouverture de session »
    SettingsLaunchAtLogin,
    /// « Accès au micro » (nom de la ligne du micro).
    SettingsMicrophoneAccess,
    /// « Accessibilité » (nom de la ligne de l'accessibilité).
    SettingsAccessibility,
    /// « Accordée » (état de la ligne du micro).
    SettingsStateGranted,
    /// « Non accordée » (état de la ligne du micro).
    SettingsStateNotGranted,
    /// « Accordée » (état de la ligne de l'accessibilité, accord de genre).
    SettingsAccessibilityStateGranted,
    /// « Non accordée » (état de la ligne de l'accessibilité, accord de genre).
    SettingsAccessibilityStateNotGranted,
    /// « Réglages du micro… » (page du micro des Réglages système).
    SettingsMicrophoneSettings,
    /// « Réglages d'accessibilité… » (page Accessibilité des Réglages système).
    SettingsAccessibilitySettings,
    /// « Ce raccourci taperait du texte : ajoutez ⌘ ou ⌃. »
    ShortcutTypesText,
    /// « Cette touche ne peut pas servir seule : ajoutez ⌘ ou ⌃. »
    ShortcutSpecialKeyAlone,
    /// « Ce geste ne peut pas servir de raccourci. »
    ShortcutNotAShortcut,
    /// « Ce raccourci est déjà pris par macOS. »
    ShortcutTakenByMacos,
    /// « Impossible d'enregistrer les réglages. »
    SaveFailed,
    /// « Impossible d'activer le lancement à l'ouverture de session. »
    EnableLaunchAtLoginFailed,
    /// « Impossible de désactiver le lancement à l'ouverture de session. »
    DisableLaunchAtLoginFailed,
    /// « { $modificateur } gauche » (touche seule).
    TapLeft,
    /// « { $modificateur } droite » (touche seule).
    TapRight,
    /// « Espace »
    KeySpace,
    /// « Retour »
    KeyReturn,
    /// « Suppr » (effacement arrière, ⌫).
    KeyDelete,
    /// « Tab »
    KeyTab,
    /// « Échap »
    KeyEscape,
}

impl TextKey {
    /// Tous les textes.
    pub const ALL: [Self; 65] = [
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
        Self::WriteInterrupted,
        Self::IconIdle,
        Self::IconDictating,
        Self::MenuStart,
        Self::MenuStop,
        Self::MenuSettings,
        Self::MenuWelcome,
        Self::MenuQuit,
        Self::WelcomeWindowTitle,
        Self::WelcomeTitle,
        Self::WelcomeMicrophoneGranted,
        Self::WelcomeMicrophoneNotGranted,
        Self::WelcomeAccessibilityGranted,
        Self::WelcomeAccessibilityNotGranted,
        Self::WelcomeAllowMicrophone,
        Self::WelcomeOpenMicrophoneSettings,
        Self::WelcomeOpenAccessibilitySettings,
        Self::WelcomeNewVersion,
        Self::WelcomeConclusionTap,
        Self::WelcomeConclusionPress,
        Self::SettingsTitle,
        Self::SettingsShortcut,
        Self::SettingsShortcutHelp,
        Self::SettingsShortcutWaiting,
        Self::SettingsRestoreShortcut,
        Self::SettingsLanguage,
        Self::SettingsMicrophone,
        Self::SettingsMacMicrophone,
        Self::SettingsMicrophoneDisconnected,
        Self::SettingsMicrophoneNumbered,
        Self::SettingsTryDictation,
        Self::SettingsBeeps,
        Self::SettingsLaunchAtLogin,
        Self::SettingsMicrophoneAccess,
        Self::SettingsAccessibility,
        Self::SettingsStateGranted,
        Self::SettingsStateNotGranted,
        Self::SettingsAccessibilityStateGranted,
        Self::SettingsAccessibilityStateNotGranted,
        Self::SettingsMicrophoneSettings,
        Self::SettingsAccessibilitySettings,
        Self::ShortcutTypesText,
        Self::ShortcutSpecialKeyAlone,
        Self::ShortcutNotAShortcut,
        Self::ShortcutTakenByMacos,
        Self::SaveFailed,
        Self::EnableLaunchAtLoginFailed,
        Self::DisableLaunchAtLoginFailed,
        Self::TapLeft,
        Self::TapRight,
        Self::KeySpace,
        Self::KeyReturn,
        Self::KeyDelete,
        Self::KeyTab,
        Self::KeyEscape,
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
            Self::WriteInterrupted => "message-ecriture-interrompue",
            Self::IconIdle => "icone-repos",
            Self::IconDictating => "icone-dictee-en-cours",
            Self::MenuStart => "menu-demarrer-la-dictee",
            Self::MenuStop => "menu-arreter-la-dictee",
            Self::MenuSettings => "menu-reglages",
            Self::MenuWelcome => "menu-accueil",
            Self::MenuQuit => "menu-quitter",
            Self::WelcomeWindowTitle => "accueil-titre-fenetre",
            Self::WelcomeTitle => "accueil-titre",
            Self::WelcomeMicrophoneGranted => "accueil-micro-accordee",
            Self::WelcomeMicrophoneNotGranted => "accueil-micro-non-accordee",
            Self::WelcomeAccessibilityGranted => "accueil-accessibilite-accordee",
            Self::WelcomeAccessibilityNotGranted => "accueil-accessibilite-non-accordee",
            Self::WelcomeAllowMicrophone => "accueil-autoriser-le-micro",
            Self::WelcomeOpenMicrophoneSettings => "accueil-ouvrir-reglages-micro",
            Self::WelcomeOpenAccessibilitySettings => "accueil-ouvrir-reglages-accessibilite",
            Self::WelcomeNewVersion => "accueil-nouvelle-version",
            Self::WelcomeConclusionTap => "accueil-conclusion-tapotez",
            Self::WelcomeConclusionPress => "accueil-conclusion-pressez",
            Self::TapLeft => "raccourci-touche-seule-gauche",
            Self::TapRight => "raccourci-touche-seule-droite",
            Self::KeySpace => "touche-espace",
            Self::KeyReturn => "touche-retour",
            Self::KeyDelete => "touche-suppr",
            Self::KeyTab => "touche-tab",
            Self::KeyEscape => "touche-echap",
            // Les textes des Réglages ont leur table ; le catalogue des textes (`textes.rs`) prouve que chacun a son
            // identifiant.
            _ => match self.settings_id() {
                Some(id) => id,
                None => "",
            },
        }
    }

    /// L'identifiant d'un texte des Réglages (et de leurs messages) ; aucun pour les autres textes.
    const fn settings_id(self) -> Option<&'static str> {
        Some(match self {
            Self::SettingsTitle => "reglages-titre",
            Self::SettingsShortcut => "reglages-raccourci",
            Self::SettingsShortcutHelp => "reglages-raccourci-aide",
            Self::SettingsShortcutWaiting => "reglages-raccourci-en-attente",
            Self::SettingsRestoreShortcut => "reglages-retablir-le-raccourci",
            Self::SettingsLanguage => "reglages-langue-de-dictee",
            Self::SettingsMicrophone => "reglages-micro",
            Self::SettingsMacMicrophone => "reglages-micro-de-macos",
            Self::SettingsMicrophoneDisconnected => "reglages-micro-debranche",
            Self::SettingsMicrophoneNumbered => "reglages-micro-numerote",
            Self::SettingsTryDictation => "reglages-essai-de-la-dictee",
            Self::SettingsBeeps => "reglages-bips",
            Self::SettingsLaunchAtLogin => "reglages-lancer-a-l-ouverture-de-session",
            Self::SettingsMicrophoneAccess => "reglages-acces-micro",
            Self::SettingsAccessibility => "reglages-accessibilite",
            Self::SettingsStateGranted => "reglages-etat-accordee",
            Self::SettingsStateNotGranted => "reglages-etat-non-accordee",
            Self::SettingsAccessibilityStateGranted => "reglages-accessibilite-etat-accordee",
            Self::SettingsAccessibilityStateNotGranted => {
                "reglages-accessibilite-etat-non-accordee"
            }
            Self::SettingsMicrophoneSettings => "reglages-reglages-du-micro",
            Self::SettingsAccessibilitySettings => "reglages-reglages-d-accessibilite",
            Self::ShortcutTypesText => "message-raccourci-texte",
            Self::ShortcutSpecialKeyAlone => "message-raccourci-touche-seule",
            Self::ShortcutNotAShortcut => "message-raccourci-hors-des-formes",
            Self::ShortcutTakenByMacos => "message-raccourci-de-macos",
            Self::SaveFailed => "message-enregistrement-impossible",
            Self::EnableLaunchAtLoginFailed => "message-activation-impossible",
            Self::DisableLaunchAtLoginFailed => "message-desactivation-impossible",
            _ => return None,
        })
    }

    /// Les paramètres du texte, dans l'ordre : vide pour un texte fixe.
    #[must_use]
    pub const fn parameters(self) -> &'static [&'static str] {
        match self {
            Self::WelcomeConclusionTap | Self::WelcomeConclusionPress => &["raccourci"],
            Self::SettingsMicrophoneDisconnected => &["micro"],
            Self::SettingsMicrophoneNumbered => &["micro", "numero"],
            Self::TapLeft | Self::TapRight => &["modificateur"],
            _ => &[],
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
                | Self::WriteInterrupted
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
#[derive(Clone)]
pub struct Texts {
    language: InterfaceLanguage,
    values: Vec<String>,
    bundle: Arc<FluentBundle<FluentResource>>,
}

impl fmt::Debug for Texts {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Texts")
            .field("language", &self.language)
            .finish_non_exhaustive()
    }
}

impl Texts {
    /// Les textes de `language`.
    ///
    /// # Errors
    /// `TextsError` si le catalogue est illisible, s'il lui manque un texte, ou si un texte n'a pas exactement ses
    /// paramètres.
    pub fn new(language: InterfaceLanguage) -> Result<Self, TextsError> {
        let resource = FluentResource::try_new(catalog(language).to_owned())
            .map_err(|_| TextsError::Unreadable(language))?;
        let tag: LanguageIdentifier = language
            .tag()
            .parse()
            .map_err(|_| TextsError::Unreadable(language))?;
        let mut bundle = FluentBundle::new_concurrent(vec![tag]);
        // Les paramètres (nom d'un micro, symbole d'un modificateur, raccourci de dictée) sont insérés sans marques
        // d'isolement : ils sont lus par VoiceOver et comparés tels quels par les tests.
        bundle.set_use_isolating(false);
        bundle
            .add_resource(resource)
            .map_err(|_| TextsError::Unreadable(language))?;
        let values = TextKey::ALL
            .iter()
            .map(|key| {
                // Un texte à paramètres est vérifié avec chaque paramètre remplacé par son nom.
                let names: Vec<&str> = key.parameters().to_vec();
                formatted(&bundle, *key, &names).ok_or(TextsError::Missing(language, key.id()))
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self {
            language,
            values,
            bundle: Arc::new(bundle),
        })
    }

    /// La langue de ces textes.
    #[must_use]
    pub const fn language(&self) -> InterfaceLanguage {
        self.language
    }

    /// Le texte `key` ; pour un texte à paramètres, chaque paramètre remplacé par son nom.
    #[must_use]
    pub fn get(&self, key: TextKey) -> &str {
        // `values` suit `TextKey::ALL`, rempli en entier par `new` : l'indice existe toujours.
        &self.values[key.index()]
    }

    /// Le texte d'une phrase à paramètres.
    #[must_use]
    pub fn phrase(&self, phrase: Phrase<'_>) -> String {
        let (key, values) = phrase.parts();
        // `new` a formé ce texte avec ses paramètres et `Phrase` en donne toujours le bon nombre : Fluent ne peut plus
        // échouer ici. Le repli, jamais pris, montrerait le texte aux noms des paramètres plutôt qu'un texte vide.
        formatted(&self.bundle, key, &values).unwrap_or_else(|| self.get(key).to_owned())
    }
}

/// Une phrase à paramètres du catalogue, avec ses valeurs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phrase<'a> {
    /// « { $micro } (débranché) »
    MicrophoneDisconnected {
        /// Nom du micro.
        micro: &'a str,
    },
    /// « { $micro } ({ $numero }) »
    MicrophoneNumbered {
        /// Nom du micro.
        micro: &'a str,
        /// Son rang parmi les micros de même nom.
        number: usize,
    },
    /// « { $modificateur } gauche » ou « … droite » : touche seule.
    Tap {
        /// `TextKey::TapLeft` ou `TextKey::TapRight`.
        side: TapSide,
        /// Symbole du modificateur (⌘, ⌥, ⌃, ⇧).
        modifier: &'a str,
    },
    /// « Tout est prêt : tapotez { $raccourci } pour dicter. »
    ConclusionTap {
        /// Le raccourci de dictée, mis en forme comme dans les Réglages.
        shortcut: &'a str,
    },
    /// « Tout est prêt : pressez { $raccourci } pour dicter. »
    ConclusionPress {
        /// Le raccourci de dictée, mis en forme comme dans les Réglages.
        shortcut: &'a str,
    },
}

/// Le côté d'une touche seule, dans le texte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TapSide {
    /// Gauche.
    Left,
    /// Droite.
    Right,
}

impl Phrase<'_> {
    fn parts(self) -> (TextKey, Vec<String>) {
        match self {
            Self::MicrophoneDisconnected { micro } => (
                TextKey::SettingsMicrophoneDisconnected,
                vec![micro.to_owned()],
            ),
            Self::MicrophoneNumbered { micro, number } => (
                TextKey::SettingsMicrophoneNumbered,
                vec![micro.to_owned(), number.to_string()],
            ),
            Self::Tap { side, modifier } => (
                match side {
                    TapSide::Left => TextKey::TapLeft,
                    TapSide::Right => TextKey::TapRight,
                },
                vec![modifier.to_owned()],
            ),
            Self::ConclusionTap { shortcut } => {
                (TextKey::WelcomeConclusionTap, vec![shortcut.to_owned()])
            }
            Self::ConclusionPress { shortcut } => {
                (TextKey::WelcomeConclusionPress, vec![shortcut.to_owned()])
            }
        }
    }
}

/// Le texte `key` de `bundle`, ses paramètres remplacés par `values` ; aucun si le texte manque, si le nombre de
/// valeurs n'est pas celui des paramètres, ou si Fluent signale une erreur.
fn formatted<S: AsRef<str>>(
    bundle: &FluentBundle<FluentResource>,
    key: TextKey,
    values: &[S],
) -> Option<String> {
    let parameters = key.parameters();
    if values.len() != parameters.len() {
        return None;
    }
    let pattern = bundle.get_message(key.id())?.value()?;
    let mut args = FluentArgs::new();
    for (name, value) in parameters.iter().zip(values) {
        args.set(*name, value.as_ref().to_owned());
    }
    let mut errors = Vec::new();
    let text = bundle.format_pattern(
        pattern,
        (!parameters.is_empty()).then_some(&args),
        &mut errors,
    );
    errors.is_empty().then(|| text.into_owned())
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

impl TextKey {
    /// Le texte d'identifiant `id` (exactement celui de `id()`).
    #[must_use]
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|key| key.id() == id)
    }
}
