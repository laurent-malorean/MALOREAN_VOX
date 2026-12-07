//! Niveau 2 : cas d'usage `Dictate` (doc/specs/dictee.md), avec un faux moteur de dictée, un faux écrivain, un faux
//! état de la saisie sécurisée, un faux lecteur de sons, un faux affichage, de faux états des autorisations, des
//! réglages, du catalogue des micros, et une fausse horloge.
// Code de test d'un bout à l'autre : `unwrap`, `expect` et `panic` y sont permis comme dans un test (clippy.toml).
#![cfg(test)]

mod affichage;
mod arreter;
mod bips;
mod boucle;
mod demarrer;
mod ecrire;
mod fakes;
mod menu;
mod moteur;
mod refuser;
mod saisie_securisee;
mod support;
