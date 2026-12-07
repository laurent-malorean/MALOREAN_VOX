# Tâches — raccourci-de-dictee

## Tâches
- [x] Ontologie mise à jour (sans objet : aucun mot nouveau, l'ontologie porte déjà `ShortcutDetector` et les trois formes)
- [x] Spécification mise à jour (sans objet : aucune exigence ni critère changé)
- [x] `raccourci.tapoter.rapide` : rouge → vert → nettoyage
- [x] `raccourci.tapoter.trop-long` : rouge → vert → nettoyage
- [x] `raccourci.tapoter.combinaison` : rouge → vert → nettoyage
- [x] `raccourci.tapoter.autre-cote` : rouge → vert → nettoyage
- [x] `raccourci.tapoter.limite-500` : rouge → vert → nettoyage
- [x] `raccourci.tapoter.limite-501` : rouge → vert → nettoyage
- [x] `raccourci.tapoter.autre-modificateur` : rouge → vert → nettoyage
- [x] `raccourci.tapoter.autre-touche-seule` : rouge → vert → nettoyage
- [ ] `raccourci.tapoter.chaque-touche-seule` : rouge → vert → nettoyage (niveau 3 écrit, non joué)
- [x] `raccourci.tapoter.modificateur-deja-presse` : rouge → vert → nettoyage
- [x] `raccourci.tapoter.touche-relachee-pendant` : rouge → vert → nettoyage
- [x] `raccourci.tapoter.touche-repetee-pendant` : rouge → vert → nettoyage
- [x] `raccourci.tapoter.deux-tapotements` : rouge → vert → nettoyage
- [x] `raccourci.tapoter.apres-combinaison` : rouge → vert → nettoyage
- [x] `raccourci.tapoter.zero-ms` : rouge → vert → nettoyage
- [x] `raccourci.tapoter.relachement-sans-pression` : rouge → vert → nettoyage
- [x] `raccourci.tapoter.reception-tardive` : rouge → vert → nettoyage
- [x] `raccourci.tapoter.reception-groupee` : rouge → vert → nettoyage
- [x] `raccourci.tapoter.verrouillage-majuscules` : rouge → vert → nettoyage
- [x] `raccourci.tapoter.message-illisible` : rouge → vert → nettoyage
- [x] `raccourci.tapoter.ecoute-relancee` : rouge → vert → nettoyage
- [x] `raccourci.tapoter.relances-limitees` : rouge → vert → nettoyage
- [x] `raccourci.ignorer-la-repetition.maintien` : rouge → vert → nettoyage
- [x] `raccourci.ignorer-la-repetition.combinaison` : rouge → vert → nettoyage
- [x] `raccourci.ignorer-la-repetition.nouvelle-pression` : rouge → vert → nettoyage
- [x] `raccourci.ignorer-la-repetition.represser-la-touche` : rouge → vert → nettoyage
- [x] `raccourci.ignorer-la-repetition.modificateur-relache-puis-repris` : rouge → vert → nettoyage
- [x] `raccourci.ignorer-la-repetition.repetition-sans-pression` : rouge → vert → nettoyage
- [x] `raccourci.ignorer-la-repetition.a-la-pression` : rouge → vert → nettoyage
- [x] `raccourci.reconnaitre-exactement.modificateur-en-trop` : rouge → vert → nettoyage
- [x] `raccourci.reconnaitre-exactement.modificateur-en-moins` : rouge → vert → nettoyage
- [x] `raccourci.reconnaitre-exactement.tous-les-ensembles` : rouge → vert → nettoyage
- [x] `raccourci.reconnaitre-exactement.cote-indifferent` : rouge → vert → nettoyage
- [x] `raccourci.reconnaitre-exactement.autre-touche` : rouge → vert → nettoyage
- [x] `raccourci.reconnaitre-exactement.modificateur-tapote` : rouge → vert → nettoyage
- [x] `raccourci.reconnaitre-exactement.touche-de-fonction-seule` : rouge → vert → nettoyage
- [x] `raccourci.reconnaitre-exactement.touche-de-fonction-avec-modificateur` : rouge → vert → nettoyage
- [x] `raccourci.reconnaitre-exactement.touche-de-fonction-avec-fn` : rouge → vert → nettoyage
- [x] `raccourci.reconnaitre-exactement.verrouillage-majuscules` : rouge → vert → nettoyage
- [ ] `raccourci.reconnaitre-exactement.evenements-transmis` : rouge → vert → nettoyage (niveau 3 écrit, non joué)
- [x] règle `tapotement.limite` : rouge → vert → nettoyage
- [x] règle `raccourci.une-pression-une-bascule` : rouge → vert → nettoyage
- [ ] Lanceur de tests et `scripts/ci.sh --fonction` (script et application écrits, commit 093866f ; application à installer et autoriser une fois par l'humain)
- [ ] Suite complète, couverture, mutation au-dessus des seuils (barrière verte ; mutation : domaine 37 détectés sur 37 viables, cas d'usage 7 sur 7 dont 2 par délai dépassé, aucun survivant ; niveau 3 non joué)

## Bilan

| Exigence / critère / règle | État | Prouvé par |
|---|---|---|
| raccourci.tapoter.rapide | ✅ fait (niveau 1) ; ⚠ niveau 3 écrit, non joué | `crates/domain/tests/raccourci/tapoter.rs` `tap_of_right_command_in_100_ms_toggles` ; commit 719702f ; rouge vu : `left: Nothing, right: Toggle` (détecteur qui ne reconnaît rien) ; niveau 3 : `crates/infrastructure/tests/mac/main.rs` `a_simulated_tap_of_right_command_toggles_through_the_use_case` (commit 265171e), non joué : lanceur de tests pas encore autorisé |
| raccourci.tapoter.trop-long | ✅ fait | `crates/domain/tests/raccourci/tapoter.rs` `holding_right_command_600_ms_does_nothing` ; commit 719702f ; rouge vu : `left: Nothing, right: Toggle` (détecteur qui ne reconnaît rien) |
| raccourci.tapoter.combinaison | ✅ fait | `crates/domain/tests/raccourci/tapoter.rs` `right_command_with_c_does_nothing` ; commit 719702f ; rouge vu : `left: Nothing, right: Toggle` (détecteur qui ne reconnaît rien) |
| raccourci.tapoter.autre-cote | ✅ fait | `crates/domain/tests/raccourci/tapoter.rs` `tap_of_left_command_does_nothing` ; commit 719702f ; rouge vu : `left: Nothing, right: Toggle` (détecteur qui ne reconnaît rien) |
| raccourci.tapoter.limite-500 | ✅ fait | `crates/domain/tests/raccourci/tapoter.rs` `tap_of_exactly_500_ms_toggles` ; commit 719702f ; rouge vu : `left: Nothing, right: Toggle` (détecteur qui ne reconnaît rien) |
| raccourci.tapoter.limite-501 | ✅ fait | `crates/domain/tests/raccourci/tapoter.rs` `tap_of_501_ms_does_nothing` ; commit 719702f ; rouge vu : `left: Nothing, right: Toggle` (détecteur qui ne reconnaît rien) |
| raccourci.tapoter.autre-modificateur | ✅ fait | `crates/domain/tests/raccourci/tapoter.rs` `another_modifier_tapped_during_the_tap_does_nothing` ; commit 719702f ; rouge vu : `left: Nothing, right: Toggle` (détecteur qui ne reconnaît rien) |
| raccourci.tapoter.autre-touche-seule | ✅ fait | `crates/domain/tests/raccourci/tapoter.rs` `left_option_shortcut_toggles_on_its_own_tap_only` ; commit 719702f ; rouge vu : `left: Nothing, right: Toggle` (détecteur qui ne reconnaît rien) |
| raccourci.tapoter.chaque-touche-seule | ⚠ écrit, non joué | `crates/infrastructure/tests/mac/main.rs` `each_sided_modifier_toggles_on_its_own_tap_only` (commit 265171e) ; niveau 3 seulement, lanceur de tests pas encore autorisé ; rouge non vu |
| raccourci.tapoter.modificateur-deja-presse | ✅ fait | `crates/domain/tests/raccourci/tapoter.rs` `tap_while_left_shift_is_held_does_nothing` ; commit 719702f ; rouge vu : `left: Nothing, right: Toggle` (détecteur qui ne reconnaît rien) |
| raccourci.tapoter.touche-relachee-pendant | ✅ fait | `crates/domain/tests/raccourci/tapoter.rs` `release_of_a_key_pressed_before_the_tap_does_not_interrupt_it` ; commit 719702f ; rouge vu : `left: Nothing, right: Toggle` (détecteur qui ne reconnaît rien) |
| raccourci.tapoter.touche-repetee-pendant | ✅ fait | `crates/domain/tests/raccourci/tapoter.rs` `repeat_of_a_held_letter_during_the_tap_does_nothing` ; commit 719702f ; rouge vu : `left: Nothing, right: Toggle` (détecteur qui ne reconnaît rien) |
| raccourci.tapoter.deux-tapotements | ✅ fait | `crates/domain/tests/raccourci/tapoter.rs` `two_taps_200_ms_apart_toggle_twice_in_order` (commit 719702f) et `crates/application/tests/surveiller/main.rs` `two_taps_send_two_toggle_requests` (commit 580072c) ; rouge vu : `left: Nothing, right: Toggle` (détecteur qui ne reconnaît rien) |
| raccourci.tapoter.apres-combinaison | ✅ fait | `crates/domain/tests/raccourci/tapoter.rs` `tap_after_a_combination_toggles_once` ; commit 719702f ; rouge vu : `left: Nothing, right: Toggle` (détecteur qui ne reconnaît rien) |
| raccourci.tapoter.zero-ms | ✅ fait | `crates/domain/tests/raccourci/tapoter.rs` `press_and_release_at_the_same_time_toggles` ; commit 719702f ; rouge vu : `left: Nothing, right: Toggle` (détecteur qui ne reconnaît rien) |
| raccourci.tapoter.relachement-sans-pression | ✅ fait | `crates/domain/tests/raccourci/tapoter.rs` `release_without_seen_press_does_nothing_then_tap_toggles_once` ; commit 719702f ; rouge vu : `left: Nothing, right: Toggle` (détecteur qui ne reconnaît rien) |
| raccourci.tapoter.reception-tardive | ✅ fait | `crates/domain/tests/raccourci/tapoter.rs` `late_reception_does_not_lengthen_the_tap` ; commit 719702f ; rouge vu : `left: Nothing, right: Toggle` (détecteur qui ne reconnaît rien) |
| raccourci.tapoter.reception-groupee | ✅ fait | `crates/domain/tests/raccourci/tapoter.rs` `grouped_reception_does_not_shorten_a_long_press` ; commit 719702f ; rouge vu : `left: Nothing, right: Toggle` (détecteur qui ne reconnaît rien) |
| raccourci.tapoter.verrouillage-majuscules | ✅ fait (traduction) ; ⚠ niveau 3 écrit, non joué | `crates/infrastructure/tests/clavier/traduction.rs` `caps_lock_flag_is_not_a_modifier_of_a_tap` (commit 23cea60, rouge vu : compilation, `cannot find keyboard in infrastructure`) ; niveau 3 : `crates/infrastructure/tests/mac/main.rs` `a_tap_with_caps_lock_on_toggles`, non joué |
| raccourci.tapoter.message-illisible | ✅ fait | `crates/infrastructure/tests/clavier/lignes.rs` `illegible_lines_are_ignored_and_the_following_tap_toggles_once` (commit 23cea60) ; rouge vu : compilation, `cannot find keyboard in infrastructure` |
| raccourci.tapoter.ecoute-relancee | ✅ fait (niveau 2) ; ⚠ niveau 3 écrit, non joué | `crates/application/tests/surveiller/main.rs` `a_press_seen_before_a_restart_is_forgotten` (commit 580072c, rouge vu : `left: GaveUp { restarts: 0 }, right: GaveUp { restarts: 3 }` / `left: 0, right: 1`) ; niveau 3 : `crates/infrastructure/tests/mac/main.rs` `a_press_seen_before_vox_clavier_stopped_is_forgotten_after_the_restart`, non joué |
| raccourci.tapoter.relances-limitees | ✅ fait | `crates/application/tests/surveiller/main.rs` `a_keyboard_listening_that_stops_at_once_is_restarted_three_times_one_second_apart` (commit 580072c) ; rouge vu : `left: GaveUp { restarts: 0 }, right: GaveUp { restarts: 3 }` / `left: 0, right: 1` |
| raccourci.ignorer-la-repetition.maintien | ✅ fait | `crates/domain/tests/raccourci/ignorer_la_repetition.rs` `holding_f5_two_seconds_toggles_once` ; commit e77e19e ; rouge vu : `left: 0, right: 1` / `left: [], right: [[Control, Shift]]` |
| raccourci.ignorer-la-repetition.combinaison | ✅ fait (niveau 1) ; ⚠ niveau 3 écrit, non joué | `crates/domain/tests/raccourci/ignorer_la_repetition.rs` `holding_control_shift_d_two_seconds_toggles_once` (commit e77e19e, rouge vu : `left: 0, right: 1` / `left: [], right: [[Control, Shift]]`) ; niveau 3 : `crates/infrastructure/tests/mac/main.rs` `holding_control_shift_d_toggles_once`, non joué |
| raccourci.ignorer-la-repetition.nouvelle-pression | ✅ fait | `crates/domain/tests/raccourci/ignorer_la_repetition.rs` `a_new_press_of_f5_after_holding_it_toggles_again` ; commit e77e19e ; rouge vu : `left: 0, right: 1` / `left: [], right: [[Control, Shift]]` |
| raccourci.ignorer-la-repetition.represser-la-touche | ✅ fait | `crates/domain/tests/raccourci/ignorer_la_repetition.rs` `pressing_d_again_with_control_and_shift_held_toggles_again` ; commit e77e19e ; rouge vu : `left: 0, right: 1` / `left: [], right: [[Control, Shift]]` |
| raccourci.ignorer-la-repetition.modificateur-relache-puis-repris | ✅ fait | `crates/domain/tests/raccourci/ignorer_la_repetition.rs` `releasing_and_pressing_shift_again_while_d_repeats_does_not_toggle_again` ; commit e77e19e ; rouge vu : `left: 0, right: 1` / `left: [], right: [[Control, Shift]]` |
| raccourci.ignorer-la-repetition.repetition-sans-pression | ✅ fait | `crates/domain/tests/raccourci/ignorer_la_repetition.rs` `repeats_and_release_of_f5_without_seen_press_do_nothing` ; commit e77e19e ; rouge vu : `left: 0, right: 1` / `left: [], right: [[Control, Shift]]` |
| raccourci.ignorer-la-repetition.a-la-pression | ✅ fait | `crates/domain/tests/raccourci/ignorer_la_repetition.rs` `f5_toggles_on_press_without_waiting_for_release` ; commit e77e19e ; rouge vu : `left: 0, right: 1` / `left: [], right: [[Control, Shift]]` |
| raccourci.reconnaitre-exactement.modificateur-en-trop | ✅ fait | `crates/domain/tests/raccourci/reconnaitre_exactement.rs` `control_shift_command_d_does_nothing` ; commit e77e19e ; rouge vu : `left: 0, right: 1` / `left: [], right: [[Control, Shift]]` |
| raccourci.reconnaitre-exactement.modificateur-en-moins | ✅ fait | `crates/domain/tests/raccourci/reconnaitre_exactement.rs` `control_d_does_nothing` ; commit e77e19e ; rouge vu : `left: 0, right: 1` / `left: [], right: [[Control, Shift]]` |
| raccourci.reconnaitre-exactement.tous-les-ensembles | ✅ fait | `crates/domain/tests/raccourci/reconnaitre_exactement.rs` `only_control_shift_among_the_sixteen_sets_toggles` ; commit e77e19e ; rouge vu : `left: 0, right: 1` / `left: [], right: [[Control, Shift]]` |
| raccourci.reconnaitre-exactement.cote-indifferent | ✅ fait | `crates/domain/tests/raccourci/reconnaitre_exactement.rs` `right_control_and_left_shift_with_d_toggles` ; commit e77e19e ; rouge vu : `left: 0, right: 1` / `left: [], right: [[Control, Shift]]` |
| raccourci.reconnaitre-exactement.autre-touche | ✅ fait | `crates/domain/tests/raccourci/reconnaitre_exactement.rs` `control_shift_e_does_nothing` ; commit e77e19e ; rouge vu : `left: 0, right: 1` / `left: [], right: [[Control, Shift]]` |
| raccourci.reconnaitre-exactement.modificateur-tapote | ✅ fait | `crates/domain/tests/raccourci/reconnaitre_exactement.rs` `tapping_control_then_shift_does_nothing` ; commit e77e19e ; rouge vu : `left: 0, right: 1` / `left: [], right: [[Control, Shift]]` |
| raccourci.reconnaitre-exactement.touche-de-fonction-seule | ✅ fait | `crates/domain/tests/raccourci/reconnaitre_exactement.rs` `shift_f5_then_f6_do_nothing_for_f5` ; commit e77e19e ; rouge vu : `left: 0, right: 1` / `left: [], right: [[Control, Shift]]` |
| raccourci.reconnaitre-exactement.touche-de-fonction-avec-modificateur | ✅ fait | `crates/domain/tests/raccourci/reconnaitre_exactement.rs` `only_shift_f5_toggles_for_shift_f5` ; commit e77e19e ; rouge vu : `left: 0, right: 1` / `left: [], right: [[Control, Shift]]` |
| raccourci.reconnaitre-exactement.touche-de-fonction-avec-fn | ✅ fait (traduction) ; ⚠ niveau 3 écrit, non joué | `crates/infrastructure/tests/clavier/traduction.rs` `fn_flag_is_not_a_modifier_of_a_function_key` (commit 23cea60, rouge vu : compilation, `cannot find keyboard in infrastructure`) ; niveau 3 : `crates/infrastructure/tests/mac/main.rs` `f5_with_the_fn_flag_toggles`, non joué |
| raccourci.reconnaitre-exactement.verrouillage-majuscules | ✅ fait (domaine et traduction) ; ⚠ niveau 3 écrit, non joué | `crates/domain/tests/raccourci/reconnaitre_exactement.rs` `control_d_toggles_for_control_d` (commit e77e19e) et `crates/infrastructure/tests/clavier/traduction.rs` `caps_lock_flag_is_not_shift_in_a_combination` (commit 23cea60) ; niveau 3 : `crates/infrastructure/tests/mac/main.rs` `control_d_with_caps_lock_on_toggles`, non joué |
| raccourci.reconnaitre-exactement.evenements-transmis | ⚠ écrit, non joué | `crates/infrastructure/tests/mac/main.rs` `every_simulated_event_is_transmitted_once_in_order_with_its_time` (commit 265171e) ; niveau 3 seulement, lanceur de tests pas encore autorisé ; rouge non vu |
| tapotement.limite | ✅ fait | `crates/domain/tests/raccourci/tapoter.rs` (annotations `@rule`), appliquée dans `domain::shortcut::TapDetector` ; commit 719702f |
| raccourci.une-pression-une-bascule | ✅ fait | `crates/domain/tests/raccourci/ignorer_la_repetition.rs` et propriétés `a_repeat_never_toggles`, `at_most_one_toggle_per_press` de `crates/domain/tests/raccourci/reconnaitre_exactement.rs`, appliquée dans `domain::shortcut::ShortcutDetector` ; commit e77e19e |

## Rapport de cohérence
- Concepts et règles touchés : Raccourci de dictée (`DictationShortcut`, formes `Tap`, `FunctionKey`, `Combination`, `ShortcutDetector`, `DEFAULT_SHORTCUT`), Touche seule (`Tap`), Tapotement (`TapDetector`, `TAP_LIMIT_MS`), écoute du clavier (`KeyboardEvents`, `vox-clavier`) ; règles `tapotement.limite` (dans `TapDetector`) et `raccourci.une-pression-une-bascule` (dans `ShortcutDetector`). Aucun mot nouveau ; la colonne « Appliquée où » de l'ontologie reste à remplir à la livraison, comme le prévoit le plan.
- Écarts trouvés :
  - Doute (outillage) — rouge commité seul impossible : la barrière de commit (`scripts/ci.sh`, relancée par le hook) refuse toute suite qui échoue ou ne compile pas. Chaque rouge a été lancé et vu échouer (messages au bilan), mais commité avec son code : la livraison avertira « rouge non prouvé » pour chaque critère. À trancher par l'humain (règle de la barrière ou du contrôle de livraison).
  - Dérive corrigée (configuration) — `toolbox-checks.json` citait `crates/*/tests`, motif qui ne désigne aucun fichier : les annotations des tests d'intégration n'étaient pas lues. Remplacé par `crates/*/tests/*` (commit 04979d0). Aucun contrôle affaibli : il lit désormais ce qu'il devait lire.
  - Évolution voulue (outillage) — les crates de test d'intégration portent `#![cfg(test)]` : leurs fonctions d'appui suivent la règle des tests de `clippy.toml` (`expect` permis), sans exception ligne à ligne.
  - Doute (plan) — `WatchEnded::Closed` (écoute arrêtée par l'application) n'est pas écrit : aucun critère ne le réclame aujourd'hui ; un canal fermé sans `Stopped` compte comme un arrêt (test `a_channel_closed_without_stop_counts_as_a_stop`). À ajouter avec la fonction « Icône et menu » si elle en a besoin.
  - Doute (plan, point ouvert) — la partie « niveau 1 » du verrouillage des majuscules et de Fn est prouvée sur la traduction (fonction pure de l'adaptateur), le domaine ne pouvant pas représenter ces indicateurs. À confirmer par le juge.
  - Évolution voulue (tests de niveau 3) — la virgule et la lettre D sont simulées par le caractère qu'elles donnent dans la disposition du clavier en cours (le simulateur cherche la touche), pour que le test tienne en AZERTY comme en QWERTY. ⌘Tab et ⌘Espace sont simulés en dernier : macOS peut en faire un geste (changer d'application, Spotlight) ; le simulateur s'arrête dès que l'application cible quitte le premier plan.
  - Doute (niveau 3 non joué) — l'heure des événements est convertie des unités de `mach_absolute_time` en nanosecondes ; seul `evenements-transmis` (écart à 10 ms près) le confirmera.
  - Doute (lanceur) — le lanceur déjà autorisé de l'essai (« VoxEssai ») n'a pas pu servir : lancé une fois avec une commande d'essai, il est resté en attente d'autorisation (il n'était plus autorisé) ; arrêté aussitôt. Le lanceur du plan (`LanceurDeTests.app`) est écrit mais pas installé : son installation demande le geste de l'humain. `VOX_LANCEUR_APP` permet d'utiliser une autre application autorisée qui lance son premier argument (VoxEssai suit ce protocole).
- Décisions à valider :
  - Comment prouver le rouge d'un test quand la barrière refuse un commit rouge.
  - Installer et autoriser le lanceur de tests une fois (`scripts/lanceur-de-tests.sh --installer`), puis jouer `scripts/ci.sh --fonction` : les 9 tests de niveau 3 n'ont jamais tourné.
