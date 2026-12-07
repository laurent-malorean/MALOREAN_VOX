# Journal — dictee

Tenu par la session principale (`/change`) : une ligne à la fin de chaque étape et de chaque passage d'un agent. Sert à mesurer le coût du changement ; l'heure vient de la commande `date`, jamais d'une estimation. Les jetons ne sont pas accessibles aux agents : à relever par l'humain dans l'outil de facturation.

| Étape | Agent | Début | Fin | Durée (min) | Résultat |
|---|---|---|---|---|---|
| Isoler et confronter | session principale | 14:31 | 14:30 | — | proposition, 13 exigences, hypothèses validées |
| QA, préparation | qa | 14:33 | 14:34 | — | 28 critères ajoutés, plan de test, aucun « À clarifier » |
| Architecte | architect | 14:36 | 14:42 | — | plan technique en 9 étapes, ontologie complétée, 8 dépendances d'interface |
| QA, complément | qa | 14:45 | 14:46 | 1 | 2 critères (échec sans annonce, son local) |
| Designer | designer | 14:45 | 14:45 | — | plan d'interface, aucun nouveau patron |
| Architecte, passe légère | architect | 14:49 | 14:46 | — | cohérent ; identifiants d'accessibilité fixes ; test des traductions |
| Validation de la préparation | session principale (droit donné par l'humain) | 14:46 | 14:46 | 0 | validée |
| Développement TDD, 9 étapes, un agent par étape | developer | 14:53 | 16:44 | 111 | application construite ; tests des niveaux 3 et 4 écrits, non joués |
| Juge, passage 1 | judge | 16:46 | 16:51 | — | À reprendre : 3 bloquants, 8 mineurs |

## Totaux
- Durée totale : <min> ; dont attente de l'humain : <min>
- Allers-retours juge / développeur : <n> sur 2 au plus
