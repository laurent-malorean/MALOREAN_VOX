# Tâches — icone-et-menu

## Tâches
- [x] Ontologie mise à jour (session principale, avant le développement)
- [x] Spécification mise à jour (QA, `spec-extract.md`)

### Étape 1 — Domaine : langue de l'interface
- [x] Déplacer `InterfaceLanguage` (`ALL`, `tag`, `from_tag`) de `macos::texts` vers `domain::interface_language` ; `catalog(InterfaceLanguage)` devient une fonction de `macos::texts` ; `pick_language` supprimée ; `macos::application::interface_language` branché sur `from_preferred_languages`
- [x] interface.parler-la-langue-du-mac.italien : rouge → vert → nettoyage
- [x] interface.parler-la-langue-du-mac.japonais : rouge → vert → nettoyage
- [x] interface.parler-la-langue-du-mac.portugais-du-bresil : rouge → vert → nettoyage
- [x] interface.parler-la-langue-du-mac.portugais-du-portugal : rouge → vert → nettoyage
- [x] interface.parler-la-langue-du-mac.variante : rouge → vert → nettoyage
- [x] interface.parler-la-langue-du-mac.premiere-des-six : rouge → vert → nettoyage
- [x] interface.parler-la-langue-du-mac.anglais-du-mac : rouge → vert → nettoyage
- [x] interface.parler-la-langue-du-mac.aucune-langue : rouge → vert → nettoyage
- [x] interface.parler-la-langue-du-mac.identifiant-illisible : rouge → vert → nettoyage
- [x] interface.parler-la-langue-du-mac.seulement-illisibles : rouge → vert → nettoyage
- [x] interface.parler-la-langue-du-mac.portugais-seul : rouge → vert → nettoyage
- [x] interface.parler-la-langue-du-mac.ecriture-et-region : rouge → vert → nettoyage
- [x] interface.parler-la-langue-du-mac.ancien-format : rouge → vert → nettoyage
- [x] interface.parler-la-langue-du-mac.espace-finale : rouge → vert → nettoyage
- [x] Propriété : le choix est l'une des six et ne change pas avec des blancs autour de chaque identifiant
- [x] Tests de `pick_language` retirés de `crates/macos/tests/presentation/textes.rs` (repris dans le domaine), `crates/macos/tests/systeme/langues.rs` adapté

### Étape 2 — Textes du menu
- [x] interface.parler-la-langue-du-mac.menu-dans-les-six-langues : rouge → vert → nettoyage

### Étape 3 — Présentation du menu
- [x] menu.proposer.ordre (présentation) : rouge → vert → nettoyage
- [x] menu.proposer.pendant-la-dictee (présentation) : rouge → vert → nettoyage

### Étape 4 — Domaine : « Quitter » et « Réglages… »
- [x] Transitions de « Quitter » et « Réglages… » dans `Dictation`, propriété après `Request::Quit` : rouge → vert → nettoyage

### Étape 5 — Cas d'usage `Dictate`
- [x] menu.proposer.repos (partie 2) : rouge → vert → nettoyage
- [x] menu.proposer.pendant-la-dictee (partie 2) : rouge → vert → nettoyage
- [x] menu.proposer.arreter-pendant-le-demarrage : rouge → vert → nettoyage
- [x] menu.proposer.arreter-perime : rouge → vert → nettoyage
- [x] menu.proposer.demarrer-perime : rouge → vert → nettoyage
- [x] menu.proposer.demarrage-refuse : rouge → vert → nettoyage
- [x] menu.proposer.reglages : rouge → vert → nettoyage
- [x] menu.proposer.reglages-pendant-la-dictee : rouge → vert → nettoyage
- [x] menu.proposer.reglages-sans-autorisation : rouge → vert → nettoyage
- [x] menu.proposer.quitter-au-repos (partie 2) : rouge → vert → nettoyage
- [x] menu.proposer.quitter-pendant-la-dictee (partie 2) : rouge → vert → nettoyage
- [x] menu.proposer.quitter-pendant-le-demarrage : rouge → vert → nettoyage
- [x] menu.proposer.quitter-sans-bip-ni-message : rouge → vert → nettoyage
- [x] menu.proposer.quitter-moteur-qui-ne-s-arrete-pas : rouge → vert → nettoyage
- [x] menu.proposer.quitter-pendant-l-ecriture : rouge → vert → nettoyage
- [x] menu.proposer.quitter-pendant-l-ecriture-sans-reponse : rouge → vert → nettoyage
- [x] menu.proposer.quitter-puis-raccourci : rouge → vert → nettoyage
- [x] menu.proposer.quitter-et-fin-du-moteur-simultanes : rouge → vert → nettoyage
- [x] menu.proposer.quitter-sans-autorisation : rouge → vert → nettoyage

