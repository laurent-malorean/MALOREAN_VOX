//! Les réglages en vigueur pendant la dictée : bips lus au moment où chacun est dû, langue et micro lus au démarrage
//! de chaque dictée, « Ouvrir l'accueil » depuis les Réglages (doc/specs/reglages.md).

use crate::faux_reglages::{FakeSettingsStore, Mac, Shown, beeps_field, language, microphone};
use crate::support::{BONJOUR, BONJOUR_WRITTEN, Rig};
use application::dictation_requests::DictationRequests;
use application::ports::SettingsControl;
use domain::dictation::{Beep, EngineEvent, Notice, PanelView};
use domain::settings::{
    Beeps, Microphone, MicrophoneChoice, MicrophoneId, MicrophoneLabel, MicrophoneOptions,
    SettingsRead, StoredFields, StoredValue,
};

fn usb_id() -> MicrophoneId {
    MicrophoneId("micro-usb-1".to_owned())
}

fn usb_chosen() -> MicrophoneChoice {
    MicrophoneChoice::Chosen(Microphone {
        id: usb_id(),
        name: "Micro USB".to_owned(),
    })
}

fn usb_microphone() -> Microphone {
    microphone("micro-usb-1", "Micro USB")
}

/// Le micro choisi montré par les Réglages.
fn selected_label(options: &MicrophoneOptions) -> MicrophoneLabel {
    options.entries[options.selected].label.clone()
}

/// Les échecs d'enregistrement montrés, contrôle par contrôle.
fn save_failures(mac: &Mac) -> Vec<SettingsControl> {
    mac.display
        .shown()
        .into_iter()
        .filter_map(|shown| match shown {
            Shown::SaveFailed(control) => Some(control),
            _ => None,
        })
        .collect()
}

/// Le micro transmis au moteur de dictée par le lancement `index`.
fn microphone_of(rig: &Rig, index: usize) -> Option<MicrophoneId> {
    rig.engine.requests()[index].microphone.clone()
}

// @spec reglages.appliquer.tout-de-suite
#[test]
fn beeps_turned_on_in_the_settings_beep_at_the_next_listening_without_a_relaunch() {
    let mut rig = Rig::new();

    rig.settings.set_beeps(Beeps::On);
    rig.listening();

    assert_eq!(rig.beeps.played(), vec![Beep::Start]);
}

// @spec reglages.appliquer.bips-pendant-la-dictee
#[test]
fn beeps_turned_on_during_a_dictation_play_the_end_beep() {
    let mut rig = Rig::new();
    rig.listening();
    assert_eq!(rig.beeps.attempts(), 0, "démarrée sans bip");

    rig.settings.set_beeps(Beeps::On);
    rig.tap();

    assert_eq!(rig.beeps.played(), vec![Beep::End]);
}

// @spec reglages.appliquer.fichier-verrouille
#[test]
fn beeps_turned_on_in_a_locked_file_beep_at_once_but_are_off_after_a_relaunch() {
    let mac = Mac::new(FakeSettingsStore::readable(beeps_field(false)).read_only());
    let mut rig = Rig::on(mac.clone());

    rig.settings.set_beeps(Beeps::On);
    rig.listening();

    assert_eq!(rig.beeps.played(), vec![Beep::Start]);
    assert_eq!(save_failures(&mac), vec![SettingsControl::Beeps]);
    assert_eq!(
        mac.store.content(),
        SettingsRead::Readable(beeps_field(false)),
        "le fichier garde son contenu d'origine"
    );
    assert!(mac.store.set_asides().is_empty(), "rien n'est mis de côté");
    let (relaunched, _) = mac.launch();
    assert_eq!(relaunched.beeps(), Beeps::Off);
}

// @spec reglages.choisir-la-langue-de-dictee.transmise-au-moteur
#[test]
fn the_dictation_language_chosen_in_the_settings_is_given_to_the_engine() {
    let mut rig = Rig::new();
    rig.tap();
    rig.tap();
    assert_eq!(
        rig.engine.requests()[0].language,
        Some(language("fr-FR")),
        "sans choix : la langue du Mac"
    );

    rig.settings.choose_language(language("en-US"));
    rig.tap();

    assert_eq!(rig.engine.requests()[1].language, Some(language("en-US")));
}

