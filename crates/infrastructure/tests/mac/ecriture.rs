//! Niveau 3 : la frappe réelle par `vox-clavier` (`SwiftKeyboard`, `SwiftTextWriter`) et la saisie sécurisée lue par
//! `vox-clavier secure-input` (`SwiftSecureInput`), vers l'application cible de test. Le texte reconnu passe par le
//! texte à écrire du domaine, comme dans le cas d'usage. Les parties de ces critères qui tiennent au cas d'usage (message
//! montré, retour au repos, frappe pendant l'écriture) sont prouvées avec la dictée assemblée (`assemblee`) : le cas
//! d'usage branché sur ces adaptateurs réels, l'arrêt demandé comme par le menu de l'icône, l'affichage par un faux.
//! Chaque test remet la disposition du clavier, le presse-papiers, les touches tenues (fin de `vox-simulateur`, même
//! après un échec) et la saisie sécurisée (`SecureInputHolder`).

use crate::assemblee::{Assembled, ON_SCREEN, Shown, WRITING_LIMIT, engine_fixing};
use crate::support::{Line, SecureInputHolder, Simulator, TypingObserver, Typist, line};
use crate::tap;
use application::ports::SecureInputState;
use domain::dictation::{IconState, Notice, PanelView};
use domain::writing::{SecureInput, WriteOutcome};
use infrastructure::keyboard::swift_secure_input::SwiftSecureInput;
use std::process::Command;

/// Écrit `recognized` dans l'application cible de forme `forme` et rend son relevé.
fn written_in(forme: &str, recognized: &str) -> crate::support::Report {
    let typist = Typist::start();
    let mut simulator = Simulator::with_target(forme);
    assert_eq!(typist.type_text(recognized), WriteOutcome::Written);
    let report = simulator.report();
    simulator.finish();
    report
}

/// Texte de 2 000 caractères avec accents précomposés, guillemets et émoji d'un seul point de code, sans « x ».
pub(crate) fn long_text() -> String {
    let pattern = "Déjà là, « œuvre » été ça 😀 — à bientôt ! ";
    // Le motif répété finit sur une espace au 2 000e caractère : le dernier est remplacé par « ! ».
    let mut text: String = pattern.chars().cycle().take(1_999).collect();
    text.push('!');
    assert!(
        !text.ends_with(char::is_whitespace),
        "le texte finit par un caractère"
    );
    text
}

// @spec dictee.ecrire.caracteres
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn accents_quotes_and_emoji_reach_the_target_exactly() {
    let report = written_in("texte", "Déjà là : « œuvre » — ok 😀");
    assert_eq!(report.texte, "Déjà là : « œuvre » — ok 😀 ");
}

// @spec dictee.ecrire.espace-finale
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn two_successive_writings_give_one_space_between_and_one_at_the_end() {
    let typist = Typist::start();
    let mut simulator = Simulator::with_target("texte");
    assert_eq!(typist.type_text("Bonjour."), WriteOutcome::Written);
    assert_eq!(simulator.report().texte, "Bonjour. ");
    assert_eq!(typist.type_text("Merci."), WriteOutcome::Written);
    assert_eq!(simulator.report().texte, "Bonjour. Merci. ");
    simulator.finish();
}

// @spec dictee.ecrire.retour-a-la-ligne
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn a_line_break_reaches_the_target_as_a_space_without_any_return_key() {
    let report = written_in("texte", "Ligne un.\nLigne deux.");
    assert_eq!(report.texte, "Ligne un. Ligne deux. ");
    assert!(!report.texte.contains('\n'), "aucun retour à la ligne");
    assert_eq!(report.entree, 0, "aucune frappe de la touche Entrée");
}

// @spec dictee.ecrire.presse-papiers-intact
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn the_clipboard_still_holds_its_text_after_a_writing() {
    let typist = Typist::start();
    let mut simulator = Simulator::with_target("texte");
    simulator.set_clipboard_text("avant");
    let before = simulator.clipboard();
    assert!(before.contains("public.utf8-plain-text="), "{before}");
    assert_eq!(typist.type_text("Bonjour."), WriteOutcome::Written);
    assert_eq!(simulator.report().texte, "Bonjour. ");
    assert_eq!(simulator.clipboard(), before, "presse-papiers inchangé");
    simulator.finish();
}

