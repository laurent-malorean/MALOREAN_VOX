<!-- Généré par toolbox-checks à partir de doc/specs/ et doc/ontology/ — ne pas modifier.
     Régénérer : python3 tools/toolbox-checks/toolbox_checks.py extract -->

# Extrait de spécification — raccourci-de-dictee

## Exigences

### raccourci.tapoter
Règle appliquée : ontologie › tapotement.limite

Quand l'utilisateur tapote la touche seule du raccourci de dictée, le système doit basculer la dictée.

#### Critères d'acceptation

##### raccourci.tapoter.rapide
- Étant donné le raccourci de dictée « ⌘ droite »
- Quand l'utilisateur presse et relâche ⌘ droite en 100 ms, sans autre touche
- Alors la dictée bascule
- Niveau : 1 (domaine, horloge de test) et 3 (adaptateur : événements simulés)
- Test : ✅ crates/domain/tests/raccourci/tapoter.rs, crates/infrastructure/tests/clavier/heure.rs, crates/infrastructure/tests/mac/main.rs

##### raccourci.tapoter.trop-long
- Étant donné le raccourci de dictée « ⌘ droite »
- Quand l'utilisateur maintient ⌘ droite 600 ms puis relâche
- Alors rien ne se déclenche
- Niveau : 1 (domaine, horloge de test)
- Test : ✅ crates/domain/tests/raccourci/tapoter.rs

##### raccourci.tapoter.combinaison
- Étant donné le raccourci de dictée « ⌘ droite »
- Quand l'utilisateur fait ⌘ droite + C
- Alors rien ne se déclenche
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/tapoter.rs

##### raccourci.tapoter.autre-cote
- Étant donné le raccourci de dictée « ⌘ droite »
- Quand l'utilisateur tapote ⌘ gauche
- Alors rien ne se déclenche
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/tapoter.rs

##### raccourci.tapoter.limite-500
- Étant donné le raccourci de dictée « ⌘ droite »
- Quand l'utilisateur presse et relâche ⌘ droite en 500 ms exactement, sans autre touche
- Alors la dictée bascule
- Niveau : 1 (domaine, horloge de test)
- Test : ✅ crates/domain/tests/raccourci/tapoter.rs

##### raccourci.tapoter.limite-501
- Étant donné le raccourci de dictée « ⌘ droite »
- Quand l'utilisateur presse et relâche ⌘ droite en 501 ms, sans autre touche
- Alors rien ne se déclenche
- Niveau : 1 (domaine, horloge de test)
- Test : ✅ crates/domain/tests/raccourci/tapoter.rs

##### raccourci.tapoter.autre-modificateur
- Étant donné le raccourci de dictée « ⌘ droite »
- Quand l'utilisateur presse ⌘ droite, tapote ⌥ gauche, puis relâche ⌘ droite, le tout en 200 ms
- Alors rien ne se déclenche
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/tapoter.rs

##### raccourci.tapoter.autre-touche-seule
- Étant donné le raccourci de dictée « ⌥ gauche »
- Quand l'utilisateur presse et relâche ⌥ gauche en 100 ms, sans autre touche
- Alors la dictée bascule
- Et un tapotement de ⌘ droite, puis un tapotement de ⌥ droite, ne déclenchent rien
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/tapoter.rs

##### raccourci.tapoter.chaque-touche-seule
- Étant donné, tour à tour, chacune des huit touches seules (⌘, ⌥, ⌃, ⇧, côté gauche et côté droit) comme raccourci de dictée, et le vrai programme `vox-clavier` lancé par l'application
- Quand le tapotement de cette touche est simulé (100 ms), puis le tapotement de la même touche de l'autre côté
- Alors la dictée bascule une fois, sur le premier tapotement seulement
- Niveau : 3 (adaptateur : événements simulés, vrai programme `vox-clavier`)
- Test : ✅ crates/infrastructure/tests/mac/main.rs

##### raccourci.tapoter.modificateur-deja-presse
- Étant donné le raccourci de dictée « ⌘ droite » et ⇧ gauche déjà enfoncée
- Quand l'utilisateur presse et relâche ⌘ droite en 100 ms, ⇧ gauche toujours enfoncée
- Alors rien ne se déclenche
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/tapoter.rs

