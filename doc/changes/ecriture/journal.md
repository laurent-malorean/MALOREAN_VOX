# Journal — ecriture

Tenu par la session principale (`/change`) : une ligne à la fin de chaque étape et de chaque passage d'un agent. Sert à mesurer le coût du changement ; l'heure vient de la commande `date`, jamais d'une estimation. Les jetons ne sont pas accessibles aux agents : à relever par l'humain dans l'outil de facturation.

| Étape | Agent | Début | Fin | Durée (min) | Résultat |
|---|---|---|---|---|---|
| Isoler et confronter | session principale | 15:42 | 15:42 | 0 | proposition, 3 exigences |
| QA, préparation | qa | 15:42 | 15:45 | 3 | 27 critères, plan de test |
| Architecte | architect | 15:45 | 15:51 | — | plan technique, aucune dépendance ; ontologie reportée par la session principale |
| Validation de la préparation | session principale (droit donné par l'humain) | 15:51 | 15:51 | 0 | validée |
| Développement TDD, 7 étapes, un agent par étape | developer | 15:52 | 17:01 | 69 | étape 5 bloquée (lanceur non autorisé) ; tests des niveaux 3 et 4 écrits, non joués |
| Juge, passage 1 | judge | 17:08 | 17:13 | — | À reprendre : 5 bloquants, 5 mineurs |
| Reprise des points du juge | developer | 17:13 | 17:17 | 4 | ontologie, critère des Réglages déplacé, test de la saisie sécurisée écrit (non joué) |
| Juge, passage 2 | judge | 17:18 | 17:18 | — | À reprendre : seul bloquant, niveaux 3 et 4 en attente de l'autorisation du lanceur (humain) ; 2 mineurs |

## Totaux
- Durée totale : <min> ; dont attente de l'humain : <min>
- Allers-retours juge / développeur : <n> sur 2 au plus
