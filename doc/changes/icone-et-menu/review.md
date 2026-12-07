# Revue — icone-et-menu

<!-- Le juge ajoute un passage à la fin à chaque évaluation. Le dernier verdict compte.
     La ligne « Verdict » contient exactement « Accepté » ou « À reprendre ».
     La ligne « Révision » cite le commit jugé (git rev-parse HEAD) : aucun fichier hors
     de doc/ ne doit changer après lui, sinon un nouveau passage est requis. -->

## Passage 1
Verdict : À reprendre
Révision : 9fabaeb21beb7783fa178d13931e6c1c191d6e29

Mesures relevées par le juge sur cette révision (arbre propre, branche contenant `origin/main`) :
- `scripts/ci.sh` : vert, mais sauté (« code inchangé depuis la dernière CI barrière verte ») ; ses étapes ont donc été rejouées à la main : mise en forme, lints (`-D warnings`), sens des dépendances, tests des niveaux 1 et 2 avec couverture : 535 tests passés, 66 ignorés (`mac:`).
- Couverture : code métier lignes 99,28 %, branches 98,25 % (seuil 90 %) ; reste lignes 96,97 %, branches 88,28 % (seuil 80 %).
- Mutation des lignes changées de `domain` et `application` (`--in-diff` de `origin/main...HEAD`, `--cap-lints true`, `--test-tool nextest`, copie dans `tmp/mutants-copie` du dépôt principal) : 48 mutants, 43 détectés, 5 non compilables, aucun survivant (100 % des viables). La règle critique touchée, `dictee.tout-arret-ecrit` (exception « Quitter »), est appliquée dans `domain::dictation::Dictation`, dans le périmètre muté, avec des tests `@rule` (`quitter.rs`, propriété `after_quit_…`).
- Avertissements « rouge non prouvé » de `release` : lus un par un. Tous viennent de tests commités avec leur code ; le bilan le justifie (la barrière refuse un commit rouge) et relève, critère par critère, le rouge vu. Cinq critères n'ont vu qu'un rouge de compilation (`arreter-pendant-le-demarrage`, `arreter-perime`, `demarrer-perime`, `demarrage-refuse`, `quitter-puis-raccourci`) : comportement déjà porté par le domaine, justifié au bilan. Accepté.
- Conformité vérifiée dans le code : un seul chemin pour « Quitter » et « Réglages… » (menu → file → `Dictate` → `Dictation`) ; l'interface ne porte aucune règle ; le domaine n'importe rien ; aucun `sleep` ajouté ; aucune dépendance nouvelle ; ontologie à jour (concept « Quitter », états, effets, noms du menu et de la langue de l'interface).

Réserve (non imputable au développeur) : les 9 tests du niveau 4 (`crates/infrastructure/tests/mac/menu.rs`) et la passe finale du plan de test n'ont pas été joués par le lanceur autorisé ; ils échouent tous au contrôle de départ des autorisations. Leur contenu vérifie bien chaque critère (ordre et séparateurs lus par l'accessibilité, aucun équivalent clavier, premier plan gardé, fin de l'application et de ses programmes relevés par `pgrep -P` avant le choix, rien reçu par la cible, langue italienne et japonaise). Deux points restent à confirmer au premier passage autorisé, déjà notés au bilan : lecture d'un séparateur par l'accessibilité, lecture de l'équivalent clavier (`AXMenuItemCmdChar`).

### Points
- [bloquant] doc/specs/accueil-et-reglages.md:845 (section « Hypothèses ») — l'hypothèse « Langue de l'interface : la première langue préférée du Mac parmi les six… » porte sur l'exigence de ce changement et n'est pas validée ; `toolbox_checks.py release doc/changes/icone-et-menu` la refuse, avec les 13 autres hypothèses du même fichier (accueil, Réglages), puisque le fichier est touché. — La valider (droit délégué, comme `doc/specs/dictee.md` et `doc/specs/raccourci.md` : « Validés le … par l'agent ») en la déplaçant dans « Choix validés » avec son critère ; trancher aussi les autres hypothèses du fichier (validées avec leur critère, ou laissées pour leur fonction d'une façon que le contrôle de livraison accepte), sans quoi ce changement ne peut pas être livré.
- [mineur] crates/application/tests/dicter/fakes.rs (`FakeDisplay::menu_items`) — « Réglages… » et « Quitter » y sont écrits en dur : au niveau 2, `menu.proposer.repos` et `.pendant-la-dictee` comparent ces deux libellés à eux-mêmes ; seul le premier élément est vraiment vérifié. La preuve réelle des deux autres est le test AppKit `icone::the_menu_is_dictation_separator_settings_separator_quit` (joué par la barrière) et le niveau 4 (non joué). — Le dire dans le bilan, ou réduire l'assertion du niveau 2 au premier élément pour ne pas laisser croire à une preuve.
- [mineur] crates/macos/tests/appkit/support.rs (`QuitWitness::install`) — exception `unsafe_code` ajoutée sans `revoir: AAAA-MM-JJ` (format de `check-exceptions.md`) ; les 11 exceptions du projet ont le même manque. — Ajouter la date de revue (et, hors de ce changement, aux autres).
- [mineur] crates/infrastructure/tests/mac/pilote.rs (`within`) — boucle sans pause qui lance `kill -0` en continu jusqu'à 3 s : des centaines de processus par vérification, sur le Mac de test. — Espacer les essais par une attente bornée sans `sleep` (par exemple `recv_timeout` sur un canal jamais alimenté) ou attendre la fin par un autre moyen.
- [mineur] crates/domain/tests/proptest-regressions/proprietes.txt — un seul fichier de graines pour deux fichiers de propriétés de même nom (`dictee/proprietes.rs`, `langue_de_l_interface/proprietes.rs`) : la graine de « Quitter » est rejouée aussi dans la propriété de la langue, sans sens pour elle. — Donner des noms de fichiers distincts ou un fichier de graines par test (`failure_persistence`).
- [mineur] doc/changes/icone-et-menu/tasks.md — ligne 29 « Mutation de `crates/domain/src/interface_language.rs` » orpheline, paragraphes des lignes 25 à 27 recopiés dans le bilan ; tâches « Noms de code reportés à l'ontologie » (faite : l'ontologie les contient) et « Suite complète, couverture, mutation » (mesures ci-dessus au-dessus des seuils) non cochées. — Nettoyer et cocher ce qui est fait ; seules restent ouvertes les tâches qui attendent le lanceur autorisé.

