# Revue — tests-mac-stables

<!-- Le juge ajoute un passage à la fin à chaque évaluation. Le dernier verdict compte.
     La ligne « Verdict » contient exactement « Accepté » ou « À reprendre ».
     La ligne « Révision » cite le commit jugé (git rev-parse HEAD) : aucun fichier hors
     de doc/ ne doit changer après lui, sinon un nouveau passage est requis. -->

## Passage 1
Verdict : À reprendre
Révision : dce649fcf0bda4760596e9d6834f311a43b6870f

### Mesures du juge
- `git status` : seuls des fichiers de `doc/` sont modifiés ou non suivis (stratégie de test, index des décisions, dossier du changement). Tout le code est commité.
- Branche à jour : `main` est un ancêtre de `HEAD`.
- Périmètre du code : deux commits, trois fichiers, tous dans `crates/infrastructure/tests/mac/`. Aucun code de production ne change. La couverture et la mutation du code de production sont donc identiques à `main` par construction. Aucune règle critique n'est touchée.
- Ordre du TDD : le premier commit `1ae1f13` ajoute le test dédié et la détection, sans le refus. Le second commit `dce649f` ajoute le refus dans le simulateur.
- `cargo clippy --locked -p infrastructure --test mac -- -D warnings` passe. `cargo fmt --check -p infrastructure` passe.
- Journaux relus :
  - `tmp/tms-rouge.log` : le test dédié échoue en 0,031 s et nomme le pid et le chemin de la seconde copie.
  - `tmp/tms-rouge-simulateur.log` : un test qui démarre le simulateur échoue en 0,768 s, à `support.rs:176`, avec le message de refus.
  - `tmp/tms-mac-complet.log` : 138 tests lancés, 138 réussis, 351,571 s.
  - `tmp/tms-barriere.log` : contrôles communs verts. L'avertissement sur `2026-12-08-reglages-attente-equitable`, absent de l'index, est corrigé par ce changement.
- Tous les tests qui simulent des événements partagés par tout le Mac passent par `Simulator::launch`, le seul appel de `VOX_SIMULATEUR`. Les événements de `crates/macos/tests/appkit` sont envoyés à une fenêtre du processus de test, pas à tout le Mac.
- Aucune assertion n'est desserrée. Le seul changement d'assertion (`ecriture_arretee.rs`) ajoute le texte relevé au message d'échec.
- Hors périmètre respecté : rien n'empêche deux instances de tourner, rien ne filtre de mots, et les tests ne quittent aucune application.
- `python3 tools/toolbox-checks/toolbox_checks.py release doc/changes/tests-mac-stables` : 100 erreurs, dont « bilan vide », 97 critères « absent du bilan » et « review.md manquant ». Les 77 avertissements « rouge non prouvé » viennent tous de commits d'anciens changements : ce changement n'ajoute aucune annotation `@spec`.
- `python3 tools/toolbox-checks/toolbox_checks.py decisions` : 1 erreur, « changement archivé introuvable « archive/2026-12-09-tests-mac-stables » ».

