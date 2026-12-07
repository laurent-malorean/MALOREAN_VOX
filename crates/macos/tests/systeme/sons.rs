//! `SystemBeepPlayer` : un son système par bip, et un bip impossible quand le son manque.

use application::ports::{BeepPlayer, BeepUnavailable};
use domain::dictation::Beep;
use macos::beep_player::{SystemBeepPlayer, sound_name, system_sound_exists};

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
