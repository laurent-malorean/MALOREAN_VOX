# Démarrage — MALOREAN_VOX

Rapport du démarrage (`doc/toolbox/developer/driven-development/project-bootstrap.md`), au 07/12/2026, mis à jour par la revue de dérive de fin de V1 (`doc/drift/2026-12-07.md`).

- Boîte à outils : révision de `doc/toolbox/VERSION.json`.
- Profil : application interactive, locale.

## État des étapes

- Cadrer : prouvé. Décision `archive/2026-12-07-cadrage-v1`, spécifications et ontologie validées par l'utilisateur.
- Profil : prouvé (ci-dessus).
- Boîte à outils : installée ; le squelette est dans `main`. Le hook git est actif par `git config core.hooksPath tools/toolbox-checks` (réglage local à chaque dossier de travail).
- Isoler le travail : une fonction = une branche et un dossier `worktrees/<fonction>`.
- Architecture : prouvée. `doc/architecture.md` ; sens des dépendances contrôlé à chaque commit et refusé sur dix violations volontaires.
- Sécurité : prouvée. `doc/security.md` écrit ; détecteur de secrets (`gitleaks`) dans la barrière de commit, prouvé par `scripts/tests/test-secrets.sh` ; fichiers privés (`_SECRET`, `CLAUDE.local.md`) refusés par la CI ; licences et failles des dépendances contrôlées par `cargo deny`.
- Chaîne de contrôle : prouvée pour la barrière (mise en forme, lints, dépendances, sens des dépendances, tests et couverture, contrôles communs). Seuil de couverture vu refusé sur une fonction à moitié testée. Mutation (livraison) et tests du Mac (fin de fonction) branchés ; les tests du Mac n'ont pas encore tourné dans leur ensemble (autorisations du lanceur de tests).
- CI sur GitHub : `.github/workflows/ci.yml` rejoue la barrière de commit (`scripts/ci.sh`, sans option) à chaque envoi sur toute branche et à chaque pull request, sur `macos-26` (SDK du moteur Swift), avec la chaîne Rust épinglée (`rust-toolchain.toml`), `cargo-nextest`, `cargo-llvm-cov`, `cargo-deny` et `gitleaks` en versions épinglées. Les tests des niveaux 3 et 4 et la mutation n'y tournent pas.
- Chaîne d'outils épinglée : Rust 1.100.0 (`rust-toolchain.toml`, lu aussi par la CI GitHub), chaque action GitHub par l'empreinte complète de son commit (commentaire `# vX.Y.Z` pour la lisibilité), `cargo-nextest`, `cargo-llvm-cov`, `cargo-deny` et `gitleaks` par version. Les commandes cargo de la barrière, de la fin de fonction et de la construction de l'application passent `--locked` : `Cargo.lock` (suivi par Git) fait foi. `scripts/tests/test-epinglage.sh` refuse une action non épinglée par empreinte, un `rust-toolchain.toml` absent ou sans version précise, et un `Cargo.lock` non suivi.
- Mise à jour des versions épinglées : changer `channel` dans `rust-toolchain.toml`, ou, pour une action, relever l'empreinte du commit de la nouvelle étiquette (`git ls-remote https://github.com/<propriétaire>/<dépôt> "refs/tags/<étiquette>" "refs/tags/<étiquette>^{}"`, en gardant le commit pointé par `^{}` si l'étiquette est annotée) et mettre à jour le commentaire ; puis `scripts/ci.sh`, et commiter à part.
- Interface : faite avec les fonctions icône et menu, Réglages et accueil (maquettes `doc/design/`, plans d'interface dans `doc/changes/`).
- Observabilité : non applicable (ni service ni processus permanent exposé).
- Première fonction de bout en bout : faite, le raccourci de dictée. Les cinq autres fonctions de la V1 (dictée, écriture, icône et menu, Réglages, accueil) sont intégrées dans `main`, aucune n'est encore livrée (archivée) : la livraison attend les tests des niveaux 3 et 4.
- Revue avant d'élargir : faite, première revue de dérive le 07/12/2026 (`doc/drift/2026-12-07.md`).

## Prochaine étape autorisée

Jouer `scripts/ci.sh --fonction` sur le Mac autorisé, puis livrer les fonctions (`release --archive`).
