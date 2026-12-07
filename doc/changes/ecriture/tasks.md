# Tâches — ecriture

Une tâche par critère de `spec-extract.md`, rangée par étape du découpage de `technical-plan.md`. Un critère joué à plusieurs niveaux n'est coché qu'une fois toutes ses parties faites ; la partie faite est dite entre parenthèses.

## Tâches
- [x] Ontologie mise à jour (noms de code reportés par la session principale avant le développement)
- [ ] Spécification mise à jour

### Étape 1 — domaine : texte à écrire (`TextToWrite`, `SecureInput`, `WriteOutcome`)
- [x] dictee.ecrire.sans-espace-au-debut — texte à écrire (niveau 1) : rouge → vert → nettoyage
- [x] dictee.ecrire.espace-finale-deja-la — texte à écrire (niveau 1) : rouge → vert → nettoyage
- [x] dictee.ecrire.retour-a-la-ligne — texte à écrire (niveau 1) : rouge → vert → nettoyage
- [x] dictee.ecrire.retours-a-la-ligne-groupes — texte à écrire (niveau 1) : rouge → vert → nettoyage
- [x] dictee.ecrire.retour-a-la-ligne-aux-bords — texte à écrire (niveau 1) : rouge → vert → nettoyage
- [x] dictee.ecrire.retour-a-la-ligne-a-la-jonction — texte reconnu puis texte à écrire (niveau 1) : rouge → vert → nettoyage
- [x] dictee.ecrire.caracteres-de-controle — texte à écrire (niveau 1) : rouge → vert → nettoyage
- [x] dictee.rien-si-vide.aucune-parole — texte à écrire (niveau 1) : rouge → vert → nettoyage
- [x] dictee.rien-si-vide.seulement-des-espaces — texte à écrire (niveau 1) : rouge → vert → nettoyage
- [x] dictee.rien-si-vide.seulement-des-retours-a-la-ligne — texte à écrire (niveau 1) : rouge → vert → nettoyage
- [x] dictee.rien-si-vide.espaces-insecables — texte à écrire (niveau 1) : rouge → vert → nettoyage
- [x] dictee.rien-si-vide.seulement-des-caracteres-de-controle — texte à écrire (niveau 1) : rouge → vert → nettoyage
- [x] Règle `ecriture.refusee-en-saisie-securisee` — décision `SecureInput::allows_writing` (niveau 1)
- [x] Propriétés `proptest` du texte à écrire (règles `ecriture.espace-finale`, `ecriture.rien-si-texte-vide`)
- [x] Mutation de `crates/domain/src/writing.rs` : 18 détectés sur 18 viables