## Passage 2
Verdict : Accepté
Révision : c87443465036d830228224e274eac426f080ec5c

Mesures relevées par le juge sur cette révision (arbre propre, branche contenant `origin/main`) :
- `scripts/ci.sh` : vert, mais sauté (« code inchangé depuis la dernière CI barrière verte ») ; étapes rejouées à la main : mise en forme, lints (`-D warnings`), dépendances (`cargo deny`), sens des dépendances, preuves des scripts, tests des niveaux 1 et 2 avec couverture : 535 tests passés, 66 ignorés (`mac:`).
- Couverture : code métier lignes 99,28 %, branches 98,25 % (seuil 90 %) ; reste lignes 96,97 %, branches 88,28 % (seuil 80 %). Aucun recul.
- Mutation des lignes changées de `domain` et `application` (`--in-diff` de `origin/main...HEAD`, `--cap-lints true`, `--test-tool nextest`, copie dans `tmp/mutants-copie` du dépôt principal) : 48 mutants, 43 détectés, 5 non compilables, aucun survivant.
- `toolbox_checks.py release doc/changes/icone-et-menu` : ne restent que les refus attendus (verdict, quatre vérifications manuelles de la passe finale du QA, tâche du lanceur autorisé). Les hypothèses de `doc/specs/accueil-et-reglages.md` ne sont plus refusées. Les avertissements « rouge non prouvé » sont les mêmes qu'au passage 1, déjà lus et justifiés au bilan.

