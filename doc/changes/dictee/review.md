# Revue — dictee

<!-- Le juge ajoute un passage à la fin à chaque évaluation. Le dernier verdict compte.
     La ligne « Verdict » contient exactement « Accepté » ou « À reprendre ».
     La ligne « Révision » cite le commit jugé (git rev-parse HEAD) : aucun fichier hors
     de doc/ ne doit changer après lui, sinon un nouveau passage est requis. -->

## Passage 1
Verdict : À reprendre
Révision : c236e507386fd025a7de0acf5270a867b5a22133

### Mesures refaites par le juge (07/12/2026, sur cette révision)
- Code commité : dossier de travail propre.
- Branche à jour : elle contient `main`, `origin/main`, `squelette` et `raccourci-de-dictee`.
- Mise en forme, lints (`clippy -D warnings`), `cargo deny`, sens des dépendances, preuves des scripts, contrôles communs : verts.
- Tests des niveaux 1 et 2 : 375 réussis, 31 non exécutés (niveaux 3 et 4, `mac: …`).
- Couverture (barrière, `crates/app/src/main.rs` exclu comme avant) : code métier lignes 99,0 % (572/578), branches 97,8 % (88/90) ; reste lignes 95,3 % (1 129/1 185), branches 84,3 % (86/102). Seuils tenus.
- Mutation de `domain` et `application` (`--cap-lints true`, `--gitignore true`) : 169 mutants, 137 détectés, 2 détectés par délai dépassé, 30 non viables pour de vraies raisons (valeur par défaut impossible à construire, `&&` en `||` dans un `if let` chaîné). Aucun survivant : 139 viables sur 139 détectés.
- Mutation de `crates/macos` : non refaite par le juge ; chiffres du bilan (179 détectés sur 187 viables) lus, non vérifiés.
- Livraison (`toolbox_checks.py release`, sans `--archive`) : 27 erreurs. Ce sont 24 tâches non cochées, un critère sans test (`dictee.biper.saisie-securisee`), 2 vérifications du plan de test non cochées et `review.md` absent. S'y ajoutent 106 avertissements « rouge non prouvé ».
- Avertissements « rouge non prouvé » lus un par un : pour chaque étape, le bilan cite le rouge observé avant le code (messages d'échec relevés). Le rouge a été commité avec le code ; l'humain l'a accepté. Non compté ici, sauf pour les tests jamais joués (point bloquant ci-dessous).

### Réponses aux questions du plan et du bilan
- `dictee.biper.saisie-securisee` reporté à « Écriture dans le champ actif » : accepté sur le fond. La saisie sécurisée est hors périmètre dans la proposition, et le faux état qu'exige le critère appartient à l'écriture. La conséquence pour la livraison est un point mineur ci-dessous.
- Tests de la colle AppKit écrits après le code : l'écart est écrit et motivé au bilan, il n'est donc pas bloquant. La mutation suffit comme preuve du pouvoir de détection de ces tests, sauf là où des mutants survivent. Elle ne remplace pas le rouge pour le comportement que rien ne teste : l'annonce VoiceOver (point mineur ci-dessous).
- Écrivain d'attente `PendingTextWriter` : conforme au découpage de la proposition. Il ne porte aucune règle.

### Points
- [bloquant] `doc/ontology/ontology.md`, tableau « Règles », colonne « Appliquée où » — La colonne reste « — » pour toutes les règles que ce changement met en œuvre. Trois sont critiques : `dictee.tout-arret-ecrit`, `dictee.son-reste-sur-le-mac`, `panneau-d-ecoute.sans-focus`. Les autres sont `raccourci.bascule`, `dictee.une-seule-a-la-fois`, `dictee.pas-d-annulation`, `dictee.silence-arrete` et `autorisation.requise-pour-dicter`. Le plan technique (« Points d'entrée et règles ») donne pourtant les chemins à écrire. La première tâche de `tasks.md` dit « rien à changer », ce qui contredit le plan. — Attendu : remplir la colonne avec les chemins du plan. Ce sont `domain::dictation::Dictation`, `domain::permission::may_dictate` (appelée par `application::dictate::Dictate`), `macos::listening_panel::ListeningPanel` et `vox-moteur`. Vérifier ensuite que chaque chemin a son test `@rule`, puis cocher la tâche.
- [bloquant] Périmètre de mutation (`scripts/ci.sh`, étape `mutation` ; `toolbox-checks.json`, `mutation_paths` vide) — Deux règles critiques sont appliquées hors du code muté. `panneau-d-ecoute.sans-focus` vit dans `crates/macos/src/listening_panel.rs`, alors que la CI ne mute que `domain` et `application` ; la mutation de `crates/macos` a été faite une fois à la main. `dictee.son-reste-sur-le-mac` vit dans `vox-moteur.swift`, que `cargo mutants` ne peut pas muter. — Attendu : une décision de l'humain, car elle touche un contrôle. Mettre `crates/macos/src/listening_panel.rs` dans le périmètre muté, et renseigner `mutation_paths`. Pour le programme Swift, écrire une exception motivée, validée par l'humain dans la proposition, qui désigne le relevé du niveau 3 comme seule preuve.
- [bloquant] Tests des niveaux 3 et 4 (`crates/infrastructure/tests/mac/`, `crates/macos/tests/appkit/niveau3.rs`) — Ils n'ont jamais tourné : jamais vus rouges, jamais vus verts. Leur écriture est saine : chaque test échoue explicitement si une autorisation ou une ressource manque, aucun ne se termine en silence et aucun n'attend une durée fixe pour avancer. Mais ils sont la seule preuve de deux règles critiques : `panneau-d-ecoute.sans-focus` au niveau 4 (`focus-garde`, `clic-sans-focus`) et `dictee.son-reste-sur-le-mac` au niveau 3 (`moteur-sans-reseau-ni-fichier`). Ils prouvent aussi seuls 18 critères (tâches non cochées). Sans passage, rien n'est prouvé pour eux. — Attendu : il faut d'abord que l'humain autorise le lanceur de tests (accessibilité et micro). Ensuite, jouer `scripts/ci.sh --fonction` et relever le résultat dans `test-plan.md` et le bilan. Corriger ce qui échoue, puis rejouer la mutation de `front_window.rs` (survivant `front_window_frame` → `None`).
- [mineur] `doc/specs/dictee.md:899` (`dictee.biper.saisie-securisee`) — Le report est accepté, mais `release` refuse ce critère sans test : ce changement ne peut pas être livré seul. — Attendu : décision de l'humain sur la livraison. Soit livrer avec « Écriture dans le champ actif », soit déplacer le critère dans la spécification de l'écriture avant la livraison.
- [mineur] `crates/macos/src/listening_panel.rs` (annonce VoiceOver d'un message) et `crates/macos/src/status_item.rs` (`Drop` de `StatusIcon`) — Des mutants survivent : `announce` remplacé par rien, et le retrait de l'icône remplacé par rien. Aucun test, même au niveau 3 ou 4, ne lit l'annonce que demande le plan d'interface. — Attendu : un test qui lit l'annonce par un client d'accessibilité (`vox-pilote`), ou une ligne d'exception au bilan qui dit pourquoi elle reste non prouvée.
- [mineur] Couverture du reste du code — Les branches passent de 92,9 % (fin du raccourci de dictée) à 84,3 % ; le seuil de 80 % reste tenu. `crates/macos/src/permissions.rs` est couvert à 50 % des lignes (`SystemPermissions::current` n'est jamais appelé dans la barrière), et `beep_player.rs` à 0 branche sur 2. — Attendu : un test de la barrière qui appelle `SystemPermissions::current` (lecture sans demande d'autorisation) et le chemin « son qui ne part pas », ou le motif écrit au bilan.
- [mineur] `crates/infrastructure/tests/moteur/main.rs:9` et `:19` — Deux `#[expect(dead_code, …)]` n'ont pas de ligne `exception:` (fiche `check-exceptions.md`, « directive native »). — Attendu : une ligne `exception: dead_code — <motif>` au-dessus de chacun.
- [mineur] `@rule dictee.tout-arret-ecrit` — Les tests marqués ne couvrent que l'arrêt par le raccourci et par le menu. La propriété marquée prouve « au plus une écriture », pas « toute fin écrit ». L'écriture après le silence et après l'arrêt du moteur est bien testée (`silence.rs`, `arret_du_moteur.rs`), mais sans marque `@rule`. — Attendu : marquer `@rule dictee.tout-arret-ecrit` les tests de l'écriture au silence et à l'arrêt du moteur.
- [mineur] `crates/application/src/dictate.rs`, `start_engine` — Le puits du moteur garde un envoyeur fort de la file. Tant qu'un moteur de dictée vit, la file ne se ferme donc pas, et `run` ne se termine pas « quand tous les émetteurs sont fermés ». Ce n'est sans effet qu'aujourd'hui, car « Quitter » n'existe pas encore. — Attendu : le noter comme risque pour « Icône et menu » (Quitter pendant une dictée), ou donner au puits un retour faible comme pour `Feedback`.
- [mineur] `doc/architecture.md:12` — Le texte parle encore d'une exception au code non sécurisé « écrite dans son manifeste ». Le plan technique demande de corriger cet écart à la livraison (`#![expect(unsafe_code, reason = …)]` par module). — Attendu : corriger la phrase.
- [mineur] `crates/infrastructure/tests/mac/echap.rs:160` et `crates/infrastructure/tests/mac/moteur.rs:159` — Ces tests prouvent une absence par une attente bornée (500 ms et 200 ms sans rien recevoir). Ils dépendent du temps comme une pause fixe. — Attendu : prouver l'absence après un événement qui suit forcément (par exemple, le tapotement suivant écrit « Bonjour. » et aucune demande n'est arrivée avant lui), ou écrire le motif de l'attente.

Bilan du passage : 3 points bloquants, 8 points mineurs.

## Passage 2
Verdict : À reprendre
Révision : b0d32f3ba992fe4d6bc9d5463f04450cdae4f8af

### Mesures refaites par le juge (07/12/2026, sur cette révision)
- Code commité : dossier de travail propre.
- Branche à jour : elle contient `main`, `origin/main`, `squelette` et `raccourci-de-dictee`.
- Mise en forme, lints (`clippy -D warnings`), sens des dépendances : verts.
- Tests des niveaux 1 et 2 : 379 réussis, 32 non exécutés (niveaux 3 et 4, `mac: …`, dont la nouvelle annonce VoiceOver).
- Couverture (barrière, `crates/app/src/main.rs` exclu) : code métier lignes 99,0 % (572/578), branches 97,8 % (88/90) ; reste lignes 96,5 % (1 143/1 185), branches 86,3 % (88/102). Seuils tenus, aucun recul. `permissions.rs` : lignes 100 % ; `beep_player.rs` : 2 branches sur 2.
- Mutation de `crates/macos/src/status_item.rs`, `beep_player.rs`, `permissions.rs` (`--test-tool nextest`, `--cap-lints true`, `--gitignore true`) : 25 mutants, 12 détectés, 13 non viables, aucun survivant. Le retrait de l'icône remplacé par rien est désormais détecté. Avec `cargo test` comme outil, la base non mutée échoue sur les tests de documentation de `macos` : ce passage-là n'est pas un résultat. `domain` et `application` n'ont pas changé depuis le passage 1 (seuls des tests ont reçu une marque `@rule`) : leur mutation n'est pas rejouée.
- Livraison (`toolbox_checks.py release`, sans `--archive`) : 26 erreurs. Ce sont 22 tâches non cochées (niveaux 3 et 4 non joués), le critère sans test `dictee.biper.saisie-securisee`, 2 vérifications du plan de test non cochées et le verdict du juge.
- Ontologie : colonne « Appliquée où » remplie pour les huit règles ; chaque chemin a au moins un test `@rule`, vérifié dans le code.
- Tests ajoutés après le code (icône, bips, lecture des autorisations, annonce) : écart écrit et motivé au bilan ; la mutation prouve leur pouvoir de détection pour l'icône et les bips.

### Points résolus depuis le passage 1
- Ontologie « Appliquée où » (ancien bloquant) : résolu.
- `@rule dictee.tout-arret-ecrit` sur l'écriture au silence et à l'arrêt du moteur : résolu.
- Lignes `exception: dead_code` dans `crates/infrastructure/tests/moteur/main.rs` : résolu.
- Mutant du retrait de l'icône, couverture de `SystemPermissions::current` et du bip qui ne part pas : résolu.
- `doc/architecture.md`, code non sécurisé déclaré module par module : résolu.
- Puits du moteur qui garde la file ouverte : noté au bilan comme risque pour « Quitter pendant une dictée » : résolu.

### Points
- [bloquant] `doc/changes/dictee/proposal.md`, « Décisions prises après le premier passage du juge » — Les deux décisions sont signées « agent, droit donné par l'utilisateur ». Elles portent sur un contrôle (périmètre de la mutation) et sur la preuve de deux règles critiques (`panneau-d-ecoute.sans-focus`, `dictee.son-reste-sur-le-mac`) appliquées hors du code muté. `CLAUDE.md` réserve à l'humain toute « modification d'un seuil, d'un contrôle ou d'une règle ». Le droit écrit dans les consignes locales couvre la validation de la préparation, pas ces décisions. Une exception sur une garantie critique sans validation humaine notée dans la proposition est bloquante. Le bilan dit aussi « Décisions à valider : aucune », ce qui est faux. — Attendu : une validation de l'humain, notée dans la proposition avec sa date et son auteur. Elle doit dire que ces deux règles critiques restent hors de la mutation et ne sont prouvées que par les niveaux 3 et 4. Sinon, mettre `crates/macos/src/listening_panel.rs` dans le périmètre muté de la CI.
- [bloquant] Tests des niveaux 3 et 4 (`crates/infrastructure/tests/mac/`, `crates/macos/tests/appkit/niveau3.rs`) — Toujours jamais joués : jamais vus rouges, jamais vus verts. La décision ci-dessus fait d'eux la seule preuve de `dictee.son-reste-sur-le-mac` (relevé du moteur, aucune autre preuve) et la preuve de bout en bout de `panneau-d-ecoute.sans-focus`. Ils prouvent seuls 18 critères et la nouvelle annonce VoiceOver. Les tâches correspondantes restent non cochées, et `release` refuse la livraison. — Attendu : l'humain autorise le lanceur de tests (accessibilité et micro). Ensuite, jouer `scripts/ci.sh --fonction`, relever le résultat dans `test-plan.md` et au bilan, et corriger ce qui échoue. Rejouer alors la mutation de `front_window.rs` (`front_window_frame` → `None`) et de `listening_panel.rs` (`announce` → rien).
- [mineur] `crates/macos/tests/systeme/autorisations.rs`, `the_permissions_are_read_from_macos_without_asking_and_without_keeping_them` — Le test compare deux lectures de suite. Il passerait si `SystemPermissions::current` rendait toujours le même état fixe, sans rien lire. Il couvre la ligne mais ne prouve pas la lecture. La limite est écrite au bilan. — Attendu : garder la limite au bilan. Ou comparer à l'état que le test lit lui-même par `AXIsProcessTrusted` et `AVCaptureDevice`.
- [mineur] `crates/infrastructure/tests/mac/bout_en_bout.rs` (`focus-garde`, `clic-sans-focus`) — Ces tests de bout en bout sont la preuve citée pour `panneau-d-ecoute.sans-focus`, mais ils ne portent pas la marque `@rule panneau-d-ecoute.sans-focus`. Seul le test AppKit de la barrière la porte. — Attendu : marquer ces deux tests `@rule panneau-d-ecoute.sans-focus`.
- [mineur] `doc/specs/dictee.md:899` (`dictee.biper.saisie-securisee`) — La proposition fixe la livraison commune avec `ecriture` : cohérent. `dictee` ne peut donc pas être archivée seule par `release`. — Attendu : le juge de `ecriture` vérifie le test de ce critère avant la livraison commune.
- [mineur] `crates/infrastructure/tests/mac/echap.rs:160` et `crates/infrastructure/tests/mac/moteur.rs:159` — Non traité dans la reprise (le bilan le dit) : ces tests prouvent une absence par une attente bornée sans événement qui la clôt. — Attendu : comme au passage 1, prouver l'absence après un événement qui suit forcément, ou écrire le motif de l'attente.

Bilan du passage : 2 points bloquants, 4 points mineurs.

## Passage 3
Verdict : À reprendre
Révision : 1c77872bb9abdc7c571c71fc2d87c2f7abab3fde

### Mesures refaites par le juge (07/12/2026, sur cette révision)
- Code commité : dossier de travail propre.
- Branche à jour : elle contient `main`.
- Barrière `scripts/ci.sh` : verte sur ce code. Lints (`clippy --all-targets -D warnings`) : verts.
- Depuis le passage 2, seuls des tests ont changé (aucun code de production) : couverture et mutation du code de production non rejouées, chiffres du passage 2 inchangés.
- `crates/macos/tests/systeme/autorisations.rs` : 13 tests du binaire `systeme` réussis. La lecture des autorisations est maintenant comparée à un état lu par le test lui-même, sans l'adaptateur : un état fixe ne passe plus que sur un Mac où il est vrai. Rouge relevé au bilan.
- `a_killed_engine_program_closes_its_output_without_the_end_event` (niveau 3, joué par le juge sur ce Mac) : vert. L'absence est prouvée par la fermeture de la file (`Disconnected`), plus par une attente : un adaptateur qui garderait l'émetteur ferait échouer le test sur `Timeout`.
- Livraison (`toolbox_checks.py release`, sans `--archive`) : 26 erreurs. Ce sont 22 tâches non cochées (niveaux 3 et 4), le critère `dictee.biper.saisie-securisee` (livré avec `ecriture`), 2 vérifications du plan de test et le verdict du juge.

### Points résolus depuis le passage 2
- Validation humaine des décisions de contrôle (ancien bloquant) : résolu. La proposition note la délégation écrite de l'humain du 07/12/2026, qui couvre les contrôles et les seuils, et les consignes de l'humain la confirment. La décision n'abaisse aucun contrôle : le périmètre muté ne change pas, et les deux règles critiques hors mutation ont pour preuve désignée les niveaux 3 et 4. Le bilan ne dit plus « Décisions à valider : aucune » sans réserve.
- Lecture réelle des autorisations comparée à l'état réel : résolu.
- `@rule panneau-d-ecoute.sans-focus` sur `focus-garde` et `clic-sans-focus` : résolu.
- Attente bornée du moteur tué (`moteur.rs`) : résolu par un événement. Attente bornée d'Échap (`echap.rs`) : motif écrit sur la ligne, accepté (aucun événement de touche hors raccourci n'existe à attendre).

### Réponse : « Accepté sous réserve des niveaux 3 et 4 » ?
Non. Le verdict porte sur une révision. Les niveaux 3 et 4 sont la seule preuve désignée de deux règles critiques (`dictee.son-reste-sur-le-mac`, `panneau-d-ecoute.sans-focus`) et de 18 critères. Un test jamais joué n'a rien prouvé, et ce qui échouera devra être corrigé dans le code, donc après la révision jugée. `release` refuse d'ailleurs la livraison tant que ces tâches ne sont pas cochées. Le reste du changement est prêt : il ne reste que ce point.

### Points
- [bloquant] Tests des niveaux 3 et 4 (`crates/infrastructure/tests/mac/`, `crates/macos/tests/appkit/niveau3.rs`) — Toujours jamais joués dans leur ensemble (un seul test du niveau 3 l'a été, par le juge). Ils portent seuls la preuve de `dictee.son-reste-sur-le-mac` (relevé du moteur sans réseau ni fichier) et la preuve de bout en bout de `panneau-d-ecoute.sans-focus`, de 18 critères et de l'annonce VoiceOver. — Attendu, dans cet ordre : (1) humain : autoriser le lanceur de tests dans Réglages Système (Accessibilité et Micro) ; (2) agent : jouer `scripts/ci.sh --fonction`, relever chaque résultat (rouge vu, puis vert) dans `test-plan.md` et au bilan, cocher les tâches, corriger ce qui échoue ; (3) agent : rejouer la mutation de `crates/macos/src/front_window.rs` (`front_window_frame` → `None`) et de `crates/macos/src/listening_panel.rs` (`announce` → rien) ; (4) nouveau passage du juge sur la révision obtenue.
- [mineur] `crates/infrastructure/tests/mac/moteur.rs`, `a_killed_engine_program_closes_its_output_without_the_end_event` — Le bilan dit « rouge non provoqué » pour la nouvelle preuve par `Disconnected`. Le test est correct par construction, mais il n'a jamais été vu échouer. — Attendu : au passage des niveaux 3 et 4, provoquer une fois le rouge (émetteur gardé) et le relever au bilan.
- [mineur] `doc/specs/dictee.md:899` (`dictee.biper.saisie-securisee`) — Inchangé : `dictee` ne se livre qu'avec `ecriture`. — Attendu : le juge de `ecriture` vérifie le test de ce critère avant la livraison commune.

Bilan du passage : 1 point bloquant, 2 points mineurs.
