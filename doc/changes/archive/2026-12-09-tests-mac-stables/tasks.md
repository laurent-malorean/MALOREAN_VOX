# Tâches — tests-mac-stables

Bug : des tests du Mac échouent au hasard pendant la livraison de la 0.1.1. Classement : test défectueux (isolement de l'environnement des tests), pas un défaut du produit. Dossier léger (bug).

## Tâches
- [x] Ontologie : aucun concept ni aucune règle touchés ; index des décisions complété (ce changement, et `2026-12-08-reglages-attente-equitable` qui y manquait)
- [x] Spécification : aucune exigence modifiée
- [x] Stratégie de test : section « Clavier » complétée (événements communs à tout le Mac, refus si une autre instance tourne)
- [x] Cause prouvée (08/12) : le programme du moteur seul, sur le fichier produit par `say`, écrit exactement « Bonjour » 42 fois sur 42 ; les mots en trop viennent de l'application installée, qui entend le raccourci simulé et dicte sur le vrai micro
- [x] Test dédié `no_other_instance_of_the_application_hears_the_simulated_events` : rouge → vert
- [x] Refus dans le simulateur (tout test qui simule un événement) : rouge → vert
- [x] Test de la détection `a_copy_of_the_application_launched_from_another_path_is_seen_as_another_instance` (relecture du juge) : rouge → vert
- [x] Test de la détection, second passage du juge : copie lancée avec un dossier des réglages neuf et la langue imposée (jamais les réglages de l'utilisateur), attente bornée commune (`pilote::within`) au lieu de pauses fixes ; rouge rejoué
- [x] Proposition corrigée (relecture du juge) : exigences touchées « aucune », limites du refus écrites
- [x] Message d'échec de l'arrêt confirmé : montre le texte relevé
- [x] Non-régression : toute la suite du Mac, une seule passe sans arrêt au premier échec (voir bilan)
- [x] Barrière de commit verte

## Bilan

- Test dédié, rouge (09/12) : une seconde copie de l'application d'essai lancée depuis `tmp/autre-instance/` ; le test échoue en 0,03 s et nomme son pid et son chemin. Vert sans elle.
- Refus du simulateur, rouge (09/12) : même seconde copie ; un test d'autorisations qui démarre le simulateur échoue en 0,8 s avec « quitter les autres instances de MALOREAN_VOX avant les tests du Mac » et le pid. Aucun événement simulé n'est envoyé.
- Test de la détection, rouge (09/12) : détection neutralisée le temps d'un essai (liste vide d'office) ; le test échoue en 5,3 s, « la copie lancée (pid 28971) n'est pas vue comme une autre instance ». Vert en 0,2 s une fois la détection rétablie, aucune copie restée ouverte.
- Test de la détection, après le second passage du juge (09/12) : rouge rejoué avec la détection neutralisée, échec en 5,1 s (« la copie lancée (pid 48605) n'est pas vue comme une autre instance »). Avant cette correction, la copie a été lancée trois fois sans dossier des réglages à part (deux preuves à la main, un rouge) : elle a pu lire les réglages de l'utilisateur du Mac ; signalé à l'humain.
- Assertions : aucune desserrée ; « Bonjour » reste attendu exactement.
- Suite complète du Mac (09/12) : 138 tests sur 138 verts en une seule passe (`--no-fail-fast`, 352 s, par le lanceur de tests), aucune autre instance ouverte. Les trois tests qui échouaient au hasard le 08/12 (texte « Bonjour » exact de bout en bout, « Merci. » en dernier après l'arrêt confirmé, message d'écriture interrompue) sont verts.

| Exigence / critère / règle | État | Prouvé par |
|---|---|---|
| Aucune exigence touchée (environnement des tests du Mac) | ✅ fait | `no_other_instance_of_the_application_hears_the_simulated_events`, `a_copy_of_the_application_launched_from_another_path_is_seen_as_another_instance`, refus du simulateur ; dernière suite du Mac : 137/139, les 2 échecs hors de ce changement, expliqués ci-dessus et verts rejoués seuls |

Niveau de capitalisation : 3. Le refus est dans le simulateur commun, par lequel passent tous les tests qui simulent un événement, et son contrat est testé (test dédié, test de la détection, refus vu échouer) ; la cause est écrite dans la stratégie de test (section « Clavier »). Pas de niveau 4 : défaut vu une fois, sans famille récidivante.

- Suite complète du Mac, nouveau test compris (09/12, 09:10) : 139 tests, une seule passe (`--no-fail-fast`, 357 s) ; 137 verts, 2 en échec, sans lien avec ce changement, puis verts tous deux rejoués seuls (45 s) :
  - `moteur::the_engine_program_has_no_network_connection_and_writes_no_file` : fichiers apparus dans le dossier temporaire de l'utilisateur, écrits par une autre session de développement ouverte en même temps (sessions d'un autre outil), pas par le moteur. Le test surveille tout le dossier temporaire de l'utilisateur : sensible à tout autre programme du Mac. À examiner hors de ce changement.
  - `reglages::a_dictation_typed_while_the_shortcut_control_waits_is_no_gesture` : déjà relevé instable le 08/12 (vert seul) ; à examiner hors de ce changement.
  - Les deux nouveaux tests de ce changement sont verts dans la passe.

## Rapport de cohérence
- Écarts trouvés : aucun écart avec la spécification ; l'index des décisions ne citait pas `2026-12-08-reglages-attente-equitable` (oubli à l'archivage, corrigé ici).
- Décisions à valider : aucune (décision prise par l'agent, droits donnés par l'humain le 07/12/2026).