// @spec dictee.ecrire.presse-papiers-temoin
// @rule ecriture.sans-presse-papiers
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn the_witness_text_stays_exactly_in_the_clipboard_after_each_of_three_writings() {
    let witness = "témoin VOX 42 — œ 😀";
    let witness_hex: String = witness.bytes().map(|b| format!("{b:02x}")).collect();
    let typist = Typist::start();
    let mut simulator = Simulator::with_target("texte");
    simulator.set_clipboard_text(witness);
    let before = simulator.clipboard();
    let (_, types) = before.split_once('|').expect("compteur puis types");
    assert_eq!(types, format!("public.utf8-plain-text={witness_hex}"));
    let mut expected = String::new();
    for recognized in ["Bonjour.", "Merci.", "Au revoir."] {
        assert_eq!(typist.type_text(recognized), WriteOutcome::Written);
        expected.push_str(recognized);
        expected.push(' ');
        assert_eq!(simulator.report().texte, expected);
        assert_eq!(
            simulator.clipboard(),
            before,
            "après « {recognized} » : le témoin, ni plus ni moins"
        );
    }
    simulator.finish();
}

// @spec dictee.ecrire.sans-champ-qui-a-le-focus
// @rule ecriture.toujours-envoyee
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn the_typing_is_sent_even_without_a_focused_field() {
    let report = written_in("sans-focus", "Bonjour.");
    assert_eq!(report.recues, "Bonjour. ", "la fenêtre relève la frappe");
    assert_eq!(report.texte, "");
}

// @spec dictee.ecrire.selection-remplacee
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn the_typing_replaces_the_selection() {
    let report = written_in("selection", "Bonjour.");
    assert_eq!(report.texte, "abc Bonjour. ");
}

// @spec dictee.ecrire.long
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn two_thousand_characters_reach_the_target_in_order() {
    let text = long_text();
    assert_eq!(text.chars().count(), 2_000);
    let report = written_in("texte", &text);
    assert_eq!(report.texte.chars().count(), 2_001);
    assert_eq!(report.texte, format!("{text} "));
}

// @spec dictee.ecrire.frappe-pendant-l-ecriture
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn a_key_typed_during_the_writing_is_not_blocked() {
    let text = long_text();
    let typist = Typist::start();
    let observer = TypingObserver::start();
    let mut simulator = Simulator::with_target("texte");
    let outcome = typist.write(&text);
    observer.wait_first_key();
    simulator.play(&[
        Line::character("presser", 'x', &[]),
        Line::character("relacher", 'x', &[]),
    ]);
    assert_eq!(
        outcome
            .recv_timeout(std::time::Duration::from_secs(30))
            .expect("réponse de vox-clavier"),
        WriteOutcome::Written
    );
    let report = simulator.report();
    simulator.finish();
    assert_eq!(
        report.texte.matches('x').count(),
        1,
        "un seul « x » en plus"
    );
    assert_eq!(report.texte.replacen('x', "", 1), format!("{text} "));
}

// @spec dictee.ecrire.graphemes-composes
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn composed_graphemes_reach_the_target_unchanged() {
    let text = "cafe\u{301}👩\u{200d}💻👍🏽🇫🇷\u{202f}:";
    let report = written_in("texte", text);
    let got: Vec<char> = report.texte.chars().collect();
    let want: Vec<char> = format!("{text} ").chars().collect();
    assert_eq!(got, want, "mêmes points de code, dans l'ordre");
}

// @spec dictee.ecrire.emoji-a-cheval
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn emoji_at_every_chunk_position_are_never_cut() {
    let pattern = format!("{}😀", "a".repeat(19));
    let text = pattern.repeat(100);
    assert_eq!(text.chars().count(), 2_000);
    for recognized in [text.clone(), format!("a{text}")] {
        let report = written_in("texte", &recognized);
        assert!(
            !report.texte.contains('\u{fffd}'),
            "aucun caractère de remplacement"
        );
        assert_eq!(report.texte, format!("{recognized} "));
    }
}

