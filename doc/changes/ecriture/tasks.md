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
- [ ] dictee.ecrire.espace-finale : rouge → vert → nettoyage (niveaux 2 et 3)
- [ ] dictee.rien-si-vide.aucune-parole, .seulement-des-espaces, .espaces-insecables, .seulement-des-caracteres-de-controle — arrêt de la dictée sans `Write` ni message (`Dictation::stop` branché sur `TextToWrite::from_recognized`)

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

### Étape 5 — mesure préalable (niveau 3)
- [ ] dictee.refuser-en-saisie-securisee.etat-lu : rouge → vert → nettoyage

### Étape 6 — frappe réelle (niveau 3)
- [ ] Partie de niveau 3 de dictee.ecrire.retour-a-la-ligne
- [ ] dictee.ecrire.caracteres : rouge → vert → nettoyage
- [ ] dictee.ecrire.presse-papiers-intact : rouge → vert → nettoyage
- [ ] dictee.ecrire.presse-papiers-temoin : rouge → vert → nettoyage
- [ ] dictee.ecrire.sans-champ-qui-a-le-focus : rouge → vert → nettoyage
- [ ] dictee.ecrire.selection-remplacee : rouge → vert → nettoyage
- [ ] dictee.ecrire.long : rouge → vert → nettoyage
- [ ] dictee.ecrire.frappe-pendant-l-ecriture : rouge → vert → nettoyage
- [ ] dictee.ecrire.graphemes-composes : rouge → vert → nettoyage
- [ ] dictee.ecrire.emoji-a-cheval : rouge → vert → nettoyage
- [ ] dictee.ecrire.disposition-du-clavier : rouge → vert → nettoyage
- [ ] dictee.ecrire.touche-de-modification-tenue : rouge → vert → nettoyage
- [ ] dictee.ecrire.presse-papiers-riche : rouge → vert → nettoyage
- [ ] dictee.ecrire.presse-papiers-vide : rouge → vert → nettoyage
- [ ] dictee.ecrire.programme-du-clavier-absent : rouge → vert → nettoyage
- [ ] dictee.refuser-en-saisie-securisee.champ-reste-vide : rouge → vert → nettoyage
- [ ] dictee.refuser-en-saisie-securisee.tenue-par-une-autre-application : rouge → vert → nettoyage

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

## Rapport de cohérence
- Écarts trouvés : aucun.
- Décisions à valider : aucune.
