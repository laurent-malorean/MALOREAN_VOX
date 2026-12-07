//! Liste des micros proposée dans les Réglages (ontologie, « Micro ») : les critères sont prouvés au niveau 2 par le
//! cas d'usage ; ici, la numérotation des noms identiques, la mention « débranché » et le micro choisi.

use crate::common::microphone;
use domain::settings::{
    Microphone, MicrophoneChoice, MicrophoneEntry, MicrophoneLabel, MicrophoneOptions,
    microphone_options,
};

fn mac_default() -> MicrophoneEntry {
    MicrophoneEntry {
        choice: MicrophoneChoice::MacDefault,
        label: MicrophoneLabel::MacDefault,
    }
}

fn named(microphone: &Microphone) -> MicrophoneEntry {
    MicrophoneEntry {
        choice: MicrophoneChoice::Chosen(microphone.clone()),
        label: MicrophoneLabel::Named(microphone.name.clone()),
    }
}

#[test]
fn without_any_microphone_only_the_mac_microphone_is_offered_and_chosen() {
    assert_eq!(
        microphone_options(&MicrophoneChoice::MacDefault, &[]),
        MicrophoneOptions {
            entries: vec![mac_default()],
            selected: 0,
        }
    );
}

#[test]
fn the_mac_microphone_comes_first_then_the_plugged_ones_in_the_order_of_macos() {
    let usb = microphone("micro-usb-1", "Micro USB");
    let headset = microphone("casque-bt-1", "Casque Bluetooth");

    assert_eq!(
        microphone_options(
            &MicrophoneChoice::MacDefault,
            &[usb.clone(), headset.clone()]
        ),
        MicrophoneOptions {
            entries: vec![mac_default(), named(&usb), named(&headset)],
            selected: 0,
        }
    );
}

#[test]
fn the_chosen_plugged_microphone_is_selected_by_its_identifier() {
    let usb = microphone("micro-usb-1", "Micro USB");
    let headset = microphone("casque-bt-1", "Casque Bluetooth");
    let renamed = microphone("casque-bt-1", "Ancien nom");

    let options = microphone_options(&MicrophoneChoice::Chosen(renamed), &[usb, headset]);

    assert_eq!(options.selected, 2);
    assert_eq!(options.entries.len(), 3);
}

#[test]
fn microphones_of_the_same_name_are_numbered_from_the_second_one() {
    let first = microphone("micro-usb-1", "Micro USB");
    let second = microphone("micro-usb-2", "Micro USB");
    let third = microphone("micro-usb-3", "Micro USB");

    let options = microphone_options(
        &MicrophoneChoice::Chosen(second.clone()),
        &[first.clone(), second.clone(), third.clone()],
    );

    assert_eq!(
        options.entries,
        vec![
            mac_default(),
            named(&first),
            MicrophoneEntry {
                choice: MicrophoneChoice::Chosen(second),
                label: MicrophoneLabel::Numbered("Micro USB".to_owned(), 2),
            },
            MicrophoneEntry {
                choice: MicrophoneChoice::Chosen(third),
                label: MicrophoneLabel::Numbered("Micro USB".to_owned(), 3),
            },
        ]
    );
    assert_eq!(options.selected, 2);
}

#[test]
fn a_chosen_unplugged_microphone_is_offered_last_as_disconnected_and_selected() {
    let usb = microphone("micro-usb-1", "Micro USB");
    let headset = microphone("casque-bt-1", "Casque Bluetooth");

    assert_eq!(
        microphone_options(
            &MicrophoneChoice::Chosen(usb.clone()),
            std::slice::from_ref(&headset)
        ),
        MicrophoneOptions {
            entries: vec![
                mac_default(),
                named(&headset),
                MicrophoneEntry {
                    choice: MicrophoneChoice::Chosen(usb),
                    label: MicrophoneLabel::Disconnected("Micro USB".to_owned()),
                },
            ],
            selected: 2,
        }
    );
}

#[test]
fn a_name_is_kept_exactly_as_macos_gives_it() {
    let lea = microphone("micro-lea", "Micro de Léa 🎙");

    let options = microphone_options(&MicrophoneChoice::MacDefault, std::slice::from_ref(&lea));

    assert_eq!(options.entries[1], named(&lea));
}
