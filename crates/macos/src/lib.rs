//! Interface native de MALOREAN_VOX (AppKit, par `objc2`). Seule partie où le code non sécurisé est permis : chaque
//! module qui appelle AppKit le dit par une exception motivée.
//!
//! Ce qui décide de la mise en page, des textes et de ce que montre chaque vue est fait de fonctions pures
//! (`panel_layout`, `presentation`, `settings_presentation`, `welcome_presentation`, `permission_presentation`, `texts`, `accessibility_ids`),
//! prouvées sans fenêtre ; le reste ne fait qu'appliquer leurs résultats à AppKit.

pub mod accessibility_ids;
pub mod activation;
pub mod application;
pub mod beep_player;
pub mod display;
pub mod front_window;
pub mod hidden;
pub mod key_events;
pub mod launch_at_login;
pub mod listening_panel;
pub mod main_thread;
pub mod panel_layout;
pub mod permission_presentation;
pub mod permissions;
pub mod presentation;
pub mod settings_presentation;
pub mod settings_window;
pub mod shortcut_control;
pub mod status_item;
pub mod system_settings;
pub mod tabbable;
pub mod texts;
pub mod welcome_presentation;
pub mod welcome_window;
