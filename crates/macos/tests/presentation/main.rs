//! Niveau 1 de l'interface : mise en page du panneau d'écoute, textes des six langues, correspondance entre les vues
//! du domaine et ce qui est montré. Fonctions pures, sans fenêtre (doc/changes/dictee/technical-plan.md, étape 8).
// Code de test d'un bout à l'autre : `unwrap`, `expect` et `panic` y sont permis comme dans un test (clippy.toml).
#![cfg(test)]

mod accueil;
mod accueil_vue;
mod autorisations;
mod autorisations_vue;
mod fenetre;
mod identifiants;
mod menu;
mod mise_en_page;
mod reglages;
mod reglages_systeme;
mod textes;
mod vues;
