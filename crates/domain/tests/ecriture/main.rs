//! Niveau 1 : texte à écrire, saisie sécurisée et résultat d'une écriture (doc/specs/dictee.md, exigences
//! `dictee.ecrire`, `dictee.rien-si-vide`, `dictee.refuser-en-saisie-securisee`).
// Code de test d'un bout à l'autre : `unwrap`, `expect` et `panic` y sont permis comme dans un test (clippy.toml).
#![cfg(test)]

mod arret;
mod proprietes;
mod resultat;
mod saisie_securisee;
mod texte_a_ecrire;