// @spec dictee.ecrire.disposition-du-clavier
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn the_typing_does_not_depend_on_the_keyboard_layout() {
    let text = "azerty qwerty AZ 1234 @#&§ ;:!?";
    for layout in [
        "com.apple.keylayout.French",
        "com.apple.keylayout.ABC",
        "com.apple.keylayout.Dvorak",
    ] {
        let typist = Typist::start();
        let mut simulator = Simulator::with_target("texte");
        simulator.select_layout(layout);
        assert_eq!(typist.type_text(text), WriteOutcome::Written, "{layout}");
        let report = simulator.report();
        simulator.finish();
        assert_eq!(report.texte, format!("{text} "), "{layout}");
    }
}

// @spec dictee.ecrire.touche-de-modification-tenue
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn a_held_modifier_never_applies_to_the_typing() {
    for (code, flag) in [(55, "cmd-left"), (56, "shift-left"), (58, "option-left")] {
        let typist = Typist::start();
        let mut simulator = Simulator::with_target("texte");
        simulator.play(&[line("presser", code, &[flag])]);
        let outcome = typist.type_text("Bonjour.");
        simulator.play(&[line("relacher", code, &[])]);
        let report = simulator.report();
        simulator.finish();
        assert_eq!(outcome, WriteOutcome::Written, "{flag}");
        assert_eq!(report.texte, "Bonjour. ", "{flag}");
        assert_eq!(report.raccourcis, Vec::<String>::new(), "{flag}");
    }
}

// @spec dictee.ecrire.presse-papiers-riche
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn a_rich_clipboard_keeps_its_types_order_bytes_and_change_count() {
    let typist = Typist::start();
    let mut simulator = Simulator::with_target("texte");
    simulator.set_rich_clipboard();
    let before = simulator.clipboard();
    let types: Vec<&str> = before
        .split('|')
        .skip(1)
        .map(|part| part.split_once('=').expect("type=octets").0)
        .collect();
    // macOS ajoute de lui-même, après les deux types posés, les formes en texte brut du texte riche (utf8, utf16) :
    // le relevé d'avant les contient, et celui d'après doit être identique en types, ordre, octets et compteur.
    assert_eq!(
        types.get(..2),
        Some(["public.png", "public.rtf"].as_slice()),
        "{before}"
    );
    assert_eq!(typist.type_text("Bonjour."), WriteOutcome::Written);
    assert_eq!(simulator.report().texte, "Bonjour. ");
    assert_eq!(
        simulator.clipboard(),
        before,
        "compteur, types, ordre et octets"
    );
    simulator.finish();
}

// @spec dictee.ecrire.presse-papiers-vide
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn an_empty_clipboard_stays_empty_with_the_same_change_count() {
    let typist = Typist::start();
    let mut simulator = Simulator::with_target("texte");
    simulator.clear_clipboard();
    let before = simulator.clipboard();
    assert!(!before.contains('|'), "presse-papiers vide : {before}");
    assert_eq!(typist.type_text("Bonjour."), WriteOutcome::Written);
    assert_eq!(simulator.report().texte, "Bonjour. ");
    assert_eq!(
        simulator.clipboard(),
        before,
        "toujours vide, même compteur"
    );
    simulator.finish();
}

// @spec dictee.ecrire.programme-du-clavier-absent
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn a_killed_typing_program_fails_the_writing_and_types_nothing() {
    let typist = Typist::start();
    let mut simulator = Simulator::with_target("texte");
    let killed = Command::new("kill")
        .args(["-9", &typist.process_id().to_string()])
        .status()
        .expect("kill");
    assert!(killed.success());
    assert_eq!(typist.type_text("Bonjour."), WriteOutcome::Failed);
    let report = simulator.report();
    simulator.finish();
    assert_eq!(report.recues, "", "l'application cible ne reçoit rien");
    assert_eq!(report.texte, "");
}