// @spec reglages.choisir-la-langue-de-dictee.choix-plus-transcrit
#[test]
fn a_saved_language_macos_no_longer_transcribes_gives_the_mac_language_and_keeps_the_file() {
    let fields = StoredFields {
        dictation_language: Some(StoredValue::Text("it-IT".to_owned())),
        ..StoredFields::default()
    };
    let mac = Mac::new(FakeSettingsStore::readable(fields.clone()));
    let mut rig = Rig::on(mac.clone());

    rig.settings.opened();
    rig.tap();

    let view = mac.display.last_settings();
    assert_eq!(view.language, language("fr-FR"));
    let shown = view
        .languages
        .iter()
        .find(|known| known.language == view.language)
        .map(|known| known.name.as_str());
    assert_eq!(shown, Some("Français (France)"));
    assert_eq!(rig.engine.requests()[0].language, Some(language("fr-FR")));
    assert!(mac.store.set_asides().is_empty(), "rien n'est mis de côté");
    assert_eq!(mac.store.content(), SettingsRead::Readable(fields));
}

// @spec reglages.choisir-le-micro.choisi-debranche
#[test]
fn a_chosen_microphone_unplugged_is_shown_unplugged_and_no_microphone_goes_to_the_engine() {
    let mut rig = Rig::new();
    rig.mac.microphones.connect(&[usb_microphone()]);
    rig.settings.choose_microphone(usb_chosen());
    rig.mac.microphones.connect(&[]);

    rig.settings.opened();
    rig.tap();

    assert_eq!(
        selected_label(&rig.mac.display.last_settings().microphones),
        MicrophoneLabel::Disconnected("Micro USB".to_owned())
    );
    assert_eq!(microphone_of(&rig, 0), None);
}

// @spec reglages.choisir-le-micro.choisi-branche
#[test]
fn a_chosen_microphone_plugged_is_given_to_the_engine() {
    let mut rig = Rig::new();
    rig.mac.microphones.connect(&[usb_microphone()]);
    rig.settings.choose_microphone(usb_chosen());

    rig.tap();

    assert_eq!(microphone_of(&rig, 0), Some(usb_id()));
}

// @spec reglages.choisir-le-micro.noms-identiques
#[test]
fn the_second_of_two_microphones_of_the_same_name_is_given_to_the_engine() {
    let mut rig = Rig::new();
    rig.mac.microphones.connect(&[
        microphone("micro-usb-1", "Micro USB"),
        microphone("micro-usb-2", "Micro USB"),
    ]);

    let options = rig.settings.microphone_options();
    let labels: Vec<MicrophoneLabel> = options
        .entries
        .iter()
        .map(|entry| entry.label.clone())
        .collect();
    assert_eq!(
        labels,
        vec![
            MicrophoneLabel::MacDefault,
            MicrophoneLabel::Named("Micro USB".to_owned()),
            MicrophoneLabel::Numbered("Micro USB".to_owned(), 2),
        ]
    );
    rig.settings
        .choose_microphone(options.entries[2].choice.clone());
    rig.tap();

    assert_eq!(
        microphone_of(&rig, 0),
        Some(MicrophoneId("micro-usb-2".to_owned()))
    );
}

// @spec reglages.choisir-le-micro.rebranche
#[test]
fn a_chosen_microphone_plugged_again_is_shown_and_given_to_the_engine() {
    let mut rig = Rig::new();
    rig.settings.choose_microphone(usb_chosen());
    rig.settings.opened();
    assert_eq!(
        selected_label(&rig.mac.display.last_settings().microphones),
        MicrophoneLabel::Disconnected("Micro USB".to_owned()),
        "débranché d'abord"
    );
    rig.mac.microphones.connect(&[usb_microphone()]);

    rig.settings.opened();
    rig.tap();

    assert_eq!(
        selected_label(&rig.mac.display.last_settings().microphones),
        MicrophoneLabel::Named("Micro USB".to_owned())
    );
    assert_eq!(microphone_of(&rig, 0), Some(usb_id()));
}

// @spec reglages.choisir-le-micro.debranche-pendant-la-dictee
#[test]
fn a_microphone_unplugged_during_a_dictation_writes_the_text_and_the_next_dictation_opens_none() {
    let mut rig = Rig::new();
    rig.mac.microphones.connect(&[usb_microphone()]);
    rig.settings.choose_microphone(usb_chosen());
    rig.listening_with(BONJOUR);
    assert_eq!(microphone_of(&rig, 0), Some(usb_id()));

    rig.mac.microphones.connect(&[]);
    rig.sends(EngineEvent::Failed);

    assert_eq!(rig.writer.texts(), vec![BONJOUR_WRITTEN]);
    assert_eq!(
        rig.display.panel(),
        PanelView::Notice(Notice::DictationStopped)
    );
    rig.tap();
    assert_eq!(rig.engine.launches(), 2);
    assert_eq!(microphone_of(&rig, 1), None);
    rig.settings.opened();
    assert_eq!(
        selected_label(&rig.mac.display.last_settings().microphones),
        MicrophoneLabel::Disconnected("Micro USB".to_owned())
    );
}

