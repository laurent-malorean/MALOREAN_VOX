# Journal — icone-et-menu

Tenu par la session principale (`/change`) : une ligne à la fin de chaque étape et de chaque passage d'un agent. Sert à mesurer le coût du changement ; l'heure vient de la commande `date`, jamais d'une estimation. Les jetons ne sont pas accessibles aux agents : à relever par l'humain dans l'outil de facturation.

| Étape | Agent | Début | Fin | Durée (min) | Résultat |
|---|---|---|---|---|---|
| Proposition | session principale | 17:39 | 17:39 | 0 | écrite |
| QA, préparation | qa | 17:27 | 17:43 | — | 30 critères ajoutés, plan de test ; 3 points pour l'architecte |
| Architecte | architect | 17:44 | 17:48 | — | plan en 8 étapes, aucune dépendance ; ontologie à reporter |
| Ontologie reportée | session principale | 17:49 | 17:50 | 1 | noms et transitions de Quitter et de la langue |
| Designer | designer | 17:49 | 17:49 | — | plan d'interface du menu, rien ne remonte |
| Architecte, passe légère | architect | 17:52 | 17:50 | — | cohérent ; grisage automatique du menu coupé |
| Validation de la préparation | session principale (droit donné par l'humain) | 17:50 | 17:50 | 0 | validée |
| Développeur, étape 4 (Quitter et Réglages… dans le domaine) | developer | 18:07 | 18:13 | 0 | 2 commits, 16 rouges puis verts, mutation sans survivant |
| Développeur, étape 5 (cas d'usage) | developer | 18:14 | 18:20 | 0 | 2 commits, 19 critères, 14 rouges puis verts, 5 mutants détectés sur 5 |
| Développeur, étape 6 (interface AppKit) | developer | 18:20 | 18:25 | 0 | 2 commits, menu à cinq lignes, fin par AppKit, mutation sans survivant |
| Développeur, étape 7 (bout en bout) | developer | 18:25 | 18:33 | 0 | 9 tests de niveau 4 écrits, non joués (autorisations du Mac) |
| Juge, passage 1 | judge | 18:33 | 18:40 | 0 | à reprendre : hypothèses de la spécification non validées ; 5 points mineurs |
| Reprise | session principale et developer | 18:40 | 18:44 | 0 | hypothèses validées par délégation ; 5 points mineurs repris |
| Juge, passage 2 | judge | 18:44 | 18:48 | 0 | accepté ; tiret mal encodé dans les exceptions |
| Juge, passage 3 | judge | 18:49 | 18:51 | 0 | accepté sur cedb287 |
| QA, passe finale | qa | 18:51 | 18:52 | 0 | aucun échec ; 4 vérifications non jouées, au test de l'application finie (autorisations) |
| Fusion dans main | session principale (droit donné par l'humain) | 18:52 | 18:52 | 0 | avance rapide, barrière verte |

## Totaux
- Durée totale : <min> ; dont attente de l'humain : <min>
- Allers-retours juge / développeur : <n> sur 2 au plus
