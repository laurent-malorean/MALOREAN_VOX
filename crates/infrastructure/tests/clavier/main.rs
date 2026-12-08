//! Adaptateur de l'écoute du clavier, sans Mac : lignes de `vox-clavier` écrites d'avance, traduction des messages.
// Code de test d'un bout à l'autre : `unwrap`, `expect` et `panic` y sont permis comme dans un test (clippy.toml).
#![cfg(test)]

mod arret;
mod contrat_frappe;
mod coutures;
mod ecrivain;
mod heure;
mod horloge;
mod lien;
mod lignes;
mod marque;
mod presse_papiers;
mod programme;
mod raccourcis_de_macos;
mod saisie_securisee;
mod support;
mod traduction;
