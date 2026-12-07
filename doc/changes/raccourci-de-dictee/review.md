# Revue — raccourci-de-dictee

<!-- Le juge ajoute un passage à la fin à chaque évaluation. Le dernier verdict compte.
     La ligne « Verdict » contient exactement « Accepté » ou « À reprendre ».
     La ligne « Révision » cite le commit jugé (git rev-parse HEAD) : aucun fichier hors
     de doc/ ne doit changer après lui, sinon un nouveau passage est requis. -->

## Passage 1
Verdict : À reprendre
Révision : fd51ce06bc19513759c7788131fc13ae9eb3d7f3

### Mesures refaites par le juge (07/12/2026, sur cette révision)
- Code commité : seuls `journal.md` et `proposal.md` (dans `doc/`) sont modifiés hors commit.
- Branche à jour : elle contient `main` et `squelette` (aussi `origin/squelette`).
- Mise en forme, lints, `cargo deny`, sens des dépendances, preuves des scripts : verts.
- Tests des niveaux 1 et 2 : 76 réussis, 9 non exécutés (niveau 3, `#[ignore = "mac: …"]`).
- Couverture, code métier : `domain` 105/105 lignes, 20/20 branches ; `application` 42/42 lignes, 6/6 branches.
- Couverture, reste du code : `reader.rs` 21/22 lignes, 9/10 branches ; `swift_keyboard.rs` 63/68 lignes, 12/14 branches ; `translate.rs` 88/88 lignes, 14/14 branches ; `system_clock.rs` 12/15 lignes. Tous au-dessus de 80 %.
- Mutation de `domain` et `application`, avec la commande de `scripts/ci.sh` : 64 mutants, 42 détectés, 2 détectés par délai dépassé, 20 qui ne compilent pas. 9 de ces 20 ne compilent pas seulement à cause des lints du projet (`unused = deny`), parmi lesquels les gardes de `TapDetector::on_event` (règle `tapotement.limite`).
- Mutation refaite avec `--cap-lints true` : 51 détectés, 2 par délai dépassé, 11 qui ne compilent pas pour de vraies raisons (`Default::default()` sur un type sans `Default` ou dans une `const fn`). Résultat : aucun survivant, 53 mutants viables sur 53 détectés.
- Livraison (`toolbox_checks.py release`, sans `--archive`) : 28 erreurs. Ce sont 4 tâches non cochées, `review.md` absent et 23 hypothèses de `doc/specs/raccourci.md` non validées. S'y ajoutent 42 avertissements « rouge non prouvé » (point remonté à l'humain, non compté ici).

### Réponse au développeur : verrouillage des majuscules et Fn prouvés sur la traduction
- Ce choix est accepté. La règle « le verrouillage des majuscules et Fn ne sont pas des modificateurs » s'applique à un seul endroit : `translate.rs`, qui écarte `caps-lock` et `fn`. Le domaine ne peut pas représenter ces indicateurs.
- Un test du domaine sur ce critère serait donc tautologique. Le test pur de la traduction, joué à chaque commit, est la vraie preuve de niveau 1. Les tests de niveau 3 confirmeront ce comportement avec le vrai programme.
- Deux ajustements suivent (points mineurs ci-dessous) : aligner le « Niveau » écrit dans la spécification, et ne pas compter comme preuve le test du domaine qui ne fait intervenir aucun verrouillage.

