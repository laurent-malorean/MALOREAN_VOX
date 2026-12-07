<!-- Généré par toolbox-checks à partir de doc/specs/ et doc/ontology/ — ne pas modifier.
     Régénérer : python3 tools/toolbox-checks/toolbox_checks.py extract -->

# Extrait de spécification — reglages

## Exigences

### reglages.appliquer
Quand l'utilisateur change un réglage, le système doit l'appliquer et le garder tout de suite, sans bouton « Enregistrer ».

#### Critères d'acceptation

##### reglages.appliquer.relance
- Étant donné les bips activés dans les Réglages
- Quand l'utilisateur relance l'application
- Alors les bips sont toujours activés
- Niveau : 3 (adaptateur : fichier des réglages)
- Test : ❌ aucun

##### reglages.appliquer.tout-de-suite
- Étant donné les bips désactivés
- Quand l'utilisateur active les bips dans les Réglages, puis démarre une dictée sans relancer l'application
- Alors un bip est joué au début de l'écoute
- Niveau : 2 (cas d'usage, faux lecteur de sons)
- Test : ❌ aucun

##### reglages.appliquer.valeurs-par-defaut
- Étant donné aucun fichier des réglages, la langue préférée du Mac `fr-FR` et macOS qui sait transcrire `fr-FR`
- Quand les réglages sont chargés
- Alors le raccourci de dictée est « ⌘ droite » tapoté, la langue de dictée `fr-FR`, le micro celui de macOS (aucun identifiant de micro), les bips désactivés et le lancement à l'ouverture de session désactivé
- Et aucun fichier n'est mis de côté
- Niveau : 1 (domaine) et 3 (adaptateur : fichier des réglages absent)
- Test : ❌ aucun

##### reglages.appliquer.libelles
- Étant donné l'application construite lancée
- Quand l'utilisateur ouvre les Réglages
- Alors la fenêtre « Réglages », lue par l'accessibilité, contient les contrôles nommés « Raccourci », « Rétablir le raccourci par défaut », « Langue de dictée », « Micro », « Bips au début et à la fin de la dictée », « Lancer à l'ouverture de session » et « Ouvrir l'accueil »
- Niveau : 4 (bout en bout, Réglages lus par l'accessibilité)
- Test : ❌ aucun

##### reglages.appliquer.enregistrement-entier
- Étant donné un fichier des réglages avec les bips désactivés
- Quand l'utilisateur active les bips et que l'application est arrêtée brutalement à chaque étape possible de l'enregistrement, puis relancée
- Alors à chaque relance le fichier des réglages est lisible et entier, avec les bips soit désactivés (ancien fichier) soit activés (nouveau fichier)
- Et aucun fichier n'est mis de côté
- Niveau : 3 (adaptateur : fichier des réglages, arrêt brutal simulé)
- Test : ❌ aucun

### reglages.recevoir-la-dictee
Quand une dictée s'arrête alors que les Réglages de MALOREAN_VOX sont au premier plan, le système doit écrire le texte reconnu dans leur champ de texte qui a le curseur, comme dans toute autre application.

Origine : critère `dictee.ecrire.reglages-de-vox`, déplacé de la spécification de la dictée le 07/12/2026 (décision écrite dans la proposition du changement `ecriture`, après son premier passage du juge) : il ne peut être prouvé qu'une fois les Réglages construits.

#### Critères d'acceptation

##### reglages.recevoir-la-dictee.champ-de-texte
- Étant donné les Réglages de MALOREAN_VOX au premier plan, avec le curseur dans un de leurs champs de texte
- Quand une dictée s'arrête avec le texte reconnu « Bonjour. »
- Alors « Bonjour. » est écrit dans ce champ des Réglages
- Niveau : 4 (bout en bout, Réglages lus par l'accessibilité)
- Test : ❌ aucun

### reglages.choisir-la-langue-de-dictee
Règle appliquée : ontologie › langue-de-dictee.fixe-pendant-la-dictee

Le système doit proposer comme langue de dictée les langues que macOS sait transcrire, la langue du Mac par défaut.

#### Critères d'acceptation

##### reglages.choisir-la-langue-de-dictee.defaut
- Étant donné la langue préférée du Mac `fr-FR` et aucun choix de l'utilisateur
- Quand l'utilisateur ouvre les Réglages
- Alors la langue de dictée est « Français (France) »
- Niveau : 2 (cas d'usage)
- Test : ❌ aucun

##### reglages.choisir-la-langue-de-dictee.liste
- Étant donné un faux catalogue des langues de dictée qui sait transcrire exactement `fr-FR`, `de-DE` et `en-US`
- Quand l'utilisateur ouvre la liste des langues de dictée dans les Réglages
- Alors la liste proposée contient exactement `fr-FR`, `de-DE` et `en-US`, ni plus ni moins
- Niveau : 2 (cas d'usage, faux catalogue des langues de dictée, faux d'interface)
- Test : ❌ aucun

##### reglages.choisir-la-langue-de-dictee.ordre-alphabetique
- Étant donné un faux catalogue des langues de dictée qui rend, dans cet ordre, `fr-FR`, `en-US` et `de-DE`
- Quand l'utilisateur ouvre la liste des langues de dictée dans les Réglages
- Alors la liste montre, dans cet ordre, « Deutsch (Deutschland) », « English (United States) » et « Français (France) »
- Niveau : 2 (cas d'usage, faux catalogue des langues de dictée, faux d'interface)
- Test : ❌ aucun

##### reglages.choisir-la-langue-de-dictee.catalogue-de-macos
- Étant donné les langues que macOS sait transcrire sur ce Mac, lues directement auprès de macOS par le test
- Quand le catalogue des langues de dictée de l'application est interrogé
- Alors il rend exactement ces langues, ni plus ni moins
- Niveau : 3 (adaptateur : vrai catalogue des langues de dictée de macOS)
- Test : ❌ aucun

##### reglages.choisir-la-langue-de-dictee.transmise-au-moteur
- Étant donné la langue de dictée `en-US` choisie dans les Réglages
- Quand une dictée démarre
- Alors le faux moteur de dictée reçoit la langue de dictée `en-US`
- Niveau : 2 (cas d'usage, faux moteur)
- Test : ❌ aucun

##### reglages.choisir-la-langue-de-dictee.variante
- Étant donné macOS qui sait transcrire `fr-FR`, `de-DE` et `en-US`, la seule langue préférée du Mac `fr-BE`, et aucun choix de l'utilisateur
- Quand l'utilisateur ouvre les Réglages
- Alors la langue de dictée est `fr-FR`
- Niveau : 2 (cas d'usage, faux catalogue des langues de dictée)
- Test : ❌ aucun

##### reglages.choisir-la-langue-de-dictee.pendant-la-dictee
- Étant donné une dictée en cours avec la langue de dictée `fr-FR`
- Quand l'utilisateur choisit la langue de dictée `en-US`
- Alors la dictée en cours reste en `fr-FR` et la suivante sera en `en-US`
- Niveau : 1 (domaine)
- Test : ❌ aucun

##### reglages.choisir-la-langue-de-dictee.choix-garde
- Étant donné la langue de dictée « English (United States) » choisie par l'utilisateur sur un Mac dont la langue préférée est `fr-FR`
- Quand la langue du Mac passe à l'allemand et que l'application se relance
- Alors la langue de dictée est toujours « English (United States) »
- Niveau : 2 (cas d'usage)
- Test : ❌ aucun

##### reglages.choisir-la-langue-de-dictee.premiere-langue-transcrite
- Étant donné macOS qui sait transcrire `fr-FR`, `de-DE` et `en-US`, les langues préférées du Mac « breton » puis « allemand (Allemagne) », et aucun choix de l'utilisateur
- Quand l'utilisateur ouvre les Réglages
- Alors la langue de dictée est `de-DE`
- Niveau : 2 (cas d'usage, faux catalogue des langues de dictée)
- Test : ❌ aucun

##### reglages.choisir-la-langue-de-dictee.anglais-a-defaut
- Étant donné macOS qui sait transcrire `fr-FR`, `de-DE` et `en-US`, la seule langue préférée du Mac « breton », et aucun choix de l'utilisateur
- Quand l'utilisateur ouvre les Réglages
- Alors la langue de dictée est `en-US`
- Niveau : 2 (cas d'usage, faux catalogue des langues de dictée)
- Test : ❌ aucun

### reglages.choisir-le-micro
Le système doit proposer les micros branchés, celui de macOS par défaut.

#### Critères d'acceptation

##### reglages.choisir-le-micro.liste
- Étant donné un faux catalogue des micros qui contient exactement deux micros branchés : « Micro USB » (identifiant `micro-usb-1`) et « Casque Bluetooth » (identifiant `casque-bt-1`), et aucun choix de l'utilisateur
- Quand l'utilisateur ouvre les Réglages
- Alors la liste propose exactement « Micro de macOS », choisi par défaut, « Micro USB » et « Casque Bluetooth »
- Niveau : 2 (cas d'usage, faux catalogue des micros)
- Test : ❌ aucun

##### reglages.choisir-le-micro.choisi-debranche
- Étant donné le micro « Micro USB » choisi dans les Réglages, puis débranché
- Quand l'utilisateur ouvre les Réglages
- Alors le micro choisi affiché est « Micro USB (débranché) »
- Et une dictée qui démarre ne transmet aucun identifiant de micro au faux moteur de dictée, qui ouvrira le micro par défaut de macOS
- Niveau : 2 (cas d'usage, faux catalogue des micros, faux moteur)
- Test : ❌ aucun

##### reglages.choisir-le-micro.choisi-branche
- Étant donné un faux catalogue des micros qui contient « Micro USB », d'identifiant `micro-usb-1`, branché, et ce micro choisi dans les Réglages
- Quand une dictée démarre
- Alors le faux moteur de dictée reçoit l'identifiant de micro `micro-usb-1`
- Niveau : 2 (cas d'usage, faux catalogue des micros, faux moteur)
- Test : ❌ aucun

##### reglages.choisir-le-micro.micro-ouvert-par-le-moteur
- Étant donné l'identifiant de l'appareil d'entrée par défaut du Mac de test, lu auprès de macOS par le test
- Quand le programme du moteur de dictée démarre avec cet identifiant de micro
- Alors il ouvre ce micro et rapporte, par l'événement « micro ouvert », exactement cet identifiant
- Niveau : 3 (adaptateur : programme Swift, appareil d'entrée par défaut du Mac de test choisi explicitement par son identifiant, aucun second micro requis)
- Test : ❌ aucun

##### reglages.choisir-le-micro.micro-de-macos-ouvert-par-le-moteur
- Étant donné l'identifiant de l'appareil d'entrée par défaut du Mac de test, lu auprès de macOS par le test
- Quand le programme du moteur de dictée démarre sans identifiant de micro
- Alors il ouvre le micro par défaut de macOS et rapporte, par l'événement « micro ouvert », exactement cet identifiant
- Niveau : 3 (adaptateur : programme Swift, aucun second micro requis)
- Test : ❌ aucun

### reglages.lancer-a-l-ouverture-de-session
Là où le lancement à l'ouverture de session est activé, le système doit démarrer l'application à l'ouverture de la session macOS.

#### Critères d'acceptation

##### reglages.lancer-a-l-ouverture-de-session.defaut
- Étant donné aucun fichier des réglages
- Quand les réglages sont chargés
- Alors le lancement à l'ouverture de session est désactivé
- Niveau : 1 (domaine)
- Test : ❌ aucun

##### reglages.lancer-a-l-ouverture-de-session.activer
- Étant donné « Lancer à l'ouverture de session » décoché
- Quand l'utilisateur le coche
- Alors l'application est inscrite auprès de macOS pour démarrer à l'ouverture de session
- Niveau : 2 (cas d'usage, faux service de lancement)
- Test : ❌ aucun

##### reglages.lancer-a-l-ouverture-de-session.desactiver
- Étant donné « Lancer à l'ouverture de session » coché
- Quand l'utilisateur le décoche
- Alors l'application n'est plus inscrite auprès de macOS pour démarrer à l'ouverture de session
- Niveau : 2 (cas d'usage, faux service de lancement)
- Test : ❌ aucun

##### reglages.lancer-a-l-ouverture-de-session.echec
- Étant donné « Lancer à l'ouverture de session » décoché et macOS qui refuse l'inscription
- Quand l'utilisateur le coche
- Alors la case revient décochée
- Et le message « Impossible d'activer le lancement à l'ouverture de session. » s'affiche sous la case « Lancer à l'ouverture de session »
- Niveau : 2 (cas d'usage, faux service de lancement qui refuse)
- Test : ❌ aucun

### reglages.lire-un-fichier-illisible
Règle appliquée : ontologie › reglages.illisibles-mis-de-cote

Si le fichier des réglages est illisible au lancement, alors le système doit le mettre de côté et appliquer les valeurs par défaut.

#### Critères d'acceptation

##### reglages.lire-un-fichier-illisible.abime
- Étant donné un fichier des réglages abîmé dont le contenu est `{pas du json`, et l'horloge de test au 07/12/2026 14:03:05
- Quand l'application se lance
- Alors le fichier est renommé `reglages.illisible-20261207-140305`, dans le même dossier, avec son contenu `{pas du json` inchangé
- Et les valeurs par défaut s'appliquent
- Niveau : 1 (domaine, horloge de test) et 3 (adaptateur : fichier mis de côté)
- Test : ❌ aucun

##### reglages.lire-un-fichier-illisible.vide
- Étant donné un fichier des réglages de 0 octet
- Quand l'application se lance
- Alors le fichier est mis de côté, non réécrit, et les valeurs par défaut s'appliquent
- Niveau : 1 (domaine) et 3 (adaptateur)
- Test : ❌ aucun

##### reglages.lire-un-fichier-illisible.tronque
- Étant donné un fichier des réglages tronqué au milieu : `{"beeps": tru`
- Quand l'application se lance
- Alors le fichier est mis de côté, non réécrit, et les bips sont désactivés (valeur par défaut)
- Niveau : 1 (domaine) et 3 (adaptateur)
- Test : ❌ aucun

##### reglages.lire-un-fichier-illisible.mis-de-cote-intact
- Étant donné un fichier des réglages illisible mis de côté au lancement
- Quand l'utilisateur active les bips dans les Réglages
- Alors le fichier mis de côté garde exactement son contenu d'origine, octet pour octet
- Niveau : 3 (adaptateur)
- Test : ❌ aucun

##### reglages.lire-un-fichier-illisible.deux-fois
- Étant donné un premier fichier des réglages illisible déjà mis de côté sous le nom `reglages.illisible-20261207-140305`
- Quand un second fichier des réglages illisible, de contenu `{pas du json non plus`, est trouvé au lancement suivant, l'horloge de test au 08/12/2026 09:15:00
- Alors les deux fichiers sont gardés côte à côte, `reglages.illisible-20261207-140305` et `reglages.illisible-20261208-091500`, chacun avec son contenu d'origine
- Niveau : 3 (adaptateur)
- Test : ❌ aucun

##### reglages.lire-un-fichier-illisible.valeur-absente
- Étant donné un fichier des réglages lisible qui ne contient que le choix « bips activés »
- Quand l'application se lance
- Alors les bips sont activés, les autres réglages ont leur valeur par défaut, et le fichier n'est pas mis de côté
- Niveau : 1 (domaine)
- Test : ❌ aucun

##### reglages.lire-un-fichier-illisible.valeur-invalide
- Étant donné un fichier des réglages lisible qui contient les bips activés, la langue de dictée `en-US` et le raccourci de dictée « Maj+A », refusé
- Quand l'application se lance
- Alors le raccourci de dictée est « ⌘ droite » (valeur par défaut), les bips sont activés et la langue de dictée est `en-US`
- Et le fichier n'est pas mis de côté
- Niveau : 1 (domaine) et 3 (adaptateur : fichier des réglages)
- Test : ❌ aucun

### reglages.rouvrir-l-accueil
Quand l'utilisateur choisit « Ouvrir l'accueil » dans les Réglages, le système doit ouvrir l'accueil.

#### Critères d'acceptation

##### reglages.rouvrir-l-accueil.bouton
- Étant donné les Réglages ouverts
- Quand l'utilisateur choisit « Ouvrir l'accueil »
- Alors l'accueil s'ouvre
- Niveau : 2 (cas d'usage)
- Test : ❌ aucun

### reglages.ouvrir-une-seule-fenetre
Quand l'utilisateur choisit « Réglages… » dans le menu de l'icône, le système doit montrer la fenêtre des Réglages, une seule à la fois.

Origine : critère `menu.proposer.reglages-une-seule-fenetre`, déplacé de l'exigence `menu.proposer` le 07/12/2026 (décision écrite dans la proposition du changement `icone-et-menu`) : la fenêtre des Réglages n'existe qu'avec la fonction Réglages, qui le prouve. Le changement `icone-et-menu` prouve seulement que « Réglages… » demande l'ouverture des Réglages (`menu.proposer.reglages`).

#### Critères d'acceptation

##### reglages.ouvrir-une-seule-fenetre.depuis-le-menu
- Étant donné les Réglages déjà ouverts
- Quand l'utilisateur choisit de nouveau « Réglages… » dans le menu de l'icône
- Alors une seule fenêtre de Réglages est ouverte
- Niveau : 4 (bout en bout, fenêtres lues par l'accessibilité)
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

## Règles de l'ontologie appliquées

- `langue-de-dictee.fixe-pendant-la-dictee` : La langue de dictée d'une dictée ne change pas pendant celle-ci.
- `reglages.illisibles-mis-de-cote` : Un fichier des réglages illisible n'est jamais réécrit : il est mis de côté et les valeurs par défaut s'appliquent.
- `raccourci.pas-celui-de-macos` : Un raccourci de dictée ne peut pas être un raccourci déjà pris par macOS. Un raccourci pris par une autre application est accepté.
