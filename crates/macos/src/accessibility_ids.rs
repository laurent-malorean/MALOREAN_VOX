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

/// La fenêtre « Réglages ».
pub const SETTINGS: &str = "vox.reglages";
/// Le contrôle « Raccourci ».
pub const SETTINGS_SHORTCUT: &str = "vox.reglages.raccourci";
/// La zone de message sous le contrôle « Raccourci ».
pub const SETTINGS_SHORTCUT_MESSAGE: &str = "vox.reglages.raccourci.message";
/// Le bouton « Rétablir le raccourci par défaut ».
pub const SETTINGS_RESTORE_SHORTCUT: &str = "vox.reglages.retablir-le-raccourci";
/// Le menu local « Langue de dictée ».
pub const SETTINGS_LANGUAGE: &str = "vox.reglages.langue-de-dictee";
/// La zone de message sous « Langue de dictée ».
pub const SETTINGS_LANGUAGE_MESSAGE: &str = "vox.reglages.langue-de-dictee.message";
/// Le menu local « Micro ».
pub const SETTINGS_MICROPHONE: &str = "vox.reglages.micro";
/// La zone de message sous « Micro ».
pub const SETTINGS_MICROPHONE_MESSAGE: &str = "vox.reglages.micro.message";
/// Le champ « Essai de la dictée ».
pub const SETTINGS_TRY_DICTATION: &str = "vox.reglages.essai-de-la-dictee";
/// La case « Bips au début et à la fin de la dictée ».
pub const SETTINGS_BEEPS: &str = "vox.reglages.bips";
/// La zone de message sous la case des bips.
pub const SETTINGS_BEEPS_MESSAGE: &str = "vox.reglages.bips.message";
/// La case « Lancer à l'ouverture de session ».
pub const SETTINGS_LAUNCH_AT_LOGIN: &str = "vox.reglages.lancer-a-l-ouverture-de-session";
/// La zone de message sous la case « Lancer à l'ouverture de session ».
pub const SETTINGS_LAUNCH_AT_LOGIN_MESSAGE: &str =
    "vox.reglages.lancer-a-l-ouverture-de-session.message";
/// Le bouton « Ouvrir l'accueil ».
pub const SETTINGS_OPEN_WELCOME: &str = "vox.reglages.ouvrir-l-accueil";

/// Tous les identifiants, pour vérifier qu'ils sont distincts.
pub const ALL: [&str; 22] = [
    LISTENING_PANEL,
    LISTENING_INDICATOR,
    MIC_LEVEL,
    MESSAGE,
    STATUS_ICON,
    MENU_DICTATE,
    MENU_SETTINGS,
    MENU_QUIT,
    SETTINGS,
    SETTINGS_SHORTCUT,
    SETTINGS_SHORTCUT_MESSAGE,
    SETTINGS_RESTORE_SHORTCUT,
    SETTINGS_LANGUAGE,
    SETTINGS_LANGUAGE_MESSAGE,
    SETTINGS_MICROPHONE,
    SETTINGS_MICROPHONE_MESSAGE,
    SETTINGS_TRY_DICTATION,
    SETTINGS_BEEPS,
    SETTINGS_BEEPS_MESSAGE,
    SETTINGS_LAUNCH_AT_LOGIN,
    SETTINGS_LAUNCH_AT_LOGIN_MESSAGE,
    SETTINGS_OPEN_WELCOME,
];