### Points
- [bloquant] `crates/infrastructure/tests/clavier/programme.rs:82` (`a_program_that_never_gets_ready_is_stopped_and_unavailable`) — Le test dort 3,5 s (`std::thread::sleep`) pour prouver une absence : le fichier témoin n'a pas été créé. La règle « pas de `sleep` dans les tests » n'est pas respectée. Le test ajoute aussi 4 s à chaque barrière et dépend du temps. — Attendu : prouver l'arrêt sans attendre. Exemple : le faux programme écrit son numéro de processus (`echo $$ > fichier`) avant de dormir. Comme `start` arrête de force le programme et attend sa fin avant de rendre `KeyboardUnavailable`, le test vérifie aussitôt après, par `kill -0`, que ce processus n'existe plus.
- [mineur] `scripts/ci.sh`, étape `mutation` — Les mutants qui violent un lint `deny` ne compilent pas. Ils sont comptés « non viables » au lieu d'être joués : 9 mutants ici, dont les gardes de la règle `tapotement.limite`. Le bilan « domaine 37/37, cas d'usage 7/7 » vient de ce passage incomplet. Mesuré par le juge avec `--cap-lints true` : aucun survivant, donc rien à corriger dans le code de ce changement. — Attendu : faire ajouter `--cap-lints true` à la commande de mutation. C'est un changement de contrôle : il remonte à l'humain. Il faut aussi corriger le chiffre du bilan (53 viables, 53 détectés).
- [mineur] `crates/domain/tests/raccourci/reconnaitre_exactement.rs:140` (`control_d_toggles_for_control_d`) — Le test porte `@spec raccourci.reconnaitre-exactement.verrouillage-majuscules`, mais aucun verrouillage des majuscules n'y figure : il ne prouve pas ce critère. — Attendu : retirer cet identifiant, puisque la preuve est `caps_lock_flag_is_not_shift_in_a_combination`. Faire aussi corriger par le QA le « Niveau : 1 (domaine) » des trois critères concernés en « 1 (traduction de l'adaptateur, fonction pure) ».
- [mineur] `crates/domain/tests/raccourci/tapoter.rs:196` et `:205` (`reception-tardive`, `reception-groupee`) — Ces tests sont identiques à `rapide` et à `trop-long`. L'heure de réception n'y figure que dans un commentaire : rien ne simule une réception décalée. La garantie vient de la structure (le domaine n'a pas d'horloge). — Attendu : ajouter une preuve au niveau 2, dans le cas d'usage. Une session de la fausse écoute avance la fausse horloge de 700 ms avant de livrer un tapotement de 100 ms : la dictée bascule. Avec 600 ms d'écart livrés au même instant, rien ne se déclenche.
- [mineur] `crates/infrastructure/src/keyboard/translate.rs:32` — Une pression dont le caractère compte plusieurs caractères est jetée entière. Il en va de même d'un code supérieur à 127 et d'un champ hors contrat. Pendant un tapotement, cette autre touche devient invisible : le tapotement n'est pas annulé, contrairement à `tapotement.limite` (« sans autre touche »). Ce cas est rare et conforme au contrat du plan. — Attendu : traduire en `Key::Unknown` un caractère inutilisable sur un message par ailleurs valide, ou noter ce cas limite en hypothèse dans la spécification.
- [mineur] `crates/infrastructure/src/keyboard/reader.rs:38` — `read_until` lit toute la ligne en mémoire avant de vérifier la limite de 1 024 octets. Une sortie sans fin de ligne serait chargée en entier. — Attendu : borner la lecture, par exemple avec `take(MAX_LINE_BYTES + 2)`, puis sauter jusqu'à la fin de ligne.
- [mineur] `scripts/lanceur-de-tests.sh:47` — La reprise d'un verrou périmé est une séquence « vérifier puis agir » non protégée. Deux lancements peuvent voir le même verrou périmé. Le second supprime alors le verrou que le premier vient de prendre, et deux suites de niveau 3 tournent ensemble. — Attendu : reprendre le verrou de façon atomique, par exemple renommer le dossier périmé vers un nom unique avant de le supprimer, puis refaire `mkdir`. Ajouter la preuve au script de test.
- [mineur] `scripts/tests/test-lanceur-de-tests.sh:61` — La libération du verrou est simulée par `sleep 2`. Le test reste correct, car il attend jusqu'à 5 s, mais il dépend du temps. — Attendu : libérer le verrou sur un signal (fichier témoin ou attente du processus) plutôt qu'après une durée.
- [mineur] `tools/lanceur-de-tests/lanceur.swift` — L'application autorisée pour l'accessibilité lance tout programme reçu en argument. Tout processus local qui peut l'ouvrir obtient le droit d'écouter le clavier. — Attendu : noter ce risque accepté dans `doc/security.md` (à écrire), ou limiter le lanceur aux tâches écrites dans `tmp/` du dépôt.
- [mineur] `doc/ontology/ontology.md:94` et `:96` — La colonne « Appliquée où » reste vide pour `tapotement.limite` et `raccourci.une-pression-une-bascule`, alors que le code existe. — Attendu : `domain::shortcut::TapDetector` et `domain::shortcut::ShortcutDetector`, comme le dit le plan.
- [mineur] `doc/changes/raccourci-de-dictee/tasks.md:4` — Le bilan dit « Ontologie mise à jour (sans objet : aucun mot nouveau) ». Or l'ontologie a changé : `ShortcutDetector` et les trois formes sont ajoutés à « Raccourci de dictée », et une ligne d'ambiguïté « Écoute » est ajoutée. — Attendu : décrire ces modifications au bilan.
- [mineur] Niveau 3 (`crates/infrastructure/tests/mac/main.rs`) — Les 9 tests sont bien écrits : simulateur, application cible au premier plan, relâchement final des modificateurs, aller-retour du contrat. Mais ils n'ont jamais tourné. `chaque-touche-seule` et `evenements-transmis` n'ont donc aucune preuve jouée. Le passage de ⌘Tab et ⌘Espace reste un risque d'instabilité. — Attendu : jouer `scripts/ci.sh --fonction` après l'autorisation du lanceur, avant le prochain passage. Noter au bilan le rouge vu, ou sa justification.
- [mineur] `doc/specs/raccourci.md` — Le contrôle de livraison refuse 23 hypothèses non validées. — Attendu : validation par l'humain avant la livraison. Ce n'est pas du ressort du développeur.

