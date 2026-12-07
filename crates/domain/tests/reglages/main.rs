//! Niveau 1 : réglages de l'utilisateur décidés par le domaine (doc/specs/accueil-et-reglages.md) : lecture du
//! fichier des réglages champ par champ, mise de côté d'un fichier illisible, langue de dictée par défaut, liste des
//! micros, lancement à l'ouverture de session.
// Code de test d'un bout à l'autre : `unwrap`, `expect` et `panic` y sont permis comme dans un test (clippy.toml).
#![cfg(test)]

mod common;
mod lancement;
mod langue;
mod lecture;
mod micros;
mod mise_de_cote;
mod proprietes;
