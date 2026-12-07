# Spécification — Raccourci de dictée

État : **brouillon, à valider par l'utilisateur** (07/12/2026).

## Objet
Le raccourci de dictée démarre et arrête la dictée depuis n'importe quelle application ; l'utilisateur le choisit dans les Réglages.

## Concepts utilisés
Raccourci de dictée, Touche seule, Tapotement, Application au premier plan, Réglages, Dictée.

## Couverture
Stratégie : `doc/tests/strategie.md`. 0 critère testé sur 22 (aucun code).

## Exigences

### raccourci.partout
Le système doit reconnaître le raccourci de dictée quelle que soit l'application au premier plan.

#### Critères d'acceptation

##### raccourci.partout.autre-application
- Étant donné Firefox au premier plan
- Quand l'utilisateur tapote le raccourci de dictée
- Alors la dictée bascule
- Niveau : 4 (bout en bout : application cible au premier plan, événements simulés)
- Test : ❌ aucun

### raccourci.tapoter
Règle appliquée : ontologie › tapotement.limite

Quand l'utilisateur tapote la touche seule du raccourci de dictée, le système doit basculer la dictée.

#### Critères d'acceptation

##### raccourci.tapoter.rapide
- Étant donné le raccourci de dictée « ⌘ droite »
- Quand l'utilisateur presse et relâche ⌘ droite en 100 ms, sans autre touche
- Alors la dictée bascule
- Niveau : 1 (domaine, horloge de test) et 3 (adaptateur : événements simulés)
- Test : ❌ aucun

##### raccourci.tapoter.trop-long
- Étant donné le raccourci de dictée « ⌘ droite »
- Quand l'utilisateur maintient ⌘ droite 600 ms puis relâche
- Alors rien ne se déclenche
- Niveau : 1 (domaine, horloge de test)
- Test : ❌ aucun

##### raccourci.tapoter.combinaison
- Étant donné le raccourci de dictée « ⌘ droite »
- Quand l'utilisateur fait ⌘ droite + C
- Alors rien ne se déclenche
- Niveau : 1 (domaine)
- Test : ❌ aucun

##### raccourci.tapoter.autre-cote
- Étant donné le raccourci de dictée « ⌘ droite »
- Quand l'utilisateur tapote ⌘ gauche
- Alors rien ne se déclenche
- Niveau : 1 (domaine)
- Test : ❌ aucun

##### raccourci.tapoter.limite-500
- Étant donné le raccourci de dictée « ⌘ droite »
- Quand l'utilisateur presse et relâche ⌘ droite en 500 ms exactement, sans autre touche
- Alors la dictée bascule
- Niveau : 1 (domaine, horloge de test)
- Test : ❌ aucun

##### raccourci.tapoter.limite-501
- Étant donné le raccourci de dictée « ⌘ droite »
- Quand l'utilisateur presse et relâche ⌘ droite en 501 ms, sans autre touche
- Alors rien ne se déclenche
- Niveau : 1 (domaine, horloge de test)
- Test : ❌ aucun

##### raccourci.tapoter.autre-modificateur
- Étant donné le raccourci de dictée « ⌘ droite »
- Quand l'utilisateur presse ⌘ droite, tapote ⌥ gauche, puis relâche ⌘ droite, le tout en 200 ms
- Alors rien ne se déclenche
- Niveau : 1 (domaine)
- Test : ❌ aucun

### raccourci.ignorer-la-repetition
Règle appliquée : ontologie › raccourci.une-pression-une-bascule

Si une touche du raccourci de dictée reste enfoncée et se répète, alors le système doit ne basculer qu'une fois.

#### Critères d'acceptation

##### raccourci.ignorer-la-repetition.maintien
- Étant donné le raccourci de dictée « F5 »
- Quand l'utilisateur maintient F5 deux secondes
- Alors la dictée bascule une seule fois
- Niveau : 1 (domaine)
- Test : ❌ aucun

##### raccourci.ignorer-la-repetition.combinaison
- Étant donné le raccourci de dictée « ⌃⇧D »
- Quand l'utilisateur maintient Ctrl+Maj+D deux secondes
- Alors la dictée bascule une seule fois
- Niveau : 1 (domaine) et 3 (adaptateur : répétition simulée)
- Test : ❌ aucun

### raccourci.choisir
Quand l'utilisateur presse un geste dans le contrôle « Raccourci » des Réglages, le système doit en faire le raccourci de dictée.

#### Critères d'acceptation

