//! `SystemBeepPlayer` : l'adaptateur du port du lecteur de sons. Joue un son système de macOS par bip (« Tink » au
//! début de l'écoute, « Pop » à la fin de la dictée : choix de l'agent, remplaçables sans changer le contrat). Le son
//! est joué sans être attendu ; un son absent ou qui ne part pas rend le bip impossible, sans autre effet.

use application::ports::{BeepPlayer, BeepUnavailable};
use domain::dictation::Beep;
use objc2::rc::Retained;
use objc2_app_kit::NSSound;
use objc2_foundation::NSString;

/// Le son système joué pour `beep`.
#[must_use]
pub const fn sound_name(beep: Beep) -> &'static str {
    match beep {
        Beep::Start => "Tink",
        Beep::End => "Pop",
    }
}

fn system_sound(name: &str) -> Option<Retained<NSSound>> {
    NSSound::soundNamed(&NSString::from_str(name))
}

/// Vrai si macOS a un son système nommé `name`.
#[must_use]
pub fn system_sound_exists(name: &str) -> bool {
    system_sound(name).is_some()
}

/// Lecteur des sons système.
#[derive(Debug, Clone)]
pub struct SystemBeepPlayer {
    start: String,
    end: String,
}

impl SystemBeepPlayer {
    /// Lecteur qui joue ces sons système au début de l'écoute et à la fin de la dictée.
    #[must_use]
    pub fn with_sounds(start: &str, end: &str) -> Self {
        Self {
            start: start.to_owned(),
            end: end.to_owned(),
        }
    }
}

impl Default for SystemBeepPlayer {
    /// Le lecteur de l'application : « Tink » au début, « Pop » à la fin.
    fn default() -> Self {
        Self::with_sounds(sound_name(Beep::Start), sound_name(Beep::End))
    }
}

impl BeepPlayer for SystemBeepPlayer {
    fn play(&self, beep: Beep) -> Result<(), BeepUnavailable> {
        let name = match beep {
            Beep::Start => &self.start,
            Beep::End => &self.end,
        };
        let sound = system_sound(name).ok_or(BeepUnavailable)?;
        if sound.play() {
            Ok(())
        } else {
            Err(BeepUnavailable)
        }
    }
}
