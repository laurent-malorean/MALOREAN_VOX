//! Ce que reçoit la prochaine dictée (`AdjustSettings::next_dictation`) : la langue de dictée en vigueur, le catalogue
//! des langues lu au lancement sur un fil à part, et le micro à ouvrir.

use crate::fakes::{Mac, language, microphone};
use domain::settings::{Microphone, MicrophoneChoice, MicrophoneId};
use std::thread;

fn usb() -> MicrophoneChoice {
    MicrophoneChoice::Chosen(Microphone {
        id: MicrophoneId("micro-usb-1".to_owned()),
        name: "Micro USB".to_owned(),
    })
}

/// Le chargement n'attend pas le catalogue des langues ; une dictée qui démarre avant sa réponse l'attend, sans le
/// relire, et reçoit la langue par défaut du Mac.
#[test]
fn a_dictation_starting_before_the_languages_are_read_waits_for_the_launch_reading() {
    let mac = Mac::without_file();
    let release = mac.languages.held();
    let (settings, _) = mac.launch();

    let dictation = thread::spawn(move || settings.next_dictation());
    release.send(()).expect("le catalogue retenu attend");
    let next = dictation.join().expect("la dictée reçoit ses réglages");

    assert_eq!(next.language, language("fr-FR"));
    assert_eq!(next.microphone, None);
    assert_eq!(mac.languages.reads(), 1, "une seule lecture du catalogue");
}

#[test]
fn the_languages_read_at_the_launch_serve_every_dictation_until_the_settings_open() {
    let mac = Mac::without_file();
    let (settings, _) = mac.launch();
    assert_eq!(settings.next_dictation().language, language("fr-FR"));

    mac.languages.set(&["en-US"]);
    assert_eq!(settings.next_dictation().language, language("fr-FR"));
    assert_eq!(mac.languages.reads(), 1);

    settings.opened();
    assert_eq!(settings.next_dictation().language, language("en-US"));
    assert_eq!(mac.languages.reads(), 2);
}

#[test]
fn the_microphones_are_read_only_when_one_is_chosen() {
    let mac = Mac::without_file();
    mac.microphones
        .connect(&[microphone("micro-usb-1", "Micro USB")]);
    let (settings, _) = mac.launch();

    assert_eq!(settings.next_dictation().microphone, None);
    assert_eq!(mac.microphones.asked(), 0);

    settings.choose_microphone(usb());
    assert_eq!(
        settings.next_dictation().microphone,
        Some(MicrophoneId("micro-usb-1".to_owned()))
    );
    assert_eq!(mac.microphones.asked(), 1);
}
