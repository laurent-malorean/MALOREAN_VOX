# Tâches — fin-de-dictee

Dossier léger : pas de plan technique ni d'interface. Le test-plan est suivi.

## Tâches
- [x] Ontologie mise à jour (déjà faite par l'architecte avant le développeur ; aucun changement ici)
- [x] Spécification mise à jour (idem ; seules les lignes « Test » / « Couverture » sont régénérées par le contrôle de commit)
- [x] dictee.finir-la-transcription.attend-la-fin (niveau 1+2) : rouge → vert → nettoyage
- [x] dictee.finir-la-transcription.provisoire-puis-programme-termine (niveau 1+2) : rouge → vert → nettoyage
- [x] dictee.finir-la-transcription.delai (niveau 1+2) : rouge → vert → nettoyage
- [x] dictee.finir-la-transcription.silence (niveau 1+2) : rouge → vert → nettoyage
- [x] dictee.finir-la-transcription.vide (niveau 1) : rouge → vert → nettoyage
- [x] dictee.finir-la-transcription.demandes-pendant-la-fin (niveau 1+2) : rouge → vert → nettoyage
- [x] dictee.finir-la-transcription.autre-dictee-ignoree (niveau 1) : rouge → vert → nettoyage
- [x] dictee.finir-la-transcription.pas-d-attente-avant-l-ecoute (niveau 1) : rouge → vert → nettoyage
- [x] dictee.finir-la-transcription.echec-du-moteur (niveau 1+2) : rouge → vert → nettoyage
- [x] dictee.finir-la-transcription.delai-limite (niveau 1+2) : rouge → vert → nettoyage
- [x] dictee.finir-la-transcription.apres-le-delai-ignore (niveau 2) : rouge → vert → nettoyage
- [x] dictee.finir-la-transcription.fin-et-delai-simultanes (niveau 1+2) : rouge → vert → nettoyage
- [x] dictee.finir-la-transcription.evenements-sans-effet (niveau 1+2) : rouge → vert → nettoyage
- [x] dictee.finir-la-transcription.provisoire-remplace-pendant-la-fin (niveau 1) : rouge → vert → nettoyage
- [x] dictee.finir-la-transcription.jonction-et-unicode (niveau 1+2) : rouge → vert → nettoyage
- [x] dictee.finir-la-transcription.raccourci-et-menu-ignores (niveau 2 (+1)) : rouge → vert → nettoyage
- [x] dictee.finir-la-transcription.reglages-honores (niveau 2 (+1)) : rouge → vert → nettoyage
- [x] dictee.finir-la-transcription.quitter-moteur-muet (niveau 1+2) : rouge → vert → nettoyage
- [x] dictee.finir-la-transcription.quitter-texte-vide (niveau 1+2) : rouge → vert → nettoyage
- [x] dictee.finir-la-transcription.icone (niveau 2 (+1)) : rouge → vert → nettoyage
- [x] dictee.finir-la-transcription.nouvelle-dictee-apres-la-fin (niveau 2) : rouge → vert → nettoyage
- [x] dictee.finir-la-transcription.moteur-finit-apres-l-ordre (niveau 3) : test écrit, compile, non joué
- [x] dictee.finir-la-transcription.dernier-mot-ecrit (niveau 4) : test écrit, compile, non joué
- [x] dictee.refuser-en-saisie-securisee.activee-pendant-la-fin-de-l-ecoute (niveau 2) : rouge → vert → nettoyage
- [x] Tests existants adaptés aux critères repassés en ❌ : dictee.arreter.raccourci, dictee.arreter.menu, dictee.arreter.arret-simultane, dictee.arreter.evenement-tardif, dictee.arreter-au-silence.arret-simultane (niveau 2), et les tests de niveau 1 / 2 qui supposaient l'écriture au moment de l'ordre d'arrêt
- [x] Suite complète, couverture au-dessus des seuils ; mutation du fichier modifié (voir le bilan)

## Bilan

| Exigence / critère / règle | État | Prouvé par |
|---|---|---|
| dictee.finir-la-transcription.attend-la-fin | ✅ fait | fin_de_l_ecoute.rs (domaine : the_stop_order_goes_out_at_once...; cas d'usage : the_stop_order_and_the_end_beep_come_at_the_tap...) |
| dictee.finir-la-transcription.provisoire-puis-programme-termine | ✅ fait | fin_de_l_ecoute.rs (domaine et cas d'usage : a_provisional_text_then_the_closed_output...) |
| dictee.finir-la-transcription.delai | ✅ fait | fin_de_l_ecoute.rs (domaine : nothing_arrives_the_text_known_at_two_seconds...; cas d'usage : a_mute_engine_is_waited_for_two_seconds... et the_dictation_thread_wakes_up_at_the_delay...) |
| dictee.finir-la-transcription.silence | ✅ fait | fin_de_l_ecoute.rs (the_silence_stop_waits_for_the_end_event_too ; the_silence_stop_writes_at_the_end_event_not_before) |
| dictee.finir-la-transcription.vide | ✅ fait | domain fin_de_l_ecoute.rs (without_any_text..., a_text_of_spaces_only...) |
| dictee.finir-la-transcription.demandes-pendant-la-fin | ✅ fait | fin_de_l_ecoute.rs (domaine et cas d'usage) |
| dictee.finir-la-transcription.autre-dictee-ignoree | ✅ fait | domain fin_de_l_ecoute.rs |
| dictee.finir-la-transcription.pas-d-attente-avant-l-ecoute | ✅ fait | domain fin_de_l_ecoute.rs (stopping_before_the_listening_does_not_wait_for_anything) |
| dictee.finir-la-transcription.echec-du-moteur | ✅ fait | fin_de_l_ecoute.rs (domaine et cas d'usage) |
| dictee.finir-la-transcription.delai-limite | ✅ fait | fin_de_l_ecoute.rs (domaine et cas d'usage) |
| dictee.finir-la-transcription.apres-le-delai-ignore | ✅ fait | application fin_de_l_ecoute.rs (what_a_late_engine_sends_after_the_delay...) ; le domaine l'appuie aussi (what_the_engine_sends_after_the_delay_is_ignored) |
| dictee.finir-la-transcription.fin-et-delai-simultanes | ✅ fait | fin_de_l_ecoute.rs (domaine : les deux ordres ; cas d'usage) |
| dictee.finir-la-transcription.evenements-sans-effet | ✅ fait | fin_de_l_ecoute.rs (la ligne illisible est écartée par l'adaptateur avant le domaine, jamais un signal : prouvée par `an_illegible_line_is_ignored_and_the_dictation_goes_on` et `unexpected_lines_are_ignored_like_illegible_lines`, crates/infrastructure/tests/moteur/lignes.rs) |
| dictee.finir-la-transcription.provisoire-remplace-pendant-la-fin | ✅ fait | domain fin_de_l_ecoute.rs |
| dictee.finir-la-transcription.jonction-et-unicode | ✅ fait | fin_de_l_ecoute.rs (domaine et cas d'usage) |
| dictee.finir-la-transcription.raccourci-et-menu-ignores | ✅ fait | application fin_de_l_ecoute.rs (a_shortcut_tap_and_the_menu_stop...) ; domaine : demandes ignorées |
| dictee.finir-la-transcription.reglages-honores | ✅ fait | fin_de_l_ecoute.rs (the_settings_are_opened_during_the_end...) |
| dictee.finir-la-transcription.quitter-moteur-muet | ✅ fait | fin_de_l_ecoute.rs (a_quit_during_a_mute_engine... / ...writes_at_the_delay_then_quits_once) |
| dictee.finir-la-transcription.quitter-texte-vide | ✅ fait | fin_de_l_ecoute.rs |
| dictee.finir-la-transcription.icone | ✅ fait | application fin_de_l_ecoute.rs (the_icon_is_busy_during_the_end...) |
| dictee.finir-la-transcription.nouvelle-dictee-apres-la-fin | ✅ fait | application fin_de_l_ecoute.rs (the_late_events_of_the_previous_dictation...) |
| dictee.finir-la-transcription.moteur-finit-apres-l-ordre | ⚠ écrit, non joué (lanceur non autorisé) | crates/infrastructure/tests/mac/moteur.rs, `#[ignore = "mac: …"]`, écrit et compile, non joué |
| dictee.finir-la-transcription.dernier-mot-ecrit | ⚠ écrit, non joué (lanceur non autorisé) | crates/infrastructure/tests/mac/bout_en_bout.rs, `#[ignore = "mac: …"]`, écrit et compile, non joué |
| dictee.refuser-en-saisie-securisee.activee-pendant-la-fin-de-l-ecoute | ✅ fait | application fin_de_l_ecoute.rs (a_secure_input_turned_on_during_the_end_is_read_at_the_writing) |
| dictee.arreter.raccourci | ✅ fait | application arreter.rs (adapté : panneau caché au tapotement, écriture après « fin ») ; niveau 4 bout_en_bout.rs (attend déjà la fin de l'écriture, inchangé) |
| dictee.arreter.menu | ✅ fait | application arreter.rs (adapté) |
| dictee.arreter.arret-simultane | ✅ fait | application arreter.rs (adapté : un seul ordre d'arrêt vérifié à 10 ms) |
| dictee.arreter.evenement-tardif | ✅ fait | application arreter.rs (adapté : « Merci. » après « fin » ignoré, un seul bip de fin) |
| dictee.arreter-au-silence.arret-simultane | ✅ fait | application arreter.rs (adapté) |
| dictee.arreter-au-silence.trente-secondes | ✅ fait | domain silence.rs (adapté : ordre d'arrêt puis écriture à « fin ») |
| règle dictee.arret-attend-la-transcription | ✅ fait | `domain::dictation::Dictation` (`Finishing`, `FINISHING_TIMEOUT`, `EndCause::waits_for_transcription`) ; tests ci-dessus |
| règle dictee.tout-arret-ecrit | ✅ fait | arrêt du moteur pendant l'écoute inchangé (domain fin_de_l_ecoute.rs, the_engine_stopping_by_itself...) ; chemins arrêt demandé et silence écrivent à la fin de l'écoute ; propriété domain proprietes.rs adaptée |

## Preuve du rouge (par critère)

Le contrôle de commit (`scripts/ci.sh`, hook git) joue les tests : un test rouge ne peut pas être commité sans contourner un contrôle. Les tests et le code sont donc dans le même commit (`04e2811`, domaine et cas d'usage ; `c714327`, niveaux 3 et 4). L'avertissement « premier commit d'un test contient aussi du code » n'est pas levé par le contrôle. Le rouge a été vu avant le code, hors commit :
- Domaine : variante `Finishing` et `FINISHING_TIMEOUT` ajoutées d'abord seules (aucun état n'y menait), puis `fin_de_l_ecoute.rs` lancé : échecs sur le comportement, par exemple `a_failure_of_the_engine_writes_at_once_without_message` : `left: []  right: [Write(SessionId(1), TextToWrite("Bonjour. "))]` ; `nothing_arrives_the_text_known_at_two_seconds_is_written` : `left: Some(Moment(40000))  right: Some(Moment(12000))` (échéance du silence, pas de celle de la fin de l'écoute) ; `stopping_from_the_menu_also_waits_for_the_end_event` : l'ordre d'arrêt contenait déjà `Write`. Passaient déjà au squelette (comportement qui ne dépend pas de la nouvelle étape, tests de non-régression) : `a_quit_without_any_text_ends_the_application_after_the_end_event_and_writes_nothing`, `no_notice_is_ever_shown_by_a_requested_stop`, `stopping_before_the_listening_does_not_wait_for_anything`.
- Cas d'usage : tests écrits, puis la décision `EndCause::waits_for_transcription` neutralisée (`false && …`, ancien comportement) : 14 échecs vus, par exemple `a_mute_engine_is_waited_for_two_seconds…` : `left: None  right: Some(Moment(12000))` ; `a_shortcut_tap_and_the_menu_stop_during_the_end_are_ignored` : `left: 2  right: 1` (deux ordres d'arrêt) ; `the_writer_receives_the_join_and_the_unicode…` : `left: ["Bonjour. "]  right: ["Bonjour. cafe\u{301} 😀 "]` ; `a_secure_input_turned_on_during_the_end…` : `left: 1  right: 0` (lecture de la saisie sécurisée à l'ordre d'arrêt). Passaient aussi avec l'ancien comportement (non-régression, leur contenu est vrai dans les deux) : apres-le-delai-ignore, fin-et-delai-simultanes, echec-du-moteur, reglages-honores, quitter-texte-vide, icone, nouvelle-dictee-apres-la-fin, et la boucle du fil (le réveil à l'échéance : le fil ne dort pas, car `Dictate::deadline` reprend l'échéance du domaine ; aucun code du cas d'usage n'a changé).

## Couverture et mutation
- Couverture mesurée (`cargo llvm-cov nextest --workspace --branch`) : code métier (domaine et cas d'usage) lignes 99,57 % (1841/1849), branches 98,81 % (249/252) ; reste du code lignes 97,12 %, branches 85,98 % (seuils 90 % et 80 %). `crates/domain/src/dictation.rs` : lignes 98,29 %, branches 96,67 % ; `crates/application/src/dictate.rs` : 100 %. Lignes non couvertes du fichier : le `Default` de `Dictation` et le retour de garde de `Dictation::finish` hors `Finishing` (inatteignable depuis les points d'entrée).
- Mutation de `crates/domain/src/dictation.rs` (`cargo mutants`, nextest) : 87 mutants détectés, 0 survivant, 7 non viables. Aucun survivant à traiter.
- Barrière `scripts/ci.sh` verte aux deux commits.

## Rapport de cohérence
- Écarts trouvés :
  - [évolution voulue, à ranger] `DictationState::Finishing` porte aussi `quit_after: bool` (« Quitter » choisi pendant la fin de l'écoute). L'ontologie liste les états sans `FinishingBeforeQuit` ni ce champ : le champ évite un état de plus. À reporter dans l'ontologie (pas modifiée par le développeur).
  - [doute] Critère « evenements-sans-effet » : « ligne illisible » n'est pas un signal du domaine (l'adaptateur la jette, `read_engine`) : couverte par les tests existants de l'adaptateur, pas par un test de la fin de l'écoute.
  - [doute] `dernier-mot-ecrit` (niveau 4) : « 2 s au plus après le tapotement » mesuré avec une marge de 1 s (`MEASURE_MARGIN`) : le tapotement est simulé par un autre programme et l'écran lu par l'accessibilité ; la règle (2 s après l'ordre d'arrêt) est prouvée au niveau 2 à la milliseconde. À confirmer au test final.
  - [doute] Niveau 3 `moteur-finit-apres-l-ordre` : la file est vidée juste avant l'ordre d'arrêt pour ne compter que les textes venus après ; fenêtre de course de quelques microsecondes.
  - Niveaux 3 et 4 écrits, compilent, non joués (pas d'autorisation du lanceur).
- Décisions à valider : aucune nouvelle ; l'ordre des effets de l'arrêt demandé est : ordre d'arrêt, panneau caché, bip de fin, `Ended(cause)` à l'ordre ; l'écriture (ou l'icône au repos) vient à la fin de l'écoute.
