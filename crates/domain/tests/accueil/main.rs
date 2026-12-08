//! Niveau 1 : accueil décidé par le domaine (doc/specs/accueil-et-reglages.md, exigences `accueil.*`) : ce que
//! montre l'accueil, ouverture au lancement, suivi des autorisations, garde des clics.
// Code de test d'un bout à l'autre : `unwrap`, `expect` et `panic` y sont permis comme dans un test (clippy.toml).
#![cfg(test)]

mod clics;
mod common;
mod proprietes;
mod section;
mod suivi;
mod vue;
