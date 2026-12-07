# Journal — reglages

Tenu par la session principale (`/change`) : une ligne à la fin de chaque étape et de chaque passage d'un agent. Sert à mesurer le coût du changement ; l'heure vient de la commande `date`, jamais d'une estimation. Les jetons ne sont pas accessibles aux agents : à relever par l'humain dans l'outil de facturation.

| Étape | Agent | Début | Fin | Durée (min) | Résultat |
|---|---|---|---|---|---|
| Proposition | session principale | 18:08 | 18:08 | 0 | écrite |
| QA, préparation | qa | 18:08 | 18:14 | 0 | 61 critères ajoutés, plan de test ; champ de texte des Réglages absent de la maquette, à trancher |
| Architecte | architect | 18:14 | 18:25 | 0 | 11 étapes ; champ d'essai ajouté, approbation de macOS comptée comme refus, dépendance objc2-service-management à vérifier |
| Designer | designer | 18:26 | 18:32 | 0 | fenêtre 560 × 580 pt, champ d'essai sur trois lignes, ordre ⌃⌥⇧⌘ d'Apple, raccourcis d'édition à trancher |
| Ontologie | session principale | 18:26 | 18:29 | 0 | fichier des réglages, lancement à l'ouverture de session, attente d'un geste ; limite du fichier alignée sur 1 Mo |
| QA, critères demandés par l'architecte et le designer | qa | 18:32 | 18:35 | 0 | 13 critères ajoutés ; 3 points tranchés par la session principale |
| Architecte, passe légère | architect | 18:32 | 18:36 | 0 | cohérent ; raccourcis d'édition interceptés dans la fenêtre |
| Validation de la préparation | session principale (droit donné par l'humain) | 18:36 | 18:36 | 0 | validée ; étapes du domaine sans lien avec le menu commencées avant sa fusion |

## Totaux
- Durée totale : <min> ; dont attente de l'humain : <min>
- Allers-retours juge / développeur : <n> sur 2 au plus
