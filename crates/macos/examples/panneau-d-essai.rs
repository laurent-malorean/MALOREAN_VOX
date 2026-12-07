//! Panneau d'essai : montre le panneau d'écoute avec un texte du catalogue, éventuellement allongé, jusqu'à ce que le
//! processus soit arrêté. Lu par l'accessibilité depuis le pilote des tests (`vox-pilote`).
//!
//! `panneau-d-essai <langue> <texte> [<allongement en %>]`, par exemple `panneau-d-essai fr
//! message-preparation-impossible 30` : langue parmi `de en es fr it pt-BR`, texte par son identifiant au catalogue.

use domain::interface_language::InterfaceLanguage;
use macos::application::accessory_application;
use macos::listening_panel::ListeningPanel;
use macos::texts::{TextKey, Texts, lengthened};
use objc2::MainThreadMarker;

/// Arguments illisibles, ou programme lancé hors du fil principal : le message est écrit en sortie d'erreur.
struct Usage(&'static str);

impl std::fmt::Debug for Usage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}

fn main() -> Result<(), Usage> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let language = args
        .first()
        .and_then(|tag| InterfaceLanguage::from_tag(tag))
        .ok_or(Usage("langue attendue : de, en, es, fr, it ou pt-BR"))?;
    let key = args
        .get(1)
        .and_then(|id| TextKey::from_id(id))
        .ok_or(Usage("texte attendu : un identifiant du catalogue"))?;
    let percent: usize = match args.get(2) {
        None => 0,
        Some(value) => value
            .parse()
            .map_err(|_| Usage("allongement : nombre entier de %"))?,
    };
    let mtm = MainThreadMarker::new().ok_or(Usage("à lancer sur le fil principal"))?;
    let texts = Texts::new(language).map_err(|_| Usage("catalogue illisible"))?;
    let original = texts.get(key).to_owned();
    let chars = original.chars().count();
    let text = lengthened(&original, (chars * (100 + percent)).div_ceil(100));
    let application = accessory_application(mtm);
    let panel = ListeningPanel::new(mtm, texts);
    panel.show_message(&text);
    application.run();
    Ok(())
}
