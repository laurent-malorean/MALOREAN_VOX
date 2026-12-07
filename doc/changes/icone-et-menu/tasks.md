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
- [x] Étape 3 : `MenuAction::OpenSettings` et `MenuAction::Quit` prouvés par `settings_and_quit_send_their_own_request` (`crates/macos/tests/presentation/menu.rs`) ; rouge vu sur une version provisoire qui n'envoyait rien : `left: []`, `right: [Request(OpenSettings), Request(Quit)]`.

Mutation des fichiers modifiés aux étapes 2 et 3 : `crates/application/src/dictation_requests.rs`, premier passage 2 survivants (`DictationRequests::open_settings` et `quit` remplacés par `()` : seuls les tests de `macos` les appelaient) ; test `requests_reach_the_queue_in_order` (`crates/application/tests/dicter/boucle.rs`) complété ; second passage : 7 détectés, 9 non compilables, aucun survivant. `crates/macos/src/presentation.rs` et `crates/macos/src/texts.rs` : 25 détectés, 3 délais dépassés (comptés détectés), 6 non compilables, aucun survivant. `crates/domain/src/dictation.rs` : deux valeurs d'énumération ajoutées, aucun mutant nouveau.

Mutation de `crates/domain/src/interface_language.rs`

### Étape 2 — Textes du menu
- [x] interface.parler-la-langue-du-mac.menu-dans-les-six-langues : rouge → vert → nettoyage

### Étape 3 — Présentation du menu
- [x] menu.proposer.ordre (présentation) : rouge → vert → nettoyage
- [x] menu.proposer.pendant-la-dictee (présentation) : rouge → vert → nettoyage

### Étape 4 — Domaine : « Quitter » et « Réglages… »
- [x] Transitions de « Quitter » et « Réglages… » dans `Dictation`, propriété après `Request::Quit` : rouge → vert → nettoyage

### Étape 5 — Cas d'usage `Dictate`
- [ ] menu.proposer.repos (partie 2) : rouge → vert → nettoyage
- [ ] menu.proposer.pendant-la-dictee (partie 2) : rouge → vert → nettoyage
- [ ] menu.proposer.arreter-pendant-le-demarrage : rouge → vert → nettoyage
- [ ] menu.proposer.arreter-perime : rouge → vert → nettoyage
- [ ] menu.proposer.demarrer-perime : rouge → vert → nettoyage
- [ ] menu.proposer.demarrage-refuse : rouge → vert → nettoyage
- [ ] menu.proposer.reglages : rouge → vert → nettoyage
- [ ] menu.proposer.reglages-pendant-la-dictee : rouge → vert → nettoyage
- [ ] menu.proposer.reglages-sans-autorisation : rouge → vert → nettoyage
- [ ] menu.proposer.quitter-au-repos (partie 2) : rouge → vert → nettoyage
- [ ] menu.proposer.quitter-pendant-la-dictee (partie 2) : rouge → vert → nettoyage
- [ ] menu.proposer.quitter-pendant-le-demarrage : rouge → vert → nettoyage
- [ ] menu.proposer.quitter-sans-bip-ni-message : rouge → vert → nettoyage
- [ ] menu.proposer.quitter-moteur-qui-ne-s-arrete-pas : rouge → vert → nettoyage
- [ ] menu.proposer.quitter-pendant-l-ecriture : rouge → vert → nettoyage
- [ ] menu.proposer.quitter-pendant-l-ecriture-sans-reponse : rouge → vert → nettoyage
- [ ] menu.proposer.quitter-puis-raccourci : rouge → vert → nettoyage
- [ ] menu.proposer.quitter-et-fin-du-moteur-simultanes : rouge → vert → nettoyage
- [ ] menu.proposer.quitter-sans-autorisation : rouge → vert → nettoyage

### Étape 6 — Interface AppKit
- [ ] `StatusIcon` construit depuis `status_menu_entries`, `AppKitDisplay::open_settings` et `quit_application` (niveau 3) : rouge → vert → nettoyage

### Étape 7 — Bout en bout (niveau 4)
- [ ] menu.proposer.repos (partie 4) : rouge → vert → nettoyage
- [ ] menu.proposer.ordre : rouge → vert → nettoyage
- [ ] menu.proposer.pendant-la-dictee (partie 4) : rouge → vert → nettoyage
- [ ] menu.proposer.premier-plan-garde : rouge → vert → nettoyage
- [ ] menu.proposer.quitter-au-repos (partie 4) : rouge → vert → nettoyage
- [ ] menu.proposer.quitter-pendant-la-dictee (partie 4) : rouge → vert → nettoyage
- [ ] menu.proposer.quitter-sans-programme-orphelin : rouge → vert → nettoyage
- [ ] interface.parler-la-langue-du-mac.menu-en-italien : rouge → vert → nettoyage
- [ ] interface.parler-la-langue-du-mac.menu-en-anglais-a-defaut : rouge → vert → nettoyage

