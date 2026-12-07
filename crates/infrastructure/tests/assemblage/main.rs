//! Assemblage de l'application, sans Mac : programmes rangés dans le paquet `.app` à côté de l'exécutable, et
//! réglages par défaut tant que la fonction Réglages n'existe pas.
// Code de test d'un bout à l'autre : `unwrap`, `expect` et `panic` y sont permis comme dans un test (clippy.toml).
#![cfg(test)]

mod programmes;
mod reglages;
