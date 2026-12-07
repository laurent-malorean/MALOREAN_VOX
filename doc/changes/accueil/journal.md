# Journal — accueil

Tenu par la session principale (`/change`) : une ligne à la fin de chaque étape et de chaque passage d'un agent. Sert à mesurer le coût du changement ; l'heure vient de la commande `date`, jamais d'une estimation. Les jetons ne sont pas accessibles aux agents : à relever par l'humain dans l'outil de facturation.

| Étape | Agent | Début | Fin | Durée (min) | Résultat |
|---|---|---|---|---|---|
| Proposition | session principale | 18:54 | 18:54 | 0 | écrite |
| QA, préparation | qa | 18:54 | 18:59 | 0 | 46 critères ajoutés, plan de test ; format de « déjà autorisé » et inscription dans la liste Accessibilité à trancher |
| Architecte | architect | 18:59 | 19:09 | 0 | 8 étapes ; « déjà autorisé » booléen, inscription Accessibilité au clic, dépendance block2 à vérifier |
| Designer | designer | 19:09 | 19:13 | 0 | fenêtre 560 × 460 pt, un bouton par ligne, focus et VoiceOver réglés |
| QA, critères demandés par le designer | qa | 19:13 | 19:17 | 0 | 13 critères ajoutés, 3 modifiés |
| Architecte, passe légère | architect | 19:13 | 19:14 | 0 | cohérent ; focus remis à zéro à l'ouverture seulement |
| Validation de la préparation | session principale (droit donné par l'humain) | 19:17 | 19:17 | 0 | validée ; code après la fusion des Réglages |
| Ontologie | general-purpose (pour la session principale) | 19:09 | 19:13 | 0 | suivi des autorisations, écoute du clavier, nouvelle version ; écarts avec le code corrigés |

## Totaux
- Durée totale : <min> ; dont attente de l'humain : <min>
- Allers-retours juge / développeur : <n> sur 2 au plus