### Étape 8 — Ontologie et traçabilité (session principale)
- [ ] Noms de code reportés à l'ontologie (session principale)

- [ ] Suite complète, couverture, mutation au-dessus des seuils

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
| menu.proposer.repos | ❌ non fait | étape suivante du plan |
| menu.proposer.quitter-pendant-la-dictee | ❌ non fait | étape suivante du plan |
| menu.proposer.ordre | 🟡 appui posé, preuve au niveau 4 (étape 7) | `crates/macos/tests/presentation/menu.rs` `at_rest_the_menu_is_start_separator_settings_separator_quit`, `the_menu_identifiers_are_those_of_accessibility` (appui, sans `@spec` : le critère est de niveau 4) ; commit 4becb02 ; rouge vu : compilation (`unresolved imports macos::presentation::StatusMenuEntry, status_menu_entries`) ; le contenu au repos était déjà juste dans la version provisoire, donc pas de rouge de comportement propre à ce test |
| menu.proposer.pendant-la-dictee | 🟡 appui posé, preuve aux niveaux 2 et 4 (étapes 5 et 7) | `crates/macos/tests/presentation/menu.rs` `while_dictating_only_the_first_item_changes_in_place` (appui, sans `@spec`) ; commit 4becb02 ; rouge vu sur une version provisoire au premier élément figé : `left: Item { id: "vox.menu.dicter", label: MenuStart, action: Start }`, `right: … label: MenuStop, action: Stop` |
| menu.proposer.arreter-pendant-le-demarrage | ❌ non fait | étape suivante du plan |
| menu.proposer.arreter-perime | ❌ non fait | étape suivante du plan |
| menu.proposer.demarrer-perime | ❌ non fait | étape suivante du plan |
| menu.proposer.demarrage-refuse | ❌ non fait | étape suivante du plan |
| menu.proposer.premier-plan-garde | ❌ non fait | étape suivante du plan |
| menu.proposer.reglages | ❌ non fait | étape suivante du plan |
| menu.proposer.reglages-pendant-la-dictee | ❌ non fait | étape suivante du plan |
| menu.proposer.reglages-sans-autorisation | ❌ non fait | étape suivante du plan |
| menu.proposer.quitter-au-repos | ❌ non fait | étape suivante du plan |
| menu.proposer.quitter-pendant-le-demarrage | ❌ non fait | étape suivante du plan |
| menu.proposer.quitter-sans-bip-ni-message | ❌ non fait | étape suivante du plan |
| menu.proposer.quitter-moteur-qui-ne-s-arrete-pas | ❌ non fait | étape suivante du plan |
| menu.proposer.quitter-sans-programme-orphelin | ❌ non fait | étape suivante du plan |
| menu.proposer.quitter-pendant-l-ecriture | ❌ non fait | étape suivante du plan |
| menu.proposer.quitter-pendant-l-ecriture-sans-reponse | ❌ non fait | étape suivante du plan |
| menu.proposer.quitter-puis-raccourci | ❌ non fait | étape suivante du plan |
| menu.proposer.quitter-et-fin-du-moteur-simultanes | ❌ non fait | étape suivante du plan |
| menu.proposer.quitter-sans-autorisation | ❌ non fait | étape suivante du plan |
| interface.parler-la-langue-du-mac.menu-en-italien | ❌ non fait | étape suivante du plan |
| interface.parler-la-langue-du-mac.menu-dans-les-six-langues | ✅ fait | `crates/macos/tests/presentation/textes.rs` `the_four_menu_texts_exist_in_the_six_languages_and_settings_ends_with_the_ellipsis` (et `the_menu_texts_are_those_of_apple_in_each_language` pour les douze textes du plan) ; commit d31e4a5 ; rouge vu : d'abord `no variant … named MenuSettings found for enum TextKey` (compilation), puis, clés ajoutées sans textes, `texte « menu-reglages » absent du catalogue de` |
| interface.parler-la-langue-du-mac.menu-en-anglais-a-defaut | ❌ non fait | étape suivante du plan |

Étape 3 : `MenuAction::OpenSettings` et `MenuAction::Quit` prouvés par `settings_and_quit_send_their_own_request` (`crates/macos/tests/presentation/menu.rs`) ; rouge vu sur une version provisoire qui n'envoyait rien : `left: []`, `right: [Request(OpenSettings), Request(Quit)]`.

Mutation des fichiers modifiés aux étapes 2 et 3 : `crates/application/src/dictation_requests.rs`, premier passage 2 survivants (`DictationRequests::open_settings` et `quit` remplacés par `()` : seuls les tests de `macos` les appelaient) ; test `requests_reach_the_queue_in_order` (`crates/application/tests/dicter/boucle.rs`) complété ; second passage : 7 détectés, 9 non compilables, aucun survivant. `crates/macos/src/presentation.rs` et `crates/macos/src/texts.rs` : 25 détectés, 3 délais dépassés (comptés détectés), 6 non compilables, aucun survivant. `crates/domain/src/dictation.rs` : deux valeurs d'énumération ajoutées, aucun mutant nouveau.

