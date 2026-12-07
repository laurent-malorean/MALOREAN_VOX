# Démarrage — MALOREAN_VOX

Rapport du démarrage (`doc/toolbox/developer/driven-development/project-bootstrap.md`), au 07/12/2026.

- Boîte à outils : révision de `doc/toolbox/VERSION.json`.
- Profil : application interactive, locale.

## État des étapes

- Cadrer : prouvé. Décision `archive/2026-12-07-cadrage-v1`, spécifications et ontologie validées par l'utilisateur.
- Profil : prouvé (ci-dessus).
- Boîte à outils : installée ; hook actif dès que le squelette est dans `main`.
- Isoler le travail : une fonction = une branche et un dossier `worktrees/<fonction>`.
- Architecture : prouvée. `doc/architecture.md` ; sens des dépendances contrôlé à chaque commit et refusé sur dix violations volontaires.
- Sécurité : partielle. `doc/security.md` et détecteur de secrets à poser ; fichiers privés (`_SECRET`, `CLAUDE.local.md`) refusés par la CI ; licences et failles des dépendances contrôlées par `cargo deny`.
- Chaîne de contrôle : prouvée pour la barrière (mise en forme, lints, dépendances, sens des dépendances, tests et couverture, contrôles communs). Seuil de couverture vu refusé sur une fonction à moitié testée. Mutation et tests du Mac branchés, sans code à éprouver encore.
- Interface : à faire, avec la première fonction qui a un écran.
- Observabilité : non applicable (ni service ni processus permanent exposé).
- Première fonction de bout en bout : à faire, le raccourci de dictée.
- Revue avant d'élargir : à faire après la première fonction.

## Prochaine étape autorisée

Le raccourci de dictée, en TDD, par `/change`.
