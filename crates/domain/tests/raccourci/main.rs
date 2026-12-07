//! Niveau 1 : reconnaissance du raccourci de dictée par le domaine (doc/specs/raccourci.md), choix d'un raccourci
//! dans le contrôle « Raccourci » et ses refus, son écriture dans le fichier des réglages.
// Code de test d'un bout à l'autre : `unwrap`, `expect` et `panic` y sont permis comme dans un test (clippy.toml).
#![cfg(test)]

mod choisir;
mod common;
mod enregistrer;
mod ignorer_la_repetition;
mod proprietes_du_choix;
mod reconnaitre_exactement;
mod refuser;
mod retablir;
mod tapoter;