### Points
- [bloquant] `doc/changes/tests-mac-stables/tasks.md`, rubrique « Bilan » — Le bilan est écrit en puces, sans le tableau du modèle. Le contrôle de livraison le lit donc comme vide (« bilan vide »). Il ne trouve non plus aucun des 97 critères des quatre exigences touchées (`dictee.ecrire`, `dictee.arreter-une-ecriture-expiree`, `dictee.ecrire-vers-la-destination`, `menu.proposer`). La livraison sera refusée. — Attendu : ajouter le tableau « Exigence / critère / règle | État | Prouvé par », avec une ligne par critère touché (état et fichier de test, comme dans `archive/2026-12-08-reglages-attente-equitable`). Ou bien réduire « Exigences touchées » aux exigences réellement en cause, avec une justification. Puis vérifier que `release` passe.
- [bloquant] `doc/changes/tests-mac-stables/tasks.md`, rubrique « Bilan » — Le niveau de capitalisation, obligatoire selon `bug-fixing.md`, n'est pas noté. Les autres endroits vérifiés ne sont écrits que dans la proposition. — Attendu : noter le niveau atteint et sa raison au bilan. Le refus est placé dans le simulateur commun à tous les tests qui simulent des événements, ce qui correspond plutôt au niveau 3. Noter aussi les autres endroits vérifiés : seul appel de `VOX_SIMULATEUR`, et événements d'AppKit envoyés dans le processus.
- [mineur] `doc/ontology/ontology.md`, index des décisions — La ligne cite `archive/2026-12-09-tests-mac-stables` avant que ce dossier existe. Le contrôle `decisions`, joué par la barrière de commit, échoue tant que le dossier n'est pas archivé. La date du nom dépend aussi du jour de l'archivage. — Attendu : commiter cette ligne avec l'archivage ou après lui, avec le nom réel du dossier archivé.
- [mineur] `crates/infrastructure/tests/mac/main.rs`, `no_other_instance_of_the_application_hears_the_simulated_events`, et `support.rs`, `foreign_instances` — Le test dédié passe aussi si la détection renvoie toujours une liste vide, par exemple après un changement du format de `ps`. Le garde-fou deviendrait alors inactif sans que personne le voie. La détection n'a été prouvée qu'une fois, à la main, avec une copie dans `tmp/autre-instance/`. — Attendu : un test permanent qui lance une copie de l'application d'essai depuis un autre chemin et vérifie que `foreign_instances` la trouve. Ou bien noter cette limite dans la stratégie de test.
- [mineur] `doc/changes/tests-mac-stables/proposal.md`, rubrique « Décision » — La phrase « un test dédié dit la même chose en tête de rapport » est inexacte. nextest classe les tests par nom, et ce test passe après `menu::…`, pas en premier. — Attendu : corriger la phrase, ou nommer le test pour qu'il passe en premier.
- [mineur] `crates/infrastructure/tests/mac/support.rs`, `Simulator::launch` — Le refus n'est vérifié qu'au démarrage du simulateur. Une instance ouverte pendant un scénario, ou une instance oubliée de l'application d'essai de ce dossier de travail (même chemin, donc exclue), entendrait encore les événements. La proposition affirme que le refus rend « désormais impossible » l'écoute du vrai micro. — Attendu : nuancer cette phrase dans la proposition, ou dans la stratégie de test.

## Passage 2
Verdict : À reprendre
Révision : aeac763ccd822abe441923f984224d87a75ab55e

### Mesures du juge
- `git status` : seuls des fichiers de `doc/` sont modifiés ou non suivis. Tout le code est commité. Branche à jour : `main` est un ancêtre de `HEAD`.
- `python3 tools/toolbox-checks/toolbox_checks.py release doc/changes/tests-mac-stables` : il ne reste qu'une erreur, le verdict du juge.
- `python3 tools/toolbox-checks/toolbox_checks.py decisions` : OK. La ligne de ce changement est retirée de l'index. La ligne `2026-12-08-reglages-attente-equitable` est gardée.
- `cargo clippy --locked -p infrastructure --test mac -- -D warnings` et `cargo fmt --check -p infrastructure` passent.
- Journaux relus :
  - `tmp/tms-detection-rouge.log` : avec la détection neutralisée, le nouveau test échoue en 5,248 s, avec « la copie lancée (pid 28971) n'est pas vue comme une autre instance ».
  - `tmp/tms-detection-vert.log` : les deux tests de détection passent, en 0,230 s et 0,031 s.
- Points du passage 1 :
  - bilan en tableau : repris ;
  - niveau de capitalisation : repris ;
  - index des décisions : repris ;
  - phrase « en tête de rapport » : retirée ;
  - limites du refus : écrites dans la proposition ;
  - test permanent de la détection : ajouté, mais voir le premier point ci-dessous.