Reprises vérifiées :
- Point bloquant du passage 1 : les hypothèses de `doc/specs/accueil-et-reglages.md` sont dans « Choix validés », datées et attribuées au droit donné par l'utilisateur (commit 9b19f62). Levé.
- Assertion circulaire : `FakeDisplay::menu_items` est retiré ; le niveau 2 ne compare plus que le premier élément, et un commentaire renvoie la preuve des deux autres au menu réel. Levé.
- Attente bornée de `within` : pause de 50 ms au plus par `recv_timeout` sur un canal jamais alimenté, sans dépasser la limite ; aucun `sleep`. Levé.
- Graines : un fichier par fichier de propriétés (`FileFailurePersistence::WithSource("regressions")`), l'ancien fichier commun déplacé vers `dictee/proprietes.regressions`. Levé.
- `tasks.md` : nettoyé ; seule reste ouverte la tâche du lanceur autorisé. Levé.

Réserve maintenue (non imputable au développeur) : les tests du niveau 4 du menu et la passe finale du plan de test attendent les autorisations du Mac, données au test final de l'application.

### Points
- [mineur] Les 11 lignes `exception:` (par exemple crates/macos/src/status_item.rs:4, crates/macos/tests/appkit/support.rs:110, crates/infrastructure/src/system_clock.rs:16) — le second séparateur est un tiret long mal encodé (octets `c3 a2 c2 80 c2 94`, affiché « â »), pas « — » : le contrôle des exceptions ne voit que deux parties, la date `revoir: 2027-03-01` reste dans le motif et n'est jamais lue ni vérifiée. — Remplacer ce caractère par « — » sur les 11 lignes, pour que la date de revue soit réellement contrôlée.

## Passage 3
Verdict : Accepté
Révision : cedb287a953921beb48dc5ceb596af6334d86aed

Mesures relevées par le juge sur cette révision (arbre propre, branche contenant `origin/main`) :
- Diff de code depuis c874434 : les 11 commentaires `exception:` seulement ; seul le second séparateur change (octets mal encodés remplacés par « — »). Rien d'autre ; plus aucune trace de ces octets dans le dépôt.
- Contrôle des exceptions : OK, 11 exceptions (unsafe_code 7, dead_code 2, clippy::expect_used 1, clippy::disallowed_methods 1). Preuve que la date est lue : le même contrôle, joué avec la date du 2027-03-02, refuse les 11 lignes (« date de réexamen dépassée (2027-03-01) ») ; avec la date du jour, aucun refus. Sur c874434, ces lignes n'avaient que deux parties.
- `scripts/ci.sh` : sauté (« code inchangé ») au premier lancement ; rejoué en entier après retrait de l'empreinte : vert. Mise en forme, lints, dépendances, sens des dépendances, preuves des scripts, 535 tests passés et 66 ignorés (`mac:`).
- Couverture : code métier lignes 99,3 %, branches 98,2 % (seuil 90 %) ; reste lignes 97,0 %, branches 88,3 % (seuil 80 %). Aucun recul.
- Mutation : non rejouée. Le diff ne touche ni `domain` ni `application`, et ne change que des commentaires ; le résultat du passage 2 tient.
- `toolbox_checks.py release doc/changes/icone-et-menu` : restent les refus attendus (verdict à jour, quatre vérifications manuelles de la passe finale du QA, tâche du lanceur autorisé). Les avertissements « rouge non prouvé » sont ceux déjà lus et justifiés aux passages 1 et 2.

Reprise vérifiée : point mineur du passage 2 (séparateur mal encodé, date de revue jamais lue). Levé.

Réserve maintenue (non imputable au développeur) : les tests du niveau 4 du menu et la passe finale du plan de test attendent les autorisations du Mac, données au test final de l'application.

### Points
Aucun.
