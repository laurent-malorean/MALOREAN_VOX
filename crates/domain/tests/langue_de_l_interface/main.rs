//! Niveau 1 : choix de la langue de l'interface d'après les langues préférées du Mac (doc/specs, exigence
//! `interface.parler-la-langue-du-mac`).
// Code de test d'un bout à l'autre : `unwrap`, `expect` et `panic` y sont permis comme dans un test (clippy.toml).
#![cfg(test)]

mod choix;
mod proprietes;