// @spec dictee.refuser-en-saisie-securisee.mot-de-passe
// @spec dictee.refuser-en-saisie-securisee.champ-reste-vide
// @rule ecriture.refusee-en-saisie-securisee
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn a_password_field_is_read_as_secure_input_and_nothing_is_typed_in_it() {
    let typist = Typist::start();
    let mut simulator = Simulator::with_target("mot-de-passe");
    let clipboard = simulator.clipboard();
    let state = SwiftSecureInput::vox_clavier().read();
    assert_eq!(state, SecureInput::Active, "lu juste avant la frappe");
    assert!(!state.allows_writing());
    // Garde de `vox-clavier` : même confiée, la frappe s'arrête avant le premier morceau.
    assert_eq!(typist.type_text("secret"), WriteOutcome::SecureInput);
    let report = simulator.report();
    assert_eq!(simulator.clipboard(), clipboard, "presse-papiers inchangé");
    simulator.finish();
    assert_eq!(
        report.mot_de_passe, "",
        "champ de mot de passe toujours vide"
    );
    assert_eq!(report.recues, "", "aucune frappe reçue par la fenêtre");
}

// @spec dictee.refuser-en-saisie-securisee.etat-lu
// @rule ecriture.refusee-en-saisie-securisee
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn the_secure_input_is_read_active_in_the_password_field_then_inactive_in_the_ordinary_field() {
    // Une seule fenêtre avec les deux champs, le focus dans le champ de mot de passe : Tab le passe au champ ordinaire
    // (macOS ne laisse pas une seconde instance passer au premier plan tant qu'un champ de mot de passe a le focus).
    let mut simulator = Simulator::with_target("deux-champs");
    let in_password_field = SwiftSecureInput::vox_clavier().read();
    simulator.play(&[line("presser", 48, &[]), line("relacher", 48, &[])]);
    // Le relevé est lu après la touche Tab : la fenêtre l'a donc traitée.
    assert_eq!(
        simulator.report().recues,
        "\t",
        "la fenêtre a reçu la touche Tab"
    );
    let in_ordinary_field = SwiftSecureInput::vox_clavier().read();
    simulator.finish();
    assert_eq!(
        in_password_field,
        SecureInput::Active,
        "champ de mot de passe : saisie sécurisée active"
    );
    assert_eq!(
        in_ordinary_field,
        SecureInput::Inactive,
        "champ ordinaire : saisie sécurisée inactive"
    );
}

// @spec dictee.refuser-en-saisie-securisee.tenue-par-une-autre-application
// @rule ecriture.refusee-en-saisie-securisee
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn a_secure_input_held_by_another_program_blocks_the_typing() {
    let typist = Typist::start();
    let mut simulator = Simulator::with_target("texte");
    let holder = SecureInputHolder::start();
    assert_eq!(SwiftSecureInput::vox_clavier().read(), SecureInput::Active);
    assert_eq!(typist.type_text("Bonjour."), WriteOutcome::SecureInput);
    let report = simulator.report();
    drop(holder);
    simulator.finish();
    assert_eq!(report.recues, "", "l'application cible ne reçoit rien");
    assert_eq!(report.texte, "");
}

/// La dictée assemblée avec l'écrivain et la saisie sécurisée réels ; le faux moteur fixe `fixed`. Rend aussi
/// l'identifiant du `vox-clavier` en cours.
pub(crate) fn real_dictation(fixed: &str) -> (Assembled, u32) {
    Assembled::start(
        engine_fixing(fixed),
        |keyboard| Box::new(keyboard.text_writer()),
        Box::new(SwiftSecureInput::vox_clavier()),
    )
}

pub(crate) fn notice(notice: Notice) -> Shown {
    Shown::Panel(PanelView::Notice(notice))
}