### Étape 6 — Interface AppKit
- [x] `StatusIcon` construit depuis `status_menu_entries`, `AppKitDisplay::open_settings` et `quit_application` (niveau 3) : rouge → vert → nettoyage

### Étape 7 — Bout en bout (niveau 4)
- [x] menu.proposer.repos (partie 4) : rouge → vert → nettoyage
- [x] menu.proposer.ordre : rouge → vert → nettoyage
- [x] menu.proposer.pendant-la-dictee (partie 4) : rouge → vert → nettoyage
- [x] menu.proposer.premier-plan-garde : rouge → vert → nettoyage
- [x] menu.proposer.quitter-au-repos (partie 4) : rouge → vert → nettoyage
- [x] menu.proposer.quitter-pendant-la-dictee (partie 4) : rouge → vert → nettoyage
- [x] menu.proposer.quitter-sans-programme-orphelin : rouge → vert → nettoyage
- [x] interface.parler-la-langue-du-mac.menu-en-italien : rouge → vert → nettoyage
- [x] interface.parler-la-langue-du-mac.menu-en-anglais-a-defaut : rouge → vert → nettoyage
- [ ] Passage par le lanceur de tests autorisé (`scripts/ci.sh --fonction`) : attend les autorisations du Mac ; se fera au test final de l'application

### Étape 8 — Ontologie et traçabilité (session principale)
- [x] Noms de code reportés à l'ontologie (session principale)

- [x] Suite complète, couverture, mutation au-dessus des seuils (mesurées par le juge au premier passage : métier 99,28 % des lignes et 98,25 % des branches, reste 96,97 % et 88,28 % ; 48 mutants, aucun survivant)

## Bilan

Rouge vu sur une fonction `from_preferred_languages` provisoire, jamais commitée : d'abord « toujours anglais », puis « toujours allemand » pour les critères dont l'attendu est l'anglais. Test et code sont dans le même commit : la barrière de commit (`scripts/ci.sh`) joue tous les tests, donc un commit du test seul, rouge, est refusé.

