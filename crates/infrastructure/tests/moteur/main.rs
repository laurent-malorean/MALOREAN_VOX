//! Moteur de dictée, sans Mac : lignes de `vox-moteur` écrites d'avance, lues par le contrat et le lecteur, puis
//! passées au cas d'usage `Dictate` avec le banc d'essai du niveau 2 (`crates/application/tests/dicter`), repris
//! tel quel et non recopié ; adaptateurs `SwiftTranscriber` et `SwiftMicrophoneCatalog` avec de faux programmes.
// Code de test d'un bout à l'autre : `unwrap`, `expect` et `panic` y sont permis comme dans un test (clippy.toml).
#![cfg(test)]

mod contrat;
#[path = "../../../application/tests/dicter/fakes.rs"]
// exception: dead_code — faux du banc d'essai du cas d'usage, repris tel quel : ce test n'en emploie qu'une partie — revoir: 2027-03-01
#[expect(
    dead_code,
    reason = "banc d'essai partagé avec les tests du cas d'usage : seule une partie de ses faux sert ici"
)]
mod fakes;
#[path = "../../../application/tests/regler/fakes.rs"]
// exception: dead_code — faux des réglages du banc d'essai du cas d'usage, repris tels quels : ce test n'en emploie qu'une partie — revoir: 2027-03-01
#[expect(
    dead_code,
    reason = "banc d'essai partagé avec les tests du cas d'usage : seule une partie des faux des réglages sert ici"
)]
mod faux_reglages;
mod langues;
mod lignes;
mod lignes_bornees;
mod micros;
mod programme;
#[path = "../../../application/tests/dicter/support.rs"]
// exception: dead_code — gestes du banc d'essai du cas d'usage, repris tels quels : ce test n'en emploie qu'une partie — revoir: 2027-03-01
#[expect(
    dead_code,
    reason = "banc d'essai partagé avec les tests du cas d'usage : seule une partie de ses gestes sert ici"
)]
mod support;
mod vox_moteur;
