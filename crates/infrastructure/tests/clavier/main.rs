//! Adaptateur de l'écoute du clavier, sans Mac : lignes de `vox-clavier` écrites d'avance, traduction des messages.
// Code de test d'un bout à l'autre : `unwrap`, `expect` et `panic` y sont permis comme dans un test (clippy.toml).
#![cfg(test)]

mod horloge;
mod lignes;
mod programme;
mod traduction;
