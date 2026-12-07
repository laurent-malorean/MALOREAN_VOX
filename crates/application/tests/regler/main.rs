//! Niveau 2 : cas d'usage `AdjustSettings` (doc/specs/reglages.md, doc/specs/raccourci.md), avec un faux fichier des
//! réglages (écriture refusable), de faux catalogues des langues de dictée, des micros et des raccourcis de macOS, un
//! faux affichage des Réglages et une fausse horloge.
// Code de test d'un bout à l'autre : `unwrap`, `expect` et `panic` y sont permis comme dans un test (clippy.toml).
#![cfg(test)]

mod chargement;
mod deja_autorise;
mod enregistrer;
mod fakes;
mod langue;
mod micros;
mod ouvrir;
mod prochaine_dictee;
mod raccourci;
