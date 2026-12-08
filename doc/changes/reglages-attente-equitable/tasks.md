# Tâches — reglages-attente-equitable

Bug : le test de la rafale d'enregistrements échoue une fois sur trois pendant la couverture de la livraison. Dossier léger (bug).

## Tâches
- [x] Ontologie mise à jour (Réglages : attente dans une même instance ; écart « défaut » ajouté et marqué corrigé)
- [x] Spécification mise à jour (critère `reglages.appliquer.attente-dans-l-application`)
- [x] reglages.appliquer.attente-dans-l-application : rouge → vert → nettoyage
- [x] reglages.appliquer.relance : non-régression
- [x] reglages.appliquer.tout-de-suite : non-régression
- [x] reglages.appliquer.valeurs-par-defaut : non-régression
- [x] reglages.appliquer.libelles : non-régression
- [x] reglages.appliquer.enregistrement-entier : non-régression
- [x] reglages.appliquer.enregistrements-simultanes : défaut reproduit par `reglages.appliquer.attente-dans-l-application`, corrigé, rafale rejouée
- [x] reglages.appliquer.fichier-prive : non-régression
- [x] reglages.appliquer.restes-d-un-arret-retires : non-régression
- [x] reglages.appliquer.lien-symbolique-remplace : non-régression
- [x] reglages.appliquer.dossier-non-synchronise : non-régression
- [x] reglages.appliquer.premier-enregistrement : non-régression
- [x] reglages.appliquer.changements-rapproches : non-régression
- [x] reglages.appliquer.fichier-verrouille : non-régression
- [x] reglages.appliquer.fichier-verrouille-sous-le-controle-change : non-régression
- [x] reglages.appliquer.bips-pendant-la-dictee : non-régression
- [x] reglages.appliquer.modification-externe : non-régression
- [x] reglages.appliquer.modification-externe-puis-changement : non-régression
- [x] reglages.appliquer.champ-inconnu-garde : non-régression
- [x] reglages.appliquer.ecriture-pendant-la-mise-de-cote : non-régression
- [x] reglages.appliquer.ecriture-pendant-la-reprise : non-régression
- [x] reglages.appliquer.mises-de-cote-simultanees : non-régression
- [x] reglages.appliquer.nettoyages-simultanes : non-régression
- [x] reglages.appliquer.verrou-libere-apres-arret : non-régression
- [x] reglages.appliquer.verrou-non-obtenu : non-régression
- [x] Commentaire du module du fichier des réglages mis à jour (`doc/architecture.md` ne décrit pas la concurrence des réglages : inchangé)
- [x] Stabilité : rafale et nouvelle preuve rejouées 20 fois sous charge ; suite instrumentée rejouée (voir bilan)
- [x] Suite complète, couverture au-dessus des seuils (barrière de commit) ; mutation ciblée du fichier modifié (voir bilan)

## Bilan

Symptôme : pendant `scripts/ci.sh --livraison` (couverture, toute la suite en parallèle sous instrumentation), `many_saves_from_many_threads_always_leave_a_whole_file_and_no_temporary_file` échoue une fois sur trois : « une écriture a échoué ».

