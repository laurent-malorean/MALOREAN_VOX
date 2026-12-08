# Spécification — Raccourci de dictée

État : **validé par l'utilisateur** (07/12/2026).

## Objet
Le raccourci de dictée démarre et arrête la dictée depuis n'importe quelle application ; l'utilisateur le choisit dans les Réglages.

## Concepts utilisés
Raccourci de dictée, Touche seule, Tapotement, Application au premier plan, Réglages, Message, Dictée, Panneau d'écoute.

## Couverture
104 critères, 104 testés, 0 sans test.

Sauf mention contraire, les messages de cette spécification sont des messages des Réglages : ils s'affichent sous le contrôle « Raccourci » et y restent jusqu'au geste suivant dans ce contrôle ou à la fermeture des Réglages. Textes attendus pour un Mac dont la langue préférée est `fr-FR`.

## Exigences

### raccourci.partout
Le système doit reconnaître le raccourci de dictée quelle que soit l'application au premier plan.

#### Critères d'acceptation

##### raccourci.partout.autre-application
- Étant donné l'application cible de test au premier plan, le raccourci de dictée « ⌘ droite » et aucune dictée en cours
- Quand le tapotement de ⌘ droite est simulé
- Alors une dictée démarre : la fenêtre « Panneau d'écoute » est visible, lue par l'accessibilité
- Et l'application cible reste au premier plan
- Niveau : 4 (bout en bout : application cible au premier plan, événements simulés)
- Test : ✅ crates/infrastructure/tests/mac/bout_en_bout.rs

##### raccourci.partout.arret-depuis-une-autre-application
- Étant donné une dictée démarrée par le tapotement simulé de ⌘ droite alors que l'application cible A est au premier plan, puis l'application cible B passée au premier plan
- Quand le tapotement de ⌘ droite est de nouveau simulé
- Alors la dictée s'arrête : la fenêtre « Panneau d'écoute » n'est plus visible, lue par l'accessibilité
- Et l'application cible B reste au premier plan
- Niveau : 4 (bout en bout : deux applications cibles, événements simulés)
- Test : ✅ crates/infrastructure/tests/mac/bout_en_bout.rs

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

### raccourci.choisir
Quand l'utilisateur presse un geste dans le contrôle « Raccourci » des Réglages, le système doit en faire le raccourci de dictée.

#### Critères d'acceptation