// @spec reglages.choisir-le-micro.change-pendant-la-dictee
#[test]
fn a_microphone_chosen_during_a_dictation_serves_only_the_next_one() {
    let mut rig = Rig::new();
    rig.mac.microphones.connect(&[usb_microphone()]);
    rig.listening();

    rig.settings.choose_microphone(usb_chosen());

    assert_eq!(rig.engine.launches(), 1, "la dictée n'est pas relancée");
    assert!(rig.engine.stops_ms(0).is_empty());
    assert_eq!(microphone_of(&rig, 0), None);
    rig.tap_and_end();
    rig.tap();
    assert_eq!(rig.engine.launches(), 2);
    assert_eq!(microphone_of(&rig, 1), Some(usb_id()));
}

// @spec reglages.choisir-le-micro.retour-au-micro-de-macos
#[test]
fn going_back_to_the_mac_microphone_opens_none_after_a_relaunch_while_usb_is_plugged() {
    let rig = Rig::new();
    rig.mac.microphones.connect(&[usb_microphone()]);
    rig.settings.choose_microphone(usb_chosen());
    rig.settings.choose_microphone(MicrophoneChoice::MacDefault);

    let mut relaunched = Rig::on(rig.mac.clone());
    relaunched.settings.opened();
    relaunched.tap();

    assert_eq!(
        selected_label(&relaunched.mac.display.last_settings().microphones),
        MicrophoneLabel::MacDefault
    );
    assert_eq!(microphone_of(&relaunched, 0), None);
    assert_eq!(
        relaunched
            .mac
            .microphones
            .connected
            .with(|connected| connected.len()),
        1
    );
}

// @spec reglages.appliquer.fichier-verrouille-sous-le-controle-change
#[test]
fn usb_chosen_in_a_locked_file_serves_the_next_dictation_with_a_message_under_the_microphone_only()
{
    let fields = StoredFields {
        dictation_shortcut: Some(StoredValue::Text("Cmd droite".to_owned())),
        ..StoredFields::default()
    };
    let mac = Mac::new(FakeSettingsStore::readable(fields.clone()).read_only());
    mac.microphones.connect(&[usb_microphone()]);
    let mut rig = Rig::on(mac.clone());

    rig.settings.choose_microphone(usb_chosen());
    rig.tap();

    assert_eq!(microphone_of(&rig, 0), Some(usb_id()));
    assert_eq!(save_failures(&mac), vec![SettingsControl::Microphone]);
    assert_eq!(mac.store.content(), SettingsRead::Readable(fields));
}

// @spec reglages.rouvrir-l-accueil.bouton
#[test]
fn open_the_welcome_in_the_settings_opens_the_welcome() {
    let mut rig = Rig::new();
    rig.settings.opened();

    rig.settings.open_welcome();
    rig.pump();

    assert_eq!(rig.display.welcomes(), 1);
}

// @spec reglages.rouvrir-l-accueil.pendant-la-dictee
#[test]
fn open_the_welcome_during_a_dictation_asks_once_and_the_dictation_keeps_listening() {
    let mut rig = Rig::new();
    rig.settings.opened();
    rig.listening_with(BONJOUR);

    rig.settings.open_welcome();
    rig.pump();

    assert_eq!(rig.display.welcomes(), 1);
    assert_eq!(rig.display.panel(), PanelView::Listening);
    assert!(rig.writer.texts().is_empty(), "rien n'est écrit");
    assert!(rig.engine.stops_ms(0).is_empty(), "aucun ordre d'arrêt");
}

// @spec reglages.rouvrir-l-accueil.bouton
#[test]
fn open_the_welcome_after_the_dictation_queue_is_closed_posts_nothing_and_does_not_fail() {
    let (requests, inputs) = DictationRequests::channel();
    let mut mac = Mac::without_file();
    mac.dictation = requests.feedback();
    let (settings, _) = mac.launch();
    drop(requests);

    settings.open_welcome();

    assert!(
        inputs.try_recv().is_err(),
        "la file fermée ne reçoit plus aucune demande"
    );
}
