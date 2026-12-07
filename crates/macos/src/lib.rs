//! Interface native de MALOREAN_VOX (AppKit, par `objc2`). Seule partie où le code non sécurisé est permis.
//!
//! Ce qui décide de la mise en page, des textes et de ce que montre chaque vue est fait de fonctions pures
//! (`panel_layout`, `presentation`, `texts`, `accessibility_ids`), prouvées sans fenêtre ; le reste ne fait
//! qu'appliquer leurs résultats à AppKit.

pub mod accessibility_ids;
pub mod panel_layout;
pub mod presentation;
pub mod texts;
