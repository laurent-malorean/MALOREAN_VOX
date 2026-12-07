//! Identifiants d'accessibilité fixes, jamais traduits : le pilote des tests cherche les éléments par eux, quelle
//! que soit la langue du Mac. Les noms lus par VoiceOver, eux, sont traduits (catalogue des textes).

/// La fenêtre « Panneau d'écoute ».
pub const LISTENING_PANEL: &str = "vox.panneau-d-ecoute";
/// Le « Voyant d'écoute ».
pub const LISTENING_INDICATOR: &str = "vox.voyant-d-ecoute";
/// Le « Niveau du micro ».
pub const MIC_LEVEL: &str = "vox.niveau-du-micro";
/// Le « Message ».
pub const MESSAGE: &str = "vox.message";
/// L'icône de la barre des menus.
pub const STATUS_ICON: &str = "vox.icone";
/// L'élément « Démarrer la dictée » / « Arrêter la dictée » du menu de l'icône.
pub const MENU_DICTATE: &str = "vox.menu.dicter";
/// L'élément « Réglages… » du menu de l'icône.
pub const MENU_SETTINGS: &str = "vox.menu.reglages";
/// L'élément « Quitter » du menu de l'icône.
pub const MENU_QUIT: &str = "vox.menu.quitter";
/// La fenêtre « Accueil ».
pub const WELCOME: &str = "vox.accueil";
/// Le titre « Bienvenue dans MALOREAN_VOX ».
pub const WELCOME_TITLE: &str = "vox.accueil.titre";
/// La phrase d'état du micro.
pub const WELCOME_MICROPHONE: &str = "vox.accueil.micro";
/// Le bouton de la ligne du micro (« Autoriser le micro » ou « Ouvrir les réglages du micro »).
pub const WELCOME_MICROPHONE_BUTTON: &str = "vox.accueil.micro.bouton";
/// La phrase d'état de l'accessibilité.
pub const WELCOME_ACCESSIBILITY: &str = "vox.accueil.accessibilite";
/// Le bouton « Ouvrir les réglages d'accessibilité ».
pub const WELCOME_ACCESSIBILITY_BUTTON: &str = "vox.accueil.accessibilite.bouton";
/// Le message « Nouvelle version ».
pub const WELCOME_NEW_VERSION: &str = "vox.accueil.nouvelle-version";
/// La ligne de conclusion.
pub const WELCOME_CONCLUSION: &str = "vox.accueil.conclusion";

/// Tous les identifiants, pour vérifier qu'ils sont distincts.
pub const ALL: [&str; 16] = [
    LISTENING_PANEL,
    LISTENING_INDICATOR,
    MIC_LEVEL,
    MESSAGE,
    STATUS_ICON,
    MENU_DICTATE,
    MENU_SETTINGS,
    MENU_QUIT,
    WELCOME,
    WELCOME_TITLE,
    WELCOME_MICROPHONE,
    WELCOME_MICROPHONE_BUTTON,
    WELCOME_ACCESSIBILITY,
    WELCOME_ACCESSIBILITY_BUTTON,
    WELCOME_NEW_VERSION,
    WELCOME_CONCLUSION,
];