// @spec dictee.ecrire.programme-du-clavier-absent
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn a_typing_program_killed_during_the_listening_shows_the_write_message_and_the_dictation_goes_on()
{
    let mut simulator = Simulator::with_target("texte");
    let (dictation, keyboard) = real_dictation("Bonjour.");
    dictation.start_listening();
    let killed = Command::new("kill")
        .args(["-9", &keyboard.to_string()])
        .status()
        .expect("kill");
    assert!(killed.success());

    // Arrêt aussitôt, avant la relance de l'écoute du clavier (1 s).
    let shown = dictation.stop_and_wait_idle();

    assert!(
        shown.contains(&notice(Notice::WriteFailed)),
        "message « Le texte n'a pas pu être écrit. » : {shown:?}"
    );
    let report = simulator.report();
    assert_eq!(report.recues, "", "l'application cible ne reçoit rien");
    assert_eq!(report.texte, "");
    // L'application tourne toujours : l'écoute du clavier est relancée et une nouvelle dictée démarre.
    dictation
        .keyboard_started
        .recv_timeout(std::time::Duration::from_secs(10))
        .expect("écoute du clavier relancée");
    dictation.start_listening();
    simulator.finish();
}

// @spec dictee.refuser-en-saisie-securisee.mot-de-passe
// @spec dictee.refuser-en-saisie-securisee.champ-reste-vide
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn a_dictation_stopped_in_a_password_field_writes_nothing_and_shows_the_password_message() {
    let mut simulator = Simulator::with_target("mot-de-passe");
    let clipboard = simulator.clipboard();
    let (dictation, _) = real_dictation("secret");
    dictation.start_listening();

    let shown = dictation.stop_and_wait_idle();

    assert!(
        shown.contains(&notice(Notice::SecureInputRefused)),
        "message « Champ de mot de passe : rien n'a été écrit. » : {shown:?}"
    );
    let report = simulator.report();
    assert_eq!(simulator.clipboard(), clipboard, "presse-papiers inchangé");
    simulator.finish();
    assert_eq!(
        report.mot_de_passe, "",
        "champ de mot de passe toujours vide"
    );
    assert_eq!(report.recues, "", "aucune frappe reçue par la fenêtre");
}

// @spec dictee.refuser-en-saisie-securisee.tenue-par-une-autre-application
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn a_dictation_stopped_while_another_program_holds_secure_input_writes_nothing_and_shows_the_password_message()
 {
    let mut simulator = Simulator::with_target("texte");
    let holder = SecureInputHolder::start();
    let (dictation, _) = real_dictation("Bonjour.");
    dictation.start_listening();

    let shown = dictation.stop_and_wait_idle();

    let report = simulator.report();
    drop(holder);
    simulator.finish();
    assert!(
        shown.contains(&notice(Notice::SecureInputRefused)),
        "message « Champ de mot de passe : rien n'a été écrit. » : {shown:?}"
    );
    assert_eq!(report.recues, "", "l'application cible ne reçoit rien");
    assert_eq!(report.texte, "");
}

// @spec dictee.arreter.tapotement-pendant-l-ecriture
#[test]
#[ignore = "mac: autorisation accessibilité, par le lanceur de tests"]
fn a_tap_of_the_shortcut_during_the_writing_leaves_the_two_thousand_characters_written_once() {
    let text = long_text();
    let mut simulator = Simulator::with_target("texte");
    let (dictation, _) = real_dictation(&text);
    dictation.start_listening();
    dictation.requests.stop();
    dictation.wait_for(&Shown::Panel(PanelView::Hidden), ON_SCREEN);

    simulator.play(&tap(54, "cmd-right"));

    let after_tap = dictation.wait_for(&Shown::Icon(IconState::Idle), WRITING_LIMIT);
    let report = simulator.report();
    let later: Vec<Shown> = dictation.shown.try_iter().collect();
    simulator.finish();
    assert_eq!(report.texte, format!("{text} "), "écrits une seule fois");
    assert_eq!(report.recues, format!("{text} "), "aucune frappe en plus");
    for shown in after_tap.iter().chain(&later) {
        assert_ne!(
            *shown,
            Shown::Panel(PanelView::Listening),
            "aucune dictée ne démarre"
        );
    }
}
