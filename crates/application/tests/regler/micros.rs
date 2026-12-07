//! Micro dans les Réglages : la liste proposée et le micro choisi (exigence `reglages.choisir-le-micro`). Ce que
//! reçoit le moteur de dictée est prouvé avec le cas d'usage de la dictée.

use crate::fakes::{Mac, microphone};
use application::adjust_settings::SaveOutcome;
use domain::settings::{MicrophoneChoice, MicrophoneLabel, MicrophoneOptions};

fn labels(options: &MicrophoneOptions) -> Vec<MicrophoneLabel> {
    options
        .entries
        .iter()
        .map(|entry| entry.label.clone())
        .collect()
}

fn named(name: &str) -> MicrophoneLabel {
    MicrophoneLabel::Named(name.to_owned())
}

// @spec reglages.choisir-le-micro.liste
#[test]
fn the_list_offers_the_mac_microphone_chosen_by_default_then_the_connected_ones() {
    let mac = Mac::without_file();
    mac.microphones.connect(&[
        microphone("micro-usb-1", "Micro USB"),
        microphone("casque-bt-1", "Casque Bluetooth"),
    ]);

    let (_, view) = mac.open_settings();

    assert_eq!(
        labels(&view.microphones),
        vec![
            MicrophoneLabel::MacDefault,
            named("Micro USB"),
            named("Casque Bluetooth")
        ]
    );
    assert_eq!(view.microphones.selected, 0);
}

// @spec reglages.choisir-le-micro.choisi-debranche
#[test]
fn a_chosen_microphone_unplugged_is_shown_as_unplugged() {
    let mac = Mac::without_file();
    let usb = microphone("micro-usb-1", "Micro USB");
    mac.microphones.connect(std::slice::from_ref(&usb));
    let (settings, _) = mac.open_settings();
    assert_eq!(
        settings.choose_microphone(MicrophoneChoice::Chosen(usb)),
        SaveOutcome::Saved
    );
    mac.microphones.connect(&[]);

    settings.opened();

    let view = mac.display.last_settings();
    assert_eq!(
        labels(&view.microphones),
        vec![
            MicrophoneLabel::MacDefault,
            MicrophoneLabel::Disconnected("Micro USB".to_owned())
        ]
    );
    assert_eq!(view.microphones.selected, 1);
}

// @spec reglages.choisir-le-micro.aucun-micro-branche
#[test]
fn without_any_microphone_the_list_offers_the_mac_microphone_alone_chosen() {
    let (settings, _) = Mac::without_file().open_settings();

    let options = settings.microphone_options();

    assert_eq!(labels(&options), vec![MicrophoneLabel::MacDefault]);
    assert_eq!(options.selected, 0);
}

// @spec reglages.choisir-le-micro.noms-identiques
#[test]
fn two_microphones_of_the_same_name_get_distinct_labels_and_the_second_can_be_chosen() {
    let mac = Mac::without_file();
    mac.microphones.connect(&[
        microphone("micro-usb-1", "Micro USB"),
        microphone("micro-usb-2", "Micro USB"),
    ]);
    let (settings, _) = mac.open_settings();

    let options = settings.microphone_options();
    assert_eq!(
        labels(&options),
        vec![
            MicrophoneLabel::MacDefault,
            named("Micro USB"),
            MicrophoneLabel::Numbered("Micro USB".to_owned(), 2)
        ]
    );
    let second = options.entries[2].choice.clone();
    assert_eq!(settings.choose_microphone(second), SaveOutcome::Saved);

    assert_eq!(
        settings.current().microphone,
        MicrophoneChoice::Chosen(microphone("micro-usb-2", "Micro USB"))
    );
    assert_eq!(settings.microphone_options().selected, 2);
}

// @spec reglages.choisir-le-micro.nom-unicode
#[test]
fn a_name_with_accents_and_emoji_is_offered_exactly() {
    let mac = Mac::without_file();
    mac.microphones
        .connect(&[microphone("micro-lea", "Micro de Léa 🎙")]);
    let (settings, _) = mac.open_settings();

    assert_eq!(
        labels(&settings.microphone_options()),
        vec![MicrophoneLabel::MacDefault, named("Micro de Léa 🎙")]
    );
}

// @spec reglages.choisir-le-micro.rebranche
#[test]
fn a_chosen_microphone_plugged_again_is_shown_without_the_unplugged_mention() {
    let mac = Mac::without_file();
    let usb = microphone("micro-usb-1", "Micro USB");
    mac.microphones.connect(std::slice::from_ref(&usb));
    let (settings, _) = mac.open_settings();
    settings.choose_microphone(MicrophoneChoice::Chosen(usb.clone()));
    mac.microphones.connect(&[]);
    settings.opened();
    mac.microphones.connect(std::slice::from_ref(&usb));

    settings.opened();

    let view = mac.display.last_settings();
    assert_eq!(
        labels(&view.microphones),
        vec![MicrophoneLabel::MacDefault, named("Micro USB")]
    );
    assert_eq!(view.microphones.selected, 1);
}

// @spec reglages.choisir-le-micro.liste-relue-a-l-ouverture
#[test]
fn the_list_is_read_again_each_time_it_opens() {
    let mac = Mac::without_file();
    let (settings, _) = mac.open_settings();
    mac.microphones
        .connect(&[microphone("casque-bt-1", "Casque Bluetooth")]);

    let options = settings.microphone_options();

    assert_eq!(
        labels(&options),
        vec![MicrophoneLabel::MacDefault, named("Casque Bluetooth")]
    );
    assert_eq!(
        settings.settings_view().microphones,
        options,
        "le contenu des Réglages garde la dernière liste lue"
    );
}

// @spec reglages.choisir-le-micro.retour-au-micro-de-macos
#[test]
fn going_back_to_the_mac_microphone_is_kept_after_a_relaunch() {
    let mac = Mac::without_file();
    let usb = microphone("micro-usb-1", "Micro USB");
    mac.microphones.connect(std::slice::from_ref(&usb));
    let (settings, _) = mac.open_settings();
    settings.choose_microphone(MicrophoneChoice::Chosen(usb));
    assert_eq!(
        settings.choose_microphone(MicrophoneChoice::MacDefault),
        SaveOutcome::Saved
    );

    let (_, view) = mac.open_settings();

    assert_eq!(view.microphones.selected, 0);
    assert_eq!(
        labels(&view.microphones),
        vec![MicrophoneLabel::MacDefault, named("Micro USB")],
        "« Micro USB » toujours branché"
    );
}
