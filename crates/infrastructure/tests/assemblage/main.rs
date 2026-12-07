//! Assemblage de l'application, sans Mac : programmes rangés dans le paquet `.app` à côté de l'exécutable.
// Code de test d'un bout à l'autre : `unwrap`, `expect` et `panic` y sont permis comme dans un test (clippy.toml).
#![cfg(test)]

mod programmes;