Mutation de `crates/domain/src/interface_language.rs` : premier passage 1 survivant (`||` remplacé par `&&` dans le contrôle « 2 ou 3 lettres ASCII ») ; contrôle redondant (seuls six identifiants exacts de deux lettres donnent une langue), donc mutant équivalent : contrôle retiré, comportement inchangé (mêmes tests verts). Second passage : 9 détectés sur 9 viables (5 non compilables), aucun survivant.

Étape 4 : transitions de « Quitter » et « Réglages… » dans `Dictation` (`DictationState::{WritingBeforeQuit, Quitting, Quit}`, `Effect::{OpenSettings, QuitApplication}`, `Dictation::engines_finished`). Tests de niveau 1, appui des critères `menu.proposer.*` du niveau 2 (sans `@spec`, prouvés à l'étape 5) : `crates/domain/tests/dictee/quitter.rs` (17 tests : chaque état de départ, demandes ignorées après « Quitter », écriture laissée finir ou échue, signaux du moteur ignorés, une seule demande de fin, « Réglages… » sans toucher la dictée) ; propriété `after_quit_no_dictation_starts_nothing_is_written_and_the_end_is_asked_once` (`@rule dictee.tout-arret-ecrit`, `@rule dictee.une-seule-a-la-fois`) dans `crates/domain/tests/dictee/proprietes.rs`, dont la propriété existante reçoit aussi `OpenSettings`, `Quit` et `engines_finished`. Rouge vu sur une version provisoire (types ajoutés, aucune transition) : 16 échecs, dont `quit_while_listening_writes_nothing_and_plays_no_beep` (`left: []`, `right: [StopEngine(SessionId(1)), Show(Hidden)]`), `after_quit_while_listening_the_engine_signals_are_ignored` (`left: [StopEngine(SessionId(1)), Show(Hidden), Beep(End), Write(SessionId(1), TextToWrite("Bonjour. à tous ")), Ended(EngineStopped)]`), `engines_finished_while_quitting_asks_once_for_the_end_of_the_application` (`left: []`, `right: [QuitApplication]`), `open_settings_at_rest_…` (`left: []`, `right: [OpenSettings]`) ; la propriété a trouvé `before_quit = [], after_quit = [(Request(Toggle), 0)]` (graine gardée dans `crates/domain/tests/proptest-regressions/proprietes.txt`). Test et code dans le même commit 7abdc9c (barrière).

`Dictate::apply` (application) ignore pour l'instant `Effect::OpenSettings` et `Effect::QuitApplication` : branche vide ajoutée pour compiler, remplacée à l'étape 5 (ports `open_settings`, `quit_application`). Comportement de l'application inchangé : `engines_finished` n'est pas encore appelé, donc « Quitter » laisse l'application en `Quitting`, sans la terminer, jusqu'à l'étape 5.

Mutation de `crates/domain/src/dictation.rs` (lignes changées, `--in-diff`) : premier passage 1 survivant (garde `current == session` de la fin d'écriture avant « Quitter » remplacée par `true`) ; test `the_end_of_the_writing_before_quit_leads_to_quitting_without_notice_nor_icon` complété (l'état ne change pas sur la réponse d'une autre écriture) ; second passage : 25 détectés, 2 non compilables, aucun survivant.

## Rapport de cohérence
- Écarts trouvés :
  - évolution voulue : `macos::application::interface_language` branché sur `from_preferred_languages` dès l'étape 1 (le plan le range à l'étape 6) : `pick_language` supprimée à l'étape 1, le lanceur ne compilait plus sans ce branchement.
  - évolution voulue : le plan décrit la lecture « première partie de 2 ou 3 lettres ASCII, sinon illisible » ; le contrôle de longueur et de lettres n'est pas écrit, car il ne change aucun résultat (seuls `de`, `en`, `es`, `fr`, `it`, `pt` donnent une langue). Comportement identique, prouvé par `a_first_part_of_one_or_four_letters_or_with_a_non_letter_is_unreadable`.
  - évolution voulue : `Request::OpenSettings`, `Request::Quit` (domaine) et `DictationRequests::open_settings`, `quit` (application) ajoutés dès l'étape 3 (le plan les range aux étapes 4 et 5) : le test de l'étape 3 lit ces demandes dans la file. Le domaine les ignore pour l'instant (aucune transition) ; leurs règles viennent à l'étape 4.
  - évolution voulue : les tests de l'étape 3 portent un commentaire « Appui de » et non `@spec`, comme les autres tests d'appui du projet : `menu.proposer.ordre` et `.pendant-la-dictee` restent à prouver aux niveaux 2 et 4.
  - doute : « rouge commité seul » impossible avec la barrière de commit actuelle (elle joue tous les tests) ; rouge vu et relevé ici.
- Décisions à valider : aucune.