##### raccourci.choisir.combinaison
- Étant donné le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Ctrl+Maj+D
- Alors le raccourci de dictée devient « ⌃⇧D » et s'applique tout de suite
- Niveau : 1 (domaine) et 4 (bout en bout, Réglages pilotés par l'accessibilité)
- Test : ✅ crates/domain/tests/raccourci/choisir.rs, crates/infrastructure/tests/mac/reglages.rs

##### raccourci.choisir.touche-de-fonction
- Étant donné le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse F5
- Alors le raccourci de dictée devient « F5 »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/choisir.rs

##### raccourci.choisir.touche-de-fonction-avec-maj
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Maj+F5
- Alors le raccourci de dictée devient « ⇧F5 », sans message sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/choisir.rs

##### raccourci.choisir.touche-de-fonction-avec-option
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Option+F5
- Alors le raccourci de dictée devient « ⌥F5 », sans message sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/choisir.rs

##### raccourci.choisir.touche-seule
- Étant donné le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur tapote ⌥ gauche
- Alors le raccourci de dictée devient « ⌥ gauche »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/choisir.rs

##### raccourci.choisir.touche-speciale-avec-ctrl
- Étant donné le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Ctrl+Retour
- Alors le raccourci de dictée devient « ⌃Retour », sans message sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/choisir.rs

##### raccourci.choisir.pas-de-bascule-pendant-l-attente
- Étant donné le raccourci de dictée « ⌘ droite », aucune dictée en cours et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur tapote ⌘ droite
- Alors aucune dictée ne démarre et le panneau d'écoute n'apparaît pas
- Niveau : 2 (cas d'usage) et 4 (bout en bout, Réglages pilotés par l'accessibilité, événements simulés)
- Test : ✅ crates/application/tests/surveiller/choisir.rs, crates/infrastructure/tests/mac/reglages.rs

##### raccourci.choisir.s-applique-tout-de-suite
- Étant donné le raccourci de dictée « ⌘ droite », changé en « F5 » dans les Réglages
- Quand l'utilisateur tapote ⌘ droite, puis presse F5, sans relancer l'application
- Alors ⌘ droite ne déclenche rien et F5 bascule la dictée
- Niveau : 2 (cas d'usage) et 3 (adaptateur : événements simulés)
- Test : ✅ crates/application/tests/surveiller/choisir.rs, crates/infrastructure/tests/mac/raccourci_choisi.rs

##### raccourci.choisir.garde-apres-relance
- Étant donné le raccourci de dictée « F5 » choisi dans les Réglages
- Quand l'utilisateur relance l'application
- Alors le raccourci de dictée est toujours « F5 »
- Niveau : 3 (adaptateur : fichier des réglages)
- Test : ✅ crates/infrastructure/tests/reglages/enregistrer.rs

##### raccourci.choisir.touche-de-fonction-avec-maj-et-option
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Maj+Option+F5
- Alors le raccourci de dictée devient « ⌥⇧F5 », sans message sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/choisir.rs

##### raccourci.choisir.touche-de-fonction-avec-cmd
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Cmd+F5
- Alors le raccourci de dictée devient « ⌘F5 », sans message sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/choisir.rs

##### raccourci.choisir.ponctuation-avec-cmd
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Cmd+virgule
- Alors le raccourci de dictée devient « ⌘, », sans message sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/choisir.rs

##### raccourci.choisir.autre-touche-avec-ctrl
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Ctrl+Suppr (la touche d'effacement arrière, ⌫)
- Alors le raccourci de dictée devient « ⌃Suppr », sans message sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/choisir.rs

##### raccourci.choisir.fin-de-l-attente
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse F5, puis F6
- Alors le raccourci de dictée devient « F5 » et le reste : après F5, le contrôle montre « F5 », n'est plus en attente d'un geste et garde le focus
- Niveau : 2 (cas d'usage, faux d'interface)
- Test : ✅ crates/application/tests/surveiller/choisir.rs

##### raccourci.choisir.au-clavier
- Étant donné le raccourci de dictée « ⌘ droite » et le focus sur le contrôle « Raccourci », atteint par la touche Tab
- Quand l'utilisateur presse Espace, puis Ctrl+Maj+D
- Alors Espace met le contrôle en attente d'un geste (« Pressez un raccourci… ») sans changer le raccourci de dictée, puis le raccourci de dictée devient « ⌃⇧D »
- Niveau : 2 (cas d'usage, faux d'interface) et 4 (bout en bout, Réglages pilotés par l'accessibilité, événements simulés)
- Test : ✅ crates/application/tests/surveiller/choisir.rs, crates/infrastructure/tests/mac/reglages.rs

##### raccourci.choisir.modificateurs-puis-touche
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse ⌃ gauche, puis ⇧ gauche 80 ms après, puis D 80 ms après, puis relâche les trois touches
- Alors le raccourci de dictée devient « ⌃⇧D », et à aucun moment « ⌃ gauche » : les modificateurs pressés d'abord ne forment pas un geste à eux seuls
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/choisir.rs

##### raccourci.choisir.modificateur-maintenu
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse ⌥ gauche, le maintient 800 ms, puis le relâche sans autre touche
- Alors le raccourci de dictée reste « ⌘ droite », aucun message n'apparaît, et le contrôle reste en attente d'un geste
- Niveau : 1 (domaine) et 2 (cas d'usage, horloge de test)
- Test : ✅ crates/application/tests/surveiller/choisir.rs, crates/domain/tests/raccourci/choisir.rs

##### raccourci.choisir.deux-modificateurs-maintenus
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse ⌘ gauche et ⇧ gauche ensemble, les maintient 800 ms, puis les relâche sans autre touche
- Alors le raccourci de dictée reste « ⌘ droite », aucun message n'apparaît sous le contrôle « Raccourci », et le contrôle reste en attente d'un geste : une pression de F5 qui suit fait du raccourci de dictée « F5 »
- Niveau : 1 (domaine) et 2 (cas d'usage, horloge de test)
- Test : ✅ crates/application/tests/surveiller/choisir.rs, crates/domain/tests/raccourci/choisir.rs

##### raccourci.choisir.ordre-des-modificateurs
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse ⌘, puis ⇧, puis ⌥, puis ⌃, puis F5
- Alors le raccourci de dictée devient « ⌃⌥⇧⌘F5 » : les modificateurs s'affichent dans l'ordre ⌃⌥⇧⌘, quel que soit l'ordre de leur pression
- Niveau : 1 (domaine : même raccourci quel que soit l'ordre de pression, ordre gardé dans le fichier) et 1 (présentation : libellé « ⌃⌥⇧⌘F5 »)
- Test : ✅ crates/domain/tests/raccourci/choisir.rs, crates/macos/tests/presentation/reglages.rs

##### raccourci.choisir.cmd-w-pendant-l-attente
- Étant donné le raccourci de dictée « ⌘ droite », les Réglages au premier plan et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Cmd+W
- Alors le raccourci de dictée devient « ⌘W », sans message sous le contrôle « Raccourci »
- Et les Réglages restent ouverts : pendant l'attente d'un geste, ⌘W est un geste et ne ferme pas la fenêtre
- Niveau : 2 (cas d'usage, faux d'interface) et 4 (bout en bout, Réglages lus par l'accessibilité, événements simulés)
- Test : ✅ crates/application/tests/surveiller/choisir.rs, crates/domain/tests/raccourci/choisir.rs, crates/infrastructure/tests/mac/reglages.rs, crates/macos/tests/appkit/reglages_clavier.rs

##### raccourci.choisir.cote-de-la-touche-seule
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur tapote ⌘ gauche, puis, hors des Réglages, tapote ⌘ droite, puis ⌘ gauche
- Alors le raccourci de dictée devient « ⌘ gauche » ; le tapotement de ⌘ droite ne démarre aucune dictée, celui de ⌘ gauche en démarre une
- Niveau : 2 (cas d'usage)
- Test : ✅ crates/application/tests/surveiller/choisir.rs

##### raccourci.choisir.verrouillage-des-majuscules
- Étant donné le verrouillage des majuscules actif et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Ctrl+D
- Alors le raccourci de dictée devient « ⌃D », le même qu'avec le verrouillage des majuscules inactif
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/choisir.rs

##### raccourci.choisir.meme-raccourci
- Étant donné le raccourci de dictée « ⌘ droite », aucune dictée en cours et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur tapote ⌘ droite
- Alors le raccourci de dictée reste « ⌘ droite », sans message, et le contrôle n'est plus en attente d'un geste
- Niveau : 2 (cas d'usage, faux d'interface)
- Test : ✅ crates/application/tests/surveiller/choisir.rs

##### raccourci.choisir.pendant-la-dictee
- Étant donné le raccourci de dictée « ⌘ droite » et une dictée en écoute, démarrée par ce raccourci, avec le texte fixé « Bonjour. »
- Quand l'utilisateur choisit F5 dans le contrôle « Raccourci », puis tapote ⌘ droite, puis presse F5
- Alors le choix de F5 n'arrête pas la dictée, le tapotement de ⌘ droite ne l'arrête pas, et la pression de F5 qui suit l'arrête et écrit « Bonjour. »
- Niveau : 2 (cas d'usage, faux moteur, faux écrivain)
- Test : ✅ crates/application/tests/dicter/raccourci.rs

### raccourci.refuser-une-touche-de-texte
Si l'utilisateur choisit une lettre ou un chiffre sans ⌘ ni ⌃ (seul, ou avec Maj, Option ou les deux), alors le système doit refuser ce raccourci et montrer « Ce raccourci taperait du texte : ajoutez ⌘ ou ⌃. ».

#### Critères d'acceptation

##### raccourci.refuser-une-touche-de-texte.lettre
- Étant donné le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Maj+A
- Alors le raccourci de dictée ne change pas
- Et le message « Ce raccourci taperait du texte : ajoutez ⌘ ou ⌃. » apparaît sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/refuser.rs

##### raccourci.refuser-une-touche-de-texte.seule
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse A seule
- Alors le raccourci de dictée reste « ⌘ droite »
- Et le message « Ce raccourci taperait du texte : ajoutez ⌘ ou ⌃. » apparaît sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/refuser.rs

##### raccourci.refuser-une-touche-de-texte.option
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Option+E
- Alors le raccourci de dictée reste « ⌘ droite »
- Et le message « Ce raccourci taperait du texte : ajoutez ⌘ ou ⌃. » apparaît sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/refuser.rs

##### raccourci.refuser-une-touche-de-texte.maj-et-option
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Maj+Option+A
- Alors le raccourci de dictée reste « ⌘ droite »
- Et le message « Ce raccourci taperait du texte : ajoutez ⌘ ou ⌃. » apparaît sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/refuser.rs

##### raccourci.refuser-une-touche-de-texte.reste-en-attente
- Étant donné le raccourci de dictée « ⌘ droite » et Maj+A refusé dans le contrôle « Raccourci »
- Quand l'utilisateur presse ensuite F5, sans cliquer de nouveau sur le contrôle
- Alors le raccourci de dictée devient « F5 »
- Et le message sous le contrôle « Raccourci » disparaît
- Niveau : 2 (cas d'usage)
- Test : ✅ crates/application/tests/surveiller/choisir.rs

##### raccourci.refuser-une-touche-de-texte.non-garde
- Étant donné le raccourci de dictée « ⌘ droite » et Maj+A refusé dans le contrôle « Raccourci »
- Quand l'utilisateur relance l'application
- Alors le raccourci de dictée est toujours « ⌘ droite »
- Niveau : 3 (adaptateur : fichier des réglages)
- Test : ✅ crates/infrastructure/tests/reglages/enregistrer.rs

##### raccourci.refuser-une-touche-de-texte.chiffre
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse une touche de chiffre seule : un cas par essai, 1 de la rangée du haut, 5 du pavé numérique
- Alors le raccourci de dictée reste « ⌘ droite »
- Et le message « Ce raccourci taperait du texte : ajoutez ⌘ ou ⌃. » apparaît sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/refuser.rs

##### raccourci.refuser-une-touche-de-texte.lettre-accentuee
- Étant donné un clavier AZERTY, le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse la touche « é » seule
- Alors le raccourci de dictée reste « ⌘ droite »
- Et le message « Ce raccourci taperait du texte : ajoutez ⌘ ou ⌃. » apparaît sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/refuser.rs

### raccourci.refuser-une-touche-speciale-seule
Si l'utilisateur choisit Échap, Espace, Retour, Tab ou une flèche sans ⌘ ni ⌃ (seul, ou avec Maj, Option ou les deux), alors le système doit refuser ce raccourci et montrer « Cette touche ne peut pas servir seule : ajoutez ⌘ ou ⌃. ».

#### Critères d'acceptation

##### raccourci.refuser-une-touche-speciale-seule.echap-seule
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Échap seule
- Alors le raccourci de dictée reste « ⌘ droite »
- Et le message « Cette touche ne peut pas servir seule : ajoutez ⌘ ou ⌃. » apparaît sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/refuser.rs

##### raccourci.refuser-une-touche-speciale-seule.espace-avec-maj
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Maj+Espace
- Alors le raccourci de dictée reste « ⌘ droite »
- Et le message « Cette touche ne peut pas servir seule : ajoutez ⌘ ou ⌃. » apparaît sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/refuser.rs

##### raccourci.refuser-une-touche-speciale-seule.retour-seul
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Retour seul
- Alors le raccourci de dictée reste « ⌘ droite »
- Et le message « Cette touche ne peut pas servir seule : ajoutez ⌘ ou ⌃. » apparaît sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/refuser.rs

##### raccourci.refuser-une-touche-speciale-seule.tab-avec-option
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Option+Tab
- Alors le raccourci de dictée reste « ⌘ droite »
- Et le message « Cette touche ne peut pas servir seule : ajoutez ⌘ ou ⌃. » apparaît sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/refuser.rs

##### raccourci.refuser-une-touche-speciale-seule.fleche-avec-option
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Option+flèche gauche
- Alors le raccourci de dictée reste « ⌘ droite »
- Et le message « Cette touche ne peut pas servir seule : ajoutez ⌘ ou ⌃. » apparaît sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/refuser.rs

##### raccourci.refuser-une-touche-speciale-seule.espace-avec-maj-et-option
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Maj+Option+Espace
- Alors le raccourci de dictée reste « ⌘ droite »
- Et le message « Cette touche ne peut pas servir seule : ajoutez ⌘ ou ⌃. » apparaît sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/refuser.rs

##### raccourci.refuser-une-touche-speciale-seule.fleche-seule
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse flèche haut seule
- Alors le raccourci de dictée reste « ⌘ droite »
- Et le message « Cette touche ne peut pas servir seule : ajoutez ⌘ ou ⌃. » apparaît sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/refuser.rs

### raccourci.refuser-un-geste-hors-des-formes
Si l'utilisateur fait dans le contrôle « Raccourci » un geste qui n'est ni une touche seule, ni une touche de fonction (F1 à F12), ni une combinaison, ni un des refus ci-dessus, alors le système doit refuser ce geste (F13 à F19 comprises, seules ou avec des modificateurs), montrer « Ce geste ne peut pas servir de raccourci. » et laisser le contrôle « Raccourci » en attente d'un geste.

#### Critères d'acceptation

##### raccourci.refuser-un-geste-hors-des-formes.deux-modificateurs-tapotes
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur tapote ⌘ gauche et ⇧ gauche ensemble : il les presse puis les relâche en 200 ms, sans autre touche
- Alors le raccourci de dictée reste « ⌘ droite »
- Et le message « Ce geste ne peut pas servir de raccourci. » apparaît sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/refuser.rs

##### raccourci.refuser-un-geste-hors-des-formes.suppr-seule
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Suppr seule (la touche d'effacement arrière, ⌫)
- Alors le raccourci de dictée reste « ⌘ droite »
- Et le message « Ce geste ne peut pas servir de raccourci. » apparaît sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/refuser.rs

##### raccourci.refuser-un-geste-hors-des-formes.f13
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse F13
- Alors le raccourci de dictée reste « ⌘ droite »
- Et le message « Ce geste ne peut pas servir de raccourci. » apparaît sous le contrôle « Raccourci »
- Et le contrôle « Raccourci » reste en attente d'un geste : une pression de F5 qui suit, sans cliquer de nouveau sur le contrôle, fait du raccourci de dictée « F5 »
- Niveau : 1 (domaine) et 2 (cas d'usage, pour l'attente)
- Test : ✅ crates/application/tests/surveiller/choisir.rs, crates/domain/tests/raccourci/refuser.rs

##### raccourci.refuser-un-geste-hors-des-formes.reste-en-attente
- Étant donné le raccourci de dictée « ⌘ droite » et ⌘ gauche et ⇧ gauche tapotés ensemble, refusés dans le contrôle « Raccourci »
- Quand l'utilisateur presse ensuite F5, sans cliquer de nouveau sur le contrôle
- Alors le raccourci de dictée devient « F5 »
- Et le message sous le contrôle « Raccourci » disparaît
- Niveau : 2 (cas d'usage)
- Test : ✅ crates/application/tests/surveiller/choisir.rs

##### raccourci.refuser-un-geste-hors-des-formes.ponctuation-seule
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse la virgule seule
- Alors le raccourci de dictée reste « ⌘ droite »
- Et le message « Ce geste ne peut pas servir de raccourci. » apparaît sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/refuser.rs

##### raccourci.refuser-un-geste-hors-des-formes.f19-avec-cmd
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Cmd+F19
- Alors le raccourci de dictée reste « ⌘ droite »
- Et le message « Ce geste ne peut pas servir de raccourci. » apparaît sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/refuser.rs

##### raccourci.refuser-un-geste-hors-des-formes.message-remplace
- Étant donné le raccourci de dictée « ⌘ droite » et Maj+A refusé dans le contrôle « Raccourci », avec le message « Ce raccourci taperait du texte : ajoutez ⌘ ou ⌃. »
- Quand l'utilisateur presse ensuite F13
- Alors un seul message est affiché sous le contrôle « Raccourci » : « Ce geste ne peut pas servir de raccourci. »
- Niveau : 2 (cas d'usage, faux d'interface)
- Test : ✅ crates/application/tests/surveiller/choisir.rs

### raccourci.refuser-un-raccourci-de-macos
Règle appliquée : ontologie › raccourci.pas-celui-de-macos

Si l'utilisateur choisit un raccourci déjà pris par macOS, alors le système doit refuser ce raccourci et montrer « Ce raccourci est déjà pris par macOS. ».

#### Critères d'acceptation

##### raccourci.refuser-un-raccourci-de-macos.spotlight
- Étant donné le raccourci de Spotlight « ⌘Espace » actif dans macOS
- Quand l'utilisateur presse ⌘Espace dans le contrôle « Raccourci »
- Alors le raccourci de dictée ne change pas
- Et le message « Ce raccourci est déjà pris par macOS. » apparaît sous le contrôle « Raccourci »
- Niveau : 2 (cas d'usage, faux catalogue des raccourcis de macOS) et 3 (adaptateur : le test lit d'abord le vrai catalogue des raccourcis de macOS du Mac de test et presse un raccourci qui y figure, ⌘Espace s'il y est actif)
- Test : ✅ crates/application/tests/surveiller/choisir.rs, crates/infrastructure/tests/mac/raccourci_choisi.rs

##### raccourci.refuser-un-raccourci-de-macos.autre-application
- Étant donné « ⌃⇧D » pris par une autre application, et absent du faux catalogue des raccourcis de macOS
- Quand l'utilisateur presse Ctrl+Maj+D dans le contrôle « Raccourci »
- Alors le raccourci de dictée devient « ⌃⇧D », sans message sous le contrôle « Raccourci »
- Niveau : 2 (cas d'usage, faux catalogue des raccourcis de macOS)
- Test : ✅ crates/application/tests/surveiller/choisir.rs

##### raccourci.refuser-un-raccourci-de-macos.reste-en-attente
- Étant donné le raccourci de dictée « ⌘ droite » et ⌘Espace refusé dans le contrôle « Raccourci » car pris par macOS
- Quand l'utilisateur presse ensuite F5, sans cliquer de nouveau sur le contrôle
- Alors le raccourci de dictée devient « F5 »
- Et le message sous le contrôle « Raccourci » disparaît
- Niveau : 2 (cas d'usage, faux catalogue des raccourcis de macOS)
- Test : ✅ crates/application/tests/surveiller/choisir.rs

##### raccourci.refuser-un-raccourci-de-macos.desactive-dans-macos
- Étant donné le raccourci de Spotlight « ⌘Espace » désactivé dans macOS (inactif dans le faux catalogue des raccourcis de macOS)
- Quand l'utilisateur presse ⌘Espace dans le contrôle « Raccourci »
- Alors le raccourci de dictée devient « ⌘Espace », sans message sous le contrôle « Raccourci »
- Niveau : 2 (cas d'usage, faux catalogue des raccourcis de macOS)
- Test : ✅ crates/application/tests/surveiller/choisir.rs

##### raccourci.refuser-un-raccourci-de-macos.modificateurs-differents
- Étant donné « ⌘Espace » actif dans le faux catalogue des raccourcis de macOS, et « ⇧⌘Espace » absent
- Quand l'utilisateur presse Maj+Cmd+Espace dans le contrôle « Raccourci »
- Alors le raccourci de dictée devient « ⇧⌘Espace », sans message sous le contrôle « Raccourci »
- Niveau : 2 (cas d'usage, faux catalogue des raccourcis de macOS)
- Test : ✅ crates/application/tests/surveiller/choisir.rs

##### raccourci.refuser-un-raccourci-de-macos.dans-le-fichier
- Étant donné un fichier des réglages lisible qui contient les bips activés et le raccourci de dictée « ⌘Espace », actif dans le faux catalogue des raccourcis de macOS
- Quand l'application se lance
- Alors le raccourci de dictée en vigueur est « ⌘ droite » (valeur par défaut), les bips sont activés, et le fichier n'est pas mis de côté
- Et « ⌘Espace » reste dans le fichier des réglages, inchangé, tant que l'utilisateur ne choisit pas un autre raccourci
- Niveau : 2 (cas d'usage, faux catalogue des raccourcis de macOS)
- Test : ✅ crates/application/tests/regler/raccourci.rs

##### raccourci.refuser-un-raccourci-de-macos.catalogue-illisible
- Étant donné un faux catalogue des raccourcis de macOS qui ne peut pas être lu
- Quand l'utilisateur presse Ctrl+Maj+D dans le contrôle « Raccourci »
- Alors le raccourci de dictée devient « ⌃⇧D », sans message sous le contrôle « Raccourci »
- Niveau : 2 (cas d'usage, faux catalogue des raccourcis de macOS en échec)
- Test : ✅ crates/application/tests/surveiller/choisir.rs

### raccourci.annuler-l-attente
Quand l'utilisateur clique ailleurs dans les Réglages, ou clique une seconde fois sur le contrôle « Raccourci », pendant que ce contrôle attend un geste, le système doit mettre fin à l'attente sans changer le raccourci de dictée.

#### Critères d'acceptation

##### raccourci.annuler-l-attente.clic-ailleurs
- Étant donné le raccourci de dictée « ⌘ droite », aucune dictée en cours et le contrôle « Raccourci » en attente d'un geste, qui montre « Pressez un raccourci… »
- Quand l'utilisateur clique ailleurs dans les Réglages, puis tapote ⌘ droite
- Alors le contrôle « Raccourci » n'est plus en attente d'un geste et montre « ⌘ droite »
- Et le raccourci de dictée reste « ⌘ droite » : le tapotement de ⌘ droite démarre une dictée
- Niveau : 2 (cas d'usage, faux d'interface)
- Test : ✅ crates/application/tests/surveiller/choisir.rs

##### raccourci.annuler-l-attente.second-clic
- Étant donné le raccourci de dictée « ⌘ droite », aucune dictée en cours et le contrôle « Raccourci » en attente d'un geste, qui montre « Pressez un raccourci… »
- Quand l'utilisateur clique de nouveau sur le contrôle « Raccourci », puis tapote ⌘ droite
- Alors le contrôle « Raccourci » n'est plus en attente d'un geste et montre « ⌘ droite »
- Et le raccourci de dictée reste « ⌘ droite » : le tapotement de ⌘ droite démarre une dictée
- Niveau : 2 (cas d'usage, faux d'interface) et 4 (bout en bout, Réglages pilotés par l'accessibilité, événements simulés)
- Test : ✅ crates/application/tests/surveiller/choisir.rs, crates/infrastructure/tests/mac/reglages.rs

##### raccourci.annuler-l-attente.fermeture
- Étant donné le raccourci de dictée « ⌘ droite », aucune dictée en cours et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur ferme les Réglages, puis tapote ⌘ droite
- Alors le tapotement de ⌘ droite démarre une dictée
- Et, aux Réglages rouverts, le contrôle « Raccourci » montre « ⌘ droite » et n'est pas en attente d'un geste
- Niveau : 2 (cas d'usage, faux d'interface) et 4 (bout en bout, Réglages pilotés par l'accessibilité, événements simulés)
- Test : ✅ crates/application/tests/surveiller/choisir.rs, crates/infrastructure/tests/mac/reglages.rs

##### raccourci.annuler-l-attente.perte-du-premier-plan
- Étant donné le raccourci de dictée « ⌘ droite », aucune dictée en cours et le contrôle « Raccourci » en attente d'un geste
- Quand une autre application passe au premier plan, puis l'utilisateur y tapote ⌘ droite
- Alors le contrôle « Raccourci » n'est plus en attente d'un geste, le raccourci de dictée reste « ⌘ droite », et le tapotement démarre une dictée
- Niveau : 2 (cas d'usage, faux d'interface) et 4 (bout en bout, événements simulés)
- Test : ✅ crates/application/tests/surveiller/choisir.rs, crates/infrastructure/tests/mac/reglages.rs

### raccourci.retablir
Quand l'utilisateur choisit « Rétablir le raccourci par défaut », le système doit remettre le raccourci de dictée à « ⌘ droite ».

#### Critères d'acceptation

##### raccourci.retablir.defaut
- Étant donné le raccourci de dictée « F5 »
- Quand l'utilisateur choisit « Rétablir le raccourci par défaut »
- Alors le raccourci de dictée redevient « ⌘ droite »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/retablir.rs

##### raccourci.retablir.deja-par-defaut
- Étant donné le raccourci de dictée « ⌘ droite »
- Quand l'utilisateur choisit « Rétablir le raccourci par défaut »
- Alors le raccourci de dictée reste « ⌘ droite », sans message, et une dictée démarre toujours au tapotement de ⌘ droite
- Niveau : 1 (domaine) et 2 (cas d'usage)
- Test : ✅ crates/application/tests/surveiller/choisir.rs, crates/domain/tests/raccourci/retablir.rs

##### raccourci.retablir.pendant-l-attente
- Étant donné le raccourci de dictée « F5 » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur choisit « Rétablir le raccourci par défaut »
- Alors le contrôle « Raccourci » n'est plus en attente d'un geste et montre « ⌘ droite », et le raccourci de dictée est « ⌘ droite »
- Niveau : 2 (cas d'usage, faux d'interface)
- Test : ✅ crates/application/tests/surveiller/choisir.rs

##### raccourci.retablir.efface-le-message
- Étant donné le raccourci de dictée « F5 » et Maj+A refusé dans le contrôle « Raccourci », avec son message
- Quand l'utilisateur choisit « Rétablir le raccourci par défaut »
- Alors le raccourci de dictée est « ⌘ droite » et le message sous le contrôle « Raccourci » disparaît
- Niveau : 2 (cas d'usage, faux d'interface)
- Test : ✅ crates/application/tests/surveiller/choisir.rs

##### raccourci.retablir.s-applique-et-se-garde
- Étant donné le raccourci de dictée « F5 »
- Quand l'utilisateur choisit « Rétablir le raccourci par défaut », presse F5, tapote ⌘ droite, puis relance l'application
- Alors F5 ne déclenche rien, le tapotement de ⌘ droite démarre une dictée, et après la relance le raccourci de dictée est toujours « ⌘ droite »
- Niveau : 2 (cas d'usage) et 3 (adaptateur : fichier des réglages)
- Test : ✅ crates/application/tests/surveiller/choisir.rs, crates/infrastructure/tests/reglages/enregistrer.rs

## Critères de succès
- Le tapotement est reconnu dans toutes les applications de l'essai du 07/12/2026 (VS Code, Slack, Notes, Firefox).

## Choix validés
Validés le 07/12/2026 par l'agent, droit donné par l'utilisateur ; chacun est prouvé par son critère.

Choix par défaut retenus le 07/12/2026 (détails délégués par l'utilisateur) :
- Un geste pressé pendant que le contrôle « Raccourci » attend un geste ne bascule pas la dictée.
- Une combinaison ne déclenche que sur ses modificateurs exacts : ⌃⇧⌘D ne déclenche pas « ⌃⇧D ».
- Trois formes (ontologie, « Raccourci de dictée ») : une touche seule (un modificateur gauche ou droit tapoté seul) ; une touche de fonction (F1 à F12, décision « Cadrage de la V1 »), seule ou avec des modificateurs, quels qu'ils soient ; une combinaison (toute autre touche, hors F13 à F19, ponctuation comprise, avec ⌘ ou ⌃).
- Espace, Échap, Retour, Tab et les flèches sont acceptés dans une combinaison avec ⌘ ou ⌃ ; sans ⌘ ni ⌃ (seuls, ou avec Maj, Option ou les deux), ils sont refusés avec le message « Cette touche ne peut pas servir seule : ajoutez ⌘ ou ⌃. ».
- Une lettre ou un chiffre sans ⌘ ni ⌃ (seul, ou avec Maj, Option ou les deux) est refusé avec le message « Ce raccourci taperait du texte : ajoutez ⌘ ou ⌃. ».
- Une touche de fonction est acceptée seule ou avec n'importe quels modificateurs, Maj et Option ensemble compris : elle ne tape pas de texte.
- F13 à F19, seules ou avec des modificateurs, sont refusées avec le message « Ce geste ne peut pas servir de raccourci. », et le contrôle « Raccourci » reste en attente d'un geste.
- « Suppr » désigne la touche d'effacement arrière (⌫) ; l'effacement avant (⌦) donne le même résultat.
- Tout autre geste (deux modificateurs tapotés ensemble, Suppr seule…) est refusé avec le message « Ce geste ne peut pas servir de raccourci. ».
- Après un refus, le contrôle « Raccourci » reste en attente d'un geste. Échap seule étant refusée, on sort de cette attente sans choisir de raccourci par un clic ailleurs dans les Réglages, un second clic sur le contrôle « Raccourci » (décidé le 07/12/2026, `doc/design/ecrans.md`) ou la fermeture des Réglages ; le raccourci de dictée ne change pas.
- L'écoute du clavier est en écoute seule (décision « Choix techniques de la V1 ») : le raccourci de dictée n'est pas retiré à l'application au premier plan, qui reçoit aussi une combinaison comme ⌃Retour ou une touche de fonction comme F5.

Choix du QA retenus le 07/12/2026 (changement `raccourci-de-dictee`, détails mineurs, chacun prouvé par son critère) :
- Une touche seule n'est pas tapotée seule si un autre modificateur est déjà enfoncé à sa pression. Entre sa pression et son relâchement, la pression ou la répétition d'une autre touche annule le tapotement ; le relâchement d'une touche pressée avant ne l'annule pas (fin d'une frappe rapide).
- Une touche de fonction ou une combinaison bascule à la pression de sa touche, sans attendre le relâchement.
- Les modificateurs exacts valent aussi pour une touche de fonction : « F5 » ne bascule pas sur ⇧F5, « ⇧F5 » ne bascule pas sur F5.
- Dans une combinaison ou avec une touche de fonction, le côté d'un modificateur ne compte pas ; seule la touche seule a un côté.
- Le verrouillage des majuscules et la touche Fn ne sont pas des modificateurs du raccourci de dictée : ils sont ignorés.
- La durée d'un tapotement se mesure sur l'heure des événements du clavier, pas sur l'heure à laquelle l'application les reçoit.
- Un relâchement ou une répétition dont la pression n'a pas été vue (touche enfoncée avant le début de l'écoute du clavier, ou avant sa relance) ne déclenche rien.
- Un message illisible de l'écoute du clavier est ignoré, sans arrêter l'écoute.
- Si le programme d'écoute du clavier s'arrête, l'application le relance.
- Si l'écoute du clavier s'arrête, elle est relancée après 1 s, trois fois au plus en 60 s ; au-delà, elle n'est plus relancée jusqu'au prochain lancement de l'application. Ce que voit alors l'utilisateur vient avec la fonction « Icône et menu » (décidé par l'agent le 07/12/2026, détail délégué).
- Une touche de combinaison est reconnue par le caractère qu'elle donne dans la disposition du clavier en cours, comme les menus de macOS : « ⌃⇧D » reste sur la touche qui tape « D » après un passage d'AZERTY à QWERTY. Le fichier des réglages garde ce caractère. Choisi par l'agent le 07/12/2026, l'utilisateur lui ayant laissé ce choix.
- Un clic de souris n'est pas une touche : ⌘ droite + clic en moins de 500 ms bascule la dictée, comme le dit la règle `tapotement.limite`, inchangée (décidé par l'agent le 07/12/2026 ; changer la règle reviendrait à l'humain).

Choix du QA du changement `reglages`, retenus le 07/12/2026 (détails mineurs délégués par l'utilisateur), chacun prouvé par son critère :
- Un geste accepté met fin à l'attente ; le contrôle « Raccourci » garde le focus et montre le nouveau raccourci de dictée. Espace sur le contrôle qui a le focus le met en attente (`raccourci.choisir.fin-de-l-attente`, `.au-clavier`).
- Des modificateurs pressés avant la touche d'une combinaison ne sont pas un geste ; un modificateur maintenu plus de 500 ms puis relâché seul n'est pas un tapotement : rien ne change, sans message, l'attente continue (`raccourci.choisir.modificateurs-puis-touche`, `.modificateur-maintenu`).
- Deux modificateurs (ou plus) maintenus plus de 500 ms puis relâchés sans autre touche ne sont pas un geste : rien ne change, sans message, l'attente continue ; seuls deux modificateurs tapotés ensemble (relâchés en 500 ms au plus) sont refusés (décision de l'architecte du changement `reglages`, `raccourci.choisir.deux-modificateurs-maintenus`).
- Les modificateurs s'affichent dans l'ordre ⌃⌥⇧⌘, celui d'Apple (menus, Clavier › Raccourcis) : « ⌃⇧D », « ⌥⇧F5 », « ⇧⌘Espace » (décision du designer du changement `reglages`, `raccourci.choisir.ordre-des-modificateurs`, `.touche-de-fonction-avec-maj-et-option`).
- Pendant l'attente d'un geste, toute touche est un geste, ⌘W compris : il devient le raccourci de dictée et ne ferme pas les Réglages (`raccourci.choisir.cmd-w-pendant-l-attente`).
- Choisir le raccourci de dictée en cours n'est pas un refus : rien ne change, l'attente prend fin (`raccourci.choisir.meme-raccourci`).
- Un nouveau raccourci de dictée choisi pendant une dictée s'applique tout de suite : c'est lui qui l'arrête (`raccourci.choisir.pendant-la-dictee`).
- Une touche de chiffre du pavé numérique et une lettre accentuée sont des touches de texte. Une ponctuation sans ⌘ ni ⌃ n'est ni une lettre ni un chiffre : elle est refusée avec « Ce geste ne peut pas servir de raccourci. » (`raccourci.refuser-une-touche-de-texte.chiffre`, `.lettre-accentuee`, `raccourci.refuser-un-geste-hors-des-formes.ponctuation-seule`).
- Un seul message à la fois sous le contrôle « Raccourci » : un nouveau refus remplace le précédent (`raccourci.refuser-un-geste-hors-des-formes.message-remplace`).
- Seuls les raccourcis actifs de macOS, avec leurs modificateurs exacts, sont refusés. Un raccourci de dictée du fichier des réglages déjà pris par macOS est une valeur invalide : le raccourci par défaut s'applique, le fichier n'est pas mis de côté. Si le catalogue des raccourcis de macOS ne peut pas être lu, le raccourci est accepté (`raccourci.refuser-un-raccourci-de-macos.*`).
- L'attente prend fin aussi quand les Réglages perdent le premier plan, pour que le raccourci de dictée ne reste jamais sans effet hors des Réglages (`raccourci.annuler-l-attente.perte-du-premier-plan`, `.fermeture`).
- « Rétablir le raccourci par défaut » compte comme un geste du contrôle « Raccourci » : il met fin à l'attente et efface le message (`raccourci.retablir.*`).

## Hors périmètre
- Mode « maintenir pour parler ».
- Touche Fn / Globe.
- Nommer l'application qui a déjà le raccourci : macOS ne donne aucun moyen de le savoir.
