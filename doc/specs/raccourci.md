# Spécification — Raccourci de dictée

État : **validé par l'utilisateur** (07/12/2026).

## Objet
Le raccourci de dictée démarre et arrête la dictée depuis n'importe quelle application ; l'utilisateur le choisit dans les Réglages.

## Concepts utilisés
Raccourci de dictée, Touche seule, Tapotement, Application au premier plan, Réglages, Message, Dictée, Panneau d'écoute.

## Couverture
47 critères, 0 testés, 47 sans test.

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

### raccourci.reconnaitre-exactement
Le système doit basculer la dictée sur une combinaison seulement quand les modificateurs pressés sont exactement ceux du raccourci de dictée.

#### Critères d'acceptation

##### raccourci.reconnaitre-exactement.modificateur-en-trop
- Étant donné le raccourci de dictée « ⌃⇧D »
- Quand l'utilisateur presse Ctrl+Maj+Cmd+D
- Alors rien ne se déclenche
- Niveau : 1 (domaine)
- Test : ❌ aucun

##### raccourci.reconnaitre-exactement.modificateur-en-moins
- Étant donné le raccourci de dictée « ⌃⇧D »
- Quand l'utilisateur presse Ctrl+D
- Alors rien ne se déclenche
- Niveau : 1 (domaine)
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

##### raccourci.choisir.touche-de-fonction-avec-maj
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Maj+F5
- Alors le raccourci de dictée devient « ⇧F5 », sans message sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ❌ aucun

##### raccourci.choisir.touche-de-fonction-avec-option
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Option+F5
- Alors le raccourci de dictée devient « ⌥F5 », sans message sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ❌ aucun

##### raccourci.choisir.touche-seule
- Étant donné le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur tapote ⌥ gauche
- Alors le raccourci de dictée devient « ⌥ gauche »
- Niveau : 1 (domaine)
- Test : ❌ aucun

##### raccourci.choisir.touche-speciale-avec-ctrl
- Étant donné le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Ctrl+Retour
- Alors le raccourci de dictée devient « ⌃Retour », sans message sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ❌ aucun

##### raccourci.choisir.pas-de-bascule-pendant-l-attente
- Étant donné le raccourci de dictée « ⌘ droite », aucune dictée en cours et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur tapote ⌘ droite
- Alors aucune dictée ne démarre et le panneau d'écoute n'apparaît pas
- Niveau : 2 (cas d'usage) et 4 (bout en bout, Réglages pilotés par l'accessibilité, événements simulés)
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

##### raccourci.choisir.touche-de-fonction-avec-maj-et-option
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Maj+Option+F5
- Alors le raccourci de dictée devient « ⇧⌥F5 », sans message sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ❌ aucun

##### raccourci.choisir.touche-de-fonction-avec-cmd
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Cmd+F5
- Alors le raccourci de dictée devient « ⌘F5 », sans message sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ❌ aucun

##### raccourci.choisir.ponctuation-avec-cmd
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Cmd+virgule
- Alors le raccourci de dictée devient « ⌘, », sans message sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ❌ aucun

