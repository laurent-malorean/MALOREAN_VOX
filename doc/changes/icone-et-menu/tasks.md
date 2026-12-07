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
- [x] Mutation de `crates/domain/src/interface_language.rs`

### Étape 2 — Textes du menu
- [x] interface.parler-la-langue-du-mac.menu-dans-les-six-langues : rouge → vert → nettoyage

### Étape 3 — Présentation du menu
- [ ] menu.proposer.ordre (présentation) : rouge → vert → nettoyage
- [ ] menu.proposer.pendant-la-dictee (présentation) : rouge → vert → nettoyage

### Étape 4 — Domaine : « Quitter » et « Réglages… »
- [ ] Transitions de « Quitter » et « Réglages… » dans `Dictation`, propriété après `Request::Quit` : rouge → vert → nettoyage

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
| menu.proposer.ordre | ❌ non fait | étape suivante du plan |
| menu.proposer.pendant-la-dictee | ❌ non fait | étape suivante du plan |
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
| interface.parler-la-langue-du-mac.menu-dans-les-six-langues | ✅ fait | `crates/macos/tests/presentation/textes.rs` `the_four_menu_texts_exist_in_the_six_languages_and_settings_ends_with_the_ellipsis` (et `the_menu_texts_are_those_of_apple_in_each_language` pour les douze textes du plan) ; commit du test et du code : voir « Étape 2 » ci-dessous ; rouge vu : d'abord `no variant … named MenuSettings found for enum TextKey` (compilation), puis, clés ajoutées sans textes, `texte « menu-reglages » absent du catalogue de` |
| interface.parler-la-langue-du-mac.menu-en-anglais-a-defaut | ❌ non fait | étape suivante du plan |

Mutation de `crates/domain/src/interface_language.rs` : premier passage 1 survivant (`||` remplacé par `&&` dans le contrôle « 2 ou 3 lettres ASCII ») ; contrôle redondant (seuls six identifiants exacts de deux lettres donnent une langue), donc mutant équivalent : contrôle retiré, comportement inchangé (mêmes tests verts). Second passage : 9 détectés sur 9 viables (5 non compilables), aucun survivant.

## Rapport de cohérence
- Écarts trouvés :
  - évolution voulue : `macos::application::interface_language` branché sur `from_preferred_languages` dès l'étape 1 (le plan le range à l'étape 6) : `pick_language` supprimée à l'étape 1, le lanceur ne compilait plus sans ce branchement.
  - évolution voulue : le plan décrit la lecture « première partie de 2 ou 3 lettres ASCII, sinon illisible » ; le contrôle de longueur et de lettres n'est pas écrit, car il ne change aucun résultat (seuls `de`, `en`, `es`, `fr`, `it`, `pt` donnent une langue). Comportement identique, prouvé par `a_first_part_of_one_or_four_letters_or_with_a_non_letter_is_unreadable`.
  - doute : « rouge commité seul » impossible avec la barrière de commit actuelle (elle joue tous les tests) ; rouge vu et relevé ici.
- Décisions à valider : aucune.
