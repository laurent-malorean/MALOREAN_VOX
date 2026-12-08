//! Niveau 3 : adaptateur du fichier des réglages (`JsonSettingsFile`, `parse_settings`), dont « déjà autorisé », et
//! heure locale (`SystemClock::local_now`), sur disque dans `tmp/` du projet, avec `AdjustSettings` réel et de faux
//! catalogues.
//! Sans autorisation du Mac : ils tournent dans la barrière.
// Code de test d'un bout à l'autre : `unwrap`, `expect` et `panic` y sont permis comme dans un test (clippy.toml).
#![cfg(test)]

mod attente;
mod concurrence;
mod deja_autorise;
mod enregistrer;
mod fichier_temporaire;
mod horloge;
mod lecture;
mod mise_de_cote;
mod support;
