# Spécification — Accueil, Réglages et menu de l'icône

État : **validé par l'utilisateur** (07/12/2026).

## Objet
Guider l'utilisateur pour accorder les autorisations, lui laisser régler la dictée, et donner accès à tout par l'icône de la barre des menus.

## Concepts utilisés
Accueil, Autorisation, Nouvelle version, Message, Réglages, Langue de dictée, Moteur de dictée, Micro, Bip, Lancement à l'ouverture de session, Raccourci de dictée, Icône de la barre des menus, Menu de l'icône, Langue de l'interface.

## Couverture
70 critères, 0 testés, 70 sans test.

Sauf mention contraire, les textes attendus sont ceux d'un Mac dont la langue préférée est `fr-FR`. L'accueil, les Réglages et le menu de l'icône se lisent au niveau 4 par l'accessibilité, au niveau 2 par un faux d'interface.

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

### accueil.nouvelle-version
Décision : `archive/2026-12-07-cadrage-v1`, « Nouvelle version et autorisation accessibilité ».

Si l'application se lance alors qu'elle a déjà été autorisée pour l'accessibilité et que l'autorisation accessibilité est non accordée, alors le système doit ouvrir l'accueil avec le message « Nouvelle version : désactivez puis réactivez MALOREAN_VOX dans Accessibilité. ».

Le système doit enregistrer « déjà autorisé » dans le fichier des réglages à chaque lancement où l'autorisation accessibilité est accordée, et dès qu'elle le devient pendant que l'application tourne.

#### Critères d'acceptation

##### accueil.nouvelle-version.message
- Étant donné un fichier des réglages qui garde « déjà autorisé », et l'autorisation accessibilité non accordée
- Quand l'application se lance
- Alors l'accueil s'ouvre et montre « Nouvelle version : désactivez puis réactivez MALOREAN_VOX dans Accessibilité. »
- Niveau : 2 (cas d'usage, faux état des autorisations, faux d'interface)
- Test : ❌ aucun

