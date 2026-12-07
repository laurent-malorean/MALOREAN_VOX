//! Adaptateurs du système de `crates/macos`, sans fil principal ni autorisation : lecteur des sons système et
//! lecture de l'état des autorisations (plan technique, `beep_player.rs` et `permissions.rs`). Aucun son n'est joué
//! et aucune autorisation n'est demandée.
// Code de test d'un bout à l'autre : `unwrap`, `expect` et `panic` y sont permis comme dans un test (clippy.toml).
#![cfg(test)]

mod accueil;
mod autorisations;
mod lancement;
mod langues;
mod sons;