##### raccourci.tapoter.touche-relachee-pendant
- Étant donné le raccourci de dictée « ⌘ droite » et la lettre A pressée juste avant (fin d'une frappe rapide)
- Quand l'utilisateur presse ⌘ droite, relâche A, puis relâche ⌘ droite, le tout en 100 ms
- Alors la dictée bascule : le relâchement d'une touche pressée avant le tapotement ne l'interrompt pas
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/tapoter.rs

##### raccourci.tapoter.touche-repetee-pendant
- Étant donné le raccourci de dictée « ⌘ droite » et la lettre A maintenue, qui se répète
- Quand l'utilisateur presse et relâche ⌘ droite en 100 ms, et qu'une répétition de A arrive entre les deux
- Alors rien ne se déclenche
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/tapoter.rs

##### raccourci.tapoter.deux-tapotements
- Étant donné le raccourci de dictée « ⌘ droite » et aucune dictée en cours
- Quand l'utilisateur tapote ⌘ droite (100 ms), attend 200 ms, puis tapote de nouveau ⌘ droite (100 ms)
- Alors la dictée bascule deux fois : une demande de bascule pour chaque tapotement, dans l'ordre, aucune perdue ni fusionnée
- Niveau : 1 (domaine, horloge de test)
- Test : ✅ crates/application/tests/surveiller/main.rs, crates/domain/tests/raccourci/tapoter.rs

##### raccourci.tapoter.apres-combinaison
- Étant donné le raccourci de dictée « ⌘ droite »
- Quand l'utilisateur fait ⌘ droite + C, relâche toutes les touches, puis tapote ⌘ droite en 100 ms
- Alors la dictée bascule une seule fois, sur le tapotement
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/tapoter.rs

##### raccourci.tapoter.zero-ms
- Étant donné le raccourci de dictée « ⌘ droite »
- Quand la pression et le relâchement de ⌘ droite portent la même heure (0 ms d'écart)
- Alors la dictée bascule
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/tapoter.rs

##### raccourci.tapoter.relachement-sans-pression
- Étant donné le raccourci de dictée « ⌘ droite », enfoncée avant que l'écoute du clavier ne commence (sa pression n'a pas été vue)
- Quand l'utilisateur relâche ⌘ droite, puis tapote ⌘ droite en 100 ms
- Alors le relâchement seul ne déclenche rien
- Et le tapotement qui suit bascule la dictée une seule fois
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/tapoter.rs

##### raccourci.tapoter.reception-tardive
- Étant donné le raccourci de dictée « ⌘ droite »
- Quand la pression et le relâchement de ⌘ droite sont à 100 ms d'écart selon l'heure des événements du clavier, mais reçus par l'application 700 ms après la pression
- Alors la dictée bascule : la durée se mesure sur l'heure des événements, pas sur leur réception
- Niveau : 1 (domaine)
- Test : ✅ crates/application/tests/surveiller/main.rs, crates/domain/tests/raccourci/tapoter.rs

##### raccourci.tapoter.reception-groupee
- Étant donné le raccourci de dictée « ⌘ droite »
- Quand la pression et le relâchement de ⌘ droite sont à 600 ms d'écart selon l'heure des événements du clavier, mais reçus par l'application au même instant
- Alors rien ne se déclenche
- Niveau : 1 (domaine)
- Test : ✅ crates/application/tests/surveiller/main.rs, crates/domain/tests/raccourci/tapoter.rs

##### raccourci.tapoter.verrouillage-majuscules
- Étant donné le raccourci de dictée « ⌘ droite » et le verrouillage des majuscules actif
- Quand le tapotement de ⌘ droite est simulé (100 ms)
- Alors la dictée bascule : le verrouillage des majuscules n'est pas un modificateur
- Niveau : 1 (traduction de l'adaptateur, fonction pure) et 3 (adaptateur : événements simulés portant l'indicateur du verrouillage des majuscules)
- Test : ✅ crates/infrastructure/tests/clavier/traduction.rs, crates/infrastructure/tests/mac/main.rs

##### raccourci.tapoter.message-illisible
- Étant donné le raccourci de dictée « ⌘ droite » et l'adaptateur de l'écoute du clavier qui lit des lignes écrites d'avance
- Quand il reçoit, tour à tour : une ligne vide, une ligne JSON tronquée, une ligne qui n'est pas du JSON, un type de message inconnu, un message auquel il manque un champ, et, pour chaque champ d'un message, ce champ avec un mauvais type (texte à la place d'un nombre, nombre à la place d'un texte, nombre négatif pour une heure, code de touche hors limites, `null`), puis un tapotement valide de ⌘ droite
- Alors aucune ligne illisible ne déclenche rien ni n'arrête l'écoute du clavier
- Et le tapotement valide qui suit bascule la dictée une seule fois
- Niveau : 3 (adaptateur : lignes écrites d'avance)
- Test : ✅ crates/infrastructure/tests/clavier/lignes.rs

##### raccourci.tapoter.ecoute-relancee
- Étant donné le raccourci de dictée « ⌘ droite », ⌘ droite enfoncée, et le programme `vox-clavier` qui s'arrête à ce moment (arrêté par le test)
- Quand l'application relance l'écoute du clavier, puis l'utilisateur relâche ⌘ droite, puis tapote ⌘ droite en 100 ms
- Alors le relâchement ne déclenche rien
- Et le tapotement qui suit bascule la dictée une seule fois
- Niveau : 3 (adaptateur : vrai programme `vox-clavier` arrêté par le test, événements simulés)
- Test : ✅ crates/application/tests/surveiller/main.rs, crates/infrastructure/tests/mac/main.rs

##### raccourci.tapoter.relances-limitees
- Étant donné le raccourci de dictée « ⌘ droite » et le programme `vox-clavier` qui s'arrête aussitôt après chaque lancement (faux programme du test)
- Quand 60 s passent (horloge de test)
- Alors l'application a relancé l'écoute du clavier trois fois, chaque fois 1 s après son arrêt, et ne la relance plus
- Niveau : 2 (cas d'usage, faux programme et fausse horloge)
- Test : ✅ crates/application/tests/surveiller/main.rs

### raccourci.ignorer-la-repetition
Règle appliquée : ontologie › raccourci.une-pression-une-bascule

Si une touche du raccourci de dictée reste enfoncée et se répète, alors le système doit ne basculer qu'une fois.

#### Critères d'acceptation

##### raccourci.ignorer-la-repetition.maintien
- Étant donné le raccourci de dictée « F5 »
- Quand l'utilisateur maintient F5 deux secondes
- Alors la dictée bascule une seule fois
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/ignorer_la_repetition.rs

##### raccourci.ignorer-la-repetition.combinaison
- Étant donné le raccourci de dictée « ⌃⇧D »
- Quand l'utilisateur maintient Ctrl+Maj+D deux secondes
- Alors la dictée bascule une seule fois
- Niveau : 1 (domaine) et 3 (adaptateur : répétition simulée)
- Test : ✅ crates/domain/tests/raccourci/ignorer_la_repetition.rs, crates/infrastructure/tests/mac/main.rs

##### raccourci.ignorer-la-repetition.nouvelle-pression
- Étant donné le raccourci de dictée « F5 »
- Quand l'utilisateur maintient F5 deux secondes, le relâche, puis presse de nouveau F5
- Alors la dictée bascule deux fois : une fois par pression
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/ignorer_la_repetition.rs

##### raccourci.ignorer-la-repetition.represser-la-touche
- Étant donné le raccourci de dictée « ⌃⇧D »
- Quand l'utilisateur garde Ctrl et Maj enfoncées, presse D, le relâche, puis presse de nouveau D
- Alors la dictée bascule deux fois : une fois par pression de D
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/ignorer_la_repetition.rs

##### raccourci.ignorer-la-repetition.modificateur-relache-puis-repris
- Étant donné le raccourci de dictée « ⌃⇧D »
- Quand l'utilisateur maintient Ctrl+Maj+D, relâche Maj puis la presse de nouveau, D toujours enfoncé et se répétant
- Alors la dictée bascule une seule fois : seule une nouvelle pression de D peut basculer de nouveau
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/ignorer_la_repetition.rs

##### raccourci.ignorer-la-repetition.repetition-sans-pression
- Étant donné le raccourci de dictée « F5 », enfoncé avant que l'écoute du clavier ne commence (sa pression n'a pas été vue)
- Quand l'écoute du clavier reçoit des répétitions de F5, puis son relâchement
- Alors rien ne se déclenche
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/ignorer_la_repetition.rs

##### raccourci.ignorer-la-repetition.a-la-pression
- Étant donné le raccourci de dictée « F5 » et aucune dictée en cours
- Quand l'utilisateur presse F5 et le garde enfoncé
- Alors la dictée bascule dès la pression, sans attendre le relâchement
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/ignorer_la_repetition.rs

### raccourci.reconnaitre-exactement
Le système doit basculer la dictée sur une combinaison seulement quand les modificateurs pressés sont exactement ceux du raccourci de dictée.

#### Critères d'acceptation

##### raccourci.reconnaitre-exactement.modificateur-en-trop
- Étant donné le raccourci de dictée « ⌃⇧D »
- Quand l'utilisateur presse Ctrl+Maj+Cmd+D
- Alors rien ne se déclenche
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/reconnaitre_exactement.rs

##### raccourci.reconnaitre-exactement.modificateur-en-moins
- Étant donné le raccourci de dictée « ⌃⇧D »
- Quand l'utilisateur presse Ctrl+D
- Alors rien ne se déclenche
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/reconnaitre_exactement.rs

##### raccourci.reconnaitre-exactement.tous-les-ensembles
- Étant donné le raccourci de dictée « ⌃⇧D »
- Quand l'utilisateur presse D avec chacun des seize ensembles de modificateurs possibles (⌘, ⌥, ⌃, ⇧, présents ou non)
- Alors la dictée bascule pour l'ensemble « ⌃⇧ » seulement, et rien ne se déclenche pour les quinze autres
- Niveau : 1 (domaine, par propriétés)
- Test : ✅ crates/domain/tests/raccourci/reconnaitre_exactement.rs

##### raccourci.reconnaitre-exactement.cote-indifferent
- Étant donné le raccourci de dictée « ⌃⇧D »
- Quand l'utilisateur presse Ctrl droite + Maj gauche + D
- Alors la dictée bascule : dans une combinaison, le côté d'un modificateur ne compte pas
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/reconnaitre_exactement.rs

##### raccourci.reconnaitre-exactement.autre-touche
- Étant donné le raccourci de dictée « ⌃⇧D »
- Quand l'utilisateur presse Ctrl+Maj+E
- Alors rien ne se déclenche
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/reconnaitre_exactement.rs

##### raccourci.reconnaitre-exactement.modificateur-tapote
- Étant donné le raccourci de dictée « ⌃⇧D »
- Quand l'utilisateur tapote Ctrl gauche (100 ms), puis tapote Maj gauche
- Alors rien ne se déclenche
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/reconnaitre_exactement.rs

##### raccourci.reconnaitre-exactement.touche-de-fonction-seule
- Étant donné le raccourci de dictée « F5 »
- Quand l'utilisateur presse Maj+F5, puis F6
- Alors rien ne se déclenche
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/reconnaitre_exactement.rs

##### raccourci.reconnaitre-exactement.touche-de-fonction-avec-modificateur
- Étant donné le raccourci de dictée « ⇧F5 »
- Quand l'utilisateur presse F5 seule, puis Maj+Option+F5, puis Maj+F5
- Alors seule la pression de Maj+F5 bascule la dictée
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/reconnaitre_exactement.rs

##### raccourci.reconnaitre-exactement.touche-de-fonction-avec-fn
- Étant donné le raccourci de dictée « F5 » et le vrai programme `vox-clavier` lancé par l'application
- Quand une pression de F5 est simulée avec l'indicateur de la touche Fn, comme sur un clavier de portable où F5 se tape avec Fn
- Alors la dictée bascule une fois : Fn n'est pas un modificateur du raccourci de dictée
- Niveau : 1 (traduction de l'adaptateur, fonction pure) et 3 (adaptateur : événements simulés, vrai programme `vox-clavier`)
- Test : ✅ crates/infrastructure/tests/clavier/traduction.rs, crates/infrastructure/tests/mac/main.rs

##### raccourci.reconnaitre-exactement.verrouillage-majuscules
- Étant donné le raccourci de dictée « ⌃D » et le verrouillage des majuscules actif
- Quand l'utilisateur presse Ctrl+D
- Alors la dictée bascule : le verrouillage des majuscules n'est pas Maj
- Niveau : 1 (traduction de l'adaptateur, fonction pure) et 3 (adaptateur : événements simulés portant l'indicateur du verrouillage des majuscules)
- Test : ✅ crates/infrastructure/tests/clavier/traduction.rs, crates/infrastructure/tests/mac/main.rs

##### raccourci.reconnaitre-exactement.evenements-transmis
- Étant donné le vrai programme `vox-clavier` lancé par l'application
- Quand sont simulés, tour à tour : la pression et le relâchement de chacun des huit modificateurs (⌘, ⌥, ⌃, ⇧, gauche et droite) ; la pression, une répétition et le relâchement de D avec ⌃ et ⇧ ; la pression de F1, F12 et F13 ; la pression de Retour, Espace, Échap, Tab, flèche gauche, virgule et Suppr avec ⌘
- Alors l'application reçoit, pour chaque événement simulé et dans le même ordre, un message qui porte la même touche, le même côté pour un modificateur, le même ensemble de modificateurs, l'indication de répétition, et une heure croissante qui respecte l'écart simulé à 10 ms près
- Et aucun message n'est reçu en plus
- Niveau : 3 (adaptateur : aller-retour avec le vrai programme `vox-clavier`)
- Test : ✅ crates/infrastructure/tests/clavier/heure.rs, crates/infrastructure/tests/mac/main.rs

## Règles de l'ontologie appliquées

- `tapotement.limite` : Un tapotement dure 500 ms au plus, sans autre touche entre la pression et le relâchement.
- `raccourci.une-pression-une-bascule` : Une pression ne bascule qu'une fois : la répétition d'une touche maintenue est ignorée.