##### accueil.nouvelle-version.bouton
- Étant donné l'accueil ouvert avec le message « Nouvelle version : désactivez puis réactivez MALOREAN_VOX dans Accessibilité. »
- Quand l'utilisateur clique sur « Ouvrir les réglages d'accessibilité »
- Alors la page « Confidentialité et sécurité › Accessibilité » des Réglages système est demandée au faux ouvreur des Réglages système
- Niveau : 2 (cas d'usage, faux ouvreur des Réglages système)
- Test : ❌ aucun

##### accueil.nouvelle-version.premiere-installation
- Étant donné aucun fichier des réglages et l'autorisation accessibilité non accordée
- Quand l'application se lance
- Alors l'accueil s'ouvre sans le message « Nouvelle version : désactivez puis réactivez MALOREAN_VOX dans Accessibilité. »
- Niveau : 2 (cas d'usage, faux état des autorisations, faux d'interface)
- Test : ❌ aucun

##### accueil.nouvelle-version.retenir
- Étant donné un fichier des réglages sans « déjà autorisé », l'application lancée et l'autorisation accessibilité non accordée
- Quand l'autorisation accessibilité devient accordée pendant que l'application tourne
- Alors le fichier des réglages garde « déjà autorisé », sans attendre une relance
- Niveau : 2 (cas d'usage, faux état des autorisations qui change) et 3 (adaptateur : fichier des réglages)
- Test : ❌ aucun

##### accueil.nouvelle-version.retenir-au-lancement
- Étant donné un fichier des réglages sans « déjà autorisé », et l'autorisation accessibilité accordée alors que l'application était fermée
- Quand l'application se lance
- Alors le fichier des réglages garde « déjà autorisé »
- Niveau : 2 (cas d'usage, faux état des autorisations) et 3 (adaptateur : fichier des réglages)
- Test : ❌ aucun

##### accueil.nouvelle-version.reautorisee
- Étant donné l'accueil ouvert avec le message « Nouvelle version : désactivez puis réactivez MALOREAN_VOX dans Accessibilité. »
- Quand l'autorisation accessibilité devient accordée
- Alors l'accueil ne montre plus ce message et montre l'autorisation accessibilité accordée en 2 s au plus
- Niveau : 2 (cas d'usage, faux état des autorisations qui change, horloge de test)
- Test : ❌ aucun

### accueil.guider
Le système doit montrer dans l'accueil, pour chaque autorisation, son état, à quoi elle sert, et un bouton qui la demande ou ouvre la page des Réglages système où l'accorder.

#### Critères d'acceptation

##### accueil.guider.accessibilite
- Étant donné l'autorisation accessibilité non accordée
- Quand l'utilisateur clique sur « Ouvrir les réglages d'accessibilité » dans l'accueil
- Alors la page « Confidentialité et sécurité › Accessibilité » des Réglages système est demandée au faux ouvreur des Réglages système
- Niveau : 2 (cas d'usage, faux ouvreur des Réglages système)
- Test : ❌ aucun

##### accueil.guider.micro
- Étant donné l'autorisation micro jamais demandée
- Quand l'utilisateur clique sur « Autoriser le micro » dans l'accueil
- Alors la demande d'accès au micro est faite une fois au faux service des autorisations
- Et aucune page des Réglages système n'est demandée au faux ouvreur des Réglages système
- Niveau : 2 (cas d'usage, faux service des autorisations, faux ouvreur des Réglages système)
- Test : ❌ aucun

##### accueil.guider.etats
- Étant donné l'autorisation micro accordée et l'autorisation accessibilité non accordée
- Quand l'accueil s'ouvre
- Alors il montre exactement « Micro : accordée. Pour entendre votre voix. » et « Accessibilité : non accordée. Pour écrire le texte et reconnaître le raccourci de dictée dans les autres applications. »
- Niveau : 2 (cas d'usage, faux état des autorisations, faux d'interface) : au niveau 4, les autorisations sont accordées et l'accord ne s'automatise pas
- Test : ❌ aucun

##### accueil.guider.micro-refuse
- Étant donné l'autorisation micro refusée
- Quand l'utilisateur clique sur « Ouvrir les réglages du micro » dans l'accueil
- Alors la page « Confidentialité et sécurité › Micro » des Réglages système est demandée au faux ouvreur des Réglages système
- Niveau : 2 (cas d'usage, faux ouvreur des Réglages système)
- Test : ❌ aucun

##### accueil.guider.etats-inverses
- Étant donné l'autorisation micro refusée et l'autorisation accessibilité accordée
- Quand l'accueil s'ouvre
- Alors il montre exactement « Micro : non accordée. Pour entendre votre voix. » et « Accessibilité : accordée. Pour écrire le texte et reconnaître le raccourci de dictée dans les autres applications. »
- Niveau : 2 (cas d'usage, faux état des autorisations, faux d'interface) : au niveau 4, les autorisations sont accordées et l'accord ne s'automatise pas
- Test : ❌ aucun

##### accueil.guider.bouton-absent-si-accordee
- Étant donné l'autorisation micro accordée et l'autorisation accessibilité non accordée
- Quand l'accueil s'ouvre
- Alors il montre le bouton « Ouvrir les réglages d'accessibilité »
- Et il ne montre ni « Autoriser le micro » ni « Ouvrir les réglages du micro »
- Niveau : 2 (cas d'usage, faux état des autorisations, faux d'interface)
- Test : ❌ aucun

##### accueil.guider.sans-bouton-si-tout-accorde
- Étant donné l'application construite lancée avec les deux autorisations accordées (héritées du lanceur de tests)
- Quand l'utilisateur ouvre l'accueil depuis les Réglages
- Alors la fenêtre « Accueil », lue par l'accessibilité, ne contient aucun des boutons « Autoriser le micro », « Ouvrir les réglages du micro » et « Ouvrir les réglages d'accessibilité »
- Niveau : 4 (bout en bout, Réglages et accueil pilotés et lus par l'accessibilité)
- Test : ❌ aucun

##### accueil.guider.titre
- Étant donné l'application construite lancée avec les deux autorisations accordées (héritées du lanceur de tests)
- Quand l'utilisateur ouvre l'accueil depuis les Réglages
- Alors une fenêtre de titre « Accueil » s'ouvre, et elle montre, lu par l'accessibilité, le titre « Bienvenue dans MALOREAN_VOX »
- Niveau : 4 (bout en bout, Réglages et accueil pilotés et lus par l'accessibilité)
- Test : ❌ aucun

### accueil.suivre
Quand une autorisation devient accordée, le système doit le voir en interrogeant macOS régulièrement, mettre à jour l'accueil en 2 s au plus et mettre en route ce qui en dépend (écoute du clavier pour l'accessibilité), sans relancer l'application.

#### Critères d'acceptation

##### accueil.suivre.accorde-dans-macos
- Étant donné l'accueil ouvert et l'autorisation accessibilité non accordée
- Quand l'utilisateur l'accorde dans les Réglages système
- Alors l'accueil la montre accordée en 2 s au plus
- Et l'écoute du clavier est mise en route dans ces 2 s, sans relancer l'application : un tapotement du raccourci de dictée démarre ensuite une dictée
- Niveau : 2 (cas d'usage, faux état des autorisations qui change, fausse écoute du clavier, horloge de test)
- Test : ❌ aucun

##### accueil.suivre.micro-accorde-dans-macos
- Étant donné l'accueil ouvert et l'autorisation micro refusée
- Quand l'utilisateur l'accorde dans les Réglages système
- Alors l'accueil la montre accordée en 2 s au plus, sans relancer l'application
- Niveau : 2 (cas d'usage, faux état des autorisations qui change, horloge de test)
- Test : ❌ aucun

##### accueil.suivre.micro-accorde-a-la-demande
- Étant donné l'accueil ouvert et l'autorisation micro jamais demandée
- Quand l'utilisateur clique sur « Autoriser le micro » et accepte la demande de macOS
- Alors l'accueil montre « Micro : accordée. Pour entendre votre voix. » en 2 s au plus, sans relancer l'application
- Niveau : 2 (cas d'usage, faux service des autorisations qui répond « accordée », horloge de test)
- Test : ❌ aucun

### accueil.conclure
Quand les deux autorisations sont accordées, ou dès l'ouverture de l'accueil si elles le sont déjà, le système doit dire dans l'accueil « Tout est prêt : tapotez <touche> pour dicter. » pour une touche seule, et « Tout est prêt : pressez <raccourci> pour dicter. » pour une touche de fonction ou une combinaison.

#### Critères d'acceptation

##### accueil.conclure.pret
- Étant donné l'accueil ouvert
- Quand la seconde autorisation devient accordée
- Alors l'accueil dit « Tout est prêt : tapotez ⌘ droite pour dicter. »
- Niveau : 2 (cas d'usage, faux état des autorisations qui change) : au niveau 4, les autorisations sont accordées et l'accord ne s'automatise pas
- Test : ❌ aucun

##### accueil.conclure.reste-ouvert
- Étant donné l'accueil ouvert, l'autorisation micro accordée et l'autorisation accessibilité non accordée
- Quand l'autorisation accessibilité devient accordée, puis l'horloge de test avance de 60 s sans action de l'utilisateur
- Alors l'accueil est toujours ouvert et dit « Tout est prêt : tapotez ⌘ droite pour dicter. »
- Niveau : 2 (cas d'usage, faux état des autorisations qui change, faux d'interface, horloge de test)
- Test : ❌ aucun

##### accueil.conclure.raccourci-choisi
- Étant donné le raccourci de dictée « F5 » et l'accueil ouvert
- Quand la seconde autorisation devient accordée
- Alors l'accueil dit « Tout est prêt : pressez F5 pour dicter. »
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
- Étant donné les deux autorisations accordées et le raccourci de dictée par défaut « ⌘ droite »
- Quand l'utilisateur ouvre l'accueil depuis les Réglages
- Alors l'accueil affiche directement « Tout est prêt : tapotez ⌘ droite pour dicter. »
- Niveau : 2 (cas d'usage)
- Test : ❌ aucun

##### accueil.conclure.deja-pret-bout-en-bout
- Étant donné l'application construite lancée avec les deux autorisations accordées (héritées du lanceur de tests) et le raccourci de dictée par défaut « ⌘ droite »
- Quand l'utilisateur ouvre l'accueil depuis les Réglages
- Alors l'accueil, lu par l'accessibilité, affiche « Tout est prêt : tapotez ⌘ droite pour dicter. »
- Niveau : 4 (bout en bout, Réglages et accueil pilotés et lus par l'accessibilité)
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
- Niveau : 2 (cas d'usage : le faux moteur de dictée reçoit l'arrêt, le faux écrivain ne reçoit rien et la fin de l'application est demandée) et 4 (bout en bout : l'application et le programme du moteur de dictée sont terminés, l'application cible ne reçoit rien)
- Test : ❌ aucun

### interface.parler-la-langue-du-mac
Le système doit afficher l'interface dans la langue du Mac si c'est l'allemand, l'anglais, l'espagnol, le français, l'italien ou le portugais du Brésil, et en anglais sinon.

#### Critères d'acceptation

##### interface.parler-la-langue-du-mac.italien
- Étant donné un Mac dont la langue préférée est `it-IT`
- Quand la langue de l'interface est choisie au lancement
- Alors la langue de l'interface retenue est `it`
- Niveau : 1 (domaine)
- Test : ❌ aucun

##### interface.parler-la-langue-du-mac.japonais
- Étant donné un Mac dont la langue préférée est `ja-JP`
- Quand la langue de l'interface est choisie au lancement
- Alors la langue de l'interface retenue est `en`
- Niveau : 1 (domaine)
- Test : ❌ aucun

##### interface.parler-la-langue-du-mac.portugais-du-bresil
- Étant donné un Mac dont la langue préférée est `pt-BR`
- Quand la langue de l'interface est choisie au lancement
- Alors la langue de l'interface retenue est `pt-BR`
- Niveau : 1 (domaine)
- Test : ❌ aucun

##### interface.parler-la-langue-du-mac.portugais-du-portugal
- Étant donné un Mac dont la langue préférée est `pt-PT`
- Quand la langue de l'interface est choisie au lancement
- Alors la langue de l'interface retenue est `pt-BR`
- Niveau : 1 (domaine)
- Test : ❌ aucun

##### interface.parler-la-langue-du-mac.variante
- Étant donné un Mac dont la langue préférée est `fr-CA`
- Quand la langue de l'interface est choisie au lancement
- Alors la langue de l'interface retenue est `fr`
- Niveau : 1 (domaine)
- Test : ❌ aucun

##### interface.parler-la-langue-du-mac.premiere-des-six
- Étant donné les langues préférées du Mac `ja-JP`, puis `it-IT`, puis `de-DE`
- Quand la langue de l'interface est choisie au lancement
- Alors la langue de l'interface retenue est `it`
- Niveau : 1 (domaine)
- Test : ❌ aucun

##### interface.parler-la-langue-du-mac.menu-en-italien
- Étant donné l'application construite lancée avec la langue préférée `it-IT` et aucune dictée en cours
- Quand l'utilisateur ouvre le menu de l'icône
- Alors le premier élément du menu, lu par l'accessibilité, est « Avvia dettatura »
- Niveau : 4 (bout en bout, menu lu par l'accessibilité)
- Test : ❌ aucun

## Critères de succès
- Un nouvel utilisateur dicte son premier texte en suivant l'accueil, sans autre aide.

## Hypothèses
Établi par l'essai du 07/12/2026 :
- Un programme qui interroge macOS régulièrement voit l'autorisation accessibilité passer à accordée sans être relancé. Les critères de niveau 2 prouvent ce que l'application en fait.
- À vérifier à la première installation : la mise en route réelle de l'écoute du clavier après l'accord de l'autorisation accessibilité, dans le même programme, n'est prouvée qu'au niveau 2 (l'accord ne s'automatise pas).
- À prouver par l'essai (décision « Nouvelle version et autorisation accessibilité ») : désactiver puis réactiver MALOREAN_VOX dans Accessibilité suffit à réautoriser une nouvelle version.

Choix par défaut retenus le 07/12/2026 (détails délégués par l'utilisateur) :
- Un fichier des réglages illisible est mis de côté à côté de lui, sous le nom `reglages.illisible-AAAAMMJJ-HHMMSS` (heure du lancement).
- Dans un fichier des réglages lisible, une valeur invalide prend seule sa valeur par défaut ; le fichier n'est pas mis de côté.
- Les réglages s'enregistrent d'un coup : après un arrêt brutal, le fichier des réglages est entier, ancien ou nouveau.
- Si macOS refuse le lancement à l'ouverture de session, la case revient décochée et le message « Impossible d'activer le lancement à l'ouverture de session. » s'affiche dans les Réglages.
- Langue de dictée par défaut : la première langue préférée du Mac que macOS sait transcrire ; pour une variante que macOS ne sait pas transcrire (par exemple `fr-BE`), la plus proche que macOS sait transcrire dans la même langue ; à défaut, l'anglais (États-Unis).
- Langue de l'interface : la première langue préférée du Mac parmi les six ; toute variante du portugais donne le portugais du Brésil, toute variante des cinq autres donne cette langue ; à défaut, l'anglais.
- L'accueil conclu dit « Tout est prêt : tapotez <touche> pour dicter. » pour une touche seule, et « Tout est prêt : pressez <raccourci> pour dicter. » pour une touche de fonction ou une combinaison. Rouvert alors que tout est prêt, il affiche directement cette phrase.
- Un message des Réglages s'affiche sous le contrôle concerné et y reste jusqu'au geste suivant dans ce contrôle ou à la fermeture des Réglages.
- Un micro choisi débranché reste affiché dans les Réglages avec la mention « (débranché) », et la dictée utilise le micro de macOS : le moteur de dictée ne reçoit aucun identifiant de micro et ouvre le micro par défaut de macOS.

Décidé le 07/12/2026 (design validé, `doc/design/ecrans.md`) :
- Dans l'accueil, le bouton d'une autorisation accordée n'est pas montré.
- L'accueil reste ouvert quand tout est prêt : c'est l'utilisateur qui le ferme.
- Les langues de dictée sont listées par ordre alphabétique de leur nom affiché.

## Hors périmètre
- Retrait d'une autorisation pendant que l'application tourne.
- Choix de la langue de l'interface dans les Réglages (elle suit le Mac).
- Signature Apple et notarisation.