### Étape 2 — domaine : machine d'états
- [ ] dictee.ecrire.espace-finale : rouge → vert → nettoyage (niveaux 2 et 3) — fait : appui de niveau 1 (arrêt) et texte attendu des tests du cas d'usage ; restent la preuve de niveau 2 des deux dictées successives (étape 3) et le niveau 3 (étape 6)
- [x] dictee.rien-si-vide.aucune-parole, .seulement-des-espaces, .espaces-insecables, .seulement-des-caracteres-de-controle — arrêt de la dictée sans `Write` ni message (`Dictation::stop` branché sur `TextToWrite::from_recognized`)
- [x] `Effect::Write(_, TextToWrite)` ; `RecognizedText::is_empty` retiré (une seule définition du « vide » pour l'écriture)
- [ ] `Writing { since }`, `written(_, outcome, _)`, échéance `WRITE_TIMEOUT` (29,9 s / 30 s), réponse tardive ignorée, message selon `WriteOutcome`, `Notice::{SecureInputRefused, WriteFailed}` — **non fait, bloqué** : voir le bilan de l'étape 2

### Étape 3 — cas d'usage (niveau 2)
- [ ] Parties de niveau 2 (faux écrivain) de : dictee.ecrire.sans-espace-au-debut, .espace-finale-deja-la, .retour-a-la-ligne, .retours-a-la-ligne-groupes, .retour-a-la-ligne-aux-bords, .retour-a-la-ligne-a-la-jonction, .caracteres-de-controle ; dictee.rien-si-vide.seulement-des-retours-a-la-ligne
- [ ] dictee.ecrire.echec-de-la-frappe : rouge → vert → nettoyage
- [ ] dictee.ecrire.echec-de-la-frappe-apres-arret-du-moteur : rouge → vert → nettoyage
- [ ] dictee.ecrire.frappe-sans-reponse : rouge → vert → nettoyage
- [ ] dictee.ecrire.une-seule-frappe-par-dictee : rouge → vert → nettoyage
- [ ] dictee.rien-si-vide.ecrivain-jamais-appele : rouge → vert → nettoyage
- [ ] dictee.refuser-en-saisie-securisee.mot-de-passe : rouge → vert → nettoyage (niveaux 2 et 3)
- [ ] dictee.refuser-en-saisie-securisee.levee-avant-l-arret : rouge → vert → nettoyage
- [ ] dictee.refuser-en-saisie-securisee.texte-vide : rouge → vert → nettoyage
- [ ] dictee.refuser-en-saisie-securisee.activee-pendant-l-ecoute : rouge → vert → nettoyage
- [ ] dictee.refuser-en-saisie-securisee.message-trois-secondes : rouge → vert → nettoyage
- [ ] dictee.refuser-en-saisie-securisee.apres-arret-du-moteur : rouge → vert → nettoyage
- [ ] dictee.refuser-en-saisie-securisee.etat-illisible : rouge → vert → nettoyage

### Étape 4 — contrat et adaptateurs sans Mac
- (appuis des critères de l'étape 6 ; aucun critère propre)
- [x] Contrat : `KeyCommand::Type`, `KeyMessage::Typed`, `TypedOutcome`, `SecureInputMessage`
- [x] `KeyboardLink` : générations, envoi sur un fil dédié, réponses, échecs (sans programme, programme fini, tuyau fermé, ligne de plus de 1 Mio)
- [x] `read_signals` : réponses `typed` rendues à l'écrivain, jamais au raccourci ; écritures en attente échouées à la fin du flux
- [x] `SwiftKeyboard` : entrée du programme confiée au lien ; `text_writer()`
- [x] `SwiftTextWriter` (méthode propre ; branchement au port à l'étape 3)
- [x] `SwiftSecureInput` (méthode propre ; branchement au port à l'étape 3)
- [x] Garde statique de `ecriture.sans-presse-papiers` sur `vox-clavier.swift`
- [x] Commande `type` et argument `secure-input` dans `vox-clavier.swift` : faits à l'étape 6

### Étape 5 — mesure préalable (niveau 3)
- [ ] dictee.refuser-en-saisie-securisee.etat-lu : rouge → vert → nettoyage

### Étape 6 — frappe réelle (niveau 3)
Code fait (`vox-clavier` : commande `type`, frappe par morceaux, garde de la saisie sécurisée, argument `secure-input`) ; tests de niveau 3 **écrits, non joués** (lanceur de tests non autorisé) : aucune case n'est cochée avant leur premier passage vert.
- [ ] Partie de niveau 3 de dictee.ecrire.retour-a-la-ligne — écrit, non joué
- [ ] dictee.ecrire.caracteres — écrit, non joué
- [ ] dictee.ecrire.espace-finale (partie 3) — écrit, non joué
- [ ] dictee.ecrire.presse-papiers-intact — écrit, non joué
- [ ] dictee.ecrire.presse-papiers-temoin — écrit, non joué
- [ ] dictee.ecrire.sans-champ-qui-a-le-focus — écrit, non joué
- [ ] dictee.ecrire.selection-remplacee — écrit, non joué
- [ ] dictee.ecrire.long — écrit, non joué ; `CHUNK_PAUSE` et durée de 2 000 caractères à mesurer
- [ ] dictee.ecrire.frappe-pendant-l-ecriture — écrit, non joué
- [ ] dictee.ecrire.graphemes-composes — écrit, non joué
- [ ] dictee.ecrire.emoji-a-cheval — écrit, non joué
- [ ] dictee.ecrire.disposition-du-clavier — écrit, non joué
- [ ] dictee.ecrire.touche-de-modification-tenue — écrit, non joué
- [ ] dictee.ecrire.presse-papiers-riche — écrit, non joué
- [ ] dictee.ecrire.presse-papiers-vide — écrit, non joué
- [ ] dictee.ecrire.programme-du-clavier-absent — partie adaptateur écrite, non jouée ; message et repos après l'étape 3
- [ ] dictee.refuser-en-saisie-securisee.mot-de-passe (partie 3) — partie adaptateur écrite, non jouée
- [ ] dictee.refuser-en-saisie-securisee.champ-reste-vide — partie adaptateur écrite, non jouée ; message après l'étape 3
- [ ] dictee.refuser-en-saisie-securisee.tenue-par-une-autre-application — partie adaptateur écrite, non jouée ; message après l'étape 3
- [ ] dictee.arreter.tapotement-pendant-l-ecriture (partie 3) — non écrit : demande le cas d'usage branché sur l'écrivain réel (étape 3)
- [x] `vox-clavier secure-input` répond selon le contrat (barrière, sans autorisation)

### Étape 7 — intégration (niveau 4)
- [ ] dictee.ecrire.autre-application : rouge → vert → nettoyage
- [ ] dictee.ecrire.reglages-de-vox : rouge → vert → nettoyage (risque ouvert : les Réglages n'existent pas encore)
- [ ] dictee.ecrire.rien-garde : rouge → vert → nettoyage

### Fin
- [ ] Suite complète, couverture, mutation au-dessus des seuils

## Bilan

Étape 1 faite le 07/12/2026, commit `af7c250` (`feat(domain): prepare the recognized text for writing`). Tests et code dans le même commit : chaque rouge a été vu avant le code, mais un test rouge seul ne passe pas la barrière (accord de la session principale). Tests dans `crates/domain/tests/ecriture/`. Pour avoir des rouges qui échouent sur une assertion et non à la compilation, le premier état de `from_recognized` ajoutait seulement l'espace finale, sans rien retirer.

| Exigence / critère / règle | État | Prouvé par |
|---|---|---|
| dictee.ecrire.sans-espace-au-debut (niveau 1) | ✅ fait ; niveau 2 à l'étape 3 | `texte_a_ecrire::the_spaces_at_the_start_are_removed` ; rouge vu : `left: "  Bonjour. "`, `right: "Bonjour. "` |
| dictee.ecrire.espace-finale-deja-la (niveau 1) | ✅ fait ; niveau 2 à l'étape 3 | `texte_a_ecrire::a_space_already_at_the_end_is_not_doubled` ; rouge vu : `left: "Bonjour.  "`, `right: "Bonjour. "` |
| dictee.rien-si-vide.aucune-parole (texte à écrire) | ✅ fait ; arrêt sans écriture ni message à l'étape 2 | `texte_a_ecrire::nothing_is_written_without_any_recognized_text` ; rouge vu : `left: Some(" ")`, `right: None` |
| dictee.rien-si-vide.seulement-des-espaces (texte à écrire) | ✅ fait ; arrêt à l'étape 2 | `texte_a_ecrire::nothing_is_written_when_the_text_has_spaces_only` ; rouge vu : `left: Some(" ")`, `right: None` |
| dictee.rien-si-vide.espaces-insecables (texte à écrire) | ✅ fait ; arrêt à l'étape 2 | `texte_a_ecrire::nothing_is_written_when_the_text_has_no_break_spaces_only` ; rouge vu : `left: Some(" ")`, `right: None` |
| dictee.ecrire.retour-a-la-ligne (niveau 1) | ✅ fait ; niveaux 2 et 3 aux étapes 3 et 6 | `texte_a_ecrire::a_line_break_is_written_as_a_space` ; rouge vu : `left: "Ligne un.\nLigne deux. "`, `right: "Ligne un. Ligne deux. "` |
| dictee.ecrire.retours-a-la-ligne-groupes (niveau 1) | ✅ fait ; niveau 2 à l'étape 3 | `texte_a_ecrire::every_run_of_line_breaks_tabs_and_their_spaces_becomes_one_space` (rouge vu : `séparateurs "\n\n"`, `left: "a\n\nb "`) et `two_spaces_without_line_break_nor_tab_are_kept` (vert dès son écriture : il garde un comportement déjà là, à protéger contre un regroupement trop large) |
| dictee.ecrire.retour-a-la-ligne-a-la-jonction (niveau 1) | ✅ fait ; niveau 2 à l'étape 3 | `texte_a_ecrire::a_line_break_at_the_junction_gives_one_space` (texte reconnu puis texte à écrire) ; rouge vu : `left: "Bonjour.\nMerci. "`, `right: "Bonjour. Merci. "` |
| dictee.ecrire.retour-a-la-ligne-aux-bords (niveau 1) | ✅ fait ; niveau 2 à l'étape 3 | `texte_a_ecrire::a_line_break_at_either_end_leaves_no_space_at_the_start_and_one_at_the_end` ; **vert dès son écriture** : le retrait des blancs aux bords, codé pour le premier critère, le couvrait déjà ; aucun rouge vu |
| dictee.rien-si-vide.seulement-des-retours-a-la-ligne (niveau 1) | ✅ fait ; niveau 2 à l'étape 3 | `texte_a_ecrire::nothing_is_written_when_the_text_has_line_breaks_tabs_and_spaces_only` ; **vert dès son écriture**, même raison ; aucun rouge vu |
| dictee.ecrire.caracteres-de-controle (niveau 1) | ✅ fait ; niveau 2 à l'étape 3 | `texte_a_ecrire::control_characters_other_than_line_breaks_and_tab_are_removed_without_space` ; rouge vu : `left: "a\0b\u{1b}c\u{7f}d "`, `right: "abcd "` |
| dictee.rien-si-vide.seulement-des-caracteres-de-controle (texte à écrire) | ✅ fait ; arrêt à l'étape 2 | `texte_a_ecrire::nothing_is_written_when_the_text_has_control_characters_only` ; rouge vu : `left: Some("\0\u{1b} ")`, `right: None` |
| ecriture.refusee-en-saisie-securisee (décision) | ✅ fait (décision seule ; lecture de l'état et refus aux étapes 3 et 6) | `saisie_securisee::only_an_inactive_secure_input_allows_writing` ; rouge vu : échec de `assert!(!SecureInput::Active.allows_writing())` avec un premier état qui permettait toujours |
| ecriture.espace-finale | ✅ propriété | `proprietes::the_text_starts_without_blank_and_ends_with_exactly_one_space` (écrite après le code, verte d'emblée) |
| ecriture.rien-si-texte-vide | ✅ propriété | `proprietes::nothing_is_written_exactly_when_nothing_but_blanks_and_controls_was_recognized` (écrite après le code, verte d'emblée) |

Mesures (07/12/2026) :
- Barrière `scripts/ci.sh` verte au commit `af7c250`.
- Couverture de `crates/domain/src/writing.rs` : lignes 100 % (40/40), branches 100 % (12/12) ; domaine entier : lignes 99,05 %, branches 98,78 %.
- Mutation de `crates/domain/src/writing.rs` : 19 mutants ; 13 détectés et 6 non compilables à cause des lints (`#[must_use]` et retours constants) ; rejoués avec `--cap-lints true` : 18 détectés, 1 non viable (`Some(Default::default())` : `TextToWrite` n'a pas de valeur par défaut). Aucun survivant.

Choix du développeur (détails tranchés) :
- Tests dans un nouveau binaire de test `crates/domain/tests/ecriture/` plutôt que dans `tests/dictee/` : aucune ligne partagée avec la branche `dictee`, qui modifie encore ce dossier.
- `WRITE_TIMEOUT` n'est pas encore écrit : il n'a d'usage qu'avec l'échéance de l'écriture (étape 2), où il sera testé.
- `RecognizedText::is_empty` est laissé tel quel : son retrait éventuel suit le branchement de `Dictation::stop` (étape 2).

### Étape 2 (partielle), 07/12/2026

Commit `db84381` (`feat(domain): write the prepared text, nothing when blank at stop`). Tests et code dans le même commit (rouges vus avant le code, non commités seuls : accord de la session principale). Tests dans `crates/domain/tests/ecriture/arret.rs`.

| Exigence / critère / règle | État | Prouvé par |
|---|---|---|
| dictee.ecrire.espace-finale (appui de niveau 1) | ✅ fait ; niveau 2 explicite (deux dictées) à l'étape 3, niveau 3 à l'étape 6 | `arret::stopping_writes_the_recognized_text_followed_by_one_space` ; rouge vu : `left: ["Bonjour.", "Merci."]`, `right: ["Bonjour. ", "Merci. "]` |
| dictee.rien-si-vide.seulement-des-caracteres-de-controle (arrêt) | ✅ fait | `arret::stopping_with_control_characters_only_writes_nothing` ; rouge vu : `left: ["\0\u{1b}"]`, `right: []` (l'ancien « vide » de `RecognizedText` comptait les caractères de contrôle comme du texte) |
| dictee.rien-si-vide.aucune-parole (arrêt) | ✅ fait | `arret::stopping_without_any_recognized_text_writes_nothing` ; **vert dès son écriture** (comportement déjà là avant le branchement) |
| dictee.rien-si-vide.seulement-des-espaces (arrêt) | ✅ fait | `arret::stopping_with_spaces_only_writes_nothing` ; **vert dès son écriture**, même raison |
| dictee.rien-si-vide.espaces-insecables (arrêt) | ✅ fait | `arret::stopping_with_no_break_spaces_only_writes_nothing` ; **vert dès son écriture** : U+00A0 et U+202F sont des blancs pour l'ancien « vide » aussi |
| ecriture.rien-si-texte-vide, ecriture.espace-finale (branchement à l'arrêt) | ✅ fait | mêmes tests ; `Dictation::stop` n'appelle plus que `TextToWrite::from_recognized` |

Tests existants mis à jour (attendu tiré de `dictee.ecrire.espace-finale` : « X est écrit » veut dire « X suivi de cette espace ») : domaine (`dictee/` : arrêt du moteur, démarrer et arrêter, silence, propriété « au plus un `Write` par session » gardée), cas d'usage (`dicter/` : constante `BONJOUR_WRITTEN` = « Bonjour. » suivi d'une espace, textes longs et Unicode suivis d'une espace), infrastructure (`moteur/lignes.rs`). Aide `to_write` des tests de la dictée : vérifie que le texte attendu est déjà prêt pour la frappe, pour ne pas recalculer l'attendu.

Test retiré : `texte_reconnu::a_text_with_words_is_not_empty_and_one_with_spaces_only_is` et une assertion `is_empty` : la méthode `RecognizedText::is_empty` est retirée (plan technique : une seule définition du « vide » pour l'écriture) ; le comportement est porté et prouvé par `TextToWrite::from_recognized` (tests de l'étape 1 et de `arret.rs`).

Mesures (07/12/2026) :
- Barrière `scripts/ci.sh` verte au commit `db84381`.
- Couverture du domaine : `dictation.rs` lignes 98,39 %, branches 97,73 % ; `writing.rs` 100 % / 100 % ; domaine entier lignes 99,05 %, branches 98,75 % (étape 1 : 99,05 % / 98,78 % ; l'écart de branches vient du retrait de `is_empty`, aucune branche découverte ajoutée).
- Mutation du diff de `crates/domain/src` (`cargo mutants --in-diff`) : 2 mutants, 1 détecté, 1 non viable ; aucun survivant.

Choix du développeur :
- Le cas d'usage passe `TextToWrite::into_string()` au port `TextWriter`, qui reçoit encore une chaîne : le changement du port (`TextToWrite`, `WriteDone` avec résultat) est à l'étape 3. Seule ligne de code touchée hors du domaine.
- `is_speech` reste la règle du silence, inchangée (plan) : « \0\x1b » compte toujours comme parole pour le délai de silence, mais n'est plus écrit.

**Écart signalé — reste de l'étape 2 non fait :** `Notice::{SecureInputRefused, WriteFailed}` ne peuvent pas être ajoutés sans toucher la crate `macos` : `presentation::notice_text` fait une correspondance exhaustive sur `Notice` (la compilation de l'espace de travail casserait), et chaque `Notice` y demande une clé `TextKey` et ses six catalogues. Consigne reçue : ne pas toucher `macos` pendant que `dictee` y code. Sans ces deux messages, `written(_, outcome, _)`, l'échéance `WRITE_TIMEOUT` (même effet qu'un échec) et `Writing { since }` ne peuvent pas être codés sans montrer un échec en silence ; rien n'en est donc écrit. À décider par la session principale : (a) ajouter maintenant dans `macos` les deux bras de `notice_text`, deux `TextKey` et leurs textes dans les six catalogues (petit changement, conflit possible avec `dictee`) ; ou (b) faire ce reste juste avant l'étape 3, une fois `dictee` stable dans `macos`.

### Étape 4 — contrat et adaptateurs sans Mac, 07/12/2026

Commit `feat(infrastructure): send typing commands to vox-clavier and read secure input` (tests et code ensemble : rouges vus avant le code, non commités seuls, accord de la session principale). Tests dans `crates/infrastructure/tests/clavier/` : `contrat_frappe.rs`, `lien.rs`, `ecrivain.rs` (faux `vox-clavier` en `/bin/sh`), `saisie_securisee.rs`, `presse_papiers.rs`, ajouts à `lignes.rs` ; appuis communs dans `support.rs`. Aucun critère propre (appuis des critères de l'étape 6).

| Exigence / critère / règle | État | Prouvé par |
|---|---|---|
| Commande `type` reçue telle quelle (accents, guillemets, émoji, 2 000 caractères) ; numéros à partir de 1 | ✅ | `lien::the_type_command_is_sent_with_the_text_as_is_and_numbers_from_one`, `ecrivain::the_text_reaches_the_program_as_is_and_its_reply_ends_the_writing` ; rouge vu : `une ligne envoyée: Disconnected` (rien n'était envoyé) |
| Réponse `typed` → fin de l'écriture une fois, avec son résultat (`written`, `secure-input`) ; réponse inconnue ou répétée sans effet | ✅ | `lien::the_reply_of_the_program_gives_the_outcome_once`, `lien::a_reply_to_an_unknown_number_changes_nothing`, `ecrivain::the_secure_input_reply_of_the_program_is_given_back`, `lignes::a_typed_reply_completes_its_writing_and_never_reaches_the_shortcut` ; rouge vu : `un résultat: Disconnected` (fin d'écriture jetée sans être appelée) |
| Programme terminé avec une écriture en attente → `Failed`, et les suivantes aussi | ✅ | `lien::the_end_of_the_program_fails_its_pending_writes_and_the_next_ones`, `ecrivain::a_program_that_ends_with_a_pending_writing_fails_it_and_the_next_ones`, `lignes::the_end_of_the_lines_fails_the_pending_writings_before_stopping` ; rouge vu : `left: Err(Disconnected)`, `right: Ok(Failed)` |
| Programme relancé : fin ou réponse de l'ancien lancement sans effet sur le nouveau | ✅ | `lien::the_end_or_a_reply_of_a_previous_program_does_not_touch_the_new_one` ; rouge vu : `left: Generation(0)`, `right: Generation(0)` (une seule génération) |
| Écriture sans programme, ou après détachement → `Failed` aussitôt, rien d'envoyé | ✅ | `lien::writing_without_a_program_fails_at_once`, `lien::writing_after_detach_fails_and_sends_nothing`, `ecrivain::writing_before_the_program_is_started_fails` ; rouge vu : `left: Err(Disconnected)`, `right: Ok(Failed)` |
| Commande de plus de 1 Mio → `Failed` sans envoi ; à 1 Mio exactement, envoyée | ✅ | `lien::a_command_of_the_limit_is_sent_and_one_byte_more_fails_without_sending` ; rouge vu : `left: Err(Disconnected)`, `right: Ok(Failed)` |
| Tuyau qui refuse la commande → `Failed` | ✅ | `lien::a_command_the_pipe_refuses_fails` ; rouge vu : `un résultat: Disconnected` |
| `write` rend la main avant toute réponse, et avant que le programme lise la ligne | ✅ | `lien::writing_returns_before_the_program_accepts_the_line` (rouge vu : `l'envoi attend: SendError`), `ecrivain::writing_returns_before_a_program_that_reads_nothing_and_stopping_fails_it` (512 Kio vers un programme qui ne lit rien) |
| Les lignes `typed` n'atteignent jamais le raccourci | ✅ | `ecrivain::typed_replies_never_reach_the_shortcut`, `lignes::a_typed_reply_completes_its_writing_and_never_reaches_the_shortcut` |
| `secure-input` actif, inactif, première ligne seule, illisible, programme absent | ✅ | `saisie_securisee::*` ; rouge vu : `left: Inactive`, `right: Unreadable` (premier état qui rendait toujours `Inactive`) ; `an_inactive_secure_input_is_read_as_inactive` vert dès son écriture pour la même raison |
| Programme muet tué à 1 s → `Unreadable` | ✅ | `saisie_securisee::a_silent_program_is_killed_after_one_second_and_unreadable` (horloge réelle bornée : entre 1 s et 3 s ; processus vérifié tué) ; rouge vu : `left: Inactive`, `right: Unreadable` |
| Contrat : `typed`, `secure-input`, commande `type` (mots du contrat, champs au mauvais type illisibles) | ✅ | `contrat_frappe::*` ; **verts dès leur écriture** : les types du contrat (données seules) ont été écrits avant leurs tests |
| ecriture.sans-presse-papiers (garde statique) | ✅ garde ; preuves de niveau 3 à l'étape 6 | `presse_papiers::the_typing_program_never_names_the_clipboard` ; **vert dès son écriture** (`vox-clavier.swift` ne touche pas le presse-papiers) |

Mesures (07/12/2026) :
- Barrière `scripts/ci.sh` verte avant le commit.
- Couverture : `link.rs` lignes 90,6 %, branches 90,0 % ; `reader.rs` 100 % / 100 % ; `contract.rs` 100 % / 100 % ; `swift_secure_input.rs` 93,2 % / 100 % ; `swift_text_writer.rs` 100 % ; `swift_keyboard.rs` 93,3 % / 85,7 % ; infrastructure entière lignes 95,1 % (523/550), branches 92,0 % (81/88).
- Six passages de suite de `tests/clavier` (60 tests, 61 avec celui de la vue de débogage) : aucun échec intermittent ; durée 1,3 à 1,6 s (le test du programme muet fait 1 s).
- Mutation des six fichiers touchés de `crates/infrastructure/src/keyboard/` (`cargo mutants --file …`, 66 mutants) : premier passage 21 détectés, 1 survivant, 44 non compilables (lints) ; rejoués avec `--cap-lints true` : 39 détectés, 1 par délai dépassé (boucle sans fin, compté détecté), 24 non viables (valeurs par défaut de types qui n'en ont pas), 2 survivants :
  - `LinkState` : vue de débogage vide → traité : `lien::the_debug_view_counts_the_pending_writings_and_never_shows_the_text` (vue qui compte les attentes et ne montre jamais le texte) ; mutant rejoué à la main, détecté ;
  - `SwiftKeyboard::stop`, `waited < EXIT_TIMEOUT` → `<=` (code d'avant ce changement) : équivalent à 10 ms près (une vérification de plus avant la fin forcée), non traité ; noté pour la suite.

Choix du développeur (détails tranchés) :
- **Ports pas encore branchés** (dépendance à l'étape 3, consigne : ne toucher ni la machine d'états ni `macos`, ni le port `TextWriter` encore utilisé par `Dictate`) : `SwiftTextWriter::write(&self, TextToWrite, TypingDone)` et `SwiftSecureInput::read(&self) -> SecureInput` sont des méthodes propres. `TypingDone` (`Box<dyn FnOnce(WriteOutcome) + Send>`, dans `keyboard::link`) a exactement la forme prévue pour le nouveau `WriteDone` du port. À l'étape 3 : `WriteDone` prend cette forme, `SecureInputState` est ajouté aux ports, puis `impl TextWriter for SwiftTextWriter` et `impl SecureInputState for SwiftSecureInput` délèguent à ces méthodes, et `TypingDone` est remplacé par `WriteDone`.
- `KeyboardLink::attach` reçoit toute entrée qui s'écrit (`impl Write + Send`), pas seulement `ChildStdin` : les tests du lien emploient des entrées en mémoire (lente, fermée, qui transmet). Un fil d'envoi par lancement possède l'entrée ; détacher ferme l'entrée une fois les commandes déjà confiées envoyées. `SwiftKeyboard::stop` détache au lieu de fermer l'entrée lui-même (fermeture un peu différée, toujours bornée par `EXIT_TIMEOUT` puis la fin forcée).
- Une réponse n'est prise que si elle vient du lancement qui a reçu la commande (numéro et génération) ; numéros uniques pour toute la vie du lien. Une commande refusée (trop longue, sans programme) ne consomme pas de numéro.
- Fin d'un lancement (`fail_generation`) : détache aussi ce lancement s'il est le lancement en cours, pour que les écritures suivantes échouent aussitôt au lieu d'aller dans un tuyau fermé.
- `read_signals` arrêté parce que personne n'écoute plus les signaux du clavier : les écritures en attente de ce lancement échouent aussi (plus rien ne lira leur réponse). Cas de l'arrêt de l'application seulement.
- Programme qui finit avant « prêt », ou « prêt » trop tardif : les écritures confiées pendant l'attente échouent (`fail_generation` dans le fil de lecture, détachement dans `start`).
- `SwiftSecureInput` : programme toujours tué et attendu après la réponse (il n'a plus rien à dire) ; seule la première ligne compte ; ligne bornée à 1 024 octets ; code de sortie ignoré, seule la ligne fait foi.

**Écart signalé — `vox-clavier.swift` non modifié à cette étape** : la commande `type`, la frappe par morceaux, la garde de la saisie sécurisée et l'argument `secure-input` ne se prouvent qu'au niveau 3 (événements réels, saisie sécurisée réelle) ; les écrire ici ferait du code sans test rouge. Ils sont faits à l'étape 6, avec leurs tests. D'ici là, le vrai `vox-clavier` ignore les commandes `type` (il lit son entrée jusqu'à la fin sans l'interpréter) : une écriture réelle resterait sans réponse jusqu'au délai de 30 s ; rien n'est branché dans `app` avant l'étape 7. `SwiftSecureInput::vox_clavier()` n'est pas testé à la barrière (le vrai programme installe l'écoute du clavier) : prouvé au niveau 3 (`etat-lu`).

### Étape 6 — frappe réelle, 07/12/2026

Commit `feat(infrastructure): type the text and read secure input in vox-clavier` (tests et code ensemble). Tests de niveau 3 dans `crates/infrastructure/tests/mac/ecriture.rs` (`#[ignore = "mac: …"]`) : **écrits, non joués** ; le lanceur de tests n'est pas autorisé pour l'accessibilité, et la consigne interdit toute demande d'autorisation à l'écran et toute frappe simulée. Aucun rouge n'a donc été vu pour eux.

| Exigence / critère / règle | État | Prouvé par |
|---|---|---|
| dictee.ecrire.caracteres | écrit, non joué | `ecriture::accents_quotes_and_emoji_reach_the_target_exactly` |
| dictee.ecrire.espace-finale (partie 3) | écrit, non joué | `ecriture::two_successive_writings_give_one_space_between_and_one_at_the_end` |
| dictee.ecrire.retour-a-la-ligne (partie 3) | écrit, non joué | `ecriture::a_line_break_reaches_the_target_as_a_space_without_any_return_key` |
| dictee.ecrire.presse-papiers-intact | écrit, non joué | `ecriture::the_clipboard_still_holds_its_text_after_a_writing` |
| dictee.ecrire.presse-papiers-temoin | écrit, non joué | `ecriture::the_witness_text_stays_exactly_in_the_clipboard_after_each_of_three_writings` |
| dictee.ecrire.sans-champ-qui-a-le-focus | écrit, non joué | `ecriture::the_typing_is_sent_even_without_a_focused_field` (résultat `Written` : aucun message côté domaine) |
| dictee.ecrire.selection-remplacee | écrit, non joué | `ecriture::the_typing_replaces_the_selection` |
| dictee.ecrire.long | écrit, non joué | `ecriture::two_thousand_characters_reach_the_target_in_order` (texte de 2 000 points de code produit par le test : le texte de l'essai du 07/12/2026 n'est pas dans le dépôt) |
| dictee.ecrire.frappe-pendant-l-ecriture | écrit, non joué | `ecriture::a_key_typed_during_the_writing_is_not_blocked` (« x » simulé dès que l'écoute voit la première touche tapée) |
| dictee.ecrire.graphemes-composes | écrit, non joué | `ecriture::composed_graphemes_reach_the_target_unchanged` |
| dictee.ecrire.emoji-a-cheval | écrit, non joué | `ecriture::emoji_at_every_chunk_position_are_never_cut` (second texte : « a » + le premier, 2 001 caractères) |
| dictee.ecrire.disposition-du-clavier | écrit, non joué | `ecriture::the_typing_does_not_depend_on_the_keyboard_layout` |
| dictee.ecrire.touche-de-modification-tenue | écrit, non joué | `ecriture::a_held_modifier_never_applies_to_the_typing` |
| dictee.ecrire.presse-papiers-riche | écrit, non joué | `ecriture::a_rich_clipboard_keeps_its_types_order_bytes_and_change_count` |
| dictee.ecrire.presse-papiers-vide | écrit, non joué | `ecriture::an_empty_clipboard_stays_empty_with_the_same_change_count` |
| dictee.ecrire.programme-du-clavier-absent | partie adaptateur écrite, non jouée | `ecriture::a_killed_typing_program_fails_the_writing_and_types_nothing` ; repos, message et application qui tourne : après l'étape 3 |
| dictee.refuser-en-saisie-securisee.mot-de-passe (partie 3), .champ-reste-vide | partie adaptateur écrite, non jouée | `ecriture::a_password_field_is_read_as_secure_input_and_nothing_is_typed_in_it` (état lu `Active`, garde de `vox-clavier`, champ vide, aucune frappe reçue, presse-papiers inchangé) ; écrivain jamais appelé et message : étape 3 |
| dictee.refuser-en-saisie-securisee.tenue-par-une-autre-application | partie adaptateur écrite, non jouée | `ecriture::a_secure_input_held_by_another_program_blocks_the_typing` ; message : étape 3 |
| Contrat `vox-clavier secure-input` (sans autorisation) | ✅ fait | `saisie_securisee::the_real_vox_clavier_answers_the_secure_input_state_by_the_contract` ; **rouge non joué** : avant le changement, le programme installait l'écoute du clavier pour tout argument, ce qui peut faire apparaître une demande d'autorisation ; vert vu après le code |
| ecriture.sans-presse-papiers | garde statique verte ; preuves de niveau 3 écrites, non jouées | `presse_papiers::the_typing_program_never_names_the_clipboard` et les quatre tests `presse-papiers-*` |

Appuis de test ajoutés : `cible.swift` (formes texte, sélection, sans focus, mot de passe ; relevé des frappes, des touches Entrée et des raccourcis, écrit dans un fifo à la touche F19), `vox-simulateur.swift` (arguments passés à la cible, touche de relevé, presse-papiers posé et relevé, disposition du clavier ; presse-papiers, disposition et touches tenues remis à la fin, même après un refus), `vox-saisie-securisee.swift` (saisie sécurisée tenue sans être au premier plan), construit par `build.rs` (`VOX_SAISIE_SECURISEE`). Les quatre programmes Swift compilent ; `vox-clavier secure-input` lancé à la main répond `{"active":false,"type":"secure-input"}`, code 0.

Mesures (07/12/2026) :
- Barrière `scripts/ci.sh` verte avant le commit ; `tests/clavier` : 62 tests verts ; `tests/mac` : 32 tests compilés, tous non exécutés (marqués `mac: …`).
- Mutation : `cargo mutants --in-diff` sur le diff de l'étape : aucun mutant (le diff ne touche aucun code Rust de `src/` : programmes Swift, `build.rs`, tests). Aucun survivant.
- Couverture : inchangée (aucun code Rust de `src/` modifié).

Choix du développeur (détails tranchés) :
- `CHUNK_PAUSE` = 10 ms, valeur de départ non mesurée (environ 100 morceaux pour 2 000 caractères, soit environ 1 s, proche de l'essai à 1,2 s) ; à fixer au premier passage des tests `long`, `emoji-a-cheval` et `frappe-pendant-l-ecriture`, avec la durée mesurée.
- Fin de l'entrée de `vox-clavier` : sortie immédiate, comme avant ; une frappe en cours est abandonnée (l'application s'arrête). La ligne de plus de 1 Mio est lue en entier puis ignorée (l'application n'en envoie jamais).
- Sorties de `vox-clavier` venues de deux fils (écoute, frappe) : une ligne à la fois (verrou).
- Les événements tapés par `vox-clavier` passent aussi par sa propre écoute du clavier et arrivent à l'application comme des touches (code 0). Sans effet attendu : pendant l'écriture, la dictée ignore le raccourci. Non filtrés, pour garder le contrat « chaque événement transmis » ; à revoir si `dictee.arreter.tapotement-pendant-l-ecriture` (partie 3) montre un effet.
- Relevé de la cible par un fifo dans le dossier temporaire des tests (`CARGO_TARGET_TMPDIR`, dans le projet), écrit quand la cible reçoit la touche F19 postée après la réponse `typed` : la cible a alors reçu tous les morceaux postés avant (même file d'événements), sans attente fixe ni boucle d'interrogation.
- Niveau 3 au niveau des adaptateurs (`SwiftKeyboard`, `SwiftTextWriter`, `SwiftSecureInput`) et non du cas d'usage : le port `TextWriter` n'est pas encore branché sur `SwiftTextWriter` (étape 3). Les parties « message », « repos » et « écrivain jamais appelé » sont à ajouter à ces tests une fois l'étape 3 faite.

**Écarts signalés :**
- Étape 5 (mesure préalable, `etat-lu`) non faite : lanceur de tests non autorisé.
- Tests de niveau 3 de l'étape 6 écrits, jamais joués : leur premier passage peut demander des corrections des appuis de test (forme sans focus, sélection, presse-papiers riche, disposition Dvorak à activer).
- `dictee.arreter.tapotement-pendant-l-ecriture` (partie 3) non écrit : dépend de l'étape 3.

## Rapport de cohérence
- Écarts trouvés : aucun.
- Décisions à valider : aucune.
