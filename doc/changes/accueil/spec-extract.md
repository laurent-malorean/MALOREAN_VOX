<!-- Généré par toolbox-checks à partir de doc/specs/ et doc/ontology/ — ne pas modifier.
     Régénérer : python3 tools/toolbox-checks/toolbox_checks.py extract -->

# Extrait de spécification — accueil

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

### reglages.rouvrir-l-accueil
Quand l'utilisateur choisit « Ouvrir l'accueil » dans les Réglages, le système doit ouvrir l'accueil.

#### Critères d'acceptation

##### reglages.rouvrir-l-accueil.bouton
- Étant donné les Réglages ouverts
- Quand l'utilisateur choisit « Ouvrir l'accueil »
- Alors l'accueil s'ouvre
- Niveau : 2 (cas d'usage)
- Test : ❌ aucun

##### reglages.rouvrir-l-accueil.pendant-la-dictee
- Étant donné les Réglages ouverts et une dictée en écoute
- Quand l'utilisateur choisit « Ouvrir l'accueil »
- Alors le port d'affichage reçoit une seule demande d'ouverture de l'accueil, et la dictée reste en écoute : rien n'est écrit et le faux moteur de dictée ne reçoit aucun ordre d'arrêt
- Niveau : 2 (cas d'usage, faux affichage, faux moteur)
- Test : ❌ aucun

##### reglages.rouvrir-l-accueil.double-clic
- Étant donné les Réglages ouverts et l'accueil fermé
- Quand l'utilisateur clique deux fois de suite, à 100 ms d'intervalle, sur « Ouvrir l'accueil »
- Alors une seule fenêtre d'accueil est ouverte
- Niveau : 4 (bout en bout, fenêtres lues par l'accessibilité ; prouvé avec la fonction Accueil)
- Test : ❌ aucun

## Règles de l'ontologie appliquées

Aucune.
