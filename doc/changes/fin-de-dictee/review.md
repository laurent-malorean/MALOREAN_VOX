# Revue — fin-de-dictee

<!-- Le juge ajoute un passage à la fin à chaque évaluation. Le dernier verdict compte.
     La ligne « Verdict » contient exactement « Accepté » ou « À reprendre ».
     La ligne « Révision » cite le commit jugé (git rev-parse HEAD) : aucun fichier hors
     de doc/ ne doit changer après lui, sinon un nouveau passage est requis. -->

## Passage 1
Verdict : À reprendre
Révision : fd3f48ab24734e65e74e4e94c168954f799c9c3b

### Points
- [bloquant] branche `fin-de-dictee` — la branche ne contient plus la dernière version de `main` : `main` a avancé d'un commit (`6f48d4a`, maquettes de la fenêtre d'accueil, documentation seule) depuis la resynchronisation — attendu : refusionner `main`, puis nouveau passage (aucun code ne change, la révision jugée reste valable pour le fond).
- [mineur] `doc/changes/fin-de-dictee/tasks.md` (critère `evenements-sans-effet`) — la « ligne illisible » n'est pas prouvée par un test de ce changement (l'adaptateur la jette avant le domaine) ; le bilan le dit — attendu : renvoyer au test existant de l'adaptateur par son nom dans le bilan, ou retirer la mention du critère.
- [mineur] `crates/domain/src/dictation.rs`, `Dictation::finish` — retour de garde hors `Finishing` non couvert (inatteignable par les points d'entrée) ; couverture du fichier 98,29 % lignes, au-dessus du seuil — attendu : aucun, à garder en tête.
- [mineur] niveaux 3 et 4 (`moteur-finit-apres-l-ordre`, `dernier-mot-ecrit`) écrits, compilent, non joués (autorisation d'accessibilité du lanceur) ; la spécification les marque ✅ alors qu'ils n'ont jamais tourné — décision déjà écrite : reportés au test final humain ; la livraison reste refusée tant que `scripts/ci.sh --fonction` n'a pas tourné (ontologie, ligne « manque »).

### Vérifications faites
- Conformité : les 24 critères de `dictee.finir-la-transcription` et celui de saisie sécurisée ont un test à leur identifiant ; les critères `dictee.arreter.*` repassés en ❌ ont été adaptés ; rien hors périmètre (le moteur `vox-moteur` n'est pas touché, aucun fichier de `application/src` ni `infrastructure/src` modifié).
- Architecture : changement entièrement dans `domain::dictation` (aucun import d'adaptateur) ; le cas d'usage `Dictate` n'a pas changé : il reprend l'échéance du domaine (`deadline`) et lit la saisie sécurisée à l'écriture (donc relue à la fin de l'écoute, test `a_secure_input_turned_on_during_the_end_is_read_at_the_writing`). Une seule décision d'attente : `EndCause::waits_for_transcription`.
- Ontologie : règle `dictee.arret-attend-la-transcription` (colonne « Appliquée où » : `domain::dictation::Dictation`) conforme au code ; état `Finishing` et `quit_after` écrits ; chemins de `dictee.tout-arret-ecrit` (raccourci, menu, silence, arrêt du moteur) chacun couvert.
- Erreurs : échec ou fermeture du moteur pendant la fin = écriture du texte connu, sans message ; fin et délai simultanés = une seule écriture ; « Quitter » différé honoré après l'écriture ; ne bloque pas sur un moteur muet (délai 2 s, égal au délai de fin forcée du programme).
- Rouge : reproduit. Copie de travail jetable de la révision jugée, avec `waits_for_transcription` neutralisée (ancien comportement) : 42 tests sur 723 du domaine et du cas d'usage échouent, dont les tests de `fin_de_l_ecoute.rs`, d'`arreter.rs` et de `silence.rs`. Les tests prouvent donc le comportement. Copie supprimée.
- Tests : `cargo nextest run --workspace` : 1123 passés, 0 échec, 103 ignorés (niveaux 3 et 4, motif `mac:` déjà déclaré ; contrôle des exceptions vert).
- Mutation (`cargo mutants`, `crates/domain/src/dictation.rs`, nextest) : 94 mutants, 49 détectés, 45 non viables, 0 survivant (seuil 80 % ; aucun survivant sur règle critique). Le développeur annonçait 87 détectés / 7 non viables : écart de comptage dû à la viabilité, même verdict.
- Barrière `scripts/ci.sh` : verte, code inchangé depuis la dernière CI verte.
- Test d'abord : tests et code dans un même commit (`04e2811`), justifié au bilan (la barrière refuse un commit rouge) et rouge prouvé ci-dessus et au bilan : accepté.

## Passage 2
Verdict : Accepté
Révision : 487f4d80c98ed19cab5da1643155902f2f6ed0a2

### Points
- [mineur] `crates/domain/src/dictation.rs`, `Dictation::finish` — retour de garde hors `Finishing` non couvert (inatteignable par les points d'entrée) ; couverture du fichier au-dessus du seuil — attendu : aucun, à garder en tête (inchangé depuis le passage 1).
- [mineur] niveaux 3 et 4 (`moteur-finit-apres-l-ordre`, `dernier-mot-ecrit`) écrits, non joués ici ; décision déjà écrite : reportés au test final humain ; la livraison reste refusée tant que `scripts/ci.sh --fonction` n'a pas tourné (inchangé depuis le passage 1).

### Vérifications faites
- Point bloquant du passage 1 levé : `git merge-base --is-ancestor main HEAD` réussit (fusion `69fc82b`).
- Point mineur du passage 1 levé : `tasks.md` renvoie aux tests de l'adaptateur qui écartent la ligne illisible (commit `487f4d8`).
- Aucun fichier hors de `doc/` modifié depuis la révision jugée au passage 1 (`fd3f48a`) : le fond jugé au passage 1 (conformité, architecture, ontologie, erreurs, tests, rouge, mutation 0 survivant) reste valable.
- Barrière `scripts/ci.sh` : verte (contrôles communs OK ; code inchangé depuis la dernière CI verte).