## Passage 2
Verdict : Accepté
Révision : a747f0e8d7ad5476e5dc3ce37df17acb7056eac6

### Mesures refaites par le juge (07/12/2026, sur cette révision)
- Code commité : `git status` vide.
- Branche à jour : elle contient `main` et `origin/main`.
- Mise en forme et lints : verts. Preuves des scripts : aucun échec.
- Tests des niveaux 1 et 2 : 81 réussis, 9 non exécutés (niveau 3, `#[ignore = "mac: …"]`), en 1,3 s : l'attente de 3,5 s a disparu.
- Couverture, code métier : `domain` 105/105 lignes, 20/20 branches ; `application` 42/42 lignes, 6/6 branches.
- Couverture, reste du code : `reader.rs` 41/42 lignes, 13/14 branches ; `swift_keyboard.rs` 63/68 lignes, 12/14 branches ; `translate.rs` 88/88 lignes, 14/14 branches ; `system_clock.rs` 12/15 lignes. Tous au-dessus de 80 %, sans recul.
- Mutation de `domain` et `application` avec `--cap-lints true` : 51 détectés, 2 détectés par délai dépassé, 11 non viables (`Default::default()` impossible), aucun survivant. 53 viables, 53 détectés. Le code muté n'a pas changé depuis le passage 1.
- Livraison (`toolbox_checks.py release`, sans `--archive`) : 5 erreurs, 42 avertissements. Les erreurs sont 4 tâches non cochées (niveau 3 non joué, lanceur, mesures complètes) et le verdict du passage 1. Les hypothèses de la spécification ne sont plus refusées.

### Reprise du passage 1, vérifiée dans le code
- Bloquant levé : `a_program_that_never_gets_ready_is_stopped_and_unavailable` ne dort plus. Le faux programme écrit son numéro puis `exec sleep 30`, et `kill -0` prouve aussitôt son arrêt.
- Lecture bornée : `take(READ_BOUND)` puis `skip_line` sans rien garder. Les limites 1 024 et 1 025 octets et une ligne de 4 Mio sont testées.
- Touche au caractère inutilisable ou au code hors contrat : traduite en `Key::Unknown`. Elle annule le tapotement (test `@rule tapotement.limite`).
- Verrou du lanceur : la reprise passe sous un second verrou et relit le numéro avant de supprimer. Testé sans `sleep 2` (lecture bornée de l'annonce d'attente).
- Ontologie : « Appliquée où » remplie pour `tapotement.limite` et `raccourci.une-pression-une-bascule`. Bilan de l'ontologie corrigé. Identifiant `verrouillage-majuscules` retiré du test du domaine.