| Exigence / critère / règle | État | Prouvé par |
|---|---|---|
| interface.parler-la-langue-du-mac.italien | ✅ fait | `crates/domain/tests/langue_de_l_interface/choix.rs` `italian_of_italy_gives_italian` ; commit fd4588b ; rouge vu : `left: English, right: Italian` |
| interface.parler-la-langue-du-mac.japonais | ✅ fait | `crates/domain/tests/langue_de_l_interface/choix.rs` `japanese_gives_english` ; commit fd4588b ; rouge vu : `left: German, right: English` |
| interface.parler-la-langue-du-mac.portugais-du-bresil | ✅ fait | `crates/domain/tests/langue_de_l_interface/choix.rs` `portuguese_of_brazil_gives_brazilian_portuguese` ; commit fd4588b ; rouge vu : `left: English, right: BrazilianPortuguese` |
| interface.parler-la-langue-du-mac.portugais-du-portugal | ✅ fait | `crates/domain/tests/langue_de_l_interface/choix.rs` `portuguese_of_portugal_gives_brazilian_portuguese` ; commit fd4588b ; rouge vu : `left: English, right: BrazilianPortuguese` |
| interface.parler-la-langue-du-mac.variante | ✅ fait | `crates/domain/tests/langue_de_l_interface/choix.rs` `french_of_canada_gives_french` ; commit fd4588b ; rouge vu : `left: English, right: French` |
| interface.parler-la-langue-du-mac.premiere-des-six | ✅ fait | `crates/domain/tests/langue_de_l_interface/choix.rs` `the_first_of_the_six_in_the_preferred_order_is_taken` ; commit fd4588b ; rouge vu : `left: English, right: Italian` |
| interface.parler-la-langue-du-mac.anglais-du-mac | ✅ fait | `crates/domain/tests/langue_de_l_interface/choix.rs` `english_chosen_first_counts_like_the_five_others` ; commit fd4588b ; rouge vu : `left: German, right: English` |
| interface.parler-la-langue-du-mac.aucune-langue | ✅ fait | `crates/domain/tests/langue_de_l_interface/choix.rs` `no_preferred_language_gives_english` ; commit fd4588b ; rouge vu : `left: German, right: English` |
| interface.parler-la-langue-du-mac.identifiant-illisible | ✅ fait | `crates/domain/tests/langue_de_l_interface/choix.rs` `unreadable_identifiers_are_skipped` ; commit fd4588b ; rouge vu : `left: English, right: Spanish` |
| interface.parler-la-langue-du-mac.seulement-illisibles | ✅ fait | `crates/domain/tests/langue_de_l_interface/choix.rs` `only_unreadable_identifiers_give_english` ; commit fd4588b ; rouge vu : `left: German, right: English` |
| interface.parler-la-langue-du-mac.portugais-seul | ✅ fait | `crates/domain/tests/langue_de_l_interface/choix.rs` `portuguese_alone_gives_brazilian_portuguese` ; commit fd4588b ; rouge vu : `left: English, right: BrazilianPortuguese` |
| interface.parler-la-langue-du-mac.ecriture-et-region | ✅ fait | `crates/domain/tests/langue_de_l_interface/choix.rs` `a_script_does_not_save_another_language_and_a_numeric_region_keeps_its_language` ; commit fd4588b ; rouge vu : `left: English, right: Spanish` |
| interface.parler-la-langue-du-mac.ancien-format | ✅ fait | `crates/domain/tests/langue_de_l_interface/choix.rs` `underscore_and_unusual_case_are_read` ; commit fd4588b ; rouge vu : `left: English, right: BrazilianPortuguese` |
| interface.parler-la-langue-du-mac.espace-finale | ✅ fait | `crates/domain/tests/langue_de_l_interface/choix.rs` `blanks_around_the_identifier_are_ignored` ; propriété `the_choice_is_one_of_the_six_and_ignores_blanks_around_each_identifier` ; commit fd4588b ; rouge vu : `left: English, right: Italian` |
| menu.proposer.repos | ✅ fait (partie 4 écrite, non jouée faute d'autorisations) | partie 2 : `crates/application/tests/dicter/menu.rs` `at_rest_the_menu_offers_start_settings_and_quit` (commit 6173c1c) ; partie 4 : `crates/infrastructure/tests/mac/menu.rs` `at_rest_the_icon_menu_shows_start_settings_and_quit` ; commit du test 3cb4659, pilote acadcf8 ; rouge vu : `accorder l'accès au micro et l'accessibilité au lanceur de tests` (autorisations du lanceur absentes, attendu) |
| menu.proposer.quitter-pendant-la-dictee | ✅ fait (partie 4 écrite, non jouée faute d'autorisations) | partie 2 : `crates/application/tests/dicter/menu.rs` `quit_while_listening_stops_the_engine_writes_nothing_and_ends_the_application` (commit 6173c1c) ; partie 4 : `crates/infrastructure/tests/mac/menu.rs` `quit_while_listening_ends_the_application_with_its_engine_and_writes_nothing` ; commit du test 3cb4659, pilote acadcf8 ; rouge vu : `accorder l'accès au micro et l'accessibilité au lanceur de tests` (autorisations du lanceur absentes, attendu) |
| menu.proposer.ordre | ✅ fait (niveau 4 écrit, non joué faute d'autorisations) | `crates/infrastructure/tests/mac/menu.rs` `the_icon_menu_is_exactly_start_separator_settings_separator_quit_without_shortcut` ; appuis : `crates/macos/tests/presentation/menu.rs` (4becb02), `crates/macos/tests/appkit/icone.rs` (4d913f1) ; commit du test 3cb4659, pilote acadcf8 ; rouge vu : `accorder l'accès au micro et l'accessibilité au lanceur de tests` (autorisations du lanceur absentes, attendu) |
| menu.proposer.pendant-la-dictee | ✅ fait (partie 4 écrite, non jouée faute d'autorisations) | partie 2 : `crates/application/tests/dicter/menu.rs` `while_listening_only_the_first_item_changes_to_stop` (commit 6173c1c) ; partie 4 : `crates/infrastructure/tests/mac/menu.rs` `while_listening_only_the_first_item_becomes_stop_at_the_same_place` ; commit du test 3cb4659, pilote acadcf8 ; rouge vu : `accorder l'accès au micro et l'accessibilité au lanceur de tests` (autorisations du lanceur absentes, attendu) |
| menu.proposer.arreter-pendant-le-demarrage | ✅ fait | `crates/application/tests/dicter/menu.rs` `stop_from_the_menu_while_starting_writes_nothing_and_returns_to_rest` ; commit 6173c1c ; rouge vu : compilation seule ; comportement déjà en place (dictée) |
| menu.proposer.arreter-perime | ✅ fait | `crates/application/tests/dicter/menu.rs` `a_stale_stop_after_the_silence_starts_no_dictation` ; commit 6173c1c ; rouge vu : compilation seule ; comportement déjà en place (domaine) |
| menu.proposer.demarrer-perime | ✅ fait | `crates/application/tests/dicter/menu.rs` `a_stale_start_while_listening_is_ignored` ; commit 6173c1c ; rouge vu : compilation seule ; comportement déjà en place (domaine) |
| menu.proposer.demarrage-refuse | ✅ fait | `crates/application/tests/dicter/menu.rs` `a_refused_start_from_the_menu_opens_the_welcome_and_keeps_the_menu` ; commit 6173c1c ; rouge vu : compilation seule ; comportement déjà en place (dictée) |
| menu.proposer.premier-plan-garde | ✅ fait (niveau 4 écrit, non joué faute d'autorisations) | `crates/infrastructure/tests/mac/menu.rs` `start_and_stop_from_the_menu_keep_the_target_in_front_and_write_in_its_field` ; commit du test 3cb4659, pilote acadcf8 ; rouge vu : `accorder l'accès au micro et l'accessibilité au lanceur de tests` (autorisations du lanceur absentes, attendu) |
| menu.proposer.reglages | ✅ fait | `crates/application/tests/dicter/menu.rs` `settings_at_rest_asks_once_for_the_settings_and_starts_nothing` ; commit 6173c1c ; rouge vu : `left: 0`, `right: 1` (Réglages jamais demandés) |
| menu.proposer.reglages-pendant-la-dictee | ✅ fait | `crates/application/tests/dicter/menu.rs` `settings_while_listening_keeps_the_dictation_which_still_writes_once` ; commit 6173c1c ; rouge vu : `left: 0`, `right: 1` |
| menu.proposer.reglages-sans-autorisation | ✅ fait | `crates/application/tests/dicter/menu.rs` `settings_without_permissions_does_not_open_the_welcome` ; commit 6173c1c ; rouge vu : `left: 0`, `right: 1` |
| menu.proposer.quitter-au-repos | ✅ fait (partie 4 écrite, non jouée faute d'autorisations) | partie 2 : `crates/application/tests/dicter/menu.rs` `quit_at_rest_asks_for_the_end_of_the_application_without_any_engine` (commit 6173c1c) ; partie 4 : `crates/infrastructure/tests/mac/menu.rs` `quit_at_rest_ends_the_application_its_icon_and_its_keyboard_watch_within_3_s` ; commit du test 3cb4659, pilote acadcf8 ; rouge vu : `accorder l'accès au micro et l'accessibilité au lanceur de tests` (autorisations du lanceur absentes, attendu) |
| menu.proposer.quitter-pendant-le-demarrage | ✅ fait | `crates/application/tests/dicter/menu.rs` `quit_while_starting_or_preparing_stops_the_engine_silently` ; commit 6173c1c ; rouge vu : `left: 0`, `right: 1` |
| menu.proposer.quitter-sans-bip-ni-message | ✅ fait | `crates/application/tests/dicter/menu.rs` `quit_while_listening_plays_no_end_beep_and_shows_no_message` ; commit 6173c1c ; rouge vu : `left: 0`, `right: 1` |
| menu.proposer.quitter-moteur-qui-ne-s-arrete-pas | ✅ fait | `crates/application/tests/dicter/menu.rs` `quit_with_an_engine_that_never_stops_kills_it_within_two_seconds_and_ends_the_loop` (boucle `run` sur son fil, file gardée ouverte par le moteur et par le test) ; commit 6173c1c ; rouge vu : `le fil de la dictée se termine sans attendre le moteur de dictée` (fil toujours vivant après 5 s) |
| menu.proposer.quitter-sans-programme-orphelin | ✅ fait (niveau 4 écrit, non joué faute d'autorisations) | `crates/infrastructure/tests/mac/menu.rs` `three_seconds_after_quit_no_engine_nor_keyboard_watch_of_the_application_runs` ; commit du test 3cb4659, pilote acadcf8 ; rouge vu : `accorder l'accès au micro et l'accessibilité au lanceur de tests` (autorisations du lanceur absentes, attendu) |
| menu.proposer.quitter-pendant-l-ecriture | ✅ fait | `crates/application/tests/dicter/menu.rs` `quit_during_a_slow_writing_lets_it_finish_once_then_ends_the_application` ; commit 6173c1c ; rouge vu : `left: 0`, `right: 1` |
| menu.proposer.quitter-pendant-l-ecriture-sans-reponse | ✅ fait | `crates/application/tests/dicter/menu.rs` `quit_during_a_silent_writing_ends_the_application_at_the_writing_timeout` ; commit 6173c1c ; rouge vu : `left: 0`, `right: 1` |
| menu.proposer.quitter-puis-raccourci | ✅ fait | `crates/application/tests/dicter/menu.rs` `a_tap_100_ms_after_quit_starts_no_dictation` ; commit 6173c1c ; rouge vu : aucun rouge de comportement (le domaine ignore déjà toute demande après « Quitter », étape 4) ; compilation seule |
| menu.proposer.quitter-et-fin-du-moteur-simultanes | ✅ fait | `crates/application/tests/dicter/menu.rs` `quit_and_the_engine_end_are_handled_in_their_order_of_arrival` ; commit 6173c1c ; rouge vu : `left: 0`, `right: 1` |
| menu.proposer.quitter-sans-autorisation | ✅ fait | `crates/application/tests/dicter/menu.rs` `quit_without_permissions_does_not_open_the_welcome` ; commit 6173c1c ; rouge vu : `left: 0`, `right: 1` |
| interface.parler-la-langue-du-mac.menu-en-italien | ✅ fait (niveau 4 écrit, non joué faute d'autorisations) | `crates/infrastructure/tests/mac/menu.rs` `with_italian_preferred_the_first_menu_item_is_avvia_dettatura` ; commit du test 3cb4659, pilote acadcf8 ; rouge vu : `accorder l'accès au micro et l'accessibilité au lanceur de tests` (autorisations du lanceur absentes, attendu) |
| interface.parler-la-langue-du-mac.menu-dans-les-six-langues | ✅ fait | `crates/macos/tests/presentation/textes.rs` `the_four_menu_texts_exist_in_the_six_languages_and_settings_ends_with_the_ellipsis` (et `the_menu_texts_are_those_of_apple_in_each_language` pour les douze textes du plan) ; commit d31e4a5 ; rouge vu : d'abord `no variant … named MenuSettings found for enum TextKey` (compilation), puis, clés ajoutées sans textes, `texte « menu-reglages » absent du catalogue de` |
| interface.parler-la-langue-du-mac.menu-en-anglais-a-defaut | ✅ fait (niveau 4 écrit, non joué faute d'autorisations) | `crates/infrastructure/tests/mac/menu.rs` `with_japanese_preferred_the_first_menu_item_is_start_dictation` ; commit du test 3cb4659, pilote acadcf8 ; rouge vu : `accorder l'accès au micro et l'accessibilité au lanceur de tests` (autorisations du lanceur absentes, attendu) |

Étape 3 : `MenuAction::OpenSettings` et `MenuAction::Quit` prouvés par `settings_and_quit_send_their_own_request` (`crates/macos/tests/presentation/menu.rs`) ; rouge vu sur une version provisoire qui n'envoyait rien : `left: []`, `right: [Request(OpenSettings), Request(Quit)]`.

Mutation des fichiers modifiés aux étapes 2 et 3 : `crates/application/src/dictation_requests.rs`, premier passage 2 survivants (`DictationRequests::open_settings` et `quit` remplacés par `()` : seuls les tests de `macos` les appelaient) ; test `requests_reach_the_queue_in_order` (`crates/application/tests/dicter/boucle.rs`) complété ; second passage : 7 détectés, 9 non compilables, aucun survivant. `crates/macos/src/presentation.rs` et `crates/macos/src/texts.rs` : 25 détectés, 3 délais dépassés (comptés détectés), 6 non compilables, aucun survivant. `crates/domain/src/dictation.rs` : deux valeurs d'énumération ajoutées, aucun mutant nouveau.

Mutation de `crates/domain/src/interface_language.rs` : premier passage 1 survivant (`||` remplacé par `&&` dans le contrôle « 2 ou 3 lettres ASCII ») ; contrôle redondant (seuls six identifiants exacts de deux lettres donnent une langue), donc mutant équivalent : contrôle retiré, comportement inchangé (mêmes tests verts). Second passage : 9 détectés sur 9 viables (5 non compilables), aucun survivant.

Étape 4 : transitions de « Quitter » et « Réglages… » dans `Dictation` (`DictationState::{WritingBeforeQuit, Quitting, Quit}`, `Effect::{OpenSettings, QuitApplication}`, `Dictation::engines_finished`). Tests de niveau 1, appui des critères `menu.proposer.*` du niveau 2 (sans `@spec`, prouvés à l'étape 5) : `crates/domain/tests/dictee/quitter.rs` (17 tests : chaque état de départ, demandes ignorées après « Quitter », écriture laissée finir ou échue, signaux du moteur ignorés, une seule demande de fin, « Réglages… » sans toucher la dictée) ; propriété `after_quit_no_dictation_starts_nothing_is_written_and_the_end_is_asked_once` (`@rule dictee.tout-arret-ecrit`, `@rule dictee.une-seule-a-la-fois`) dans `crates/domain/tests/dictee/proprietes.rs`, dont la propriété existante reçoit aussi `OpenSettings`, `Quit` et `engines_finished`. Rouge vu sur une version provisoire (types ajoutés, aucune transition) : 16 échecs, dont `quit_while_listening_writes_nothing_and_plays_no_beep` (`left: []`, `right: [StopEngine(SessionId(1)), Show(Hidden)]`), `after_quit_while_listening_the_engine_signals_are_ignored` (`left: [StopEngine(SessionId(1)), Show(Hidden), Beep(End), Write(SessionId(1), TextToWrite("Bonjour. à tous ")), Ended(EngineStopped)]`), `engines_finished_while_quitting_asks_once_for_the_end_of_the_application` (`left: []`, `right: [QuitApplication]`), `open_settings_at_rest_…` (`left: []`, `right: [OpenSettings]`) ; la propriété a trouvé `before_quit = [], after_quit = [(Request(Toggle), 0)]` (graine gardée dans `crates/domain/tests/proptest-regressions/proprietes.txt`). Test et code dans le même commit 7abdc9c (barrière).

`Dictate::apply` (application) ignore pour l'instant `Effect::OpenSettings` et `Effect::QuitApplication` : branche vide ajoutée pour compiler, remplacée à l'étape 5 (ports `open_settings`, `quit_application`). Comportement de l'application inchangé : `engines_finished` n'est pas encore appelé, donc « Quitter » laisse l'application en `Quitting`, sans la terminer, jusqu'à l'étape 5. Fait à l'étape 5 (commit 6173c1c).

Mutation de `crates/domain/src/dictation.rs` (lignes changées, `--in-diff`) : premier passage 1 survivant (garde `current == session` de la fin d'écriture avant « Quitter » remplacée par `true`) ; test `the_end_of_the_writing_before_quit_leads_to_quitting_without_notice_nor_icon` complété (l'état ne change pas sur la réponse d'une autre écriture) ; second passage : 25 détectés, 2 non compilables, aucun survivant.

Étape 5 (commit 6173c1c) : `DictationDisplay::open_settings` et `quit_application` (port), appliqués par `Dictate::apply` (branche vide de l'étape 4 remplacée) ; `Dictate::handle` appelle `Dictation::engines_finished` dès qu'aucun moteur de dictée ne vit (`engine` et `stopping` vides) ; `Dictate::run` rend la main à l'état `Quit`, même si la file reste ouverte. Faux : `Shown::{Settings, QuitApplication}`, `FakeDisplay::{menu_items, settings_opened, quits, wait_for_quit}`, `Rig::{menu_settings, menu_quit}`. 21 tests dans `crates/application/tests/dicter/menu.rs` (19 critères, plus « Quitter » choisi deux fois et la sortie de `run` au repos). Rouge vu avant le code (fakes et ports en place, `Dictate` inchangé) : 14 échecs, 7 verts déjà (comportement porté par le domaine des étapes précédentes : leur seul rouge est la compilation, `menu_items` absent). Test et code dans le même commit (barrière). `menu.proposer.quitter-moteur-qui-ne-s-arrete-pas` : horloge qui avance de 1 s à chaque lecture, donc le fil attend en vrai 1 s au plus ; mesure : fin forcée 2 000 ms après l'ordre d'arrêt.

Mutation des lignes changées de `crates/application` (`--in-diff`, étape 5) : 5 mutants, 5 détectés, aucun survivant.

Étape 6 (commit 4d913f1) : `StatusIcon` construit depuis `status_menu_entries` (cinq lignes, `autoenablesItems = false`, une cible par élément, gardée par l'icône) ; `show` relit la même description et ne change en fait que le premier élément ; `AppKitDisplay::quit_application` poste `NSApplication::terminate` sur le fil principal, après les affichages déjà postés ; `AppKitDisplay::open_settings` reste sans effet (la fenêtre des Réglages vient avec la fonction Réglages, hors périmètre). `macos::application::interface_language` était déjà branché sur `from_preferred_languages` depuis l'étape 1. Tests dans `crates/macos/tests/appkit/` (harnais du fil principal, joués par la barrière comme les tests existants de l'icône) :
- `icone::the_menu_is_dictation_separator_settings_separator_quit` (appui de `menu.proposer.ordre` et `.repos`) : titres, séparateurs, identifiants, `keyEquivalent` vides ; chaque élément actif, sans image, sans coche, sans sous-menu. Rouge vu : `left: [Item { title: "Démarrer la dictée", id: "vox.menu.dicter", key: "" }]`, `right: [… cinq lignes …]`.
- `icone::while_dictating_only_the_first_item_changes` (appui de `menu.proposer.pendant-la-dictee`) : rouge vu `left: [Item { title: "Arrêter la dictée", … }]`, `right: [… cinq lignes …]`. Première version trop faible (comparaison de tranches vides, verte sans le code) : renforcée avant le code par la liste complète attendue.
- `icone::settings_and_quit_send_their_own_request` : rouge vu `left: []`, `right: [Request(OpenSettings), Request(Quit), Request(Quit)]`.
- `icone::at_rest_the_icon_says_malorean_vox_and_the_menu_starts` : nombre d'éléments passé de 1 à 5 (comportement changé) ; rouge vu `left: 1`, `right: 5`.
- `affichage::quitting_asks_appkit_to_end_the_application_on_the_main_thread` (appui de `menu.proposer.quitter-au-repos`) : appel depuis un autre fil ; un délégué témoin (`QuitWitness`, `support.rs`) compte `applicationShouldTerminate:` et annule la fin, sinon le harnais se terminerait. Rouge vu : `fin de l'application demandée à AppKit une fois` (rien après 5 s).
- `affichage::opening_the_settings_changes_nothing_yet` : panneau caché, menu inchangé ; rouge vu `left: 1`, `right: 5` (nombre d'éléments seulement : l'absence d'effet existait déjà).
Test et code dans le même commit (barrière).

Tests du Mac (`mac:`) : aucun nouveau à cette étape ; tout ce qui est vérifié se lit sans dessin à l'écran, donc dans la barrière. `cargo nextest run --workspace --run-ignored only --no-run` : compile. Lancé une fois hors du lanceur, `cargo nextest run -p macos --run-ignored only` : 4 sur 4 verts (dessin du panneau, symboles, bips) ; les tests ignorés des autres paquets (autorisations, niveau 4) ne sont pas lancés ici : ils attendent le lanceur autorisé.

Mutation des lignes changées de `crates/macos` (`--in-diff`, étape 6) : 3 mutants, 2 détectés (`quit_application` et `StatusIcon::show` remplacés par `()`), 1 non compilable, aucun survivant.

Étape 7 (commits 3cb4659 pour les tests, acadcf8 pour le pilote) : neuf tests de niveau 4 dans `crates/infrastructure/tests/mac/menu.rs`, marqués `#[ignore = "mac: …"]`. Pilote : commande `menu-elements <pid> <identifiant-icone>` (`tools/pilote/vox-pilote.swift`), sortie `{"trouve", "elements": [{"role", "titre", "identifiant", "raccourci"}]}` ; un séparateur est un élément de menu sans titre ni identifiant. Appuis de test (`pilote.rs`) : `MenuEntry`, `App::{launch_in, menu_entries, choose, children, exits_within}`, `running`, `processes_named`, `within` (attente bornée) ; aides de `bout_en_bout.rs` partagées (`start_listening`, `wait_spoken`, `wait_written`, `app_on_file`, `GREETING`). Processus : programmes de l'application relevés par `pgrep -P` avant le choix de « Quitter », fin de l'application attendue sur son fil (3 s comptées depuis le choix), puis chaque programme relevé vérifié fini avant la même échéance ; au repos, aucun `vox-moteur` nouveau sur tout le Mac (tests du Mac joués un à un, groupe `mac` de nextest).
- Compilation : `cargo nextest run --workspace --run-ignored only --no-run` passe ; `scripts/construire-app.sh --essais` construit l'application d'essai.
- Passage sur le Mac, hors du lanceur (`cargo nextest run -p infrastructure --run-ignored only -E 'binary(mac) and test(/^menu::/)'`), avant et après le commit du pilote : 9 échecs sur 9, tous à la même vérification de départ, `accorder l'accès au micro et l'accessibilité au lanceur de tests` : autorisations absentes, attendu. Aucun autre échec. Aucune application d'essai laissée en cours après le passage.
- Rouge propre au comportement non vu : la vérification des autorisations précède tout geste, et le pilote refuse toute commande d'accessibilité sans autorisation. Le premier passage autorisé (`scripts/ci.sh --fonction`) donnera le résultat réel.
- Rien à prouver sans autorisation dans ces neuf critères : chacun lit l'application par l'accessibilité.
- Transcription de « Bonjour à tous » (`premier-plan-garde`) : comparée mot à mot, sans casse ni ponctuation (`bonjour`, `à`, `tous`), puis une seule espace finale ; aucune transcription de référence enregistrée pour cette phrase.

Reprise après le premier passage du juge (points mineurs) :
- `menu.proposer.repos` et `.pendant-la-dictee`, niveau 2 : le faux affichage écrivait « Réglages… » et « Quitter » en dur, donc l'assertion les comparait à eux-mêmes. Elle ne porte plus que sur le premier élément, seul décidé par le cas d'usage (par l'aspect de l'icône). « Réglages… », « Quitter » et l'ordre sont prouvés par le menu réel : `icone::the_menu_is_dictation_separator_settings_separator_quit` (AppKit, joué par la barrière) et le niveau 4 (écrit, non joué faute d'autorisations).
- Exceptions du projet : les 11 lignes `exception:` reçoivent `revoir: 2027-03-01` (moins de 90 jours), motifs inchangés.
- Attente bornée des tests de bout en bout (`within`, `crates/infrastructure/tests/mac/pilote.rs`) : 50 ms au plus entre deux essais, par `recv_timeout` sur un canal jamais alimenté, sans dépasser la limite.
- Graines des propriétés du domaine : un fichier par fichier de propriétés, à côté de lui (`proprietes.regressions`, `FileFailurePersistence::WithSource`) pour la dictée, l'écriture et la langue de l'interface ; la graine de « Quitter » passe dans `crates/domain/tests/dictee/proprietes.regressions`. Emplacement vérifié par une propriété d'essai qui échoue, retirée ensuite.

## Rapport de cohérence
- Écarts trouvés :
  - évolution voulue : `macos::application::interface_language` branché sur `from_preferred_languages` dès l'étape 1 (le plan le range à l'étape 6) : `pick_language` supprimée à l'étape 1, le lanceur ne compilait plus sans ce branchement.
  - évolution voulue : le plan décrit la lecture « première partie de 2 ou 3 lettres ASCII, sinon illisible » ; le contrôle de longueur et de lettres n'est pas écrit, car il ne change aucun résultat (seuls `de`, `en`, `es`, `fr`, `it`, `pt` donnent une langue). Comportement identique, prouvé par `a_first_part_of_one_or_four_letters_or_with_a_non_letter_is_unreadable`.
  - évolution voulue : `Request::OpenSettings`, `Request::Quit` (domaine) et `DictationRequests::open_settings`, `quit` (application) ajoutés dès l'étape 3 (le plan les range aux étapes 4 et 5) : le test de l'étape 3 lit ces demandes dans la file. Le domaine les ignore pour l'instant (aucune transition) ; leurs règles viennent à l'étape 4.
  - évolution voulue : les tests de l'étape 3 portent un commentaire « Appui de » et non `@spec`, comme les autres tests d'appui du projet : `menu.proposer.ordre` et `.pendant-la-dictee` restent à prouver aux niveaux 2 et 4.
  - évolution voulue : `AppKitDisplay::open_settings` (sans effet, la fenêtre des Réglages n'existe pas, comme `open_welcome`, conforme au plan) et `AppKitDisplay::quit_application` ajoutés à l'étape 5 pour compiler ; `quit_application` poste `NSApplication::terminate` depuis l'étape 6 (commit 4d913f1). `open_settings` reste sans effet jusqu'à la fonction Réglages : choisir « Réglages… » ne montre encore rien.
  - évolution voulue : le plan range les tests de l'étape 6 au niveau 3 ; ils ne dessinent rien à l'écran et sont joués par la barrière, dans le harnais du fil principal, comme les tests existants de l'icône. La fin réelle du processus n'est pas prouvée ici (le témoin l'annule) : elle l'est au niveau 4 (`menu.proposer.quitter-au-repos`, étape 7).
  - doute : « rouge commité seul » impossible avec la barrière de commit actuelle (elle joue tous les tests) ; rouge vu et relevé ici.
  - doute : la reconnaissance d'un séparateur par l'accessibilité (élément de menu sans titre ni identifiant) et la lecture de l'équivalent clavier (`AXMenuItemCmdChar`) n'ont pas pu être vérifiées sans l'autorisation accessibilité ; à confirmer au premier passage du lanceur autorisé.
  - doute : `menu.proposer.quitter-au-repos` dit « aucun programme du moteur de dictée n'a été lancé » ; le test le vérifie par les enfants de l'application avant le choix et par l'absence de tout `vox-moteur` nouveau sur le Mac après la fin.
- Décisions à valider : aucune.