##### raccourci.choisir.autre-touche-avec-ctrl
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Ctrl+Suppr (la touche d'effacement arrière, ⌫)
- Alors le raccourci de dictée devient « ⌃Suppr », sans message sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ❌ aucun

### raccourci.refuser-une-touche-de-texte
Si l'utilisateur choisit une lettre ou un chiffre sans ⌘ ni ⌃ (seul, ou avec Maj, Option ou les deux), alors le système doit refuser ce raccourci et montrer « Ce raccourci taperait du texte : ajoutez ⌘ ou ⌃. ».

#### Critères d'acceptation

##### raccourci.refuser-une-touche-de-texte.lettre
- Étant donné le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Maj+A
- Alors le raccourci de dictée ne change pas
- Et le message « Ce raccourci taperait du texte : ajoutez ⌘ ou ⌃. » apparaît sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ❌ aucun

##### raccourci.refuser-une-touche-de-texte.seule
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse A seule
- Alors le raccourci de dictée reste « ⌘ droite »
- Et le message « Ce raccourci taperait du texte : ajoutez ⌘ ou ⌃. » apparaît sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ❌ aucun

##### raccourci.refuser-une-touche-de-texte.option
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Option+E
- Alors le raccourci de dictée reste « ⌘ droite »
- Et le message « Ce raccourci taperait du texte : ajoutez ⌘ ou ⌃. » apparaît sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ❌ aucun

##### raccourci.refuser-une-touche-de-texte.maj-et-option
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Maj+Option+A
- Alors le raccourci de dictée reste « ⌘ droite »
- Et le message « Ce raccourci taperait du texte : ajoutez ⌘ ou ⌃. » apparaît sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ❌ aucun

##### raccourci.refuser-une-touche-de-texte.reste-en-attente
- Étant donné le raccourci de dictée « ⌘ droite » et Maj+A refusé dans le contrôle « Raccourci »
- Quand l'utilisateur presse ensuite F5, sans cliquer de nouveau sur le contrôle
- Alors le raccourci de dictée devient « F5 »
- Et le message sous le contrôle « Raccourci » disparaît
- Niveau : 2 (cas d'usage)
- Test : ❌ aucun

##### raccourci.refuser-une-touche-de-texte.non-garde
- Étant donné le raccourci de dictée « ⌘ droite » et Maj+A refusé dans le contrôle « Raccourci »
- Quand l'utilisateur relance l'application
- Alors le raccourci de dictée est toujours « ⌘ droite »
- Niveau : 3 (adaptateur : fichier des réglages)
- Test : ❌ aucun

### raccourci.refuser-une-touche-speciale-seule
Si l'utilisateur choisit Échap, Espace, Retour, Tab ou une flèche sans ⌘ ni ⌃ (seul, ou avec Maj, Option ou les deux), alors le système doit refuser ce raccourci et montrer « Cette touche ne peut pas servir seule : ajoutez ⌘ ou ⌃. ».

#### Critères d'acceptation

##### raccourci.refuser-une-touche-speciale-seule.echap-seule
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Échap seule
- Alors le raccourci de dictée reste « ⌘ droite »
- Et le message « Cette touche ne peut pas servir seule : ajoutez ⌘ ou ⌃. » apparaît sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ❌ aucun

##### raccourci.refuser-une-touche-speciale-seule.espace-avec-maj
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Maj+Espace
- Alors le raccourci de dictée reste « ⌘ droite »
- Et le message « Cette touche ne peut pas servir seule : ajoutez ⌘ ou ⌃. » apparaît sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ❌ aucun

##### raccourci.refuser-une-touche-speciale-seule.retour-seul
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Retour seul
- Alors le raccourci de dictée reste « ⌘ droite »
- Et le message « Cette touche ne peut pas servir seule : ajoutez ⌘ ou ⌃. » apparaît sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ❌ aucun

##### raccourci.refuser-une-touche-speciale-seule.tab-avec-option
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Option+Tab
- Alors le raccourci de dictée reste « ⌘ droite »
- Et le message « Cette touche ne peut pas servir seule : ajoutez ⌘ ou ⌃. » apparaît sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ❌ aucun

##### raccourci.refuser-une-touche-speciale-seule.fleche-avec-option
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Option+flèche gauche
- Alors le raccourci de dictée reste « ⌘ droite »
- Et le message « Cette touche ne peut pas servir seule : ajoutez ⌘ ou ⌃. » apparaît sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ❌ aucun

##### raccourci.refuser-une-touche-speciale-seule.espace-avec-maj-et-option
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Maj+Option+Espace
- Alors le raccourci de dictée reste « ⌘ droite »
- Et le message « Cette touche ne peut pas servir seule : ajoutez ⌘ ou ⌃. » apparaît sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ❌ aucun

### raccourci.refuser-un-geste-hors-des-formes
Si l'utilisateur fait dans le contrôle « Raccourci » un geste qui n'est ni une touche seule, ni une touche de fonction (F1 à F12), ni une combinaison, ni un des refus ci-dessus, alors le système doit refuser ce geste (F13 à F19 comprises, seules ou avec des modificateurs), montrer « Ce geste ne peut pas servir de raccourci. » et laisser le contrôle « Raccourci » en attente d'un geste.

#### Critères d'acceptation

##### raccourci.refuser-un-geste-hors-des-formes.deux-modificateurs-tapotes
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur tapote ⌘ gauche et ⇧ gauche ensemble : il les presse puis les relâche en 200 ms, sans autre touche
- Alors le raccourci de dictée reste « ⌘ droite »
- Et le message « Ce geste ne peut pas servir de raccourci. » apparaît sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ❌ aucun

##### raccourci.refuser-un-geste-hors-des-formes.suppr-seule
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Suppr seule (la touche d'effacement arrière, ⌫)
- Alors le raccourci de dictée reste « ⌘ droite »
- Et le message « Ce geste ne peut pas servir de raccourci. » apparaît sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ❌ aucun

##### raccourci.refuser-un-geste-hors-des-formes.f13
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse F13
- Alors le raccourci de dictée reste « ⌘ droite »
- Et le message « Ce geste ne peut pas servir de raccourci. » apparaît sous le contrôle « Raccourci »
- Et le contrôle « Raccourci » reste en attente d'un geste : une pression de F5 qui suit, sans cliquer de nouveau sur le contrôle, fait du raccourci de dictée « F5 »
- Niveau : 1 (domaine) et 2 (cas d'usage, pour l'attente)
- Test : ❌ aucun

##### raccourci.refuser-un-geste-hors-des-formes.reste-en-attente
- Étant donné le raccourci de dictée « ⌘ droite » et ⌘ gauche et ⇧ gauche tapotés ensemble, refusés dans le contrôle « Raccourci »
- Quand l'utilisateur presse ensuite F5, sans cliquer de nouveau sur le contrôle
- Alors le raccourci de dictée devient « F5 »
- Et le message sous le contrôle « Raccourci » disparaît
- Niveau : 2 (cas d'usage)
- Test : ❌ aucun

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
- Test : ❌ aucun

##### raccourci.refuser-un-raccourci-de-macos.autre-application
- Étant donné « ⌃⇧D » pris par une autre application, et absent du faux catalogue des raccourcis de macOS
- Quand l'utilisateur presse Ctrl+Maj+D dans le contrôle « Raccourci »
- Alors le raccourci de dictée devient « ⌃⇧D », sans message sous le contrôle « Raccourci »
- Niveau : 2 (cas d'usage, faux catalogue des raccourcis de macOS)
- Test : ❌ aucun

##### raccourci.refuser-un-raccourci-de-macos.reste-en-attente
- Étant donné le raccourci de dictée « ⌘ droite » et ⌘Espace refusé dans le contrôle « Raccourci » car pris par macOS
- Quand l'utilisateur presse ensuite F5, sans cliquer de nouveau sur le contrôle
- Alors le raccourci de dictée devient « F5 »
- Et le message sous le contrôle « Raccourci » disparaît
- Niveau : 2 (cas d'usage, faux catalogue des raccourcis de macOS)
- Test : ❌ aucun

### raccourci.annuler-l-attente
Quand l'utilisateur clique ailleurs dans les Réglages, ou clique une seconde fois sur le contrôle « Raccourci », pendant que ce contrôle attend un geste, le système doit mettre fin à l'attente sans changer le raccourci de dictée.

#### Critères d'acceptation

##### raccourci.annuler-l-attente.clic-ailleurs
- Étant donné le raccourci de dictée « ⌘ droite », aucune dictée en cours et le contrôle « Raccourci » en attente d'un geste, qui montre « Pressez un raccourci… »
- Quand l'utilisateur clique ailleurs dans les Réglages, puis tapote ⌘ droite
- Alors le contrôle « Raccourci » n'est plus en attente d'un geste et montre « ⌘ droite »
- Et le raccourci de dictée reste « ⌘ droite » : le tapotement de ⌘ droite démarre une dictée
- Niveau : 2 (cas d'usage, faux d'interface)
- Test : ❌ aucun

##### raccourci.annuler-l-attente.second-clic
- Étant donné le raccourci de dictée « ⌘ droite », aucune dictée en cours et le contrôle « Raccourci » en attente d'un geste, qui montre « Pressez un raccourci… »
- Quand l'utilisateur clique de nouveau sur le contrôle « Raccourci », puis tapote ⌘ droite
- Alors le contrôle « Raccourci » n'est plus en attente d'un geste et montre « ⌘ droite »
- Et le raccourci de dictée reste « ⌘ droite » : le tapotement de ⌘ droite démarre une dictée
- Niveau : 2 (cas d'usage, faux d'interface) et 4 (bout en bout, Réglages pilotés par l'accessibilité, événements simulés)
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

## Hors périmètre
- Mode « maintenir pour parler ».
- Touche Fn / Globe.
- Nommer l'application qui a déjà le raccourci : macOS ne donne aucun moyen de le savoir.
