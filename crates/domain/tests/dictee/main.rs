//! Niveau 1 : texte reconnu, parole, niveau du micro et machine d'états de la dictée (doc/specs/dictee.md).
// Code de test d'un bout à l'autre : `unwrap`, `expect` et `panic` y sont permis comme dans un test (clippy.toml).
#![cfg(test)]

mod accueil;
mod arret_du_moteur;
mod autorisations_et_micro;
mod demarrer_et_arreter;
mod langue;
mod niveau_du_micro;
mod proprietes;
mod quitter;
mod silence;
mod support;
mod temps;
mod texte_reconnu;
