# Changement — raccourci-de-dictee

## Demande
Raccourci de dictée, première fonction de bout en bout : reconnaître le tapotement du raccourci de dictée (« ⌘ droite » par défaut) et les autres formes de raccourci dans toutes les applications, par l'écoute bas niveau du clavier (programme Swift `vox-clavier`), et basculer la dictée.

## Exigences touchées
- `raccourci.tapoter`
- `raccourci.ignorer-la-repetition`
- `raccourci.reconnaitre-exactement`

(Identifiants d'exigences, jamais de critères. Sert à générer `spec-extract.md`.)

## Confrontation
- Concepts et règles touchés : Raccourci de dictée, Touche seule, Tapotement ; `tapotement.limite`, `raccourci.une-pression-une-bascule`, `raccourci.bascule`.
- Contradictions : aucune.
- Classement : évolution voulue (première réalisation de la spécification validée).

## Décision
- Ce changement livre la reconnaissance du raccourci de dictée : le domaine décide, à partir des événements du clavier, quand la dictée bascule ; le programme Swift `vox-clavier` écoute le clavier de tout le Mac et transmet ses événements à l'application par lignes JSON (`doc/architecture.md`).
- « La dictée bascule » se prouve par une demande de bascule reçue par le port de la dictée. La dictée elle-même (démarrer, arrêter, écrire) vient avec la fonction dictée.
- `raccourci.partout` (preuve de bout en bout : panneau d'écoute visible au-dessus de l'application cible) part avec la fonction dictée, qui crée le panneau d'écoute : sans lui, ce critère ne peut pas être observé. Choisir le raccourci dans les Réglages (`raccourci.choisir`, refus, annulation, rétablissement) part avec la fonction Réglages.
- Le lanceur de tests (application autorisée une fois pour l'accessibilité, `doc/tests/strategie.md`) est créé ici : les tests de niveau 3 de `vox-clavier` en ont besoin.
- Conséquences : le format des messages de `vox-clavier` devient un contrat, prouvé au niveau 3 par aller-retour avec le vrai programme.
- Remplace : aucune.

## Impacts
- Ontologie : aucun changement attendu.
- Spécification : aucune exigence retirée ; critères complétés par le QA si besoin.
- Autres endroits qui supposaient l'ancienne règle : aucun.
- Dépendances ajoutées : à proposer par l'architecte (lecture des lignes JSON : `serde`, `serde_json`, si retenues), avec vérification de licence par `cargo deny`.

## Hors périmètre
- `raccourci.partout` (fonction dictée).
- Choisir, refuser, annuler l'attente, rétablir le raccourci (fonction Réglages).
- Démarrer et arrêter réellement une dictée.

## Décision prise en cours de développement (07/12/2026)
- Rouge non commité seul : la barrière de commit reste telle quelle, aucun commit ne porte un test en échec. Un test qui échoue signale soit un code à corriger, soit un test à réécrire ; il ne s'enregistre jamais tel quel. Les avertissements « rouge non prouvé » de la livraison sont acceptés (validé par l'humain le 07/12/2026 : « c'est la base du TDD ») : le rouge de chaque test est noté au bilan de `tasks.md`.