### Points
- [mineur] `crates/application/tests/surveiller/main.rs` (`a_tap_received_700_ms_after_its_press_still_toggles`) — La fausse écoute avance l'horloge avant de livrer tous les signaux de la session. La pression et le relâchement sont donc reçus au même instant. Un cas d'usage qui mesurerait la durée sur l'heure de réception (0 ms) basculerait aussi : ce test ne distingue pas l'erreur visée par `reception-tardive`. Le test `reception-groupee` la distingue bien. — Attendu : livrer la pression, avancer l'horloge de 700 ms, puis livrer le relâchement (par exemple deux sessions ou une étape d'avance entre deux signaux).
- [mineur] `scripts/ci.sh`, étape `mutation` — `--cap-lints true` n'est toujours pas dans la commande. La mesure du juge le confirme (53/53), mais la barrière de livraison joue un passage incomplet (9 mutants non joués). — Attendu : ajout par l'humain, puisque c'est un changement de contrôle.
- [mineur] `doc/specs/raccourci.md` — Les critères du verrouillage des majuscules et de Fn portent toujours « Niveau : 1 (domaine) ». — Attendu : « 1 (traduction de l'adaptateur, fonction pure) », par le QA.
- [mineur] `scripts/lanceur-de-tests.sh` — Un lancement tué pendant la reprise laisse `reprise`. Tous les lancements suivants échouent alors après 1 800 s. La limite est notée au bilan, mais rien ne la répare. — Attendu : écrire le numéro du processus dans `reprise` et reprendre ce verrou s'il est lui-même périmé, ou ramener ce cas à un échec immédiat qui nomme le dossier.
- [mineur] `doc/changes/raccourci-de-dictee/proposal.md`, « Décision prise en cours de développement » — La décision d'accepter les 42 avertissements « rouge non prouvé » touche à l'application d'un contrôle. Le texte ne dit pas qui l'a prise. Chaque rouge est bien noté au bilan avec son message. — Attendu : noter la validation de l'humain, avec sa date.
- [mineur] `tools/lanceur-de-tests/lanceur.swift` — Le risque du lanceur (tout programme reçu obtient le droit d'écouter le clavier) n'est toujours écrit nulle part : `doc/security.md` n'existe pas. — Attendu : l'écrire dans `doc/security.md`, hors de ce changement comme prévu.
- [mineur] Niveau 3 (`crates/infrastructure/tests/mac/main.rs`) — Les 9 tests n'ont jamais tourné. `chaque-touche-seule` et `evenements-transmis` n'ont donc aucune preuve jouée. Le contrôle de livraison le refuse par les tâches non cochées. — Attendu : autoriser le lanceur, jouer `scripts/ci.sh --fonction`, noter au bilan le rouge vu ou sa justification, avant la livraison.

## Passage 3
Verdict : Accepté
Révision : 132955bbd02ed48930e74842bc7acc4a14d9fdb1

### Périmètre jugé
Modifications depuis le passage 2 (`a747f0e..132955b`) : fusion de la branche `squelette` (détecteur de secrets dans `scripts/ci.sh`, preuve `scripts/tests/test-secrets.sh`, `doc/security.md`, `CLAUDE.md`), puis passe finale du QA (documentation seule). Aucun fichier de `crates/`, `tools/`, `Cargo.toml` ni `Cargo.lock` n'a changé.

### Mesures refaites par le juge (07/12/2026, sur cette révision)
- Code commité : `git status` vide.
- Branche à jour : elle contient `main`, `origin/main` et `origin/squelette`.
- Barrière complète (`scripts/ci.sh`, empreinte du code nouvelle, donc rejouée en entier) : verte, dont l'étape « Secrets dans le contenu indexé », la mise en forme, les lints, `cargo deny`, le sens des dépendances, les preuves des scripts et la couverture au-dessus des seuils.
- Preuve du détecteur (`scripts/tests/test-secrets.sh`, gitleaks 8.30.1) : 3 cas sur 3 réussis en 0,4 s. Le contenu propre passe ; un jeton GitHub fabriqué à l'exécution est refusé dans un fichier de configuration et dans un fichier Markdown. Le test échouerait si le détecteur ne faisait rien (les deux refus attendus passeraient à 0) et s'il manquait (le cas propre échouerait). Aucun dossier jetable laissé dans `tmp/`.
- Historique complet du dépôt passé à gitleaks : aucun secret.
- Le fichier de test ne contient aucun jeton : il est assemblé à l'exécution (`"gh""p_"` + `openssl rand`), et le détecteur s'exécute avec `--redact`.
- Mutation : le code muté (`domain`, `application`) est identique à celui du passage 2 ; le résultat mesuré alors (53 viables, 53 détectés, aucun survivant) reste valable.
- `doc/security.md` vérifié contre le code : le refus de `std::net` hors de l'infrastructure est bien appliqué par `scripts/controle-graphe.sh`, et aucun usage réseau n'existe dans `crates/`.
- Livraison (`toolbox_checks.py release`, sans `--archive`) : 7 erreurs, 42 avertissements. Ces erreurs sont les 4 tâches non cochées et la vérification non cochée du plan de test (tous liés au niveau 3 non joué), plus les 2 fichiers modifiés après la révision a747f0e : ce passage lève ces deux derniers.

### Points du passage 2 levés
- Niveau des critères du verrouillage des majuscules et de Fn : « 1 (traduction de l'adaptateur, fonction pure) » dans la spécification et dans l'extrait.
- Décision sur les avertissements « rouge non prouvé » : validation de l'humain notée avec sa date dans la proposition.
- Risque du lanceur de tests : écrit dans `doc/security.md`, section « Risques acceptés ».

### Points
- [mineur] `scripts/tests/test-secrets.sh:11` (`scan`) — La preuve recopie la commande gitleaks au lieu de jouer l'étape `secrets` de `scripts/ci.sh`. Si la commande de `ci.sh` change (option `--staged` retirée, autre dossier visé), la preuve reste verte. — Attendu : faire appeler la même commande des deux côtés, par exemple une fonction ou un script partagé, ou un test qui vérifie que les deux commandes sont identiques.
- [mineur] `scripts/tests/test-secrets.sh:23` (`expect`) — Tout code non nul compte comme un refus. Une erreur de gitleaks (configuration illisible, option inconnue) passerait donc pour « jeton refusé ». Le cas du contenu propre limite le risque, sans l'exclure. — Attendu : exiger le code 1 pour un refus.
- [mineur] `crates/application/tests/surveiller/main.rs` (`a_tap_received_700_ms_after_its_press_still_toggles`) — Point du passage 2 toujours ouvert : la pression et le relâchement sont reçus au même instant, donc le test ne distingue pas une mesure sur l'heure de réception. — Attendu : avancer l'horloge entre la pression et le relâchement.
- [mineur] `scripts/ci.sh`, étape `mutation` — Point du passage 2 toujours ouvert : `--cap-lints true` absent, 9 mutants non joués à la livraison. — Attendu : ajout par l'humain (changement de contrôle).
- [mineur] `scripts/lanceur-de-tests.sh` — Point du passage 2 toujours ouvert : un lancement tué pendant la reprise laisse `reprise`, et les suivants échouent après 1 800 s. — Attendu : reprendre ce verrou s'il est périmé, ou échouer aussitôt en nommant le dossier.
- [mineur] Niveau 3 (`crates/infrastructure/tests/mac/main.rs`) — Les 9 tests n'ont jamais tourné ; `chaque-touche-seule` et `evenements-transmis` n'ont aucune preuve jouée. Le contrôle de livraison le refuse. — Attendu : autoriser le lanceur, jouer `scripts/ci.sh --fonction`, noter le résultat au bilan avant la livraison.
