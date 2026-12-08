//! Niveau 2 : cas d'usage `Welcome` (doc/specs/accueil.md, doc/specs/reglages.md), avec un faux état des autorisations
//! (qui change et compte ses lectures), un faux service des autorisations, un faux ouvreur des Réglages système, un
//! faux affichage de l'accueil et une fausse horloge ; les réglages réels chargés d'un faux Mac ; la dictée réelle et
//! ses faux ; la surveillance du raccourci réelle sur une fausse écoute du clavier quand un critère tapote le
//! raccourci de dictée ou choisit un raccourci dans les Réglages.
// Code de test d'un bout à l'autre : `unwrap`, `expect` et `panic` y sont permis comme dans un test (clippy.toml).
#![cfg(test)]

mod boucle;
mod clavier;
mod conclure;
mod fakes;
#[path = "../dicter/fakes.rs"]
// exception: dead_code — faux des tests de la dictée, repris tels quels : l'accueil n'en emploie qu'une partie — revoir: 2027-03-01
#[expect(
    dead_code,
    reason = "faux partagés avec les tests de la dictée : seule une partie sert aux demandes de dictée refusées"
)]
mod faux_dictee;
#[path = "../regler/fakes.rs"]
// exception: dead_code — faux des tests des réglages, repris tels quels : l'accueil n'en emploie qu'une partie — revoir: 2027-03-01
#[expect(
    dead_code,
    reason = "faux partagés avec les tests des réglages : seule une partie sert au raccourci et à « déjà autorisé »"
)]
mod faux_reglages;
mod guider;
mod lancement;
mod menu;
mod nouvelle_version;
#[path = "../surveiller/script.rs"]
// exception: dead_code — clavier écrit d'avance des tests du raccourci, repris tel quel : l'accueil n'en emploie qu'une partie — revoir: 2027-03-01
#[expect(
    dead_code,
    reason = "clavier écrit d'avance partagé avec les tests du raccourci : seule une partie sert ici"
)]
mod script;
mod section;
mod suivre;
mod support;
