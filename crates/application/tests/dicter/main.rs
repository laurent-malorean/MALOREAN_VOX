//! Niveau 2 : cas d'usage `Dictate` (doc/specs/dictee.md), avec un faux moteur de dictée, un faux écrivain, un faux
//! état de la saisie sécurisée, un faux lecteur de sons, un faux affichage, de faux états des autorisations, les
//! réglages chargés d'un faux Mac (faux fichier, faux catalogues des langues et des micros), et une fausse horloge.
// Code de test d'un bout à l'autre : `unwrap`, `expect` et `panic` y sont permis comme dans un test (clippy.toml).
#![cfg(test)]

mod affichage;
mod arreter;
mod bips;
mod boucle;
mod demarrer;
mod ecrire;
mod expiree;
mod fakes;
#[path = "../regler/fakes.rs"]
// exception: dead_code — faux des tests des réglages, repris tels quels : ce test n'en emploie qu'une partie — revoir: 2027-03-01
#[expect(
    dead_code,
    reason = "faux partagés avec les tests des réglages : seule une partie sert aux réglages en vigueur pendant la dictée"
)]
mod faux_reglages;
mod fin_de_l_ecoute;
mod interrompue;
mod menu;
mod moteur;
mod raccourci;
mod refuser;
mod reglages;
mod saisie_securisee;
#[path = "../surveiller/script.rs"]
// exception: dead_code — clavier écrit d'avance des tests du raccourci, repris tel quel : ce test n'en emploie qu'une partie — revoir: 2027-03-01
#[expect(
    dead_code,
    reason = "clavier écrit d'avance partagé avec les tests du raccourci : seule une partie sert ici"
)]
mod script;
mod support;