### Points
- [bloquant] `crates/infrastructure/tests/mac/main.rs`, `a_copy_of_the_application_launched_from_another_path_is_seen_as_another_instance` — La copie de l'application d'essai est lancée sans `MALOREAN_VOX_DOSSIER_REGLAGES`. Dans l'application d'essai (`crates/app/src/main.rs`, `settings_file`, avec la fonction `couture-audio`), l'absence de cette variable donne le fichier des réglages de l'utilisateur (`JsonSettingsFile::user()`). Le test lit donc, et peut modifier, les vrais réglages de l'utilisateur du Mac. C'est contraire à la garantie écrite à cet endroit (« les tests de bout en bout le donnent toujours, pour ne jamais lire ni écrire celui de l'utilisateur ») et à `pilote.rs`, `Seams::settings_dir` (« Jamais celui de l'utilisateur »). L'arrêt brutal de la copie (`kill`) pendant son démarrage aggrave le risque. — Attendu : lancer la copie avec un dossier des réglages neuf (`pilote::fresh_settings_dir`), et avec `-AppleLanguages` comme `App::launch_in`. Ou bien réutiliser le lancement de `pilote::App` sur le chemin de la copie.
- [mineur] `crates/infrastructure/tests/mac/main.rs`, même test — L'attente de la copie se fait par `thread::sleep(Duration::from_millis(100))` dans une boucle de 50 tours. C'est une attente bornée d'une condition, pas une synchronisation à l'aveugle, mais c'est le seul `sleep` des tests du Mac. — Attendu : interroger la liste des processus jusqu'à une échéance, sans pause fixe. Ou bien porter une exception déclarée, avec son motif.
- [mineur] `doc/changes/tests-mac-stables/tasks.md`, bilan — La suite complète du Mac (138 tests sur 138) a été jouée avant l'ajout du nouveau test. Ce test n'a tourné qu'avec le test dédié, pas dans la suite entière. — Attendu : le préciser au bilan, ou le constater au prochain `scripts/ci.sh --fonction`.

## Passage 3
Verdict : Accepté
Révision : 7fb0ad409829078dc69c8b7a6d99d91561d3540f

### Mesures du juge
- `git status` : seuls des fichiers de `doc/` sont modifiés ou non suivis. Tout le code est commité. Branche à jour : `main` est un ancêtre de `HEAD`.
- Commit `7fb0ad4` : la copie est lancée avec `MALOREAN_VOX_DOSSIER_REGLAGES` pointant vers `pilote::fresh_settings_dir("autre-instance")`, et avec `-AppleLanguages (fr)`, comme `pilote::App::launch_in`. Les vrais réglages de l'utilisateur ne sont plus touchés.
- L'attente passe par `pilote::within(Duration::from_secs(5), …)`, l'attente bornée commune. Plus aucun `sleep` dans `crates/infrastructure/tests/mac/`.
- `cargo clippy --locked -p infrastructure --test mac -- -D warnings` et `cargo fmt --check -p infrastructure` passent.
- `python3 tools/toolbox-checks/toolbox_checks.py release doc/changes/tests-mac-stables` : seule erreur restante, le verdict du juge. `decisions` : OK.
- Journaux relus :
  - `tmp/tms-detection-rouge.log` : avec la détection neutralisée, le test échoue en 5,054 s, avec « la copie lancée (pid 48605) n'est pas vue comme une autre instance ».
  - `tmp/tms-mac-complet-2.log` : 139 tests, 137 réussis, 2 échecs, 357,228 s. Les deux tests de ce changement passent, en 0,165 s et 0,033 s.
  - Échec de `moteur::the_engine_program_has_no_network_connection_and_writes_no_file` : des fichiers d'autres programmes sont apparus dans le dossier temporaire de l'utilisateur. Le moteur n'y est pour rien, et ce changement non plus.
  - Échec de `reglages::a_dictation_typed_while_the_shortcut_control_waits_is_no_gesture` : `vox.reglages.raccourci` absent. Ce test est hors de ce changement, et son instabilité était déjà relevée le 08/12.
  - `tmp/tms-rejeu.log` : les deux tests en échec, rejoués seuls, passent (2 sur 2, 45,066 s).
- Les points du passage 2 sont tous repris.

### Points
- [mineur] `doc/changes/tests-mac-stables/tasks.md`, tableau du bilan — La colonne « Prouvé par » indique encore « suite du Mac 138/138 ». La dernière passe compte 139 tests, dont 137 réussis. — Attendu : citer la dernière passe et renvoyer aux deux échecs expliqués plus bas.
- [mineur] `crates/infrastructure/tests/mac/moteur.rs` et `reglages.rs`, hors de ce changement — Deux tests du Mac restent instables. Le premier surveille tout le dossier temporaire de l'utilisateur, donc les écritures de n'importe quel programme du Mac le font échouer. Le second avait déjà échoué seul le 08/12. Le bilan les renvoie « hors de ce changement », sans changement ouvert pour les suivre. — Attendu : ouvrir un changement (bug) pour chacun avant la prochaine livraison, faute de quoi la livraison retombera sur des échecs au hasard.
