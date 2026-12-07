//! `SystemBeepPlayer` : un son système par bip, et un bip impossible quand le son manque ou ne part pas. Les sons
//! joués ici sont muets : rien ne s'entend.

use application::ports::{BeepPlayer, BeepUnavailable};
use domain::dictation::Beep;
use macos::beep_player::{SystemBeepPlayer, sound_name, system_sound_exists};
use objc2::AnyThread;
use objc2::rc::Retained;
use objc2_app_kit::NSSound;
use objc2_foundation::{NSData, NSString};

#[test]
fn the_start_beep_is_tink_and_the_end_beep_is_pop() {
    assert_eq!(sound_name(Beep::Start), "Tink");
    assert_eq!(sound_name(Beep::End), "Pop");
}

#[test]
fn both_beep_sounds_exist_on_the_mac() {
    for beep in [Beep::Start, Beep::End] {
        assert!(system_sound_exists(sound_name(beep)), "{beep:?}");
    }
}

#[test]
fn an_unknown_sound_is_not_a_system_sound() {
    assert!(!system_sound_exists("Son-qui-n-existe-pas"));
}

#[test]
fn a_missing_sound_makes_the_beep_unavailable() {
    let player = SystemBeepPlayer::with_sounds("Son-qui-n-existe-pas", "Autre-son-absent");

    assert_eq!(player.play(Beep::Start), Err(BeepUnavailable));
    assert_eq!(player.play(Beep::End), Err(BeepUnavailable));
}

#[test]
#[ignore = "mac: joue les deux sons sur le haut-parleur du Mac de développement"]
fn both_beeps_are_played() {
    let player = SystemBeepPlayer::default();

    assert_eq!(player.play(Beep::Start), Ok(()));
    assert_eq!(player.play(Beep::End), Ok(()));
}

/// Une seconde de silence en WAV (PCM 16 bits, mono, 8 000 Hz) : un son qui se joue sans rien faire entendre.
fn silent_wav() -> Vec<u8> {
    let samples: u32 = 8_000;
    let data_len = samples * 2;
    let mut wav = Vec::new();
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data_len).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16_u32.to_le_bytes());
    wav.extend_from_slice(&1_u16.to_le_bytes());
    wav.extend_from_slice(&1_u16.to_le_bytes());
    wav.extend_from_slice(&8_000_u32.to_le_bytes());
    wav.extend_from_slice(&16_000_u32.to_le_bytes());
    wav.extend_from_slice(&2_u16.to_le_bytes());
    wav.extend_from_slice(&16_u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_len.to_le_bytes());
    wav.resize(wav.len() + data_len as usize, 0);
    wav
}

/// Enregistre auprès d'AppKit un son muet nommé `name`, que `NSSound::soundNamed` rend ensuite.
fn register_silent_sound(name: &str) -> Retained<NSSound> {
    let data = NSData::with_bytes(&silent_wav());
    let sound =
        NSSound::initWithData(NSSound::alloc(), &data).expect("un son muet lisible par AppKit");
    assert!(
        sound.setName(Some(&NSString::from_str(name))),
        "nom du son muet libre"
    );
    sound
}

#[test]
fn a_sound_that_plays_makes_the_beep_played() {
    let sound = register_silent_sound("Vox-Muet-Qui-Part");
    let player = SystemBeepPlayer::with_sounds("Vox-Muet-Qui-Part", "Son-qui-n-existe-pas");

    assert_eq!(player.play(Beep::Start), Ok(()));
    assert!(sound.isPlaying(), "le bip a bien lancé le son");
    sound.stop();
}

#[test]
fn a_sound_that_does_not_start_makes_the_beep_unavailable() {
    let sound = register_silent_sound("Vox-Muet-Deja-Joue");
    assert!(sound.play(), "le son muet part une première fois");
    let player = SystemBeepPlayer::with_sounds("Son-qui-n-existe-pas", "Vox-Muet-Deja-Joue");

    assert_eq!(player.play(Beep::End), Err(BeepUnavailable));
    sound.stop();
}
