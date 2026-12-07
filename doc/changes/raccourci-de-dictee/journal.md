# Journal — raccourci-de-dictee

Tenu par la session principale (`/change`) : une ligne à la fin de chaque étape et de chaque passage d'un agent. Sert à mesurer le coût du changement ; l'heure vient de la commande `date`, jamais d'une estimation. Les jetons ne sont pas accessibles aux agents : à relever par l'humain dans l'outil de facturation.

| Étape | Agent | Début | Fin | Durée (min) | Résultat |
|---|---|---|---|---|---|
| Isoler et confronter | session principale | 13:26 | 13:26 | 0 | proposition, 3 exigences |
| QA, préparation | qa | 13:27 | 13:30 | 3 | 28 critères ajoutés, 4 points ouverts (3 tranchés par l'agent, 1 à l'humain) |
| Architecte | architect | 13:30 | 13:36 | 6 | plan technique, 3 dépendances proposées |
| Validation de la préparation | session principale (délégation de l'humain) | 13:36 | 13:36 | 0 | validée ; disposition du clavier tranchée par l'agent à la demande de l'humain |
| Développement TDD | developer | 13:37 | 14:05 | 28 | 35 critères sur 40 prouvés en continu, mutation sans survivant ; 9 tests Mac écrits non joués (lanceur à autoriser) ; rouge commité seul impossible (à trancher) |
| Juge, passage 1 | judge | 14:06 | 14:11 | — | À reprendre : 1 bloquant (sleep 3,5 s dans un test), 12 mineurs ; mutation incomplète sans --cap-lints |
| Développeur, reprise | developer | 14:25 | 14:40 | 15 | bloquant et mineurs corrigés ; option de mutation refusée par le garde-fou de l'outil |
| Juge, passage 2 | judge | 14:41 | 14:25 | — | Accepté sur a747f0e, 7 mineurs |

## Totaux
- Durée totale : <min> ; dont attente de l'humain : <min>
- Allers-retours juge / développeur : <n> sur 2 au plus
