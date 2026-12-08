//! Arrêt d'une dictée : le texte à écrire vient du texte reconnu, suivi d'une espace ; rien à écrire, pas même une
//! espace, et aucun message quand le texte reconnu n'a ni lettre ni signe.

use domain::dictation::{
    Dictation, DictationState, Effect, EngineEvent, EngineSignal, PanelView, Request, SessionId,
    Step,
};
use domain::settings::DictationLanguage;
use domain::time::Moment;

/// La langue de dictée `fr-FR`.
fn french() -> DictationLanguage {
    DictationLanguage("fr-FR".to_owned())
}

/// L'instant `secs` secondes.
fn at(secs: u64) -> Moment {
    Moment::from_millis(secs * 1000)
}

/// Une dictée en écoute à `now` dont le seul texte fixé est `fixed` (aucun texte si `None`).
fn listening_with(fixed: Option<&str>, now: Moment) -> (Dictation, SessionId) {
    let mut dictation = Dictation::new();
    let session = dictation
        .request(Request::Toggle, now, &french())
        .iter()
        .find_map(|effect| match effect {
            Effect::StartEngine(session, _) => Some(*session),
            _ => None,
        })
        .expect("le raccourci de dictée lance le moteur de dictée");
    dictation.engine(session, EngineSignal::Event(EngineEvent::Listening), now);
    if let Some(fixed) = fixed {
        dictation.engine(
            session,
            EngineSignal::Event(EngineEvent::Fixed(fixed.to_owned())),
            now,
        );
    }
    (dictation, session)
}

/// L'utilisateur arrête la dictée à 5 s, puis le moteur de dictée envoie « fin » aussitôt : les effets de l'ordre
/// d'arrêt, puis ceux de la fin de l'écoute (`dictee.finir-la-transcription`).
fn stop_then_end(dictation: &mut Dictation, session: SessionId) -> Step {
    let mut step = dictation.request(Request::Toggle, at(5), &french());
    step.extend(dictation.engine(session, EngineSignal::Event(EngineEvent::Ended), at(5)));
    step
}

/// Les textes que l'arrêt demande d'écrire.
fn writes(step: &Step) -> Vec<String> {
    step.iter()
        .filter_map(|effect| match effect {
            Effect::Write(_, text) => Some(text.as_str().to_owned()),
            _ => None,
        })
        .collect()
}

/// Les changements du panneau d'écoute demandés par l'arrêt.
fn shown(step: &Step) -> Vec<PanelView> {
    step.iter()
        .filter_map(|effect| match effect {
            Effect::Show(view) => Some(*view),
            _ => None,
        })
        .collect()
}

// @spec dictee.ecrire.espace-finale
#[test]
fn stopping_writes_the_recognized_text_followed_by_one_space() {
    let (mut first, first_session) = listening_with(Some("Bonjour."), at(0));
    let (mut second, second_session) = listening_with(Some("Merci."), at(0));

    let written = [
        writes(&stop_then_end(&mut first, first_session)),
        writes(&stop_then_end(&mut second, second_session)),
    ]
    .concat();

    assert_eq!(written, vec!["Bonjour. ", "Merci. "]);
    assert_eq!(written.concat(), "Bonjour. Merci. ");
}

/// Vérifie qu'arrêter une dictée dont le seul texte fixé est `fixed` n'écrit rien, ne montre aucun message et revient
/// au repos.
fn assert_nothing_written(fixed: Option<&str>) {
    let (mut dictation, session) = listening_with(fixed, at(0));

    let step = stop_then_end(&mut dictation, session);

    assert!(
        step.contains(&Effect::StopEngine(session)),
        "la dictée est bien arrêtée"
    );
    assert_eq!(writes(&step), Vec::<String>::new(), "{fixed:?}");
    assert_eq!(shown(&step), vec![PanelView::Hidden], "{fixed:?}");
    assert_eq!(dictation.state(), &DictationState::Idle, "{fixed:?}");
    assert_eq!(dictation.deadline(), None, "aucun message en attente");
}

// @spec dictee.rien-si-vide.aucune-parole
#[test]
fn stopping_without_any_recognized_text_writes_nothing() {
    assert_nothing_written(None);
}

// @spec dictee.rien-si-vide.seulement-des-espaces
#[test]
fn stopping_with_spaces_only_writes_nothing() {
    assert_nothing_written(Some("   "));
}

// @spec dictee.rien-si-vide.espaces-insecables
#[test]
fn stopping_with_no_break_spaces_only_writes_nothing() {
    assert_nothing_written(Some("\u{a0}\u{202f}"));
}

// @spec dictee.rien-si-vide.seulement-des-caracteres-de-controle
#[test]
fn stopping_with_control_characters_only_writes_nothing() {
    assert_nothing_written(Some("\0\u{1b}"));
}
