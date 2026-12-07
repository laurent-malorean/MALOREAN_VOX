//! Niveau 1 : reconnaissance du raccourci de dictée par le domaine (doc/specs/raccourci.md).
// Code de test d'un bout à l'autre : `unwrap`, `expect` et `panic` y sont permis comme dans un test (clippy.toml).
#![cfg(test)]

mod common;
mod ignorer_la_repetition;
mod reconnaitre_exactement;
mod tapoter;
