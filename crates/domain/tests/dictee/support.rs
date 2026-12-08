//! Aides des tests de la machine d'états : instants, dictée amenée dans un état donné.

use domain::dictation::{
    Dictation, DictationState, Effect, EngineEvent, EngineSignal, Request, SessionId, Step,
};
use domain::settings::DictationLanguage;
use domain::time::Moment;
use domain::writing::TextToWrite;

/// L'instant `secs` secondes.
pub(crate) fn at(secs: u64) -> Moment {
    Moment::from_millis(secs * 1000)
}

/// L'instant `millis` millisecondes.
pub(crate) fn at_ms(millis: u64) -> Moment {
    Moment::from_millis(millis)
}

/// La langue de dictée `fr-FR`.
pub(crate) fn french() -> DictationLanguage {
    DictationLanguage("fr-FR".to_owned())
}

/// La langue de dictée `en-US`.
pub(crate) fn english() -> DictationLanguage {
    DictationLanguage("en-US".to_owned())
}

/// Une dictée en `fr-FR` démarrée par le raccourci de dictée à `now`, et son numéro lu dans l'ordre de lancement du moteur.
pub(crate) fn started(now: Moment) -> (Dictation, SessionId) {
    let mut dictation = Dictation::new();
    let step = dictation.request(Request::Toggle, now, &french());
    let session = step
        .iter()
        .find_map(|effect| match effect {
            Effect::StartEngine(session, _) => Some(*session),
            _ => None,
        })
        .expect("le raccourci de dictée lance le moteur de dictée");
    (dictation, session)
}

/// Un événement du moteur de dictée de `session`.
pub(crate) fn event(
    dictation: &mut Dictation,
    session: SessionId,
    event: EngineEvent,
    now: Moment,
) -> Step {
    dictation.engine(session, EngineSignal::Event(event), now)
}

/// Le raccourci de dictée arrête la dictée à `now`, puis le moteur de dictée envoie « fin » au même instant : les
/// effets de l'ordre d'arrêt, puis ceux de la fin de l'écoute (`dictee.finir-la-transcription`).
pub(crate) fn toggle_then_end(dictation: &mut Dictation, session: SessionId, now: Moment) -> Step {
    let mut step = dictation.request(Request::Toggle, now, &french());
    step.extend(event(dictation, session, EngineEvent::Ended, now));
    step
}

/// Une dictée en préparation de la langue depuis `now`.
pub(crate) fn preparing(now: Moment) -> (Dictation, SessionId) {
    let (mut dictation, session) = started(now);
    event(&mut dictation, session, EngineEvent::Preparing, now);
    (dictation, session)
}

/// Une dictée dont l'écoute a commencé à `now`.
pub(crate) fn listening(now: Moment) -> (Dictation, SessionId) {
    let (mut dictation, session) = started(now);
    event(&mut dictation, session, EngineEvent::Listening, now);
    (dictation, session)
}

/// Une dictée en écoute depuis `now` dont le texte fixé est « Bonjour. ».
pub(crate) fn listening_with_bonjour(now: Moment) -> (Dictation, SessionId) {
    let (mut dictation, session) = listening(now);
    event(
        &mut dictation,
        session,
        EngineEvent::Fixed("Bonjour.".to_owned()),
        now,
    );
    (dictation, session)
}

/// La langue portée par l'état `state` de la dictée ; `None` hors dictée.
pub(crate) fn language_of(state: &DictationState) -> Option<DictationLanguage> {
    match state {
        DictationState::Starting { language, .. }
        | DictationState::Preparing { language, .. }
        | DictationState::Listening { language, .. }
        | DictationState::Finishing { language, .. }
        | DictationState::Writing { language, .. } => Some(language.clone()),
        DictationState::Idle
        | DictationState::WritingBeforeQuit { .. }
        | DictationState::Quitting
        | DictationState::Quit => None,
    }
}

/// Vrai si la dictée est en écoute.
pub(crate) fn is_listening(dictation: &Dictation) -> bool {
    matches!(dictation.state(), DictationState::Listening { .. })
}

/// Le texte à écrire `expected`, tel qu'il doit être tapé (déjà suivi de son espace finale, règle
/// `ecriture.espace-finale`).
pub(crate) fn to_write(expected: &str) -> TextToWrite {
    let text = TextToWrite::from_recognized(expected).expect("un texte à écrire");
    assert_eq!(
        text.as_str(),
        expected,
        "texte attendu déjà prêt pour la frappe"
    );
    text
}