##### raccourci.choisir.combinaison
- Étant donné le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Ctrl+Maj+D
- Alors le raccourci de dictée devient « ⌃⇧D » et s'applique tout de suite
- Niveau : 1 (domaine) et 4 (bout en bout, Réglages pilotés par l'accessibilité)
- Test : ❌ aucun

##### raccourci.choisir.touche-de-fonction
- Étant donné le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse F5
- Alors le raccourci de dictée devient « F5 »
- Niveau : 1 (domaine)
- Test : ❌ aucun

##### raccourci.choisir.touche-seule
- Étant donné le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur tapote ⌥ gauche
- Alors le raccourci de dictée devient « ⌥ gauche »
- Niveau : 1 (domaine)
- Test : ❌ aucun

##### raccourci.choisir.s-applique-tout-de-suite
- Étant donné le raccourci de dictée « ⌘ droite », changé en « F5 » dans les Réglages
- Quand l'utilisateur tapote ⌘ droite, puis presse F5, sans relancer l'application
- Alors ⌘ droite ne déclenche rien et F5 bascule la dictée
- Niveau : 2 (cas d'usage) et 3 (adaptateur : événements simulés)
- Test : ❌ aucun

##### raccourci.choisir.garde-apres-relance
- Étant donné le raccourci de dictée « F5 » choisi dans les Réglages
- Quand l'utilisateur relance l'application
- Alors le raccourci de dictée est toujours « F5 »
- Niveau : 3 (adaptateur : fichier des réglages)
- Test : ❌ aucun

### raccourci.refuser-une-touche-de-texte
Si l'utilisateur choisit une touche qui tape du texte, seule ou avec seulement Maj ou Option, alors le système doit refuser ce raccourci et montrer « Ce raccourci taperait du texte : ajoutez ⌘ ou ⌃. ».

#### Critères d'acceptation

##### raccourci.refuser-une-touche-de-texte.lettre
- Étant donné le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Maj+A
- Alors le raccourci de dictée ne change pas
- Et le message « Ce raccourci taperait du texte : ajoutez ⌘ ou ⌃. » apparaît
- Niveau : 1 (domaine)
- Test : ❌ aucun

##### raccourci.refuser-une-touche-de-texte.seule
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse A seule
- Alors le raccourci de dictée reste « ⌘ droite »
- Et le message « Ce raccourci taperait du texte : ajoutez ⌘ ou ⌃. » apparaît
- Niveau : 1 (domaine)
- Test : ❌ aucun

##### raccourci.refuser-une-touche-de-texte.option
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Option+E
- Alors le raccourci de dictée reste « ⌘ droite »
- Et le message « Ce raccourci taperait du texte : ajoutez ⌘ ou ⌃. » apparaît
- Niveau : 1 (domaine)
- Test : ❌ aucun

##### raccourci.refuser-une-touche-de-texte.non-garde
- Étant donné le raccourci de dictée « ⌘ droite » et Maj+A refusé dans le contrôle « Raccourci »
- Quand l'utilisateur relance l'application
- Alors le raccourci de dictée est toujours « ⌘ droite »
- Niveau : 3 (adaptateur : fichier des réglages)
- Test : ❌ aucun

### raccourci.refuser-un-raccourci-de-macos
Règle appliquée : ontologie › raccourci.pas-celui-de-macos

Si l'utilisateur choisit un raccourci déjà pris par macOS, alors le système doit refuser ce raccourci et montrer « Ce raccourci est déjà pris par macOS. ».

#### Critères d'acceptation

##### raccourci.refuser-un-raccourci-de-macos.spotlight
- Étant donné le raccourci de Spotlight « ⌘Espace » actif dans macOS
- Quand l'utilisateur presse ⌘Espace dans le contrôle « Raccourci »
- Alors le raccourci de dictée ne change pas
- Et le message « Ce raccourci est déjà pris par macOS. » apparaît
- Niveau : 2 (cas d'usage, faux catalogue des raccourcis de macOS) et 3 (adaptateur : lecture du vrai catalogue)
- Test : ❌ aucun

##### raccourci.refuser-un-raccourci-de-macos.autre-application
- Étant donné un raccourci pris par une autre application, mais pas par macOS
- Quand l'utilisateur le choisit dans le contrôle « Raccourci »
- Alors il devient le raccourci de dictée, sans message
- Niveau : 2 (cas d'usage)
- Test : ❌ aucun

### raccourci.retablir
Quand l'utilisateur choisit « Rétablir le raccourci par défaut », le système doit remettre le raccourci de dictée à « ⌘ droite ».

#### Critères d'acceptation

##### raccourci.retablir.defaut
- Étant donné le raccourci de dictée « F5 »
- Quand l'utilisateur choisit « Rétablir le raccourci par défaut »
- Alors le raccourci de dictée redevient « ⌘ droite »
- Niveau : 1 (domaine)
- Test : ❌ aucun

## Critères de succès
- Le tapotement est reconnu dans toutes les applications de l'essai du 07/12/2026 (VS Code, Slack, Notes, Firefox).

## Hypothèses
- Aucune.

## Hors périmètre
- Mode « maintenir pour parler ».
- Touche Fn / Globe.
- Nommer l'application qui a déjà le raccourci : macOS ne donne aucun moyen de le savoir.