Reproduction, sans dépendre de la charge : `crates/infrastructure/tests/reglages/attente.rs`. Des enregistrements de la même instance gardent tour à tour le verrou 400 ms chacun (le test compte le temps et vérifie qu'aucun autre ne prend le verrou pendant ce temps) : le dernier attend plus de 1 s en tout. Le rouge ci-dessous a été vu avec cinq enregistrements (1,6 s) ; le test en compte sept (2,4 s pour le dernier) depuis la reprise des survivants de la mutation.

Commit du test et du code : `e9d3ba5`. Rouge vu sur le code d'avant la correction (sortie copiée de `cargo nextest run -p infrastructure --test reglages attente`) :
- `saves_of_the_same_application_wait_their_turn_beyond_one_second_and_all_succeed` : « une opération a échoué parce qu'une autre de la même application tenait le verrou », `left: [(0, Err(SettingsFileError)), (1, Err(SettingsFileError)), (2, Ok(())), (3, Ok(())), (4, Ok(()))]`.
- `a_turn_kept_without_end_makes_the_waiting_save_fail_after_a_bounded_wait_and_change_nothing` : « le second a renoncé après 1.209s, avant 2s ».
- Test et code commités ensemble : la barrière de commit joue toute la suite et refuse un test rouge.

Cause (prouvée par le rouge) : le verrou du dossier des réglages se prenait par 200 essais espacés de 5 ms, sans ordre ; le délai de 1 s, écrit pour une autre instance, comptait aussi l'attente des autres opérations de la même instance. Classement : défaut d'intégration (le verrou du 08/12/2026 contredisait `reglages.appliquer.enregistrements-simultanes`).

Autres endroits vérifiés : un seul verrou par essais répétés dans le code (`try_lock`, `crates/infrastructure/src/settings_file.rs`) ; les trois opérations (lecture, mise de côté, mise en place d'un enregistrement) passent par lui, donc toutes profitent de la correction.

Correction : avant le verrou entre processus, une file par dossier des réglages dans le processus (appareil et numéro du dossier), servie dans l'ordre d'arrivée ; attente bornée par ses progrès (nombre de tours rendus) : échec seulement si aucun tour n'est rendu pendant 200 tranches pleines de 10 ms (2 s). Celui qui renonce quitte la file. Le verrou entre processus est inchangé (1 s face à une autre instance, rendu à la mort du processus).

Niveau de capitalisation : 3. La correction est dans le verrou commun aux trois opérations, dont le contrat est testé (`attente.rs`, `concurrence.rs`) ; la cause est écrite dans l'ontologie (écart « défaut », corrigé) et dans un critère de la spécification. Pas de niveau 4 : défaut vu une fois, sans famille récidivante.

Mesures de stabilité (après correction) :
- Version finale : 20 passages de suite de `cargo nextest run -p infrastructure --test reglages --test-threads 16` (88 tests, dont la rafale et les deux preuves), pendant que 12 processus `yes` occupaient les 10 cœurs : 20 réussis, 0 échec, 2,9 à 3,1 s par passage.
- Version de la première correction (file servie dans l'ordre d'arrivée, progrès vus par le changement de détenteur), avant la reprise des survivants :
- 20 passages de suite de `cargo nextest run -p infrastructure --test reglages --test-threads 16` (88 tests, dont la rafale et les deux nouvelles preuves), pendant que 12 processus `yes` occupaient les 10 cœurs : 20 réussis, 0 échec, 2,5 à 2,8 s par passage.
- Même charge sur le code d'avant la correction, 20 passages sans les nouvelles preuves : 20 réussis. La charge du processeur seule ne reproduit pas l'échec de la rafale ; seul le test déterministe le fait.
- Même version, condition de l'échec d'origine : 20 passages de toute la suite instrumentée (`cargo llvm-cov nextest --workspace --branch`, 1 274 tests) : 20 réussis, 0 échec, 16 à 37 s de tests par passage ; pendant ces passages, 100 passages de la suite des réglages (`--test-threads 16`) tournaient en même temps : 100 réussis, 0 échec.

Mutation ciblée du code ajouté (`cargo mutants --package infrastructure --file crates/infrastructure/src/settings_file.rs --re 'Turn|all_turns|lock_settings_dir'`, tests des réglages) :
- Premier passage : 7 tués, 3 survivants, 1 délai dépassé, 10 non viables. Survivants : remise à zéro de l'attente au changement de détenteur (`!=` en `==`), retrait de celui qui renonce (`!=` en `==`), oubli d'un dossier sans tour (`forget_if_idle` vidée).
- Traitement : progrès comptés par les tours rendus (un instant sans détenteur ne masque plus un changement) ; preuve à sept enregistrements (2,4 s, au-delà de la borne de 2 s) ; enregistrement suivant après un renoncement ; oubli des dossiers retiré (une entrée par dossier servi, effet sur la mémoire seulement, inobservable).
- Second passage : 9 tués, 0 survivant, 10 non viables, 2 délais dépassés. Les deux (`!=` en `==` sur les tours rendus, `+=` en `*=` sur les tranches) rendent l'attente sans fin : les tests qui simulent une seconde instance dans le fil de la première attendent alors pour toujours, ce que seul le délai de l'outil arrête.

| Exigence / critère / règle | État | Prouvé par |
|---|---|---|
| reglages.appliquer.attente-dans-l-application | ✅ fait | crates/infrastructure/tests/reglages/attente.rs |
| reglages.appliquer.relance | ✅ non-régression | crates/infrastructure/tests/reglages/enregistrer.rs |
| reglages.appliquer.tout-de-suite | ✅ non-régression | crates/application/tests/dicter/reglages.rs |
| reglages.appliquer.valeurs-par-defaut | ✅ non-régression | crates/domain/tests/reglages/lecture.rs, crates/infrastructure/tests/reglages/lecture.rs |
| reglages.appliquer.libelles | ✅ inchangé, non rejoué (niveau 4, fin de fonction) | crates/infrastructure/tests/mac/reglages.rs |
| reglages.appliquer.enregistrement-entier | ✅ non-régression | crates/infrastructure/tests/reglages/enregistrer.rs |
| reglages.appliquer.enregistrements-simultanes | ✅ fait (défaut corrigé) | crates/infrastructure/tests/reglages/fichier_temporaire.rs |
| reglages.appliquer.fichier-prive | ✅ non-régression | crates/infrastructure/tests/reglages/fichier_temporaire.rs |
| reglages.appliquer.restes-d-un-arret-retires | ✅ non-régression | crates/infrastructure/tests/reglages/fichier_temporaire.rs |
| reglages.appliquer.lien-symbolique-remplace | ✅ non-régression | crates/infrastructure/tests/reglages/fichier_temporaire.rs |
| reglages.appliquer.dossier-non-synchronise | ✅ non-régression | crates/infrastructure/tests/reglages/fichier_temporaire.rs |
| reglages.appliquer.premier-enregistrement | ✅ non-régression | crates/infrastructure/tests/reglages/enregistrer.rs |
| reglages.appliquer.changements-rapproches | ✅ non-régression | crates/infrastructure/tests/reglages/enregistrer.rs |
| reglages.appliquer.fichier-verrouille | ✅ non-régression | crates/application/tests/dicter/reglages.rs, crates/application/tests/regler/enregistrer.rs, crates/infrastructure/tests/reglages/enregistrer.rs |
| reglages.appliquer.fichier-verrouille-sous-le-controle-change | ✅ non-régression | crates/application/tests/dicter/reglages.rs, crates/application/tests/surveiller/choisir.rs |
| reglages.appliquer.bips-pendant-la-dictee | ✅ non-régression | crates/application/tests/dicter/reglages.rs |
| reglages.appliquer.modification-externe | ✅ non-régression | crates/infrastructure/tests/reglages/enregistrer.rs |
| reglages.appliquer.modification-externe-puis-changement | ✅ non-régression | crates/infrastructure/tests/reglages/enregistrer.rs |
| reglages.appliquer.champ-inconnu-garde | ✅ non-régression | crates/domain/tests/reglages/lecture.rs, crates/infrastructure/tests/reglages/enregistrer.rs |
| reglages.appliquer.ecriture-pendant-la-mise-de-cote | ✅ non-régression (variante sans attente : échec après 2 s, voir écarts) | crates/infrastructure/tests/reglages/concurrence.rs |
| reglages.appliquer.ecriture-pendant-la-reprise | ✅ non-régression (variante sans attente : échec après 2 s, voir écarts) | crates/infrastructure/tests/reglages/concurrence.rs |
| reglages.appliquer.mises-de-cote-simultanees | ✅ non-régression (seconde mise de côté : échec après 2 s, voir écarts) | crates/infrastructure/tests/reglages/concurrence.rs |
| reglages.appliquer.nettoyages-simultanes | ✅ non-régression | crates/infrastructure/tests/reglages/concurrence.rs |
| reglages.appliquer.verrou-libere-apres-arret | ✅ non-régression | crates/infrastructure/tests/reglages/concurrence.rs |
| reglages.appliquer.verrou-non-obtenu | ✅ non-régression | crates/infrastructure/tests/reglages/concurrence.rs |

## Rapport de cohérence
- Écarts trouvés :
  - doute : les critères `reglages.appliquer.ecriture-pendant-la-mise-de-cote`, `reglages.appliquer.ecriture-pendant-la-reprise` et `reglages.appliquer.mises-de-cote-simultanees` simulent la seconde instance par un second fichier des réglages appelé dans le fil de la première, au pire moment. Ce second appel attend désormais le tour de la première, qui ne peut pas avancer, et échoue après 2 s au lieu de 1 s. L'issue spécifiée (échec sans rien modifier) est inchangée ; seule la durée change.
  - doute : `reglages.appliquer.enregistrements-simultanes` parle de « huit instances », mais son test les fait tourner dans un même processus (huit fils). Avec la correction, elles se comportent comme les opérations d'une même instance. Entre vrais processus, l'attente reste celle du verrou entre processus (hors périmètre).
- Décisions à valider : aucune (borne de 2 s décidée par l'agent, écrite en hypothèse dans la spécification).
