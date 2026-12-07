# Spécification — Accueil, Réglages et menu de l'icône

État : **brouillon, à valider par l'utilisateur** (07/12/2026).

## Objet
Guider l'utilisateur pour accorder les autorisations, lui laisser régler la dictée, et donner accès à tout par l'icône de la barre des menus.

## Concepts utilisés
Accueil, Autorisation, Réglages, Langue de dictée, Micro, Bip, Lancement à l'ouverture de session, Raccourci de dictée, Icône de la barre des menus, Menu de l'icône, Langue de l'interface.

## Couverture
Stratégie : `doc/tests/strategie.md`. 0 critère testé sur 45 (aucun code).

## Exigences

### accueil.montrer-au-lancement
Quand l'application se lance alors qu'une autorisation n'est pas accordée, le système doit ouvrir l'accueil.

#### Critères d'acceptation

##### accueil.montrer-au-lancement.autorisation-manquante
- Étant donné l'autorisation accessibilité non accordée
- Quand l'application se lance
- Alors l'accueil s'ouvre
- Niveau : 2 (cas d'usage, faux état des autorisations)
- Test : ❌ aucun

##### accueil.montrer-au-lancement.micro-manquant
- Étant donné l'autorisation accessibilité accordée et l'autorisation micro non accordée
- Quand l'application se lance
- Alors l'accueil s'ouvre
- Niveau : 2 (cas d'usage, faux état des autorisations)
- Test : ❌ aucun

##### accueil.montrer-au-lancement.tout-accorde
- Étant donné les deux autorisations accordées
- Quand l'application se lance
- Alors l'accueil ne s'ouvre pas
- Niveau : 2 (cas d'usage)
- Test : ❌ aucun

### accueil.guider
Le système doit montrer dans l'accueil, pour chaque autorisation, son état, à quoi elle sert, et un bouton qui la demande ou ouvre la page des Réglages système où l'accorder.

#### Critères d'acceptation

##### accueil.guider.accessibilite
- Étant donné l'autorisation accessibilité non accordée
- Quand l'utilisateur clique sur son bouton dans l'accueil
- Alors macOS ouvre la page « Confidentialité et sécurité › Accessibilité » des Réglages système
- Niveau : 2 (cas d'usage, faux ouvreur des Réglages système)
- Test : ❌ aucun

##### accueil.guider.micro
- Étant donné l'autorisation micro jamais demandée
- Quand l'utilisateur clique sur son bouton dans l'accueil
- Alors macOS demande l'accès au micro
- Niveau : 2 (cas d'usage)
- Test : ❌ aucun

##### accueil.guider.etats
- Étant donné l'autorisation micro accordée et l'autorisation accessibilité non accordée
- Quand l'accueil s'ouvre
- Alors il montre l'autorisation micro « accordée » et l'autorisation accessibilité « non accordée », chacune avec ce à quoi elle sert
- Niveau : 2 (cas d'usage) et 4 (bout en bout, accueil lu par l'accessibilité)
- Test : ❌ aucun

##### accueil.guider.micro-refuse
- Étant donné l'autorisation micro déjà refusée une fois par l'utilisateur
- Quand l'utilisateur clique sur son bouton dans l'accueil
- Alors la page du micro dans « Confidentialité et sécurité » des Réglages système s'ouvre
- Niveau : 2 (cas d'usage, faux ouvreur des Réglages système)
- Test : ❌ aucun

### accueil.suivre
Quand une autorisation devient accordée, le système doit mettre à jour l'accueil sans relancer l'application.

#### Critères d'acceptation

##### accueil.suivre.accorde-dans-macos
- Étant donné l'accueil ouvert et l'autorisation accessibilité non accordée
- Quand l'utilisateur l'accorde dans les Réglages système
- Alors l'accueil la montre accordée en 2 s au plus, et le raccourci de dictée fonctionne sans relancer
- Niveau : 2 (cas d'usage, faux état des autorisations qui change)
- Test : ❌ aucun

### accueil.conclure
Quand les deux autorisations sont accordées, le système doit le dire dans l'accueil et rappeler le raccourci de dictée.

#### Critères d'acceptation

##### accueil.conclure.pret
- Étant donné l'accueil ouvert
- Quand la seconde autorisation devient accordée
- Alors l'accueil dit « Tout est prêt : tapotez ⌘ droite pour dicter. »
- Niveau : 2 (cas d'usage) et 4 (bout en bout)
- Test : ❌ aucun

##### accueil.conclure.raccourci-choisi
- Étant donné le raccourci de dictée « F5 » et l'accueil ouvert
- Quand la seconde autorisation devient accordée
- Alors l'accueil rappelle le raccourci de dictée « F5 », et ne cite pas « ⌘ droite »
- Niveau : 2 (cas d'usage)
- Test : ❌ aucun

##### accueil.conclure.combinaison
- Étant donné le raccourci de dictée « ⌃⇧D » et l'accueil ouvert
- Quand la seconde autorisation devient accordée
- Alors l'accueil dit « Tout est prêt : pressez ⌃⇧D pour dicter. »
- Niveau : 2 (cas d'usage)
- Test : ❌ aucun

##### accueil.conclure.touche-seule
- Étant donné le raccourci de dictée « ⌥ gauche » et l'accueil ouvert
- Quand la seconde autorisation devient accordée
- Alors l'accueil dit « Tout est prêt : tapotez ⌥ gauche pour dicter. »
- Niveau : 2 (cas d'usage)
- Test : ❌ aucun

##### accueil.conclure.deja-pret
- Étant donné les deux autorisations accordées
- Quand l'utilisateur ouvre l'accueil depuis les Réglages
- Alors l'accueil dit d'emblée que tout est prêt et rappelle le raccourci de dictée
- Niveau : 2 (cas d'usage)
- Test : ❌ aucun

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
- Étant donné une première installation sur un Mac en français, sans fichier des réglages
- Quand l'utilisateur ouvre les Réglages
- Alors le raccourci de dictée est « ⌘ droite », la langue de dictée « Français (France) », le micro « Micro de macOS », les bips désactivés et « Lancer à l'ouverture de session » décoché
- Et aucun fichier n'est mis de côté
- Niveau : 1 (domaine) et 3 (adaptateur : fichier des réglages absent)
- Test : ❌ aucun

##### reglages.appliquer.enregistrement-entier
- Étant donné un fichier des réglages avec les bips désactivés
- Quand l'utilisateur active les bips et que l'application est arrêtée brutalement à chaque étape possible de l'enregistrement, puis relancée
- Alors à chaque relance le fichier des réglages est lisible et entier, avec les bips soit désactivés (ancien fichier) soit activés (nouveau fichier)
- Et aucun fichier n'est mis de côté
- Niveau : 3 (adaptateur : fichier des réglages, arrêt brutal simulé)
- Test : ❌ aucun

### reglages.choisir-la-langue-de-dictee
Règle appliquée : ontologie › langue-de-dictee.fixe-pendant-la-dictee

Le système doit proposer comme langue de dictée les langues que macOS sait transcrire, la langue du Mac par défaut.

#### Critères d'acceptation

##### reglages.choisir-la-langue-de-dictee.defaut
- Étant donné un Mac en français et aucun choix de l'utilisateur
- Quand l'utilisateur ouvre les Réglages
- Alors la langue de dictée est « Français (France) »
- Niveau : 2 (cas d'usage)
- Test : ❌ aucun

##### reglages.choisir-la-langue-de-dictee.pendant-la-dictee
- Étant donné une dictée en cours en français
- Quand l'utilisateur choisit l'anglais
- Alors la dictée en cours reste en français et la suivante sera en anglais
- Niveau : 1 (domaine)
- Test : ❌ aucun

##### reglages.choisir-la-langue-de-dictee.choix-garde
- Étant donné la langue de dictée « English (United States) » choisie par l'utilisateur sur un Mac en français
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
- Étant donné deux micros branchés
- Quand l'utilisateur ouvre les Réglages
- Alors les deux sont proposés, plus « Micro de macOS », choisi par défaut
- Niveau : 2 (cas d'usage, faux catalogue des micros)
- Test : ❌ aucun

##### reglages.choisir-le-micro.choisi-debranche
- Étant donné le micro « Micro USB » choisi dans les Réglages, puis débranché
- Quand l'utilisateur ouvre les Réglages
- Alors le micro choisi affiché est « Micro USB (débranché) »
- Et une dictée qui démarre écoute le micro de macOS
- Niveau : 2 (cas d'usage, faux catalogue des micros)
- Test : ❌ aucun

### reglages.lancer-a-l-ouverture-de-session
Là où le lancement à l'ouverture de session est activé, le système doit démarrer l'application à l'ouverture de la session macOS.

#### Critères d'acceptation

##### reglages.lancer-a-l-ouverture-de-session.defaut
- Étant donné une première installation
- Quand l'utilisateur ouvre les Réglages
- Alors « Lancer à l'ouverture de session » est décoché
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
- Et le message « Impossible d'activer le lancement à l'ouverture de session. » s'affiche dans les Réglages
- Niveau : 2 (cas d'usage, faux service de lancement qui refuse)
- Test : ❌ aucun

### reglages.lire-un-fichier-illisible
Règle appliquée : ontologie › reglages.illisibles-mis-de-cote

Si le fichier des réglages est illisible au lancement, alors le système doit le mettre de côté et appliquer les valeurs par défaut.

#### Critères d'acceptation

##### reglages.lire-un-fichier-illisible.abime
- Étant donné un fichier des réglages abîmé
- Quand l'application se lance
- Alors le fichier est renommé et gardé, non réécrit
- Et les valeurs par défaut s'appliquent
- Niveau : 1 (domaine) et 3 (adaptateur : fichier mis de côté)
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
- Étant donné un premier fichier des réglages illisible déjà mis de côté
- Quand un second fichier des réglages illisible est trouvé au lancement suivant
- Alors les deux fichiers sont gardés, chacun avec son contenu d'origine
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

### menu.proposer
Le système doit proposer dans le menu de l'icône « Démarrer la dictée » (ou « Arrêter la dictée » pendant une dictée), « Réglages… » et « Quitter ».

#### Critères d'acceptation

##### menu.proposer.repos
- Étant donné aucune dictée en cours
- Quand l'utilisateur ouvre le menu de l'icône
- Alors il voit « Démarrer la dictée », « Réglages… » et « Quitter »
- Niveau : 2 (cas d'usage) et 4 (bout en bout)
- Test : ❌ aucun

##### menu.proposer.reglages-une-seule-fenetre
- Étant donné les Réglages déjà ouverts
- Quand l'utilisateur choisit de nouveau « Réglages… » dans le menu de l'icône
- Alors une seule fenêtre de Réglages est ouverte
- Niveau : 4 (bout en bout, fenêtres lues par l'accessibilité)
- Test : ❌ aucun

##### menu.proposer.quitter-pendant-la-dictee
- Étant donné une dictée en écoute dont le texte fixé est « Bonjour. »
- Quand l'utilisateur choisit « Quitter » dans le menu de l'icône
- Alors l'application se termine, avec le programme du moteur de dictée
- Et l'application cible ne reçoit rien
- Niveau : 2 (cas d'usage) et 4 (bout en bout)
- Test : ❌ aucun

### interface.parler-la-langue-du-mac
Le système doit afficher l'interface dans la langue du Mac si c'est l'allemand, l'anglais, l'espagnol, le français, l'italien ou le portugais du Brésil, et en anglais sinon.

#### Critères d'acceptation

##### interface.parler-la-langue-du-mac.italien
- Étant donné un Mac en italien
- Quand l'application se lance
- Alors le menu de l'icône est en italien
- Niveau : 1 (domaine)
- Test : ❌ aucun

##### interface.parler-la-langue-du-mac.japonais
- Étant donné un Mac en japonais
- Quand l'application se lance
- Alors le menu de l'icône est en anglais
- Niveau : 1 (domaine)
- Test : ❌ aucun

##### interface.parler-la-langue-du-mac.portugais-du-bresil
- Étant donné un Mac en portugais du Brésil
- Quand l'application se lance
- Alors le menu de l'icône est en portugais du Brésil
- Niveau : 1 (domaine)
- Test : ❌ aucun

##### interface.parler-la-langue-du-mac.portugais-du-portugal
- Étant donné un Mac en portugais du Portugal
- Quand l'application se lance
- Alors le menu de l'icône est en portugais du Brésil
- Niveau : 1 (domaine)
- Test : ❌ aucun

##### interface.parler-la-langue-du-mac.variante
- Étant donné un Mac en français (Canada)
- Quand l'application se lance
- Alors le menu de l'icône est en français
- Niveau : 1 (domaine)
- Test : ❌ aucun

##### interface.parler-la-langue-du-mac.premiere-des-six
- Étant donné les langues préférées du Mac « japonais » puis « italien » puis « allemand »
- Quand l'application se lance
- Alors le menu de l'icône est en italien
- Niveau : 1 (domaine)
- Test : ❌ aucun

## Critères de succès
- Un nouvel utilisateur dicte son premier texte en suivant l'accueil, sans autre aide.

## Hypothèses
Choix par défaut retenus le 07/12/2026 (détails délégués par l'utilisateur) :
- Dans un fichier des réglages lisible, une valeur invalide prend seule sa valeur par défaut ; le fichier n'est pas mis de côté.
- Les réglages s'enregistrent d'un coup : après un arrêt brutal, le fichier des réglages est entier, ancien ou nouveau.
- Si macOS refuse le lancement à l'ouverture de session, la case revient décochée et le message « Impossible d'activer le lancement à l'ouverture de session. » s'affiche dans les Réglages.
- Langue de dictée par défaut : la première langue préférée du Mac que macOS sait transcrire ; à défaut, l'anglais (États-Unis).
- Langue de l'interface : la première langue préférée du Mac parmi les six ; toute variante du portugais donne le portugais du Brésil, toute variante des cinq autres donne cette langue ; à défaut, l'anglais.
- L'accueil conclu dit « Tout est prêt : tapotez <touche> pour dicter. » pour une touche seule, et « Tout est prêt : pressez <combinaison> pour dicter. » pour une combinaison.
- Un micro choisi débranché reste affiché dans les Réglages avec la mention « (débranché) », et la dictée utilise le micro de macOS.

## Hors périmètre
- Retrait d'une autorisation pendant que l'application tourne.
- Choix de la langue de l'interface dans les Réglages (elle suit le Mac).
- Signature Apple et notarisation.
