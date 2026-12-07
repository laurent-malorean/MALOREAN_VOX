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

/// Tous les identifiants, pour vérifier qu'ils sont distincts.
pub const ALL: [&str; 6] = [
    LISTENING_PANEL,
    LISTENING_INDICATOR,
    MIC_LEVEL,
    MESSAGE,
    STATUS_ICON,
    MENU_DICTATE,
];
