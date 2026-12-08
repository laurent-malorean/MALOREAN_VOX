<!-- Généré par toolbox-checks à partir de doc/specs/ et doc/ontology/ — ne pas modifier.
     Régénérer : python3 tools/toolbox-checks/toolbox_checks.py extract -->

# Extrait de spécification — reglages-autorisations

## Exigences

### menu.proposer
Le système doit proposer dans le menu de l'icône « Démarrer la dictée » (ou « Arrêter la dictée » pendant une dictée), « Réglages… », « Accueil » et « Quitter ».

Origine de « Accueil » : changement `reglages-autorisations` (décision de navigation de l'humain, 08/12/2026). Les Réglages n'ouvrent plus l'accueil ; l'entrée « Accueil » du menu de l'icône en est le seul chemin manuel. Les huit critères de l'ancienne exigence `reglages.rouvrir-l-accueil` (retirée : `.bouton`, `.pendant-la-dictee`, `.double-clic`, `.deja-ouvert`, `.au-clavier`, `.pendant-l-attente-d-un-geste`, `.sans-autorisation`, `.nouvelle-version-rouverte`) sont remplacés, dans cet ordre, par `menu.proposer.accueil`, `.accueil-pendant-la-dictee`, `.accueil-double-clic`, `.accueil-deja-ouvert`, `.accueil-au-clavier`, `.accueil-pendant-l-attente-d-un-geste`, `.accueil-sans-autorisation`, `.accueil-nouvelle-version-rouverte`. Les anciens identifiants ne sont plus réutilisés et n'ont plus de test attendu.

#### Critères d'acceptation

##### menu.proposer.repos
- Étant donné aucune dictée en cours
- Quand l'utilisateur ouvre le menu de l'icône
- Alors il voit « Démarrer la dictée », « Réglages… », « Accueil » et « Quitter »
- Niveau : 2 (cas d'usage) et 4 (bout en bout)
- Test : ✅ crates/application/tests/dicter/menu.rs, crates/infrastructure/tests/mac/menu.rs

##### menu.proposer.quitter-pendant-la-dictee
- Étant donné une dictée en écoute dont le texte fixé est « Bonjour. »
- Quand l'utilisateur choisit « Quitter » dans le menu de l'icône
- Alors l'application se termine, avec le programme du moteur de dictée
- Et l'application cible ne reçoit rien
- Niveau : 2 (cas d'usage : le faux moteur de dictée reçoit l'arrêt, le faux écrivain ne reçoit rien et la fin de l'application est demandée) et 4 (bout en bout : l'application et le programme du moteur de dictée sont terminés, l'application cible ne reçoit rien)
- Test : ✅ crates/application/tests/dicter/menu.rs, crates/infrastructure/tests/mac/menu.rs

##### menu.proposer.ordre
- Étant donné l'application construite lancée et aucune dictée en cours
- Quand l'utilisateur ouvre le menu de l'icône
- Alors le menu, lu par l'accessibilité, contient exactement, dans cet ordre : « Démarrer la dictée », un séparateur, « Réglages… », « Accueil », un séparateur, « Quitter »
- Et aucun élément n'a d'équivalent clavier
- Niveau : 4 (bout en bout, menu lu par l'accessibilité)
- Test : ✅ crates/infrastructure/tests/mac/menu.rs, crates/macos/tests/presentation/menu.rs

##### menu.proposer.pendant-la-dictee
- Étant donné une dictée en écoute
- Quand l'utilisateur ouvre le menu de l'icône
- Alors le menu contient, dans cet ordre, « Arrêter la dictée », « Réglages… », « Accueil » et « Quitter » : seul le premier élément a changé, à la même place
- Niveau : 2 (cas d'usage, faux d'interface) et 4 (bout en bout, menu lu par l'accessibilité)
- Test : ✅ crates/application/tests/dicter/menu.rs, crates/infrastructure/tests/mac/menu.rs

##### menu.proposer.arreter-pendant-le-demarrage
- Étant donné une dictée en démarrage (le faux moteur de dictée n'a encore envoyé aucun événement) et les bips désactivés
- Quand l'utilisateur choisit « Arrêter la dictée » dans le menu de l'icône
- Alors le faux moteur de dictée reçoit l'ordre d'arrêt, rien n'est écrit, aucun message n'apparaît
- Et la dictée revient au repos et le faux menu propose « Démarrer la dictée »
- Niveau : 2 (cas d'usage, faux moteur, faux écrivain, faux d'interface)
- Test : ✅ crates/application/tests/dicter/menu.rs

##### menu.proposer.arreter-perime
- Étant donné le menu de l'icône ouvert pendant une dictée en écoute, qui montre « Arrêter la dictée », puis la dictée arrêtée par le silence et son texte reconnu « Bonjour. » écrit avant le choix
- Quand l'utilisateur choisit « Arrêter la dictée » dans ce menu
- Alors aucune dictée ne démarre : le faux moteur de dictée n'est lancé qu'une fois en tout
- Et « Bonjour. » a été remis une seule fois au faux écrivain, et la dictée reste au repos
- Niveau : 2 (cas d'usage, horloge de test)
- Test : ✅ crates/application/tests/dicter/menu.rs

##### menu.proposer.demarrer-perime
- Étant donné le menu de l'icône ouvert au repos, qui montre « Démarrer la dictée », puis une dictée démarrée par le raccourci de dictée et en écoute avant le choix
- Quand l'utilisateur choisit « Démarrer la dictée » dans ce menu
- Alors la demande est ignorée : la dictée reste en écoute, le faux moteur de dictée n'est lancé qu'une fois et ne reçoit aucun ordre d'arrêt, rien n'est écrit
- Niveau : 2 (cas d'usage)
- Test : ✅ crates/application/tests/dicter/menu.rs

##### menu.proposer.demarrage-refuse
- Étant donné l'autorisation micro non accordée et l'autorisation accessibilité accordée
- Quand l'utilisateur choisit « Démarrer la dictée » dans le menu de l'icône
- Alors aucune dictée ne démarre et l'accueil s'ouvre
- Et la fausse icône reste dans l'état « repos », et le faux menu propose toujours « Démarrer la dictée », « Réglages… », « Accueil » et « Quitter »
- Niveau : 2 (cas d'usage, faux état des autorisations, faux d'interface)
- Test : ✅ crates/application/tests/dicter/menu.rs

##### menu.proposer.premier-plan-garde
- Étant donné l'application construite lancée avec le moteur de dictée alimenté par le fichier audio « Bonjour à tous », et l'application cible de test au premier plan avec le curseur dans son champ
- Quand l'utilisateur choisit « Démarrer la dictée » dans le menu de l'icône, puis, après la fin du fichier audio, « Arrêter la dictée »
- Alors l'application cible reste l'application au premier plan pendant toute la dictée, y compris après chaque choix dans le menu
- Et son champ reçoit le texte reconnu, suivi d'une espace
- Niveau : 4 (bout en bout, menu piloté par l'accessibilité, application cible de test)
- Test : ✅ crates/infrastructure/tests/mac/menu.rs

##### menu.proposer.reglages
- Étant donné aucune dictée en cours
- Quand l'utilisateur choisit « Réglages… » dans le menu de l'icône
- Alors l'ouverture des Réglages est demandée une fois
- Et aucune dictée ne démarre et le faux moteur de dictée n'est pas lancé
- Niveau : 2 (cas d'usage, faux d'ouverture des Réglages)
- Test : ✅ crates/application/tests/dicter/menu.rs

##### menu.proposer.reglages-pendant-la-dictee
- Étant donné une dictée en écoute dont le texte fixé est « Bonjour. »
- Quand l'utilisateur choisit « Réglages… » dans le menu de l'icône
- Alors l'ouverture des Réglages est demandée une fois, la dictée reste en écoute et rien n'est écrit
- Et quand l'utilisateur arrête ensuite la dictée par le raccourci de dictée, « Bonjour. » est remis une seule fois au faux écrivain
- Niveau : 2 (cas d'usage, faux d'ouverture des Réglages, faux écrivain)
- Test : ✅ crates/application/tests/dicter/menu.rs

##### menu.proposer.reglages-sans-autorisation
- Étant donné les autorisations micro et accessibilité non accordées
- Quand l'utilisateur choisit « Réglages… » dans le menu de l'icône
- Alors l'ouverture des Réglages est demandée une fois, et l'accueil n'est pas ouvert par ce choix
- Niveau : 2 (cas d'usage, faux état des autorisations)
- Test : ✅ crates/application/tests/dicter/menu.rs

##### menu.proposer.accueil
- Étant donné aucune dictée en cours et l'accueil fermé
- Quand l'utilisateur choisit « Accueil » dans le menu de l'icône
- Alors l'ouverture de l'accueil est demandée une fois au port d'affichage
- Et aucune dictée ne démarre, le faux moteur de dictée n'est pas lancé, et aucun réglage ne change
- Niveau : 2 (cas d'usage, faux d'interface)
- Test : ✅ crates/application/tests/accueil/menu.rs, crates/application/tests/dicter/menu.rs, crates/domain/tests/dictee/accueil.rs

##### menu.proposer.accueil-pendant-la-dictee
- Étant donné une dictée dont le texte fixé est « Bonjour. », un cas par essai : en démarrage, en préparation de la langue, en écoute, en fin de l'écoute, en écriture (faux écrivain lent)
- Quand l'utilisateur choisit « Accueil » dans le menu de l'icône
- Alors dans chaque cas l'ouverture de l'accueil est demandée une seule fois, la dictée garde son état, le faux moteur de dictée ne reçoit aucun ordre d'arrêt et rien n'est écrit par ce choix
- Et quand l'utilisateur arrête ensuite la dictée en écoute par le raccourci de dictée, « Bonjour. » est remis une seule fois au faux écrivain
- Niveau : 2 (cas d'usage, faux moteur, faux écrivain, faux d'interface)
- Test : ✅ crates/application/tests/accueil/menu.rs, crates/domain/tests/dictee/accueil.rs

##### menu.proposer.accueil-double-clic
- Étant donné l'application construite lancée avec les deux autorisations accordées et l'accueil fermé
- Quand l'utilisateur choisit deux fois « Accueil » dans le menu de l'icône, à 100 ms d'intervalle
- Alors une seule fenêtre d'accueil est ouverte
- Niveau : 3 (adaptateur : fenêtre AppKit, deux demandes d'ouverture rapprochées) et 4 (bout en bout, fenêtres lues par l'accessibilité)
- Test : ✅ crates/infrastructure/tests/mac/accueil.rs, crates/macos/tests/appkit/accueil.rs

##### menu.proposer.accueil-deja-ouvert
- Étant donné l'application construite lancée avec les deux autorisations accordées, les Réglages ouverts, l'accueil ouvert puis caché derrière la fenêtre d'une autre application au premier plan
- Quand l'utilisateur choisit de nouveau « Accueil » dans le menu de l'icône
- Alors MALOREAN_VOX est au premier plan avec la fenêtre « Accueil » devant, une seule fenêtre d'accueil est ouverte, et la fenêtre « Réglages » reste ouverte
- Niveau : 4 (bout en bout, fenêtres lues par l'accessibilité) et 3 (adaptateur : fenêtre AppKit, application d'essai)
- Test : ✅ crates/infrastructure/tests/mac/accueil.rs, crates/macos/tests/appkit/accueil.rs

##### menu.proposer.accueil-avec-les-reglages-ouverts
- Étant donné l'application construite lancée avec les deux autorisations accordées, les Réglages ouverts au premier plan et l'accueil fermé
- Quand l'utilisateur choisit « Accueil » dans le menu de l'icône
- Alors une fenêtre « Accueil » s'ouvre, qui montre « Tout est prêt : tapotez ⌘ droite pour dicter. », la fenêtre « Réglages » reste ouverte, et aucun réglage ne change
- Niveau : 4 (bout en bout, fenêtres lues par l'accessibilité)
- Test : ✅ crates/infrastructure/tests/mac/accueil.rs

##### menu.proposer.accueil-au-clavier
- Étant donné l'application construite lancée avec les deux autorisations accordées et l'accueil fermé
- Quand l'utilisateur ouvre le menu de l'icône, presse la flèche bas jusqu'à « Accueil », puis Retour
- Alors une fenêtre « Accueil » s'ouvre, aucune dictée ne démarre et aucun autre élément du menu n'est choisi
- Niveau : 4 (bout en bout, menu lu par l'accessibilité, événements simulés)
- Test : ✅ crates/infrastructure/tests/mac/accueil.rs

##### menu.proposer.accueil-pendant-l-attente-d-un-geste
- Étant donné les Réglages ouverts, le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur choisit « Accueil » dans le menu de l'icône
- Alors l'accueil s'ouvre et l'attente d'un geste prend fin sans changer le raccourci de dictée (« ⌘ droite », aucun message)
- Niveau : 2 (cas d'usage de l'Accueil, qui met fin à l'attente à chaque ouverture ; faux d'interface)
- Test : ✅ crates/application/tests/accueil/menu.rs

##### menu.proposer.accueil-sans-autorisation
- Étant donné l'autorisation micro jamais demandée et l'autorisation accessibilité non accordée, l'accueil fermé par l'utilisateur après le lancement
- Quand l'utilisateur choisit « Accueil » dans le menu de l'icône
- Alors l'accueil s'ouvre et montre les deux autorisations non accordées avec les boutons « Autoriser le micro » et « Ouvrir les réglages d'accessibilité »
- Et aucune demande d'accès au micro n'est faite par ce choix, et aucune page des Réglages système n'est demandée
- Niveau : 2 (cas d'usage, faux état des autorisations, faux service des autorisations, faux ouvreur des Réglages système, faux d'interface)
- Test : ✅ crates/application/tests/accueil/menu.rs

##### menu.proposer.accueil-nouvelle-version-rouverte
- Étant donné un fichier des réglages qui garde « déjà autorisé », l'autorisation accessibilité non accordée, l'accueil ouvert au lancement avec le message « Nouvelle version : désactivez puis réactivez MALOREAN_VOX dans Accessibilité. », puis fermé par l'utilisateur
- Quand l'utilisateur choisit « Accueil » dans le menu de l'icône
- Alors l'accueil montre de nouveau ce message, tant que l'autorisation accessibilité n'est pas accordée
- Niveau : 2 (cas d'usage, faux fichier des réglages, faux état des autorisations, faux d'interface)
- Test : ✅ crates/application/tests/accueil/menu.rs

##### menu.proposer.accueil-et-dictee-refusee
- Étant donné l'autorisation micro non accordée, l'accueil fermé, un cas par ordre d'arrivée
- Quand l'utilisateur choisit « Accueil » dans le menu de l'icône et tapote le raccourci de dictée à 10 ms d'intervalle (le choix d'abord, puis le tapotement d'abord)
- Alors aucune dictée ne démarre et une seule fenêtre d'accueil existe : chaque demande ramène la même fenêtre, avec l'état du moment
- Niveau : 2 (cas d'usage, faux état des autorisations, faux d'interface) et 3 (adaptateur : fenêtre AppKit, deux demandes d'ouverture rapprochées)
- Test : ✅ crates/application/tests/accueil/menu.rs, crates/macos/tests/appkit/accueil.rs

##### menu.proposer.accueil-apres-quitter
- Étant donné une dictée en écoute dont le texte fixé est « Bonjour. »
- Quand l'utilisateur choisit « Quitter » dans le menu de l'icône, puis « Accueil » 100 ms après, avant la fin de l'application
- Alors le port d'affichage ne reçoit aucune demande d'ouverture de l'accueil, et la fin de l'application est demandée
- Et rien n'est remis au faux écrivain
- Niveau : 2 (cas d'usage, horloge de test)
- Test : ✅ crates/application/tests/dicter/menu.rs, crates/domain/tests/dictee/accueil.rs

##### menu.proposer.accueil-perime
- Étant donné le menu de l'icône ouvert, puis l'accueil ouvert par un autre chemin avant le choix (demande de dictée refusée faute d'autorisation)
- Quand l'utilisateur choisit « Accueil » dans ce menu
- Alors une seule fenêtre d'accueil existe, ramenée au premier plan
- Niveau : 2 (cas d'usage, faux d'interface)
- Test : ✅ crates/application/tests/accueil/menu.rs

##### menu.proposer.quitter-au-repos
- Étant donné l'application construite lancée et aucune dictée en cours
- Quand l'utilisateur choisit « Quitter » dans le menu de l'icône
- Alors l'application se termine en 3 s au plus, l'icône disparaît de la barre des menus, et aucun programme du moteur de dictée n'a été lancé
- Et le programme de l'écoute du clavier lancé par l'application est terminé, et l'application cible ne reçoit rien
- Niveau : 2 (cas d'usage : la fin de l'application est demandée, le faux moteur n'est jamais lancé) et 4 (bout en bout : processus relevés après la fin)
- Test : ✅ crates/application/tests/dicter/menu.rs, crates/infrastructure/tests/mac/menu.rs

##### menu.proposer.quitter-pendant-le-demarrage
- Étant donné une dictée en démarrage, puis, dans un second essai, une dictée en préparation de la langue, et les bips activés
- Quand l'utilisateur choisit « Quitter » dans le menu de l'icône
- Alors dans chaque cas le faux moteur de dictée reçoit l'ordre d'arrêt, rien n'est remis au faux écrivain, aucun bip n'est joué, aucun message n'apparaît, et la fin de l'application est demandée
- Niveau : 2 (cas d'usage, faux moteur, faux écrivain, faux lecteur de sons)
- Test : ✅ crates/application/tests/dicter/menu.rs

##### menu.proposer.quitter-sans-bip-ni-message
- Étant donné une dictée en écoute dont le texte fixé est « Bonjour. », les bips activés
- Quand l'utilisateur choisit « Quitter » dans le menu de l'icône
- Alors aucun bip de fin n'est joué, aucun message n'apparaît, le panneau d'écoute est caché, et rien n'est remis au faux écrivain
- Niveau : 2 (cas d'usage, faux lecteur de sons, faux d'interface, faux écrivain)
- Test : ✅ crates/application/tests/dicter/menu.rs

##### menu.proposer.quitter-moteur-qui-ne-s-arrete-pas
- Étant donné une dictée en écoute avec un faux moteur de dictée qui ignore l'ordre d'arrêt, n'envoie jamais « fin » et garde sa sortie ouverte
- Quand l'utilisateur choisit « Quitter » dans le menu de l'icône
- Alors le programme du moteur de dictée est terminé de force au plus 2 s après le choix
- Et la boucle de la dictée se termine au plus 2 s après le choix, sans attendre le moteur de dictée : la file des demandes ne reste pas ouverte parce qu'un moteur vit encore
- Et rien n'est écrit
- Niveau : 2 (cas d'usage, faux moteur muet, horloge de test)
- Test : ✅ crates/application/tests/dicter/menu.rs

##### menu.proposer.quitter-sans-programme-orphelin
- Étant donné l'application construite lancée, une dictée en écoute alimentée par un fichier audio, et l'application cible de test au premier plan
- Quand l'utilisateur choisit « Quitter » dans le menu de l'icône
- Alors 3 s après le choix, aucun programme du moteur de dictée ni de l'écoute du clavier lancé par l'application ne tourne encore
- Et l'application cible n'a rien reçu
- Niveau : 4 (bout en bout, processus relevés par le lanceur de tests)
- Test : ✅ crates/infrastructure/tests/mac/menu.rs

##### menu.proposer.quitter-pendant-l-ecriture
- Étant donné l'écriture en cours d'un texte reconnu de 2 000 caractères par un faux écrivain lent
- Quand l'utilisateur choisit « Quitter » dans le menu de l'icône
- Alors les 2 000 caractères sont remis au faux écrivain une seule fois, en entier, et la fin de l'application n'est demandée qu'après la fin de l'écriture
- Et aucune nouvelle dictée ne démarre
- Niveau : 2 (cas d'usage, faux écrivain lent)
- Test : ✅ crates/application/tests/dicter/menu.rs

##### menu.proposer.quitter-pendant-l-ecriture-sans-reponse
- Étant donné l'écriture en cours par un faux écrivain qui ne répond jamais
- Quand l'utilisateur choisit « Quitter » dans le menu de l'icône
- Alors la fin de l'application est demandée au plus 30 s après le début de l'écriture (délai de l'écriture), et le texte n'est jamais remis une seconde fois
- Niveau : 2 (cas d'usage, faux écrivain muet, horloge de test)
- Test : ✅ crates/application/tests/dicter/menu.rs

##### menu.proposer.quitter-puis-raccourci
- Étant donné une dictée en écoute dont le texte fixé est « Bonjour. »
- Quand l'utilisateur choisit « Quitter » dans le menu de l'icône, puis tapote le raccourci de dictée 100 ms après, avant la fin de l'application
- Alors aucune nouvelle dictée ne démarre : le faux moteur de dictée n'a été lancé qu'une fois
- Et rien n'est remis au faux écrivain
- Niveau : 2 (cas d'usage, horloge de test)
- Test : ✅ crates/application/tests/dicter/menu.rs

##### menu.proposer.quitter-et-fin-du-moteur-simultanes
- Étant donné une dictée en écoute dont le texte fixé est « Bonjour. »
- Quand le choix de « Quitter » et l'événement « fin » du moteur de dictée arrivent presque ensemble, dans un ordre puis dans l'autre (un ordre par essai)
- Alors si « Quitter » arrive le premier, rien n'est remis au faux écrivain et la fin de l'application est demandée
- Et si « fin » arrive le premier, « Bonjour. » est remis une seule fois au faux écrivain, puis la fin de l'application est demandée après la fin de l'écriture
- Niveau : 2 (cas d'usage : demandes et événements traités dans l'ordre d'arrivée)
- Test : ✅ crates/application/tests/dicter/menu.rs

##### menu.proposer.quitter-sans-autorisation
- Étant donné les autorisations micro et accessibilité non accordées
- Quand l'utilisateur choisit « Quitter » dans le menu de l'icône
- Alors la fin de l'application est demandée, l'accueil n'est pas ouvert par ce choix, et aucun moteur de dictée n'est lancé
- Niveau : 2 (cas d'usage, faux état des autorisations)
- Test : ✅ crates/application/tests/dicter/menu.rs

### reglages.appliquer
Quand l'utilisateur change un réglage, le système doit l'appliquer et le garder tout de suite, sans bouton « Enregistrer ».

#### Critères d'acceptation

##### reglages.appliquer.relance
- Étant donné les bips activés dans les Réglages
- Quand l'utilisateur relance l'application
- Alors les bips sont toujours activés
- Niveau : 3 (adaptateur : fichier des réglages)
- Test : ✅ crates/infrastructure/tests/reglages/enregistrer.rs

##### reglages.appliquer.tout-de-suite
- Étant donné les bips désactivés
- Quand l'utilisateur active les bips dans les Réglages, puis démarre une dictée sans relancer l'application
- Alors un bip est joué au début de l'écoute
- Niveau : 2 (cas d'usage, faux lecteur de sons)
- Test : ✅ crates/application/tests/dicter/reglages.rs

##### reglages.appliquer.valeurs-par-defaut
- Étant donné aucun fichier des réglages, la langue préférée du Mac `fr-FR` et macOS qui sait transcrire `fr-FR`
- Quand les réglages sont chargés
- Alors le raccourci de dictée est « ⌘ droite » tapoté, la langue de dictée `fr-FR`, le micro celui de macOS (aucun identifiant de micro), les bips désactivés
- Et aucun fichier n'est mis de côté
- Et le lancement à l'ouverture de session n'est pas lu dans les réglages : il vient de macOS seul (voir `reglages.lancer-a-l-ouverture-de-session.defaut`)
- Niveau : 1 (domaine) et 3 (adaptateur : fichier des réglages absent)
- Test : ✅ crates/domain/tests/reglages/lecture.rs, crates/infrastructure/tests/reglages/lecture.rs

##### reglages.appliquer.libelles
- Étant donné l'application construite lancée
- Quand l'utilisateur ouvre les Réglages
- Alors la fenêtre « Réglages », lue par l'accessibilité, contient les contrôles nommés « Raccourci », « Rétablir le raccourci par défaut », « Langue de dictée », « Micro », « Essai de la dictée », « Bips au début et à la fin de la dictée », « Lancer à l'ouverture de session », et les deux éléments de la section « Autorisations » « Micro : accordée. Pour entendre votre voix. » et « Accessibilité : accordée. Pour écrire le texte et reconnaître le raccourci de dictée dans les autres applications. » (les deux autorisations étant accordées, héritées du lanceur de tests)
- Et elle ne contient ni bouton « Ouvrir l'accueil » ni texte « Autorisations micro et accessibilité » : les Réglages n'ouvrent plus l'accueil
- Niveau : 4 (bout en bout, Réglages lus par l'accessibilité)
- Test : ✅ crates/infrastructure/tests/mac/reglages.rs

##### reglages.appliquer.enregistrement-entier
- Étant donné un fichier des réglages avec les bips désactivés
- Quand l'utilisateur active les bips et que l'application est arrêtée brutalement à chaque étape possible de l'enregistrement, puis relancée
- Alors à chaque relance le fichier des réglages est lisible et entier, avec les bips soit désactivés (ancien fichier) soit activés (nouveau fichier)
- Et aucun fichier n'est mis de côté
- Niveau : 3 (adaptateur : fichier des réglages, arrêt brutal simulé)
- Test : ✅ crates/infrastructure/tests/reglages/enregistrer.rs

##### reglages.appliquer.enregistrements-simultanes
- Étant donné deux instances de l'application sur le même dossier des réglages, une qui enregistre les bips activés et une qui les enregistre désactivés, leurs écritures se chevauchant (chacune a fini d'écrire avant que l'autre ait remplacé le fichier), puis, dans un second essai, huit instances qui enregistrent chacune vingt-cinq fois de suite
- Quand les enregistrements se font
- Alors chaque enregistrement réussit, le fichier des réglages est lisible et entier, avec les bips soit activés soit désactivés (celui du dernier remplacement), et aucun fichier temporaire ne reste dans le dossier
- Et si le nom d'un fichier temporaire est déjà pris, l'enregistrement prend un autre nom et réussit ; si tous les noms essayés sont pris, il échoue et le fichier des réglages est inchangé, octet pour octet
- Niveau : 3 (adaptateur : fichier des réglages, fils concurrents)
- Test : ✅ crates/infrastructure/tests/reglages/fichier_temporaire.rs

##### reglages.appliquer.fichier-prive
- Étant donné un fichier des réglages dont les droits sont lisibles par d'autres utilisateurs (0644)
- Quand l'utilisateur change un réglage
- Alors le fichier des réglages réécrit n'est lisible et modifiable que par l'utilisateur (0600)
- Et un fichier créé pour l'enregistrement n'en remplace jamais un qui existe déjà, même quand son nom est un lien symbolique : sa cible garde son contenu
- Niveau : 3 (adaptateur : fichier des réglages)
- Test : ✅ crates/infrastructure/tests/reglages/fichier_temporaire.rs

##### reglages.appliquer.restes-d-un-arret-retires
- Étant donné un dossier des réglages qui contient des fichiers temporaires d'enregistrement laissés par un arrêt brutal (`.settings.json.<unique>.tmp` et l'ancien nom `.settings.json.tmp`) vieux de plus de 60 s, des fichiers de noms voisins (`.settings.json.bak`, `autre.tmp`) et un fichier temporaire de moins de 60 s
- Quand l'application se lance
- Alors les fichiers temporaires vieux de plus de 60 s sont retirés, et seulement eux : les fichiers de noms voisins, le fichier temporaire récent (peut-être en cours d'écriture par une autre instance) et le fichier des réglages restent, et les réglages sont lus
- Et chaque enregistrement arrêté brutalement laisse un fichier temporaire de nom propre à cet enregistrement
- Niveau : 3 (adaptateur : fichier des réglages)
- Test : ✅ crates/infrastructure/tests/reglages/fichier_temporaire.rs

##### reglages.appliquer.lien-symbolique-remplace
- Étant donné le fichier des réglages remplacé par un lien symbolique vers un autre fichier, un cas par essai : le fichier visé contient les bips désactivés (lisible) ; le fichier visé contient `{pas du json` ; et, dans un troisième essai, un lien symbolique au nom de l'ancien fichier temporaire `.settings.json.tmp`
- Quand l'utilisateur active les bips
- Alors le lien est remplacé par un vrai fichier des réglages avec les bips activés, et le fichier visé garde son contenu d'origine, octet pour octet : rien n'est jamais écrit à travers un lien
- Et dans le deuxième essai le fichier illisible est d'abord mis de côté (`reglages.illisible-…`)
- Niveau : 3 (adaptateur : fichier des réglages)
- Test : ✅ crates/infrastructure/tests/reglages/fichier_temporaire.rs

##### reglages.appliquer.dossier-non-synchronise
- Étant donné un enregistrement dont le fichier temporaire a été écrit et renommé sur le fichier des réglages, et dont la synchronisation du dossier échoue ensuite
- Quand l'enregistrement se termine
- Alors il est réussi : le nouveau fichier des réglages est en place, aucun message « Impossible d'enregistrer les réglages. » n'est montré, et aucun fichier temporaire ne reste
- Niveau : 3 (adaptateur : fichier des réglages, synchronisation en échec simulée)
- Test : ✅ crates/infrastructure/tests/reglages/fichier_temporaire.rs

##### reglages.appliquer.premier-enregistrement
- Étant donné aucun fichier des réglages et aucun dossier des réglages
- Quand l'utilisateur active les bips dans les Réglages, puis relance l'application
- Alors le dossier et le fichier des réglages sont créés, et les bips sont toujours activés
- Niveau : 3 (adaptateur : fichier des réglages)
- Test : ✅ crates/infrastructure/tests/reglages/enregistrer.rs

##### reglages.appliquer.changements-rapproches
- Étant donné les bips désactivés et la langue de dictée `fr-FR`
- Quand l'utilisateur active les bips, puis choisit la langue de dictée `en-US` moins de 10 ms après, puis relance l'application
- Alors les bips sont activés et la langue de dictée est `en-US` : aucun des deux changements n'est perdu
- Niveau : 3 (adaptateur : fichier des réglages, deux enregistrements rapprochés)
- Test : ✅ crates/infrastructure/tests/reglages/enregistrer.rs

##### reglages.appliquer.fichier-verrouille
- Étant donné un fichier des réglages lisible avec les bips désactivés, que l'application ne peut pas réécrire (fichier et dossier en lecture seule)
- Quand l'utilisateur active les bips dans les Réglages, puis démarre une dictée sans relancer l'application
- Alors un bip est joué au début de l'écoute : le changement s'applique pendant ce lancement
- Et le message « Impossible d'enregistrer les réglages. » s'affiche sous la case « Bips au début et à la fin de la dictée »
- Et le fichier des réglages garde exactement son contenu d'origine, octet pour octet, et aucun fichier n'est mis de côté
- Et, après une relance, les bips sont désactivés
- Niveau : 2 (cas d'usage, faux fichier des réglages qui refuse l'écriture) et 3 (adaptateur : fichier et dossier en lecture seule)
- Test : ✅ crates/application/tests/dicter/reglages.rs, crates/application/tests/regler/enregistrer.rs, crates/infrastructure/tests/reglages/enregistrer.rs

##### reglages.appliquer.fichier-verrouille-sous-le-controle-change
- Étant donné un fichier des réglages lisible avec le raccourci de dictée « ⌘ droite » et le micro de macOS, que l'application ne peut pas réécrire (fichier et dossier en lecture seule), et le faux catalogue des micros avec « Micro USB » (`micro-usb-1`)
- Quand l'utilisateur fait un changement, un cas par essai : il choisit F5 dans le contrôle « Raccourci » ; il choisit « Micro USB » dans le menu « Micro »
- Alors le changement s'applique pendant ce lancement (F5 bascule la dictée ; la dictée suivante reçoit `micro-usb-1`)
- Et le message « Impossible d'enregistrer les réglages. » s'affiche sous le contrôle changé (« Raccourci » ou « Micro »), et sous aucun autre contrôle
- Et le fichier des réglages garde exactement son contenu d'origine, octet pour octet
- Niveau : 2 (cas d'usage, faux fichier des réglages qui refuse l'écriture, faux d'interface)
- Test : ✅ crates/application/tests/dicter/reglages.rs, crates/application/tests/surveiller/choisir.rs

##### reglages.appliquer.bips-pendant-la-dictee
- Étant donné les bips désactivés et une dictée en écoute, démarrée sans bip
- Quand l'utilisateur active les bips dans les Réglages, puis arrête la dictée
- Alors le bip de fin est joué : chaque bip suit le réglage au moment où il est dû
- Niveau : 2 (cas d'usage, faux lecteur de sons)
- Test : ✅ crates/application/tests/dicter/reglages.rs

##### reglages.appliquer.modification-externe
- Étant donné l'application lancée avec les bips désactivés
- Quand un autre programme écrit les bips activés dans le fichier des réglages, puis une dictée démarre
- Alors aucun bip n'est joué : l'application ne relit pas le fichier des réglages pendant qu'elle tourne
- Et, après une relance sans autre changement, les bips sont activés
- Niveau : 3 (adaptateur : fichier des réglages modifié par le test)
- Test : ✅ crates/infrastructure/tests/reglages/enregistrer.rs

##### reglages.appliquer.modification-externe-puis-changement
- Étant donné l'application lancée avec les bips désactivés et la langue de dictée `fr-FR`, et un autre programme qui a écrit les bips activés dans le fichier des réglages
- Quand l'utilisateur choisit la langue de dictée `en-US` dans les Réglages, puis relance l'application
- Alors la langue de dictée est `en-US` et les bips sont désactivés : le dernier enregistrement, celui de l'application, l'emporte en entier
- Et le fichier des réglages est lisible et n'est pas mis de côté
- Niveau : 3 (adaptateur : fichier des réglages modifié par le test)
- Test : ✅ crates/infrastructure/tests/reglages/enregistrer.rs

##### reglages.appliquer.champ-inconnu-garde
- Étant donné un fichier des réglages lisible qui contient, en plus des réglages connus, un champ inconnu `"theme": "sombre"` (écrit par une version plus récente)
- Quand l'application se lance, puis l'utilisateur active les bips
- Alors le fichier n'est pas mis de côté, et le fichier réécrit contient les bips activés et toujours `"theme": "sombre"`
- Niveau : 1 (domaine) et 3 (adaptateur : fichier des réglages)
- Test : ✅ crates/domain/tests/reglages/lecture.rs, crates/infrastructure/tests/reglages/enregistrer.rs

##### reglages.appliquer.ecriture-pendant-la-mise-de-cote
- Étant donné un fichier des réglages illisible `{pas du json` lu au lancement par une instance de l'application, et une seconde instance sur le même dossier des réglages qui enregistre les bips activés au moment où la première a donné au fichier son nom de mise de côté sans l'avoir encore retiré de `settings.json`
- Quand la mise de côté et l'enregistrement se terminent
- Alors ils se font l'un après l'autre et réussissent tous les deux : le fichier mis de côté, seul de son espèce, garde `{pas du json` octet pour octet, et le fichier des réglages contient les bips activés : aucun réglage enregistré n'est supprimé par une opération d'une autre instance
- Et, dans un second essai, si la seconde instance ne peut pas attendre la fin de la mise de côté (délai d'attente du verrou du dossier des réglages dépassé), son enregistrement échoue sans rien modifier : aucun fichier des réglages, le fichier mis de côté intact, aucun fichier temporaire
- Niveau : 3 (adaptateur : fichier des réglages, deux instances simulées par deux fichiers des réglages sur le même dossier)
- Test : ✅ crates/infrastructure/tests/reglages/concurrence.rs

##### reglages.appliquer.ecriture-pendant-la-reprise
- Étant donné une mise de côté arrêtée brutalement entre le lien et le retrait (le même fichier `{pas du json` sous les noms `settings.json` et `reglages.illisible-20261207-140305`), et une seconde instance qui enregistre les bips activés au moment où la première, à son lancement, a reconnu la mise de côté arrêtée sans avoir encore retiré `settings.json`
- Quand la lecture et l'enregistrement se terminent
- Alors la mise de côté est terminée (seul `reglages.illisible-20261207-140305` garde `{pas du json`), la première instance ne trouve aucun fichier des réglages, et le fichier des réglages contient les bips activés de la seconde
- Et, dans un second essai, si la seconde instance ne peut pas attendre la fin de la reprise, son enregistrement échoue sans rien modifier
- Niveau : 3 (adaptateur : fichier des réglages, deux instances simulées)
- Test : ✅ crates/infrastructure/tests/reglages/concurrence.rs

##### reglages.appliquer.mises-de-cote-simultanees
- Étant donné deux instances lancées sur le même fichier des réglages illisible `{pas du json`, la seconde qui le met de côté au moment où la première lui a donné son nom de mise de côté sans l'avoir encore retiré
- Quand les deux mises de côté se terminent
- Alors le contenu est mis de côté une seule fois, sous le seul nom `reglages.illisible-20261207-140305`, octet pour octet, aucun fichier des réglages ne reste, et la mise de côté de la seconde échoue sans rien modifier
- Et, dans un second essai, un fichier des réglages devenu lisible (bips activés, écrit par une autre instance) entre la lecture et la mise de côté n'est pas mis de côté : la mise de côté échoue, le fichier des réglages garde son contenu octet pour octet et aucun fichier n'est mis de côté
- Niveau : 3 (adaptateur : fichier des réglages, deux instances simulées)
- Test : ✅ crates/infrastructure/tests/reglages/concurrence.rs

##### reglages.appliquer.nettoyages-simultanes
- Étant donné un fichier des réglages lisible avec les bips activés, deux fichiers temporaires d'enregistrement vieux de plus de 60 s, et deux instances lancées ensemble, la seconde qui lit le fichier des réglages au moment où la première retire les fichiers temporaires
- Quand les deux lectures se terminent
- Alors les deux lisent les bips activés, les fichiers temporaires sont retirés, et le fichier des réglages garde son contenu octet pour octet
- Niveau : 3 (adaptateur : fichier des réglages, deux instances simulées)
- Test : ✅ crates/infrastructure/tests/reglages/concurrence.rs

##### reglages.appliquer.verrou-libere-apres-arret
- Étant donné un fichier des réglages avec les bips désactivés et un autre processus qui tient le verrou du dossier des réglages, un cas par essai : le processus est tué (arrêt brutal) ; le verrou est fermé sans être rendu
- Quand l'utilisateur active les bips après la fin du processus ou la fermeture du verrou
- Alors l'enregistrement réussit et le fichier des réglages contient les bips activés : le système rend le verrou à la fin de celui qui le tenait
- Et, dans le premier essai, tant que le processus tient le verrou, l'enregistrement échoue et le fichier des réglages garde son contenu octet pour octet
- Niveau : 3 (adaptateur : fichier des réglages, processus fils tué)
- Test : ✅ crates/infrastructure/tests/reglages/concurrence.rs

##### reglages.appliquer.verrou-non-obtenu
- Étant donné un fichier des réglages avec les bips désactivés, ou illisible `{pas du json` pour la mise de côté, et le verrou du dossier des réglages tenu par une autre instance pendant tout l'essai
- Quand l'application enregistre, lit ou met de côté le fichier des réglages
- Alors après un délai d'attente court (au plus 1 s), l'opération échoue avec l'erreur existante sans rien modifier : l'enregistrement échoue (« Impossible d'enregistrer les réglages. »), la lecture rend le fichier inaccessible (valeurs par défaut, fichier jamais écrit pendant ce lancement), la mise de côté échoue ; le fichier des réglages garde son contenu octet pour octet, aucun fichier n'est mis de côté et aucun fichier temporaire ne reste
- Niveau : 3 (adaptateur : fichier des réglages, verrou tenu par le test)
- Test : ✅ crates/infrastructure/tests/reglages/concurrence.rs

##### reglages.appliquer.attente-dans-l-application
- Étant donné un fichier des réglages avec les bips désactivés, aucune autre instance de l'application, et sept enregistrements simultanés de la même instance, chacun gardant le verrou du dossier des réglages 400 ms (moins que le délai de 1 s), soit 2,8 s en tout
- Quand les enregistrements se font
- Alors chacun attend son tour, même au-delà de 1 s et de 2 s tant que les tours avancent, un seul tient le verrou à la fois, et tous réussissent : le fichier des réglages est entier, avec les bips du dernier enregistrement mis en place, et aucun fichier temporaire ne reste
- Et, dans un second essai, si un enregistrement de la même instance garde le verrou sans le rendre, un autre enregistrement de cette instance attend au moins 2 s puis échoue avec l'erreur existante, sans rien modifier : le fichier des réglages garde ses bips désactivés octet pour octet ; une fois le premier libéré, il réussit et le fichier contient ses bips activés ; l'enregistrement qui a renoncé ne garde pas sa place : un enregistrement suivant réussit aussitôt
- Hypothèse (décision de l'agent, 08/12/2026) : le délai de 1 s ne compte que l'attente d'une autre instance ; l'attente entre opérations d'une même instance est bornée par ses progrès, 2 s sans changement de tour (1 s d'attente d'une autre instance, plus 1 s pour l'opération elle-même)
- Niveau : 3 (adaptateur : fichier des réglages, fils concurrents d'un même processus)
- Test : ✅ crates/infrastructure/tests/reglages/attente.rs

### reglages.recevoir-la-dictee
Quand une dictée s'arrête alors que les Réglages de MALOREAN_VOX sont au premier plan, le système doit écrire le texte reconnu dans leur champ de texte qui a le curseur, comme dans toute autre application.

Origine : critère `dictee.ecrire.reglages-de-vox`, déplacé de la spécification de la dictée le 07/12/2026 (décision écrite dans la proposition du changement `ecriture`, après son premier passage du juge) : il ne peut être prouvé qu'une fois les Réglages construits.

#### Critères d'acceptation

##### reglages.recevoir-la-dictee.champ-de-texte
- Étant donné les Réglages de MALOREAN_VOX au premier plan, avec le curseur dans un de leurs champs de texte
- Quand une dictée s'arrête avec le texte reconnu « Bonjour. »
- Alors « Bonjour. » est écrit dans ce champ des Réglages
- Niveau : 4 (bout en bout, Réglages lus par l'accessibilité)
- Test : ✅ crates/infrastructure/tests/mac/reglages.rs

##### reglages.recevoir-la-dictee.aucun-reglage-change
- Étant donné les Réglages de MALOREAN_VOX au premier plan, les bips et le lancement à l'ouverture de session décochés, et le focus sur un contrôle qui n'est pas un champ de texte : un cas par essai, la case « Bips au début et à la fin de la dictée », la case « Lancer à l'ouverture de session », le bouton « Rétablir le raccourci par défaut » avec le raccourci de dictée « ⌘ droite », le menu « Langue de dictée », le menu « Micro » (les boutons de la section « Autorisations » sont couverts par `reglages.agir-sur-une-autorisation.frappe-de-la-dictee`)
- Quand une dictée démarrée et arrêtée par le raccourci de dictée s'arrête avec le texte reconnu « Bonjour. », dont la frappe se termine par une espace
- Alors aucun réglage ne change (cases toujours décochées, raccourci, langue de dictée et micro inchangés), aucune liste ne s'ouvre et l'accueil ne s'ouvre pas
- Et le fichier des réglages est inchangé, octet pour octet
- Niveau : 4 (bout en bout, Réglages lus par l'accessibilité, événements simulés, fichier audio)
- Test : ✅ crates/infrastructure/tests/mac/reglages.rs

##### reglages.recevoir-la-dictee.controle-raccourci-en-attente
- Étant donné les Réglages de MALOREAN_VOX au premier plan, le raccourci de dictée « ⌘ droite », une dictée en écoute, et le contrôle « Raccourci » en attente d'un geste
- Quand la dictée s'arrête par le silence avec le texte reconnu « Bonjour. »
- Alors la frappe du texte n'est pas prise pour un geste : le raccourci de dictée reste « ⌘ droite », aucun message n'apparaît sous le contrôle « Raccourci », et le contrôle reste en attente d'un geste
- Niveau : 4 (bout en bout, Réglages lus par l'accessibilité, fichier audio suivi de silence)
- Test : ✅ crates/infrastructure/tests/mac/reglages.rs

##### reglages.recevoir-la-dictee.essai-jamais-enregistre
- Étant donné les Réglages ouverts et « Bonjour. » écrit dans le champ « Essai de la dictée »
- Quand l'utilisateur ferme les Réglages puis les rouvre, puis relance l'application et rouvre les Réglages
- Alors à chaque réouverture le champ « Essai de la dictée » est vide
- Et le fichier des réglages est inchangé, octet pour octet, et ne contient pas « Bonjour. »
- Niveau : 2 (cas d'usage, faux d'interface : rien n'est enregistré), 3 (adaptateur : fichier des réglages) et 3 (fenêtre : champ vide à la réouverture)
- Test : ✅ crates/application/tests/regler/ouvrir.rs, crates/infrastructure/tests/reglages/enregistrer.rs, crates/macos/tests/appkit/reglages.rs

##### reglages.recevoir-la-dictee.raccourcis-d-edition
- Étant donné les Réglages au premier plan, le curseur dans le champ « Essai de la dictée » qui contient « Bonjour le monde », le presse-papiers qui contient « Salut » (sauvegardé et rendu par le test)
- Quand l'utilisateur fait, un cas par essai : ⌘A puis ⌘C ; ⌘A puis ⌘X ; ⌘A puis ⌘V ; ⌘A puis ⌘X puis ⌘Z
- Alors comme dans tout champ de macOS, et le champ garde le focus après chaque geste :
- ⌘A puis ⌘C : tout le texte est sélectionné, le presse-papiers contient « Bonjour le monde », le champ est inchangé
- ⌘A puis ⌘X : le champ est vide, le presse-papiers contient « Bonjour le monde »
- ⌘A puis ⌘V : le champ contient « Salut », le curseur est après « Salut »
- ⌘A puis ⌘X puis ⌘Z : le champ contient de nouveau « Bonjour le monde »
- Et aucun réglage ne change, et le fichier des réglages est inchangé, octet pour octet
- Niveau : 4 (bout en bout, Réglages lus par l'accessibilité, événements simulés)
- Test : ✅ crates/infrastructure/tests/mac/reglages.rs

##### reglages.recevoir-la-dictee.raccourcis-d-edition-champ-vide
- Étant donné les Réglages au premier plan, le curseur dans le champ « Essai de la dictée » vide, le presse-papiers qui contient « Salut »
- Quand l'utilisateur fait ⌘A, ⌘X, ⌘C, puis ⌘V
- Alors ⌘A, ⌘X et ⌘C ne changent rien (champ vide, presse-papiers toujours « Salut »), puis ⌘V écrit « Salut » ; le champ garde le focus
- Niveau : 4 (bout en bout, Réglages lus par l'accessibilité, événements simulés)
- Test : ✅ crates/infrastructure/tests/mac/reglages.rs

### reglages.montrer-les-autorisations
Le système doit montrer, dans la section « Autorisations » des Réglages, l'état de l'autorisation micro et de l'autorisation accessibilité, avec un bouton sur une ligne seulement si son autorisation manque.

#### Critères d'acceptation

##### reglages.montrer-les-autorisations.tout-accorde
- Étant donné les deux autorisations accordées
- Quand l'utilisateur ouvre les Réglages
- Alors la section « Autorisations » est le dernier groupe de la fenêtre et montre deux lignes, dans cet ordre : « Accès au micro » puis « Accessibilité »
- Et chaque ligne montre la pastille « accordée » (une coche verte) et l'état « Accordée »
- Et aucun bouton n'est montré dans la section, et la zone de message de la section est vide
- Niveau : 2 (cas d'usage, faux état des autorisations, faux d'interface) et 4 (bout en bout, Réglages lus par l'accessibilité : les deux phrases de `reglages.appliquer.libelles`, aucun bouton dans la section)
- Test : ✅ crates/application/tests/accueil/section.rs

##### reglages.montrer-les-autorisations.micro-jamais-demande
- Étant donné l'autorisation micro jamais demandée et l'autorisation accessibilité accordée
- Quand l'utilisateur ouvre les Réglages
- Alors la ligne « Accès au micro » montre la pastille « non accordée » (un point d'exclamation orange), l'état « Non accordée » et le bouton « Autoriser le micro »
- Et la ligne « Accessibilité » montre la pastille « accordée », l'état « Accordée » et aucun bouton
- Niveau : 2 (cas d'usage, faux état des autorisations, faux d'interface)
- Test : ✅ crates/application/tests/accueil/section.rs

##### reglages.montrer-les-autorisations.micro-refuse
- Étant donné l'autorisation micro refusée et l'autorisation accessibilité accordée
- Quand l'utilisateur ouvre les Réglages
- Alors la ligne « Accès au micro » montre la pastille « non accordée », l'état « Non accordée » et le bouton « Réglages du micro… », et non « Autoriser le micro »
- Et la ligne « Accessibilité » ne montre aucun bouton
- Niveau : 2 (cas d'usage, faux état des autorisations, faux d'interface)
- Test : ✅ crates/application/tests/accueil/section.rs

##### reglages.montrer-les-autorisations.accessibilite-non-accordee
- Étant donné l'autorisation micro accordée et l'autorisation accessibilité non accordée
- Quand l'utilisateur ouvre les Réglages
- Alors la ligne « Accessibilité » montre la pastille « non accordée », l'état « Non accordée » et le bouton « Réglages d'accessibilité… »
- Et la ligne « Accès au micro » montre la pastille « accordée », l'état « Accordée » et aucun bouton
- Niveau : 2 (cas d'usage, faux état des autorisations, faux d'interface)
- Test : ✅ crates/application/tests/accueil/section.rs

##### reglages.montrer-les-autorisations.les-deux-manquantes
- Étant donné l'autorisation micro jamais demandée et l'autorisation accessibilité non accordée
- Quand l'utilisateur ouvre les Réglages
- Alors la section montre les deux boutons « Autoriser le micro » et « Réglages d'accessibilité… », chacun sur sa ligne, et aucun autre bouton
- Niveau : 2 (cas d'usage, faux état des autorisations, faux d'interface)
- Test : ✅ crates/application/tests/accueil/section.rs

##### reglages.montrer-les-autorisations.etat-sans-la-couleur
- Étant donné chacun des deux états d'une ligne (accordée, non accordée), pour la ligne micro puis pour la ligne accessibilité
- Quand la vue de la section est formée
- Alors la forme de la pastille (coche ou point d'exclamation) et le texte de l'état (« Accordée » ou « Non accordée ») diffèrent d'un état à l'autre, indépendamment de la couleur
- Et la présence d'un bouton distingue aussi l'état non accordé de l'état accordé
- Niveau : 1 (domaine : vue de la section) et 2 (cas d'usage)
- Test : ✅ crates/domain/tests/accueil/section.rs, crates/macos/tests/presentation/autorisations_vue.rs

##### reglages.montrer-les-autorisations.nouvelle-version
- Étant donné un fichier des réglages qui garde « déjà autorisé » et l'autorisation accessibilité non accordée
- Quand l'utilisateur ouvre les Réglages
- Alors le message « Nouvelle version : désactivez puis réactivez MALOREAN_VOX dans Accessibilité. » s'affiche sous la ligne « Accessibilité », dans la zone de message de la section, et la ligne montre aussi l'état « Non accordée » et le bouton « Réglages d'accessibilité… »
- Niveau : 2 (cas d'usage, faux fichier des réglages, faux état des autorisations, faux d'interface)
- Test : ✅ crates/application/tests/accueil/section.rs, crates/macos/tests/appkit/reglages_autorisations.rs

##### reglages.montrer-les-autorisations.sans-nouvelle-version
- Étant donné un fichier des réglages sans « déjà autorisé » (première installation) et l'autorisation accessibilité non accordée, puis, dans un second essai, un fichier avec « déjà autorisé » et l'autorisation accessibilité accordée
- Quand l'utilisateur ouvre les Réglages
- Alors aucun message de nouvelle version n'est affiché dans la section, dans les deux essais
- Niveau : 2 (cas d'usage, faux fichier des réglages, faux état des autorisations, faux d'interface)
- Test : ✅ crates/application/tests/accueil/section.rs

##### reglages.montrer-les-autorisations.etat-a-la-reouverture
- Étant donné les Réglages fermés, l'autorisation micro refusée, puis accordée dans les Réglages système pendant que les Réglages sont fermés
- Quand l'utilisateur ouvre les Réglages, 1 s après l'accord
- Alors la ligne « Accès au micro » montre dès l'ouverture la pastille « accordée », l'état « Accordée » et aucun bouton : l'état montré est celui du moment, jamais celui de la fermeture précédente
- Et le port d'affichage n'a reçu aucune demande d'ouverture des Réglages entre l'accord et l'ouverture
- Niveau : 2 (cas d'usage, faux état des autorisations qui change, faux d'interface, horloge de test)
- Test : ✅ crates/application/tests/accueil/section.rs, crates/macos/tests/appkit/reglages_autorisations.rs

##### reglages.montrer-les-autorisations.suivi-micro
- Étant donné les Réglages ouverts, l'autorisation micro refusée et l'autorisation accessibilité accordée
- Quand l'utilisateur accorde l'autorisation micro dans les Réglages système
- Alors en 2 s au plus la ligne « Accès au micro » passe à la pastille « accordée » et à l'état « Accordée », et son bouton « Réglages du micro… » disparaît, sans relancer l'application et sans fermer ni rouvrir les Réglages
- Et la fenêtre des Réglages ne passe pas au premier plan et ne prend pas le focus du fait de la mise à jour
- Niveau : 2 (cas d'usage, faux état des autorisations qui change, faux d'interface, horloge de test) et 3 (adaptateur : fenêtre AppKit, une mise à jour ne rend pas MALOREAN_VOX active)
- Test : ✅ crates/application/tests/accueil/section.rs, crates/macos/tests/appkit/accueil.rs

##### reglages.montrer-les-autorisations.suivi-accessibilite
- Étant donné les Réglages ouverts, l'autorisation micro accordée, l'autorisation accessibilité non accordée et le message de nouvelle version affiché
- Quand l'utilisateur accorde l'autorisation accessibilité dans les Réglages système
- Alors en 2 s au plus la ligne « Accessibilité » passe à « Accordée », son bouton disparaît et le message de nouvelle version est retiré
- Et l'écoute du clavier est mise en route une seule fois (`accueil.suivre.ecoute-du-clavier-une-seule-fois`)
- Niveau : 2 (cas d'usage, faux état des autorisations qui change, fausse écoute du clavier, faux d'interface, horloge de test)
- Test : ✅ crates/application/tests/accueil/section.rs

##### reglages.montrer-les-autorisations.accord-vu-par-les-deux-fenetres
- Étant donné les Réglages et l'accueil ouverts, l'autorisation micro refusée
- Quand l'utilisateur accorde l'autorisation micro dans les Réglages système
- Alors en 2 s au plus la section « Autorisations » des Réglages et l'accueil montrent tous deux « accordée » pour le micro, sans bouton dans cette ligne
- Niveau : 2 (cas d'usage, faux état des autorisations qui change, faux d'interface, horloge de test)
- Test : ✅ crates/application/tests/accueil/section.rs

##### reglages.montrer-les-autorisations.sans-interrogation-si-tout-accorde
- Étant donné les deux autorisations accordées au lancement et les Réglages ouverts
- Quand l'horloge de test avance de 60 s
- Alors le faux état des autorisations n'est interrogé que pour l'ouverture des Réglages : aucun suivi régulier ne tourne du fait des Réglages ouverts
- Niveau : 2 (cas d'usage, faux état des autorisations qui compte les interrogations, horloge de test)
- Test : ✅ crates/application/tests/accueil/section.rs

##### reglages.montrer-les-autorisations.retrait-pendant-l-ouverture
- Étant donné les Réglages ouverts avec les deux autorisations accordées
- Quand l'autorisation accessibilité est retirée dans les Réglages système pendant que les Réglages sont ouverts, puis l'horloge de test avance de 60 s
- Alors la section montre toujours « Accordée » (le retrait n'est vu qu'à la réouverture, comme dans l'accueil : `accueil.suivre.sans-interrogation-si-tout-accorde`) ; fermés puis rouverts, les Réglages montrent « Non accordée » et le bouton « Réglages d'accessibilité… »
- Niveau : 2 (cas d'usage, faux état des autorisations qui change, faux d'interface, horloge de test)
- Test : ✅ crates/application/tests/accueil/section.rs

##### reglages.montrer-les-autorisations.reponse-tardive
- Étant donné l'autorisation micro jamais demandée, les Réglages ouverts, et un faux service des autorisations qui répond « accordée » seulement quand le test le décide
- Quand l'utilisateur clique sur « Autoriser le micro », ferme les Réglages, puis la réponse « accordée » arrive
- Alors la réponse ne rouvre pas les Réglages : le port d'affichage ne reçoit aucune demande d'ouverture des Réglages, ni de l'accueil
- Et les Réglages rouverts montrent « Accordée » pour le micro, sans bouton dans cette ligne
- Niveau : 2 (cas d'usage, faux service des autorisations, faux d'interface, horloge de test)
- Test : ✅ crates/application/tests/accueil/section.rs

##### reglages.montrer-les-autorisations.ancien-bouton-retire
- Étant donné l'application construite lancée
- Quand l'utilisateur ouvre les Réglages
- Alors la fenêtre « Réglages », lue par l'accessibilité, ne contient aucun bouton « Ouvrir l'accueil » ni aucun texte « Autorisations micro et accessibilité », et un seul groupe est consacré aux autorisations
- Niveau : 4 (bout en bout, Réglages lus par l'accessibilité)
- Test : ✅ crates/infrastructure/tests/mac/autorisations.rs

### reglages.agir-sur-une-autorisation
Quand l'utilisateur choisit le bouton d'une ligne de la section « Autorisations », le système doit demander l'autorisation ou ouvrir la page des Réglages système où l'accorder, sans ouvrir aucune fenêtre de l'application.

#### Critères d'acceptation

##### reglages.agir-sur-une-autorisation.autoriser-le-micro
- Étant donné l'autorisation micro jamais demandée et les Réglages ouverts
- Quand l'utilisateur clique sur « Autoriser le micro »
- Alors la demande d'accès au micro est faite une fois au faux service des autorisations
- Et aucune page des Réglages système n'est demandée au faux ouvreur des Réglages système, et aucune demande d'ouverture de l'accueil n'est faite au port d'affichage
- Et le fichier des réglages est inchangé, octet pour octet
- Niveau : 2 (cas d'usage, faux service des autorisations, faux ouvreur des Réglages système, faux d'interface, faux fichier des réglages)
- Test : ✅ crates/application/tests/accueil/section.rs

##### reglages.agir-sur-une-autorisation.micro-refuse
- Étant donné l'autorisation micro refusée et les Réglages ouverts
- Quand l'utilisateur clique sur « Réglages du micro… »
- Alors la page « Confidentialité et sécurité › Micro » des Réglages système est demandée une fois au faux ouvreur des Réglages système
- Et aucune demande d'accès au micro n'est faite, et aucune demande d'ouverture de l'accueil n'est faite au port d'affichage
- Niveau : 2 (cas d'usage, faux ouvreur des Réglages système, faux service des autorisations, faux d'interface)
- Test : ✅ crates/application/tests/accueil/section.rs

##### reglages.agir-sur-une-autorisation.accessibilite
- Étant donné l'autorisation accessibilité non accordée et les Réglages ouverts
- Quand l'utilisateur clique sur « Réglages d'accessibilité… »
- Alors une seule demande est faite au faux ouvreur des Réglages système : ouvrir la page « Confidentialité et sécurité › Accessibilité » (l'inscription de l'application dans la liste Accessibilité fait partie de cette ouverture, dans l'adaptateur : elle n'est pas une demande à part)
- Et aucune demande d'accès au micro n'est faite, et aucune demande d'ouverture de l'accueil n'est faite au port d'affichage
- Niveau : 2 (cas d'usage, faux ouvreur des Réglages système, faux d'interface) ; l'ordre « inscription puis page » est prouvé au niveau 3 par l'adaptateur de l'ouverture des Réglages système (`accueil.guider.accessibilite-sans-autre-demande`)
- Test : ✅ crates/application/tests/accueil/section.rs

##### reglages.agir-sur-une-autorisation.aucune-fenetre-empilee
- Étant donné la fenêtre AppKit des Réglages au premier plan avec une vue qui montre les trois boutons possibles, un cas par essai : « Autoriser le micro », « Réglages du micro… », « Réglages d'accessibilité… », et le faux ouvreur des Réglages système qui accepte
- Quand le bouton est actionné
- Alors la fenêtre « Réglages » est toujours la seule fenêtre de MALOREAN_VOX visible, aucune fenêtre « Accueil » n'existe, et la fenêtre « Réglages » est toujours la fenêtre principale
- Niveau : 3 (adaptateur : fenêtre AppKit, fausses dépendances) et 2 (cas d'usage : le port d'affichage ne reçoit aucune demande de fenêtre)
- Test : ✅ crates/application/tests/accueil/section.rs, crates/macos/tests/appkit/reglages_autorisations.rs

##### reglages.agir-sur-une-autorisation.double-clic
- Étant donné les Réglages ouverts, l'autorisation micro refusée et l'autorisation accessibilité non accordée
- Quand l'utilisateur clique deux fois de suite, à 100 ms d'intervalle, sur « Réglages d'accessibilité… », puis deux fois de suite, à 100 ms d'intervalle, sur « Réglages du micro… »
- Alors le faux ouvreur des Réglages système reçoit exactement deux demandes : « Confidentialité et sécurité › Accessibilité », puis « Confidentialité et sécurité › Micro »
- Niveau : 2 (cas d'usage, faux ouvreur des Réglages système, horloge de test)
- Test : ✅ crates/application/tests/accueil/section.rs

##### reglages.agir-sur-une-autorisation.double-clic-autoriser-le-micro
- Étant donné les Réglages ouverts et l'autorisation micro jamais demandée
- Quand l'utilisateur clique deux fois de suite, à 100 ms d'intervalle, sur « Autoriser le micro »
- Alors une seule demande d'accès au micro est faite au faux service des autorisations
- Niveau : 2 (cas d'usage, faux service des autorisations, horloge de test)
- Test : ✅ crates/application/tests/accueil/section.rs

##### reglages.agir-sur-une-autorisation.second-clic-plus-tard
- Étant donné les Réglages ouverts et l'autorisation accessibilité non accordée
- Quand l'utilisateur clique sur « Réglages d'accessibilité… », puis de nouveau 5 s plus tard
- Alors le faux ouvreur des Réglages système reçoit deux demandes de la page « Confidentialité et sécurité › Accessibilité »
- Niveau : 2 (cas d'usage, faux ouvreur des Réglages système, horloge de test)
- Test : ✅ crates/application/tests/accueil/section.rs

##### reglages.agir-sur-une-autorisation.demande-micro-sans-reponse
- Étant donné les Réglages ouverts, l'autorisation micro jamais demandée et un faux service des autorisations qui ne répond jamais
- Quand l'utilisateur clique sur « Autoriser le micro », puis de nouveau 5 s plus tard
- Alors une seule demande d'accès au micro est faite, et la ligne « Accès au micro » reste « Non accordée » avec le bouton « Autoriser le micro »
- Niveau : 2 (cas d'usage, faux service des autorisations muet, faux d'interface, horloge de test)
- Test : ✅ crates/application/tests/accueil/section.rs

##### reglages.agir-sur-une-autorisation.reponse-micro-accordee
- Étant donné les Réglages ouverts, l'autorisation micro jamais demandée et un faux service des autorisations qui répond « accordée »
- Quand l'utilisateur clique sur « Autoriser le micro »
- Alors en 2 s au plus la ligne « Accès au micro » montre la pastille « accordée », l'état « Accordée » et aucun bouton
- Niveau : 2 (cas d'usage, faux service des autorisations, faux d'interface, horloge de test)
- Test : ✅ crates/application/tests/accueil/section.rs

##### reglages.agir-sur-une-autorisation.reponse-micro-refusee
- Étant donné les Réglages ouverts, l'autorisation micro jamais demandée et un faux service des autorisations qui répond « refusée »
- Quand l'utilisateur clique sur « Autoriser le micro »
- Alors la ligne « Accès au micro » reste « Non accordée » et son bouton devient « Réglages du micro… » ; aucun message n'est affiché et aucune page des Réglages système n'est demandée par cette réponse
- Niveau : 2 (cas d'usage, faux service des autorisations, faux ouvreur des Réglages système, faux d'interface)
- Test : ✅ crates/application/tests/accueil/section.rs

##### reglages.agir-sur-une-autorisation.ouverture-des-reglages-systeme-en-echec
- Étant donné les Réglages ouverts, l'autorisation accessibilité non accordée et un faux ouvreur des Réglages système qui échoue
- Quand l'utilisateur clique sur « Réglages d'accessibilité… », puis de nouveau 5 s plus tard
- Alors l'application ne s'arrête pas, la section reste inchangée, sans message, et la seconde demande est faite au faux ouvreur des Réglages système
- Niveau : 2 (cas d'usage, faux ouvreur des Réglages système en échec, faux d'interface, horloge de test)
- Test : ✅ crates/application/tests/accueil/section.rs

##### reglages.agir-sur-une-autorisation.clic-sur-un-bouton-retire
- Étant donné les Réglages ouverts, l'autorisation accessibilité non accordée, puis accordée dans les Réglages système, et un clic sur « Réglages d'accessibilité… » arrivé après que la section a retiré le bouton
- Quand le clic est traité
- Alors aucune page des Réglages système n'est demandée au faux ouvreur des Réglages système, aucune inscription n'est demandée au faux service des autorisations, et aucun message n'est affiché
- Niveau : 2 (cas d'usage, faux état des autorisations qui change, faux ouvreur des Réglages système, faux d'interface, horloge de test)
- Test : ✅ crates/application/tests/accueil/section.rs

##### reglages.agir-sur-une-autorisation.pendant-la-dictee
- Étant donné les Réglages ouverts, une dictée en écoute dont le texte fixé est « Bonjour. », et l'autorisation accessibilité non accordée ou l'autorisation micro refusée, un cas par essai
- Quand l'utilisateur clique sur « Réglages d'accessibilité… » ou sur « Réglages du micro… »
- Alors la page demandée est celle du bouton choisi, la dictée reste en écoute, rien n'est écrit et le faux moteur de dictée ne reçoit aucun ordre d'arrêt
- Niveau : 2 (cas d'usage, faux moteur, faux ouvreur des Réglages système, faux d'interface)
- Test : ✅ crates/application/tests/accueil/section.rs

##### reglages.agir-sur-une-autorisation.pendant-l-attente-d-un-geste
- Étant donné les Réglages ouverts, le raccourci de dictée « ⌘ droite », le contrôle « Raccourci » en attente d'un geste et l'autorisation accessibilité non accordée
- Quand l'utilisateur clique sur « Réglages d'accessibilité… »
- Alors l'attente d'un geste prend fin sans changer le raccourci de dictée (« ⌘ droite », aucun message) et la page « Confidentialité et sécurité › Accessibilité » est demandée une fois
- Niveau : 2 (cas d'usage de l'Accueil, qui met fin à l'attente à chaque clic sur un bouton de la section ; faux ouvreur des Réglages système, faux d'interface)
- Test : ✅ crates/application/tests/accueil/section.rs

##### reglages.agir-sur-une-autorisation.frappe-de-la-dictee
- Étant donné la fenêtre AppKit des Réglages au premier plan avec une vue qui montre un bouton d'autorisation, le focus sur ce bouton
- Quand la fenêtre reçoit les frappes simulées de l'écriture (marquées comme telles) Espace, puis Retour, puis « a »
- Alors le bouton n'est pas actionné : aucune demande d'accès au micro et aucune page des Réglages système n'est demandée, et aucun réglage ne change
- Niveau : 3 (adaptateur : fenêtre AppKit, frappes marquées)
- Test : ✅ crates/macos/tests/appkit/reglages_autorisations.rs

##### reglages.agir-sur-une-autorisation.au-clavier
- Étant donné la fenêtre AppKit des Réglages au premier plan avec une vue qui montre le bouton « Réglages d'accessibilité… », sans focus
- Quand l'utilisateur presse Tab jusqu'à ce bouton, puis Espace
- Alors la page « Confidentialité et sécurité › Accessibilité » est demandée une fois, aucune fenêtre ne s'ouvre et aucun réglage ne change
- Et ce résultat est le même que le réglage « Navigation au clavier » de macOS soit activé ou non : Tab atteint le bouton dans les deux cas, et la même vérification est faite pour « Autoriser le micro » et « Réglages du micro… »
- Niveau : 3 (adaptateur : fenêtre AppKit, événements simulés, réglage « Navigation au clavier » activé puis désactivé)
- Test : ✅ crates/macos/tests/appkit/reglages_autorisations.rs

##### reglages.agir-sur-une-autorisation.reglages-fermes-avant-la-reponse
- Étant donné les Réglages ouverts, l'autorisation micro jamais demandée et un faux service des autorisations qui répond « refusée » quand le test le décide
- Quand l'utilisateur clique sur « Autoriser le micro », ferme les Réglages, puis la réponse arrive, puis l'utilisateur rouvre les Réglages
- Alors aucune fenêtre ne s'est ouverte du fait de la réponse, et les Réglages rouverts montrent « Non accordée » avec le bouton « Réglages du micro… »
- Niveau : 2 (cas d'usage, faux service des autorisations, faux d'interface, horloge de test)
- Test : ✅ crates/application/tests/accueil/section.rs

### reglages.autorisations-accessibles
Le système doit rendre la section « Autorisations » utilisable avec VoiceOver et au clavier, avec les mêmes règles que l'accueil.

#### Critères d'acceptation

##### reglages.autorisations-accessibles.phrases-lues
- Étant donné l'application construite lancée avec les deux autorisations accordées (héritées du lanceur de tests)
- Quand l'utilisateur ouvre les Réglages
- Alors la fenêtre « Réglages », lue par l'accessibilité, contient les deux éléments texte « Micro : accordée. Pour entendre votre voix. » et « Accessibilité : accordée. Pour écrire le texte et reconnaître le raccourci de dictée dans les autres applications. », dans cet ordre
- Et le nom visible de la ligne (« Accès au micro », « Accessibilité ») et l'état visible (« Accordée ») ne sont pas des éléments lus en plus
- Et un seul élément de la fenêtre est nommé « Micro » : le menu local de choix du micro
- Niveau : 4 (bout en bout, Réglages lus par l'accessibilité)
- Test : ✅ crates/infrastructure/tests/mac/autorisations.rs

##### reglages.autorisations-accessibles.phrases-non-accordees
- Étant donné la fenêtre AppKit des Réglages avec une vue où le micro et l'accessibilité sont non accordés
- Quand la fenêtre est lue par l'accessibilité
- Alors les éléments texte de la section sont « Micro : non accordée. Pour entendre votre voix. » et « Accessibilité : non accordée. Pour écrire le texte et reconnaître le raccourci de dictée dans les autres applications. »
- Niveau : 3 (adaptateur : fenêtre AppKit lue par l'accessibilité)
- Test : ✅ crates/macos/tests/appkit/reglages_autorisations.rs, crates/macos/tests/presentation/autorisations_vue.rs

##### reglages.autorisations-accessibles.noms-des-boutons
- Étant donné la fenêtre AppKit des Réglages avec une vue qui montre les deux boutons « Autoriser le micro » et « Réglages d'accessibilité… », puis une vue avec « Réglages du micro… »
- Quand la fenêtre est lue par l'accessibilité
- Alors le nom accessible de chaque bouton est son libellé visible, et chaque nom est unique dans la fenêtre
- Niveau : 3 (adaptateur : fenêtre AppKit lue par l'accessibilité)
- Test : ✅ crates/macos/tests/appkit/reglages_autorisations.rs, crates/macos/tests/presentation/autorisations_vue.rs

##### reglages.autorisations-accessibles.ordre-de-lecture-et-de-tabulation
- Étant donné la fenêtre AppKit des Réglages avec une vue qui montre les deux boutons de la section, puis une vue qui n'en montre aucun
- Quand l'utilisateur parcourt la fenêtre avec Tab, et que la fenêtre est lue dans l'ordre de l'accessibilité
- Alors l'ordre est celui des contrôles des Réglages, puis (à la place de l'ancien bouton « Ouvrir l'accueil ») le bouton de la ligne micro, puis le bouton de la ligne accessibilité, chacun seulement s'il est visible
- Et avec une vue sans bouton, Tab après « Lancer à l'ouverture de session » ne s'arrête sur aucun élément de la section
- Niveau : 3 (adaptateur : fenêtre AppKit, événements simulés) et 4 (bout en bout : aucun arrêt de tabulation dans la section quand tout est accordé)
- Test : ✅ crates/infrastructure/tests/mac/autorisations.rs, crates/macos/tests/appkit/reglages_autorisations.rs

##### reglages.autorisations-accessibles.bouton-masque-hors-de-l-arbre
- Étant donné la fenêtre AppKit des Réglages qui montre le bouton « Réglages d'accessibilité… », puis une mise à jour de la vue qui le retire
- Quand la fenêtre est lue par l'accessibilité et parcourue avec Tab
- Alors le bouton retiré n'est ni dans l'arbre d'accessibilité ni dans la boucle de tabulation
- Niveau : 3 (adaptateur : fenêtre AppKit)
- Test : ✅ crates/macos/tests/appkit/reglages_autorisations.rs

##### reglages.autorisations-accessibles.sans-bouton-par-defaut
- Étant donné les Réglages ouverts avec une vue qui montre un bouton d'autorisation
- Quand la fenêtre est ouverte, puis l'utilisateur presse Retour sans avoir déplacé le focus
- Alors aucun bouton de la section n'est le bouton par défaut et aucun bouton de la section n'a le focus à l'ouverture : aucune demande d'accès au micro et aucune page des Réglages système n'est demandée
- Niveau : 3 (adaptateur : fenêtre AppKit, événements simulés)
- Test : ✅ crates/macos/tests/appkit/reglages_autorisations.rs

##### reglages.autorisations-accessibles.focus-apres-mise-a-jour
- Étant donné la fenêtre AppKit des Réglages avec les deux boutons de la section visibles, le focus sur le bouton de la ligne micro, un cas par essai : le micro est accordé et l'accessibilité reste non accordée ; puis les deux sont accordées ; puis, le focus sur le bouton de la ligne accessibilité, une mise à jour qui ne retire que le bouton du micro
- Quand la vue est mise à jour
- Alors dans le premier essai le focus passe au bouton de la ligne accessibilité ; dans le deuxième il ne reste sur aucun bouton retiré (aucun élément de la section n'a le focus) ; dans le troisième il reste sur le bouton de la ligne accessibilité
- Niveau : 3 (adaptateur : fenêtre AppKit)
- Test : ✅ crates/macos/tests/appkit/reglages_autorisations.rs, crates/macos/tests/presentation/autorisations_vue.rs

##### reglages.autorisations-accessibles.annonces
- Étant donné les Réglages visibles, l'autorisation micro non accordée
- Quand l'autorisation micro devient accordée, puis les Réglages sont fermés et l'autorisation accessibilité devient accordée
- Alors une seule annonce VoiceOver est demandée : « Micro : accordée. Pour entendre votre voix. » ; l'ouverture des Réglages n'annonce rien en elle-même, et rien n'est annoncé Réglages fermés
- Et hypothèse acceptée (inoffensive) : un état qui a changé pendant que les Réglages étaient fermés peut être annoncé au premier relevé après l'ouverture, quand il diffère de la dernière section montrée ; une seule annonce, jamais une par fenêtre
- Et quand l'accueil et les Réglages sont tous deux visibles, chaque changement d'état est annoncé une seule fois, pas une fois par fenêtre
- Niveau : 3 (adaptateur : fenêtres des Réglages et de l'accueil, visibilité des fenêtres, annonces VoiceOver notées) pour « une seule annonce, pas une par fenêtre » ; 2 (cas d'usage, faux d'interface) pour « aucune annonce à l'ouverture des Réglages »
- Test : ✅ crates/macos/tests/presentation/autorisations_vue.rs

##### reglages.autorisations-accessibles.pastilles-masquees
- Étant donné la fenêtre AppKit des Réglages
- Quand la fenêtre est lue par l'accessibilité
- Alors les pastilles ne sont pas des éléments séparés de l'arbre d'accessibilité : l'état n'est dit que par la phrase de la ligne
- Niveau : 3 (adaptateur : fenêtre AppKit lue par l'accessibilité)
- Test : ✅ crates/macos/tests/appkit/reglages_autorisations.rs

### reglages.parler-les-autorisations
Le système doit écrire la section « Autorisations » dans la langue de l'interface, avec des textes qui tiennent dans leur place même allongés de 30 %.

#### Critères d'acceptation

##### reglages.parler-les-autorisations.textes-dans-les-six-langues
- Étant donné chacune des six langues de l'interface
- Quand les textes de la section « Autorisations » sont lus dans son catalogue
- Alors les deux noms de ligne, les deux états de la ligne micro, les deux états de la ligne accessibilité et les trois boutons (neuf textes) sont, dans l'ordre (nom micro, nom accessibilité, état micro accordé, état micro non accordé, état accessibilité accordé, état accessibilité non accordé, bouton « autoriser », bouton « page du micro », bouton « page d'accessibilité ») :
  - français : « Accès au micro », « Accessibilité », « Accordée », « Non accordée », « Accordée », « Non accordée », « Autoriser le micro », « Réglages du micro… », « Réglages d'accessibilité… »
  - allemand : « Mikrofonzugriff », « Bedienungshilfen », « Erlaubt », « Nicht erlaubt », « Erlaubt », « Nicht erlaubt », « Mikrofon erlauben », « Mikrofoneinstellungen… », « Bedienungshilfen öffnen… »
  - anglais : « Microphone Access », « Accessibility », « Allowed », « Not allowed », « Allowed », « Not allowed », « Allow Microphone », « Microphone Settings… », « Accessibility Settings… »
  - espagnol : « Acceso a micrófono », « Accesibilidad », « Permitido », « No permitido », « Permitida », « No permitida », « Permitir micrófono », « Ajustes del micrófono… », « Ajustes de accesibilidad… »
  - italien : « Accesso microfono », « Accessibilità », « Consentito », « Non consentito », « Consentita », « Non consentita », « Consenti microfono », « Impostazioni microfono… », « Impostazioni accessibilità… »
  - portugais du Brésil : « Acesso a microfone », « Acessibilidade », « Permitido », « Não permitido », « Permitida », « Não permitida », « Permitir microfone », « Ajustes do microfone… », « Ajustes de acessibilidade… »
- Et en espagnol, en italien et en portugais du Brésil les états de la ligne accessibilité sont au féminin (accord avec « Accesibilidad », « Accessibilità », « Acessibilidade ») et diffèrent de ceux de la ligne micro, au masculin ; en français, en allemand et en anglais les deux lignes ont les mêmes états
- Et le texte de l'entrée « Accueil » du menu de l'icône est exactement le titre de la fenêtre de l'accueil dans la même langue (« Accueil », « Willkommen », « Welcome », « Bienvenida », « Benvenuto », « Boas-vindas »)
- Et « Autoriser le micro » est exactement le texte du bouton de l'accueil dans la même langue, et le message de nouvelle version de la section est exactement celui de l'accueil dans la même langue
- Et les trois boutons ont trois textes différents, les deux boutons qui ouvrent une page des Réglages système finissent par des points de suspension (`…`, un seul caractère) et « Autoriser le micro » n'en a pas
- Et les phrases d'état lues par l'accessibilité sont exactement celles de l'accueil dans la même langue (`accueil.guider.etats`)
- Niveau : 1 (catalogues des textes)
- Test : ✅ crates/macos/tests/presentation/autorisations.rs

##### reglages.parler-les-autorisations.place
- Étant donné chacune des six langues de l'interface
- Quand la longueur de chaque texte de la section est mesurée dans son catalogue
- Alors chaque nom de ligne compte 18 caractères au plus (« Acesso a microfone » : 18), chaque état, y compris les deux états propres à la ligne accessibilité (« Non consentita » : 14), 14 au plus, chaque bouton 28 au plus, et aucun n'a d'espace au début ni à la fin
- Et avec la pseudo-traduction +30 %, un nom de ligne tient sur une ligne dans 164 pt (13 pt, 6,8 pt par caractère au plus), un état tient sur une ligne dans 164 pt (11 pt, 5,5 pt par caractère au plus) et un bouton tient dans 292 pt avec ses 24 pt de marges
- Niveau : 1 (catalogues des textes, calcul de place) et 3 (adaptateur : fenêtre AppKit, mesure réelle de `reglages.mettre-en-page.boutons-qui-tiennent`)
- Test : ✅ crates/macos/tests/appkit/reglages_autorisations.rs, crates/macos/tests/presentation/autorisations.rs

##### reglages.parler-les-autorisations.anciens-textes-retires
- Étant donné chacune des six langues de l'interface
- Quand les textes des Réglages sont lus dans son catalogue
- Alors le catalogue ne contient plus le bouton « Ouvrir l'accueil » (« Willkommensfenster öffnen » en allemand, etc.) ni son texte d'aide « Autorisations micro et accessibilité » : aucun texte d'une section « Accueil » des Réglages ne subsiste
- Niveau : 1 (catalogues des textes)
- Test : ✅ crates/macos/tests/presentation/textes.rs

##### reglages.parler-les-autorisations.section-en-italien
- Étant donné l'application construite lancée avec la langue préférée `it-IT` et les deux autorisations accordées
- Quand l'utilisateur ouvre les Réglages
- Alors la fenêtre « Réglages », lue par l'accessibilité, montre les deux phrases d'état de l'accueil en italien (« Microfono: consentito. Per sentire la tua voce. » et celle de l'accessibilité) et aucun texte en français ni en anglais dans la section
- Niveau : 4 (bout en bout, Réglages lus par l'accessibilité)
- Test : ✅ crates/infrastructure/tests/mac/autorisations.rs

### reglages.mettre-en-page
Le système doit disposer la fenêtre des Réglages sans espace réservé inutile, avec un écart plus grand entre les groupes qu'à l'intérieur d'un groupe, et sans que l'apparition d'un message ne déplace rien.

#### Critères d'acceptation

##### reglages.mettre-en-page.taille-de-la-fenetre
- Étant donné la fenêtre AppKit des Réglages, un cas par état : tout accordé ; micro jamais demandé et accessibilité non accordée avec le message de nouvelle version ; micro refusé seul ; et chacune des six langues, en texte réel puis en pseudo-traduction +30 %
- Quand la fenêtre est ouverte
- Alors le contenu de la fenêtre mesure 560 × 580 pt dans tous les cas, et sa taille ne change pas d'un état à l'autre
- Et la fenêtre entière, barre de titre comprise, tient dans 616 pt de haut (zone utile du plus petit écran visé ; 612 pt mesurés sur le macOS de développement, la hauteur de la barre de titre dépendant du système) et dans la largeur de l'écran
- Niveau : 3 (adaptateur : fenêtre AppKit, cadres mesurés)
- Test : ✅ crates/macos/tests/appkit/reglages_autorisations.rs

##### reglages.mettre-en-page.zones-de-message-au-repos
- Étant donné la fenêtre AppKit des Réglages sans aucun message, dans les six langues
- Quand les cadres des zones de message sont mesurés
- Alors les zones sous « Raccourci », « Langue de dictée », « Micro » et la case des bips mesurent 16 pt de haut au plus, 488 pt de large, et leur bord gauche est celui du contenu de leur groupe (non celui de la colonne des contrôles)
- Et seules deux zones font 30 pt de haut (deux lignes) : celle sous « Lancer à l'ouverture de session » et celle sous la ligne « Accessibilité » de la section « Autorisations »
- Et aucune autre zone de message n'est plus haute
- Niveau : 3 (adaptateur : fenêtre AppKit, cadres mesurés)
- Test : ✅ crates/macos/tests/appkit/reglages_autorisations.rs

##### reglages.mettre-en-page.message-sur-une-ligne
- Étant donné la fenêtre AppKit des Réglages dans chacune des six langues en pseudo-traduction +30 %, et un cas par message : chacun des quatre messages du raccourci (dont, en allemand, « Dieser Kurzbefehl würde Text eingeben: ⌘ oder ⌃ hinzufügen. »), « Impossible d'enregistrer les réglages. » sous chacun des quatre contrôles (Raccourci, Langue de dictée, Micro, bips), et le message du micro
- Quand le message s'affiche sous son contrôle
- Alors le message tient sur une ligne dans les 472 pt de texte de la zone (488 pt moins le pictogramme de 12 pt et son écart de 4 pt), sans être tronqué ni passer sur deux lignes
- Et les messages de la zone sous « Lancer à l'ouverture de session » (les deux messages d'échec) et de la zone sous la ligne « Accessibilité » (le message de nouvelle version) tiennent sur deux lignes au plus, sans être tronqués
- Niveau : 3 (adaptateur : fenêtre AppKit, texte mesuré)
- Test : ✅ crates/macos/tests/appkit/reglages_autorisations.rs

##### reglages.mettre-en-page.message-ne-deplace-rien
- Étant donné la fenêtre AppKit des Réglages sans message, le cadre de chaque élément et la taille de la fenêtre relevés, un cas par zone de message (six zones : quatre contrôles, « Lancer à l'ouverture de session », ligne « Accessibilité »)
- Quand un message s'affiche dans la zone, puis est retiré
- Alors le cadre de chaque autre élément et la taille de la fenêtre sont identiques, au point près, avant, pendant et après le message
- Niveau : 3 (adaptateur : fenêtre AppKit, cadres mesurés)
- Test : ✅ crates/macos/tests/appkit/reglages_autorisations.rs

##### reglages.mettre-en-page.proximite
- Étant donné la fenêtre AppKit des Réglages sans message
- Quand les écarts entre bords des éléments sont mesurés
- Alors l'écart entre deux contrôles voisins d'un même groupe est de 22 pt (contrôle de 24 pt, 2 pt, zone de 16 pt, 4 pt), l'écart entre deux boîtes de groupes voisins est de 16 pt, et l'écart visible entre le dernier contrôle d'un groupe et le premier du suivant (8 pt de marge, 16 pt, 8 pt de marge) est de 32 pt
- Et l'écart visible entre deux groupes est supérieur à tout écart à l'intérieur d'un groupe
- Niveau : 3 (adaptateur : fenêtre AppKit, cadres mesurés)
- Test : ✅ crates/macos/tests/appkit/reglages_autorisations.rs

##### reglages.mettre-en-page.retablir-pres-du-controle
- Étant donné la fenêtre AppKit des Réglages sans message
- Quand les cadres du contrôle « Raccourci » et du bouton « Rétablir le raccourci par défaut » sont mesurés
- Alors le bouton est à 22 pt sous le bord bas du contrôle, aligné à droite sur le bord droit du contenu du groupe
- Niveau : 3 (adaptateur : fenêtre AppKit, cadres mesurés)
- Test : ✅ crates/macos/tests/appkit/reglages_autorisations.rs

##### reglages.mettre-en-page.grille-inchangee
- Étant donné la fenêtre AppKit des Réglages
- Quand les cadres des groupes et de leurs libellés sont mesurés
- Alors les marges de la fenêtre sont de 20 pt, les groupes mesurent 520 pt de large, la colonne des libellés 180 pt et celle des contrôles 296 pt, et l'ordre des groupes est : « Raccourci », « Langue et micro », « Sons et démarrage », « Autorisations »
- Niveau : 3 (adaptateur : fenêtre AppKit, cadres mesurés)
- Test : ✅ crates/macos/tests/appkit/reglages_autorisations.rs

##### reglages.mettre-en-page.section-autorisations
- Étant donné la fenêtre AppKit des Réglages avec la vue la plus chargée (micro jamais demandé, accessibilité non accordée, message de nouvelle version)
- Quand les cadres de la section « Autorisations » sont mesurés
- Alors le groupe mesure 520 × 117 pt et les deux lignes 40 pt de haut chacune, séparées par un trait de 1 pixel
- Et la pastille mesure 16 pt, touche le bord gauche du contenu du groupe et est centrée verticalement dans sa ligne ; le nom est à 20 pt de la pastille sur 164 pt de large, l'état est sous le nom, au même bord
- Et chaque bouton mesure 24 pt de haut au moins, est centré verticalement dans sa ligne, mesure la largeur de son libellé et est aligné à droite sur le même bord que « Rétablir le raccourci par défaut »
- Et la zone de message mesure 488 pt de large et 30 pt de haut, sous la ligne « Accessibilité »
- Niveau : 3 (adaptateur : fenêtre AppKit, cadres mesurés)
- Test : ✅ crates/macos/tests/appkit/reglages_autorisations.rs

##### reglages.mettre-en-page.boutons-qui-tiennent
- Étant donné la fenêtre AppKit des Réglages dans chacune des six langues en pseudo-traduction +30 %, avec la vue qui montre les deux boutons et le message de nouvelle version
- Quand les cadres de la section sont mesurés
- Alors chaque nom de ligne et chaque état tiennent sur une ligne dans leur colonne de 164 pt, sans être tronqués
- Et chaque bouton tient dans les 292 pt à droite du nom, sans être tronqué, sans recouvrir le nom ni la pastille, et reste dans la fenêtre
- Et le message de nouvelle version tient sur deux lignes au plus
- Niveau : 3 (adaptateur : fenêtre AppKit, texte mesuré)
- Test : ✅ crates/macos/tests/appkit/reglages_autorisations.rs

##### reglages.mettre-en-page.changement-d-etat-sans-saut
- Étant donné la fenêtre AppKit des Réglages avec les deux boutons visibles
- Quand la vue passe à « tout accordé » (les deux boutons et le message disparaissent), puis revient
- Alors la taille de la fenêtre et les cadres de tous les éléments hors des deux lignes de la section ne changent pas, et la hauteur des deux lignes reste de 40 pt
- Niveau : 3 (adaptateur : fenêtre AppKit, cadres mesurés)
- Test : ✅ crates/macos/tests/appkit/reglages_autorisations.rs

##### reglages.mettre-en-page.apparences
- Étant donné la fenêtre AppKit des Réglages, un cas par apparence : claire, sombre
- Quand la section « Autorisations » est montrée dans l'état le plus chargé
- Alors les textes de la section sont en couleur de texte principal du système, les pastilles en vert et en orange du système, le trait entre les lignes en couleur de séparation du système, et le bouton est un bouton poussoir standard
- Niveau : 3 (adaptateur : fenêtre AppKit, jetons de couleur lus)
- Test : ✅ crates/macos/tests/appkit/reglages_autorisations.rs

### accueil.montrer-au-lancement
Quand l'application se lance alors qu'une autorisation n'est pas accordée, le système doit ouvrir l'accueil.

#### Critères d'acceptation

##### accueil.montrer-au-lancement.autorisation-manquante
- Étant donné l'autorisation accessibilité non accordée
- Quand l'application se lance
- Alors l'accueil s'ouvre
- Niveau : 2 (cas d'usage, faux état des autorisations)
- Test : ✅ crates/application/tests/accueil/lancement.rs, crates/domain/tests/accueil/vue.rs

##### accueil.montrer-au-lancement.micro-manquant
- Étant donné l'autorisation accessibilité accordée et l'autorisation micro non accordée
- Quand l'application se lance
- Alors l'accueil s'ouvre
- Niveau : 2 (cas d'usage, faux état des autorisations)
- Test : ✅ crates/application/tests/accueil/lancement.rs, crates/domain/tests/accueil/vue.rs

##### accueil.montrer-au-lancement.tout-accorde
- Étant donné les deux autorisations accordées
- Quand l'application se lance
- Alors l'accueil ne s'ouvre pas
- Niveau : 2 (cas d'usage)
- Test : ✅ crates/application/tests/accueil/lancement.rs, crates/domain/tests/accueil/vue.rs

##### accueil.montrer-au-lancement.les-deux-manquantes
- Étant donné aucun fichier des réglages, l'autorisation micro jamais demandée et l'autorisation accessibilité non accordée
- Quand l'application se lance
- Alors le port d'affichage reçoit une seule demande d'ouverture de l'accueil
- Et l'accueil montre « Micro : non accordée. Pour entendre votre voix. » avec le bouton « Autoriser le micro », et « Accessibilité : non accordée. Pour écrire le texte et reconnaître le raccourci de dictée dans les autres applications. » avec le bouton « Ouvrir les réglages d'accessibilité »
- Et la ligne de conclusion est vide
- Niveau : 2 (cas d'usage, faux état des autorisations, faux d'interface)
- Test : ✅ crates/application/tests/accueil/lancement.rs, crates/domain/tests/accueil/vue.rs, crates/macos/tests/presentation/accueil_vue.rs

##### accueil.montrer-au-lancement.aucune-demande-au-lancement
- Étant donné l'autorisation micro jamais demandée et l'autorisation accessibilité non accordée
- Quand l'application se lance, puis l'horloge de test avance de 60 s sans action de l'utilisateur
- Alors aucune demande d'accès au micro n'est faite au faux service des autorisations, et aucune page des Réglages système n'est demandée au faux ouvreur des Réglages système : seuls les boutons de l'accueil les demandent
- Et aucun moteur de dictée n'est lancé
- Niveau : 2 (cas d'usage, faux service des autorisations, faux ouvreur des Réglages système, faux moteur, horloge de test)
- Test : ✅ crates/application/tests/accueil/lancement.rs

##### accueil.montrer-au-lancement.sans-ecoute-du-clavier
- Étant donné l'autorisation micro accordée et l'autorisation accessibilité non accordée
- Quand l'application se lance
- Alors l'accueil s'ouvre, l'écoute du clavier n'est pas mise en route, et l'application reste lancée : l'icône de la barre des menus est au repos et le menu de l'icône propose « Démarrer la dictée », « Réglages… » et « Quitter »
- Niveau : 2 (cas d'usage, faux état des autorisations, fausse écoute du clavier, faux d'interface)
- Test : ✅ crates/application/tests/accueil/lancement.rs, crates/application/tests/surveiller/mise_en_route.rs, crates/domain/tests/accueil/suivi.rs

##### accueil.montrer-au-lancement.ecoute-du-clavier-si-accordee
- Étant donné l'autorisation micro non accordée et l'autorisation accessibilité accordée
- Quand l'application se lance
- Alors l'accueil s'ouvre et l'écoute du clavier est mise en route une seule fois, dès le lancement
- Niveau : 2 (cas d'usage, faux état des autorisations, fausse écoute du clavier)
- Test : ✅ crates/application/tests/accueil/lancement.rs, crates/domain/tests/accueil/suivi.rs

##### accueil.montrer-au-lancement.fichier-illisible
- Étant donné un fichier des réglages de contenu `{pas du json` et l'autorisation accessibilité non accordée
- Quand l'application se lance
- Alors le fichier est mis de côté comme tout fichier des réglages illisible, et l'accueil s'ouvre sans le message « Nouvelle version : désactivez puis réactivez MALOREAN_VOX dans Accessibilité. »
- Niveau : 2 (cas d'usage, faux fichier des réglages, faux état des autorisations, faux d'interface)
- Test : ✅ crates/application/tests/accueil/lancement.rs

##### accueil.montrer-au-lancement.demande-de-dictee-accueil-ouvert
- Étant donné l'accueil ouvert au lancement, l'autorisation accessibilité accordée et l'autorisation micro non accordée
- Quand l'utilisateur tapote le raccourci de dictée, puis choisit « Démarrer la dictée » dans le menu de l'icône
- Alors aucune dictée ne démarre, et le port d'affichage reçoit pour chaque demande une demande d'ouverture de l'accueil, qui ramène au premier plan l'accueil déjà ouvert (une seule fenêtre d'accueil : `menu.proposer.accueil-deja-ouvert`)
- Et l'accueil montre toujours les mêmes états
- Niveau : 2 (cas d'usage, faux état des autorisations, faux d'interface)
- Test : ✅ crates/application/tests/accueil/lancement.rs

### accueil.guider
Le système doit montrer dans l'accueil, pour chaque autorisation, son état, à quoi elle sert, et un bouton qui la demande ou ouvre la page des Réglages système où l'accorder.

#### Critères d'acceptation

##### accueil.guider.accessibilite
- Étant donné l'autorisation accessibilité non accordée
- Quand l'utilisateur clique sur « Ouvrir les réglages d'accessibilité » dans l'accueil
- Alors la page « Confidentialité et sécurité › Accessibilité » des Réglages système est demandée au faux ouvreur des Réglages système
- Niveau : 2 (cas d'usage, faux ouvreur des Réglages système)
- Test : ✅ crates/application/tests/accueil/guider.rs, crates/domain/tests/accueil/clics.rs, crates/macos/tests/presentation/reglages_systeme.rs

##### accueil.guider.micro
- Étant donné l'autorisation micro jamais demandée
- Quand l'utilisateur clique sur « Autoriser le micro » dans l'accueil
- Alors la demande d'accès au micro est faite une fois au faux service des autorisations
- Et aucune page des Réglages système n'est demandée au faux ouvreur des Réglages système
- Niveau : 2 (cas d'usage, faux service des autorisations, faux ouvreur des Réglages système)
- Test : ✅ crates/application/tests/accueil/guider.rs, crates/domain/tests/accueil/clics.rs

##### accueil.guider.etats
- Étant donné l'autorisation micro accordée et l'autorisation accessibilité non accordée
- Quand l'accueil s'ouvre
- Alors il montre exactement « Micro : accordée. Pour entendre votre voix. » et « Accessibilité : non accordée. Pour écrire le texte et reconnaître le raccourci de dictée dans les autres applications. »
- Niveau : 2 (cas d'usage, faux état des autorisations, faux d'interface) : au niveau 4, les autorisations sont accordées et l'accord ne s'automatise pas
- Test : ✅ crates/application/tests/accueil/guider.rs, crates/domain/tests/accueil/vue.rs, crates/macos/tests/presentation/accueil_vue.rs

##### accueil.guider.micro-refuse
- Étant donné l'autorisation micro refusée
- Quand l'utilisateur clique sur « Ouvrir les réglages du micro » dans l'accueil
- Alors la page « Confidentialité et sécurité › Micro » des Réglages système est demandée au faux ouvreur des Réglages système
- Niveau : 2 (cas d'usage, faux ouvreur des Réglages système)
- Test : ✅ crates/application/tests/accueil/guider.rs, crates/domain/tests/accueil/clics.rs, crates/macos/tests/presentation/accueil_vue.rs, crates/macos/tests/presentation/reglages_systeme.rs

##### accueil.guider.etats-inverses
- Étant donné l'autorisation micro refusée et l'autorisation accessibilité accordée
- Quand l'accueil s'ouvre
- Alors il montre exactement « Micro : non accordée. Pour entendre votre voix. » et « Accessibilité : accordée. Pour écrire le texte et reconnaître le raccourci de dictée dans les autres applications. »
- Niveau : 2 (cas d'usage, faux état des autorisations, faux d'interface) : au niveau 4, les autorisations sont accordées et l'accord ne s'automatise pas
- Test : ✅ crates/application/tests/accueil/guider.rs, crates/domain/tests/accueil/vue.rs, crates/macos/tests/presentation/accueil_vue.rs

##### accueil.guider.bouton-absent-si-accordee
- Étant donné l'autorisation micro accordée et l'autorisation accessibilité non accordée
- Quand l'accueil s'ouvre
- Alors il montre le bouton « Ouvrir les réglages d'accessibilité »
- Et il ne montre ni « Autoriser le micro » ni « Ouvrir les réglages du micro »
- Niveau : 2 (cas d'usage, faux état des autorisations, faux d'interface)
- Test : ✅ crates/application/tests/accueil/guider.rs, crates/domain/tests/accueil/vue.rs

##### accueil.guider.sans-bouton-si-tout-accorde
- Étant donné l'application construite lancée avec les deux autorisations accordées (héritées du lanceur de tests)
- Quand l'utilisateur choisit « Accueil » dans le menu de l'icône
- Alors la fenêtre « Accueil », lue par l'accessibilité, ne contient aucun des boutons « Autoriser le micro », « Ouvrir les réglages du micro » et « Ouvrir les réglages d'accessibilité »
- Niveau : 4 (bout en bout, menu et accueil pilotés et lus par l'accessibilité)
- Test : ✅ crates/infrastructure/tests/mac/accueil.rs, crates/macos/tests/appkit/accueil.rs

##### accueil.guider.titre
- Étant donné l'application construite lancée avec les deux autorisations accordées (héritées du lanceur de tests)
- Quand l'utilisateur choisit « Accueil » dans le menu de l'icône
- Alors une fenêtre de titre « Accueil » s'ouvre, et elle montre, lu par l'accessibilité, le titre « Bienvenue dans MALOREAN_VOX »
- Niveau : 4 (bout en bout, menu et accueil pilotés et lus par l'accessibilité)
- Test : ✅ crates/infrastructure/tests/mac/accueil.rs

##### accueil.guider.lu-par-l-accessibilite
- Étant donné l'application construite lancée avec les deux autorisations accordées (héritées du lanceur de tests)
- Quand l'utilisateur choisit « Accueil » dans le menu de l'icône
- Alors la fenêtre « Accueil », lue par l'accessibilité, contient dans cet ordre les textes « Bienvenue dans MALOREAN_VOX », « Micro : accordée. Pour entendre votre voix. », « Accessibilité : accordée. Pour écrire le texte et reconnaître le raccourci de dictée dans les autres applications. » et « Tout est prêt : tapotez ⌘ droite pour dicter. »
- Et aucun élément de la fenêtre n'a un nom accessible vide
- Niveau : 4 (bout en bout, menu et accueil pilotés et lus par l'accessibilité)
- Test : ✅ crates/infrastructure/tests/mac/accueil.rs, crates/macos/tests/appkit/accueil.rs

##### accueil.guider.micro-refuse-a-la-demande
- Étant donné l'accueil ouvert et l'autorisation micro jamais demandée
- Quand l'utilisateur clique sur « Autoriser le micro » et refuse la demande de macOS
- Alors l'accueil montre « Micro : non accordée. Pour entendre votre voix. » avec le bouton « Ouvrir les réglages du micro » à la place de « Autoriser le micro », en 2 s au plus, sans relancer l'application
- Et la ligne de conclusion reste vide
- Niveau : 2 (cas d'usage, faux service des autorisations qui répond « refusée », faux d'interface, horloge de test)
- Test : ✅ crates/application/tests/accueil/guider.rs, crates/domain/tests/accueil/suivi.rs, crates/macos/tests/appkit/accueil.rs

##### accueil.guider.demande-micro-sans-reponse
- Étant donné l'accueil ouvert, l'autorisation micro jamais demandée et un faux service des autorisations qui ne répond jamais à la demande d'accès au micro
- Quand l'utilisateur clique sur « Autoriser le micro », clique de nouveau dessus 5 s plus tard, puis ferme l'accueil
- Alors une seule demande d'accès au micro est faite tant que la première n'a pas de réponse
- Et l'accueil montre toujours « Micro : non accordée. Pour entendre votre voix. » et le bouton « Autoriser le micro » jusqu'à sa fermeture, qui se fait normalement
- Niveau : 2 (cas d'usage, faux service des autorisations, faux d'interface, horloge de test)
- Test : ✅ crates/application/tests/accueil/guider.rs, crates/domain/tests/accueil/clics.rs

##### accueil.guider.double-clic
- Étant donné l'accueil ouvert, l'autorisation micro refusée et l'autorisation accessibilité non accordée
- Quand l'utilisateur clique deux fois de suite, à 100 ms d'intervalle, sur « Ouvrir les réglages d'accessibilité », puis deux fois de suite, à 100 ms d'intervalle, sur « Ouvrir les réglages du micro »
- Alors le faux ouvreur des Réglages système reçoit exactement deux demandes : « Confidentialité et sécurité › Accessibilité », puis « Confidentialité et sécurité › Micro »
- Niveau : 2 (cas d'usage, faux ouvreur des Réglages système, horloge de test)
- Test : ✅ crates/application/tests/accueil/guider.rs, crates/domain/tests/accueil/clics.rs

##### accueil.guider.second-clic-plus-tard
- Étant donné l'accueil ouvert et l'autorisation accessibilité non accordée
- Quand l'utilisateur clique sur « Ouvrir les réglages d'accessibilité », puis de nouveau 5 s plus tard
- Alors le faux ouvreur des Réglages système reçoit deux demandes de la page « Confidentialité et sécurité › Accessibilité »
- Niveau : 2 (cas d'usage, faux ouvreur des Réglages système, horloge de test)
- Test : ✅ crates/application/tests/accueil/guider.rs, crates/domain/tests/accueil/clics.rs

##### accueil.guider.ouverture-des-reglages-systeme-en-echec
- Étant donné l'accueil ouvert, l'autorisation accessibilité non accordée et un faux ouvreur des Réglages système qui échoue
- Quand l'utilisateur clique sur « Ouvrir les réglages d'accessibilité », puis de nouveau 5 s plus tard
- Alors l'application ne s'arrête pas, l'accueil reste ouvert et inchangé, sans message, et la seconde demande est faite au faux ouvreur des Réglages système
- Niveau : 2 (cas d'usage, faux ouvreur des Réglages système en échec, faux d'interface, horloge de test)
- Test : ✅ crates/application/tests/accueil/guider.rs

##### accueil.guider.sans-bouton-par-defaut
- Étant donné l'autorisation micro jamais demandée et l'autorisation accessibilité non accordée
- Quand l'accueil s'ouvre
- Alors aucun de ses boutons n'est le bouton par défaut et aucun bouton n'a le focus : un Retour ou un Espace machinal ne demande ni l'accès au micro ni une page des Réglages système
- Niveau : 2 (cas d'usage, faux d'interface : la vue de l'accueil ne désigne ni bouton par défaut ni focus)
- Test : ✅ crates/application/tests/accueil/lancement.rs, crates/domain/tests/accueil/vue.rs, crates/macos/tests/appkit/accueil.rs

##### accueil.guider.cmd-w-ferme
- Étant donné l'application construite lancée avec les deux autorisations accordées, les Réglages ouverts, et l'accueil ouvert par « Accueil » dans le menu de l'icône, au premier plan
- Quand l'utilisateur presse Cmd+W
- Alors la fenêtre « Accueil » se ferme, la fenêtre « Réglages » reste ouverte et aucun réglage ne change
- Niveau : 4 (bout en bout, fenêtres lues par l'accessibilité, événements simulés)
- Test : ✅ crates/infrastructure/tests/mac/accueil.rs, crates/macos/tests/appkit/accueil.rs

##### accueil.guider.accessibilite-sans-autre-demande
- Étant donné l'accueil ouvert, l'autorisation micro jamais demandée et l'autorisation accessibilité non accordée
- Quand l'utilisateur clique sur « Ouvrir les réglages d'accessibilité »
- Alors le faux ouvreur des Réglages système reçoit une seule demande, celle de la page « Confidentialité et sécurité › Accessibilité » (l'inscription de MALOREAN_VOX dans la liste Accessibilité en fait partie), et aucune demande d'accès au micro n'est faite au faux service des autorisations
- Niveau : 2 (cas d'usage, faux ouvreur des Réglages système, faux service des autorisations)
- Test : ✅ crates/application/tests/accueil/guider.rs

##### accueil.guider.clic-sur-un-bouton-retire
- Étant donné l'accueil ouvert qui montre le bouton « Ouvrir les réglages d'accessibilité », l'autorisation micro accordée, puis l'autorisation accessibilité vue accordée par le suivi
- Quand un clic sur « Ouvrir les réglages d'accessibilité », fait juste avant la mise à jour de l'accueil, arrive après elle
- Alors aucune page des Réglages système n'est demandée au faux ouvreur des Réglages système, aucun message ne s'affiche, et l'accueil dit « Tout est prêt : tapotez ⌘ droite pour dicter. »
- Niveau : 2 (cas d'usage, faux état des autorisations qui change, faux ouvreur des Réglages système, faux d'interface, horloge de test)
- Test : ✅ crates/application/tests/accueil/guider.rs, crates/domain/tests/accueil/clics.rs

##### accueil.guider.reponse-micro-accueil-ferme
- Étant donné l'accueil ouvert, l'autorisation micro jamais demandée et un faux service des autorisations qui répond « accordée » seulement quand le test le décide
- Quand l'utilisateur clique sur « Autoriser le micro », ferme l'accueil, puis la réponse « accordée » arrive, puis l'utilisateur choisit « Accueil » dans le menu de l'icône
- Alors la réponse ne rouvre pas l'accueil : entre la fermeture et le choix « Accueil », le port d'affichage ne reçoit aucune demande d'ouverture de l'accueil
- Et l'accueil rouvert montre « Micro : accordée. Pour entendre votre voix. », sans bouton dans cette ligne
- Niveau : 2 (cas d'usage, faux service des autorisations, faux d'interface, horloge de test)
- Test : ✅ crates/application/tests/accueil/guider.rs

##### accueil.guider.frappe-de-la-dictee
- Étant donné la fenêtre « Accueil » au premier plan, le focus sur le bouton « Autoriser le micro »
- Quand la fenêtre reçoit les frappes simulées de l'écriture (marquées comme telles) Espace, puis Retour, puis « a »
- Alors aucun bouton n'est actionné : aucune demande n'est postée au cas d'usage, et le focus reste sur « Autoriser le micro »
- Niveau : 3 (adaptateur : fenêtre AppKit, événements clavier marqués)
- Test : ✅ crates/macos/tests/appkit/accueil.rs, crates/macos/tests/presentation/accueil_vue.rs

##### accueil.guider.focus-apres-mise-a-jour
- Étant donné la fenêtre « Accueil » visible qui montre les boutons « Autoriser le micro » et « Ouvrir les réglages d'accessibilité », un cas par essai :
  - le focus sur « Autoriser le micro », puis l'autorisation micro devient accordée ;
  - le focus sur « Ouvrir les réglages d'accessibilité », puis l'autorisation accessibilité devient accordée ;
  - le focus sur « Ouvrir les réglages d'accessibilité » seul visible (autorisation micro accordée), puis l'autorisation accessibilité devient accordée ;
  - le focus sur « Autoriser le micro », puis l'autorisation micro devient refusée à la demande ;
  - le focus sur « Ouvrir les réglages d'accessibilité », puis l'autorisation micro devient accordée
- Quand l'accueil est mis à jour
- Alors, dans l'ordre des cas : le focus est sur « Ouvrir les réglages d'accessibilité » ; le focus est sur « Autoriser le micro » ; aucun élément n'a le focus ; le focus est sur le même bouton, devenu « Ouvrir les réglages du micro » ; le focus reste sur « Ouvrir les réglages d'accessibilité »
- Et jamais un bouton masqué n'a le focus
- Niveau : 3 (adaptateur : fenêtre AppKit, vues données au port d'affichage)
- Test : ✅ crates/macos/tests/appkit/accueil.rs, crates/macos/tests/presentation/accueil_vue.rs

##### accueil.guider.premier-plan-a-l-ouverture
- Étant donné la fenêtre « Réglages » ouverte, et une autre application au premier plan, un cas par essai : accueil jamais ouvert ; accueil ouvert puis fermé ; accueil ouvert, caché derrière l'autre application
- Quand le port d'affichage reçoit une demande d'ouverture de l'accueil
- Alors MALOREAN_VOX est au premier plan avec la fenêtre « Accueil » devant la fenêtre « Réglages », une seule fenêtre d'accueil existe, et aucun bouton de l'accueil n'a le focus
- Niveau : 3 (adaptateur : fenêtre AppKit, application d'essai)
- Test : ✅ crates/macos/tests/appkit/accueil.rs

### accueil.suivre
Quand une autorisation devient accordée, le système doit le voir en interrogeant macOS régulièrement, mettre à jour l'accueil en 2 s au plus et mettre en route ce qui en dépend (écoute du clavier pour l'accessibilité), sans relancer l'application.

#### Critères d'acceptation

##### accueil.suivre.accorde-dans-macos
- Étant donné l'accueil ouvert et l'autorisation accessibilité non accordée
- Quand l'utilisateur l'accorde dans les Réglages système
- Alors l'accueil la montre accordée en 2 s au plus
- Et l'écoute du clavier est mise en route dans ces 2 s, sans relancer l'application : un tapotement du raccourci de dictée démarre ensuite une dictée
- Niveau : 2 (cas d'usage, faux état des autorisations qui change, fausse écoute du clavier, horloge de test)
- Test : ✅ crates/application/tests/accueil/boucle.rs, crates/application/tests/accueil/suivre.rs, crates/domain/tests/accueil/suivi.rs

##### accueil.suivre.micro-accorde-dans-macos
- Étant donné l'accueil ouvert et l'autorisation micro refusée
- Quand l'utilisateur l'accorde dans les Réglages système
- Alors l'accueil la montre accordée en 2 s au plus, sans relancer l'application
- Niveau : 2 (cas d'usage, faux état des autorisations qui change, horloge de test)
- Test : ✅ crates/application/tests/accueil/suivre.rs

##### accueil.suivre.micro-accorde-a-la-demande
- Étant donné l'accueil ouvert et l'autorisation micro jamais demandée
- Quand l'utilisateur clique sur « Autoriser le micro » et accepte la demande de macOS
- Alors l'accueil montre « Micro : accordée. Pour entendre votre voix. » en 2 s au plus, sans relancer l'application
- Niveau : 2 (cas d'usage, faux service des autorisations qui répond « accordée », horloge de test)
- Test : ✅ crates/application/tests/accueil/suivre.rs, crates/domain/tests/accueil/suivi.rs

##### accueil.suivre.limite-de-deux-secondes
- Étant donné l'accueil ouvert depuis 10 s et l'autorisation accessibilité non accordée
- Quand macOS la dit accordée juste après une interrogation, puis l'horloge de test avance de 2 s exactement
- Alors l'accueil la montre accordée au plus tard à ces 2 s
- Niveau : 2 (cas d'usage, faux état des autorisations qui change, horloge de test)
- Test : ✅ crates/application/tests/accueil/suivre.rs, crates/domain/tests/accueil/suivi.rs

##### accueil.suivre.une-ligne-a-la-fois
- Étant donné l'accueil ouvert, l'autorisation micro refusée et l'autorisation accessibilité non accordée
- Quand l'utilisateur accorde l'autorisation micro dans les Réglages système
- Alors en 2 s au plus l'accueil montre « Micro : accordée. Pour entendre votre voix. » sans bouton dans cette ligne, la ligne de l'autorisation accessibilité est inchangée (« non accordée », bouton « Ouvrir les réglages d'accessibilité ») et la ligne de conclusion reste vide
- Niveau : 2 (cas d'usage, faux état des autorisations qui change, faux d'interface, horloge de test)
- Test : ✅ crates/application/tests/accueil/suivre.rs, crates/domain/tests/accueil/suivi.rs

##### accueil.suivre.ferme-pendant-le-suivi
- Étant donné l'accueil ouvert au lancement, l'autorisation micro accordée et l'autorisation accessibilité non accordée, puis l'accueil fermé par l'utilisateur
- Quand l'utilisateur accorde l'autorisation accessibilité dans les Réglages système
- Alors en 2 s au plus l'écoute du clavier est mise en route et le fichier des réglages garde « déjà autorisé »
- Et l'accueil ne se rouvre pas : le port d'affichage ne reçoit aucune demande d'ouverture de l'accueil
- Niveau : 2 (cas d'usage, faux état des autorisations qui change, fausse écoute du clavier, faux fichier des réglages, faux d'interface, horloge de test)
- Test : ✅ crates/application/tests/accueil/suivre.rs, crates/macos/tests/appkit/accueil.rs

##### accueil.suivre.rouvert-a-jour
- Étant donné l'accueil ouvert au lancement avec l'autorisation micro refusée, puis fermé par l'utilisateur
- Quand l'utilisateur accorde l'autorisation micro dans les Réglages système, puis choisit « Accueil » dans le menu de l'icône 1 s plus tard
- Alors l'accueil montre dès son ouverture « Micro : accordée. Pour entendre votre voix. », sans bouton dans cette ligne
- Niveau : 2 (cas d'usage, faux état des autorisations qui change, faux d'interface, horloge de test)
- Test : ✅ crates/application/tests/accueil/suivre.rs

##### accueil.suivre.ecoute-du-clavier-une-seule-fois
- Étant donné l'accueil ouvert et l'autorisation accessibilité non accordée
- Quand l'autorisation accessibilité devient accordée, puis l'horloge de test avance de 60 s, l'accueil est fermé puis rouvert par « Accueil » dans le menu de l'icône
- Alors l'écoute du clavier est mise en route une seule fois
- Niveau : 2 (cas d'usage, faux état des autorisations qui change, fausse écoute du clavier, horloge de test)
- Test : ✅ crates/application/tests/accueil/suivre.rs, crates/application/tests/surveiller/mise_en_route.rs, crates/domain/tests/accueil/suivi.rs

##### accueil.suivre.ecoute-du-clavier-reessayee
- Étant donné l'accueil ouvert, l'autorisation micro accordée, l'autorisation accessibilité non accordée et une fausse écoute du clavier dont la première mise en route échoue
- Quand l'autorisation accessibilité devient accordée
- Alors la mise en route de l'écoute du clavier est refaite chaque seconde (horloge de test) jusqu'à ce qu'elle réussisse, sans que le faux état des autorisations soit de nouveau interrogé une fois les deux autorisations vues accordées, et un tapotement du raccourci de dictée démarre ensuite une dictée
- Niveau : 2 (cas d'usage, faux état des autorisations qui change, fausse écoute du clavier, horloge de test)
- Test : ✅ crates/application/tests/accueil/suivre.rs, crates/application/tests/surveiller/mise_en_route.rs, crates/domain/tests/accueil/suivi.rs

##### accueil.suivre.arrete-quand-tout-est-accorde
- Étant donné l'accueil ouvert, l'autorisation micro accordée et l'autorisation accessibilité non accordée
- Quand l'autorisation accessibilité devient accordée, puis l'horloge de test avance de 60 s sans action de l'utilisateur
- Alors le faux état des autorisations n'est plus interrogé après la première interrogation qui voit les deux autorisations accordées
- Niveau : 2 (cas d'usage, faux état des autorisations qui compte les interrogations, horloge de test)
- Test : ✅ crates/application/tests/accueil/boucle.rs, crates/application/tests/accueil/suivre.rs, crates/domain/tests/accueil/suivi.rs

##### accueil.suivre.sans-interrogation-si-tout-accorde
- Étant donné les deux autorisations accordées au lancement
- Quand l'application tourne pendant 60 s (horloge de test), sans demande de dictée ni ouverture de l'accueil
- Alors le faux état des autorisations n'est interrogé qu'au lancement : aucun suivi régulier ne tourne
- Niveau : 2 (cas d'usage, faux état des autorisations qui compte les interrogations, horloge de test)
- Test : ✅ crates/application/tests/accueil/suivre.rs, crates/domain/tests/accueil/suivi.rs

##### accueil.suivre.mise-a-jour-sans-premier-plan
- Étant donné l'accueil ouvert, l'autorisation micro accordée, l'autorisation accessibilité non accordée, puis une autre application passée au premier plan devant l'accueil
- Quand l'autorisation accessibilité devient accordée, puis le raccourci de dictée devient « F5 » dans les Réglages
- Alors l'accueil est mis à jour deux fois (« Accessibilité : accordée. … » puis « Tout est prêt : pressez F5 pour dicter. ») sans aucune demande d'ouverture de l'accueil au port d'affichage
- Et l'autre application reste au premier plan : l'accueil ne passe jamais devant de lui-même et ne prend pas le focus
- Niveau : 2 (cas d'usage, faux état des autorisations qui change, faux d'interface, horloge de test : mises à jour sans ouverture) et 3 (adaptateur : fenêtre AppKit, une mise à jour ne rend pas MALOREAN_VOX active)
- Test : ✅ crates/application/tests/accueil/suivre.rs, crates/macos/tests/appkit/accueil.rs

### accueil.conclure
Quand les deux autorisations sont accordées, ou dès l'ouverture de l'accueil si elles le sont déjà, le système doit dire dans l'accueil « Tout est prêt : tapotez <touche> pour dicter. » pour une touche seule, et « Tout est prêt : pressez <raccourci> pour dicter. » pour une touche de fonction ou une combinaison.

#### Critères d'acceptation

##### accueil.conclure.pret
- Étant donné l'accueil ouvert
- Quand la seconde autorisation devient accordée
- Alors l'accueil dit « Tout est prêt : tapotez ⌘ droite pour dicter. »
- Niveau : 2 (cas d'usage, faux état des autorisations qui change) : au niveau 4, les autorisations sont accordées et l'accord ne s'automatise pas
- Test : ✅ crates/application/tests/accueil/conclure.rs, crates/domain/tests/accueil/vue.rs, crates/macos/tests/presentation/accueil_vue.rs

##### accueil.conclure.reste-ouvert
- Étant donné l'accueil ouvert, l'autorisation micro accordée et l'autorisation accessibilité non accordée
- Quand l'autorisation accessibilité devient accordée, puis l'horloge de test avance de 60 s sans action de l'utilisateur
- Alors l'accueil est toujours ouvert et dit « Tout est prêt : tapotez ⌘ droite pour dicter. »
- Niveau : 2 (cas d'usage, faux état des autorisations qui change, faux d'interface, horloge de test)
- Test : ✅ crates/application/tests/accueil/conclure.rs

##### accueil.conclure.raccourci-choisi
- Étant donné le raccourci de dictée « F5 » et l'accueil ouvert
- Quand la seconde autorisation devient accordée
- Alors l'accueil dit « Tout est prêt : pressez F5 pour dicter. »
- Niveau : 2 (cas d'usage)
- Test : ✅ crates/application/tests/accueil/conclure.rs, crates/domain/tests/accueil/vue.rs, crates/macos/tests/presentation/accueil_vue.rs

##### accueil.conclure.combinaison
- Étant donné le raccourci de dictée « ⌃⇧D » et l'accueil ouvert
- Quand la seconde autorisation devient accordée
- Alors l'accueil dit « Tout est prêt : pressez ⌃⇧D pour dicter. »
- Niveau : 2 (cas d'usage)
- Test : ✅ crates/application/tests/accueil/conclure.rs, crates/domain/tests/accueil/vue.rs, crates/macos/tests/presentation/accueil_vue.rs

##### accueil.conclure.touche-seule
- Étant donné le raccourci de dictée « ⌥ gauche » et l'accueil ouvert
- Quand la seconde autorisation devient accordée
- Alors l'accueil dit « Tout est prêt : tapotez ⌥ gauche pour dicter. »
- Niveau : 2 (cas d'usage)
- Test : ✅ crates/application/tests/accueil/conclure.rs, crates/domain/tests/accueil/vue.rs, crates/macos/tests/presentation/accueil_vue.rs

##### accueil.conclure.deja-pret
- Étant donné les deux autorisations accordées et le raccourci de dictée par défaut « ⌘ droite »
- Quand l'utilisateur choisit « Accueil » dans le menu de l'icône
- Alors l'accueil affiche directement « Tout est prêt : tapotez ⌘ droite pour dicter. »
- Niveau : 2 (cas d'usage)
- Test : ✅ crates/application/tests/accueil/conclure.rs, crates/domain/tests/accueil/vue.rs

##### accueil.conclure.deja-pret-bout-en-bout
- Étant donné l'application construite lancée avec les deux autorisations accordées (héritées du lanceur de tests) et le raccourci de dictée par défaut « ⌘ droite »
- Quand l'utilisateur choisit « Accueil » dans le menu de l'icône
- Alors l'accueil, lu par l'accessibilité, affiche « Tout est prêt : tapotez ⌘ droite pour dicter. »
- Niveau : 4 (bout en bout, menu et accueil pilotés et lus par l'accessibilité)
- Test : ✅ crates/infrastructure/tests/mac/accueil.rs

##### accueil.conclure.vide-tant-qu-il-manque
- Étant donné l'accueil ouvert, un cas par essai : les deux autorisations non accordées ; seule l'autorisation micro accordée ; seule l'autorisation accessibilité accordée
- Quand l'accueil s'affiche
- Alors la ligne de conclusion est vide : ni « tapotez » ni « pressez » n'y figure
- Niveau : 2 (cas d'usage, faux état des autorisations, faux d'interface)
- Test : ✅ crates/application/tests/accueil/conclure.rs, crates/domain/tests/accueil/vue.rs

##### accueil.conclure.raccourci-change-accueil-ouvert
- Étant donné les deux autorisations accordées, l'accueil ouvert qui dit « Tout est prêt : tapotez ⌘ droite pour dicter. » et les Réglages ouverts
- Quand l'utilisateur choisit le raccourci de dictée « F5 » dans les Réglages
- Alors l'accueil dit « Tout est prêt : pressez F5 pour dicter. » en 2 s au plus, sans être fermé ni rouvert
- Niveau : 2 (cas d'usage, faux d'interface, horloge de test)
- Test : ✅ crates/application/tests/accueil/conclure.rs, crates/application/tests/regler/deja_autorise.rs

##### accueil.conclure.raccourci-le-plus-long
- Étant donné le raccourci de dictée « ⌃⌥⇧⌘F5 » et les deux autorisations accordées
- Quand l'utilisateur choisit « Accueil » dans le menu de l'icône
- Alors l'accueil dit « Tout est prêt : pressez ⌃⌥⇧⌘F5 pour dicter. »
- Niveau : 2 (cas d'usage, faux d'interface)
- Test : ✅ crates/application/tests/accueil/conclure.rs, crates/domain/tests/accueil/vue.rs, crates/macos/tests/presentation/accueil_vue.rs

##### accueil.conclure.raccourci-du-fichier-refuse
- Étant donné un fichier des réglages qui contient le raccourci de dictée « ⌘Espace », actif dans le faux catalogue des raccourcis de macOS, et les deux autorisations accordées
- Quand l'utilisateur choisit « Accueil » dans le menu de l'icône
- Alors l'accueil dit « Tout est prêt : tapotez ⌘ droite pour dicter. » : la conclusion montre le raccourci de dictée en vigueur, jamais celui refusé
- Niveau : 2 (cas d'usage, faux fichier des réglages, faux catalogue des raccourcis de macOS, faux d'interface)
- Test : ✅ crates/application/tests/accueil/conclure.rs, crates/application/tests/regler/deja_autorise.rs

##### accueil.conclure.raccourci-en-attente
- Étant donné les deux autorisations accordées, le raccourci de dictée « ⌘ droite », l'accueil ouvert et le contrôle « Raccourci » des Réglages en attente d'un geste
- Quand l'accueil s'affiche pendant l'attente
- Alors l'accueil dit « Tout est prêt : tapotez ⌘ droite pour dicter. » : l'attente d'un geste ne change pas le raccourci de dictée montré
- Niveau : 2 (cas d'usage, faux d'interface)
- Test : ✅ crates/application/tests/accueil/conclure.rs

##### accueil.conclure.ferme-par-l-utilisateur
- Étant donné l'accueil ouvert qui dit « Tout est prêt : tapotez ⌘ droite pour dicter. »
- Quand l'utilisateur le ferme, puis l'horloge de test avance de 60 s
- Alors l'accueil reste fermé : le port d'affichage ne reçoit aucune demande d'ouverture de l'accueil
- Niveau : 2 (cas d'usage, faux d'interface, horloge de test)
- Test : ✅ crates/application/tests/accueil/conclure.rs, crates/macos/tests/appkit/accueil.rs

##### accueil.conclure.pret-meme-si-l-ecoute-du-clavier-echoue
- Étant donné l'accueil ouvert, l'autorisation micro accordée, l'autorisation accessibilité non accordée et une fausse écoute du clavier dont les deux premières mises en route échouent
- Quand l'autorisation accessibilité devient accordée
- Alors l'accueil dit « Tout est prêt : tapotez ⌘ droite pour dicter. » en 2 s au plus, sans attendre que l'écoute du clavier soit en route : la conclusion dépend des seules autorisations
- Et aucun message ne s'affiche dans l'accueil, la mise en route est refaite 1 s puis 2 s après le premier échec, et la troisième réussit
- Niveau : 2 (cas d'usage, faux état des autorisations qui change, fausse écoute du clavier, faux d'interface, horloge de test)
- Test : ✅ crates/application/tests/accueil/conclure.rs, crates/domain/tests/accueil/suivi.rs

### interface.parler-la-langue-du-mac
Le système doit afficher l'interface dans la langue du Mac si c'est l'allemand, l'anglais, l'espagnol, le français, l'italien ou le portugais du Brésil, et en anglais sinon.

#### Critères d'acceptation

##### interface.parler-la-langue-du-mac.italien
- Étant donné un Mac dont la langue préférée est `it-IT`
- Quand la langue de l'interface est choisie au lancement
- Alors la langue de l'interface retenue est `it`
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/langue_de_l_interface/choix.rs

##### interface.parler-la-langue-du-mac.japonais
- Étant donné un Mac dont la langue préférée est `ja-JP`
- Quand la langue de l'interface est choisie au lancement
- Alors la langue de l'interface retenue est `en`
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/langue_de_l_interface/choix.rs

##### interface.parler-la-langue-du-mac.portugais-du-bresil
- Étant donné un Mac dont la langue préférée est `pt-BR`
- Quand la langue de l'interface est choisie au lancement
- Alors la langue de l'interface retenue est `pt-BR`
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/langue_de_l_interface/choix.rs

##### interface.parler-la-langue-du-mac.portugais-du-portugal
- Étant donné un Mac dont la langue préférée est `pt-PT`
- Quand la langue de l'interface est choisie au lancement
- Alors la langue de l'interface retenue est `pt-BR`
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/langue_de_l_interface/choix.rs

##### interface.parler-la-langue-du-mac.variante
- Étant donné un Mac dont la langue préférée est `fr-CA`
- Quand la langue de l'interface est choisie au lancement
- Alors la langue de l'interface retenue est `fr`
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/langue_de_l_interface/choix.rs

##### interface.parler-la-langue-du-mac.premiere-des-six
- Étant donné les langues préférées du Mac `ja-JP`, puis `it-IT`, puis `de-DE`
- Quand la langue de l'interface est choisie au lancement
- Alors la langue de l'interface retenue est `it`
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/langue_de_l_interface/choix.rs

##### interface.parler-la-langue-du-mac.menu-en-italien
- Étant donné l'application construite lancée avec la langue préférée `it-IT` et aucune dictée en cours
- Quand l'utilisateur ouvre le menu de l'icône
- Alors le premier élément du menu, lu par l'accessibilité, est « Avvia dettatura »
- Niveau : 4 (bout en bout, menu lu par l'accessibilité)
- Test : ✅ crates/infrastructure/tests/mac/menu.rs

##### interface.parler-la-langue-du-mac.anglais-du-mac
- Étant donné les langues préférées du Mac `en-GB`, puis `fr-FR`
- Quand la langue de l'interface est choisie au lancement
- Alors la langue de l'interface retenue est `en` : l'anglais choisi par l'utilisateur compte comme les cinq autres
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/langue_de_l_interface/choix.rs

##### interface.parler-la-langue-du-mac.aucune-langue
- Étant donné une liste vide de langues préférées du Mac
- Quand la langue de l'interface est choisie au lancement
- Alors la langue de l'interface retenue est `en`
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/langue_de_l_interface/choix.rs

##### interface.parler-la-langue-du-mac.identifiant-illisible
- Étant donné les langues préférées du Mac `` (vide), puis `??`, puis `es-ES`
- Quand la langue de l'interface est choisie au lancement
- Alors la langue de l'interface retenue est `es` : un identifiant illisible est ignoré, sans erreur
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/langue_de_l_interface/choix.rs

##### interface.parler-la-langue-du-mac.seulement-illisibles
- Étant donné les seules langues préférées du Mac `` (vide) et `???`
- Quand la langue de l'interface est choisie au lancement
- Alors la langue de l'interface retenue est `en`
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/langue_de_l_interface/choix.rs

##### interface.parler-la-langue-du-mac.portugais-seul
- Étant donné un Mac dont la langue préférée est `pt`
- Quand la langue de l'interface est choisie au lancement
- Alors la langue de l'interface retenue est `pt-BR`
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/langue_de_l_interface/choix.rs

##### interface.parler-la-langue-du-mac.ecriture-et-region
- Étant donné les langues préférées du Mac `zh-Hans-CN`, puis `es-419`
- Quand la langue de l'interface est choisie au lancement
- Alors la langue de l'interface retenue est `es` : une langue hors des six est sautée, même avec une écriture (`Hans`), et une région numérique (`419`) garde sa langue
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/langue_de_l_interface/choix.rs

##### interface.parler-la-langue-du-mac.ancien-format
- Étant donné un Mac dont la langue préférée est `PT_br` (soulignement, casse inhabituelle)
- Quand la langue de l'interface est choisie au lancement
- Alors la langue de l'interface retenue est `pt-BR`
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/langue_de_l_interface/choix.rs

##### interface.parler-la-langue-du-mac.espace-finale
- Étant donné un Mac dont la langue préférée est `it-IT ` (avec une espace finale)
- Quand la langue de l'interface est choisie au lancement
- Alors la langue de l'interface retenue est `it` : les espaces autour de l'identifiant sont ignorées
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/langue_de_l_interface/choix.rs, crates/domain/tests/langue_de_l_interface/proprietes.rs

##### interface.parler-la-langue-du-mac.menu-dans-les-six-langues
- Étant donné chacune des six langues de l'interface
- Quand les textes du menu de l'icône sont lus dans son catalogue
- Alors « Démarrer la dictée », « Arrêter la dictée », « Réglages… », « Accueil » et « Quitter » y ont chacun un texte non vide, sans espace au début ni à la fin
- Et le texte de « Réglages… » finit par des points de suspension (`…`, un seul caractère) et celui de « Accueil » n'en a pas
- Et le texte de « Accueil » est celui du titre de la fenêtre de l'accueil dans la même langue : « Willkommen », « Welcome », « Bienvenida », « Accueil », « Benvenuto », « Boas-vindas »
- Et les cinq textes du menu sont distincts
- Niveau : 1 (catalogues des textes)
- Test : ✅ crates/macos/tests/presentation/textes.rs

##### interface.parler-la-langue-du-mac.menu-en-anglais-a-defaut
- Étant donné l'application construite lancée avec la langue préférée `ja-JP` et aucune dictée en cours
- Quand l'utilisateur ouvre le menu de l'icône
- Alors le premier élément du menu, lu par l'accessibilité, est « Start Dictation »
- Niveau : 4 (bout en bout, menu lu par l'accessibilité)
- Test : ✅ crates/infrastructure/tests/mac/menu.rs

##### interface.parler-la-langue-du-mac.accueil-dans-les-six-langues
- Étant donné chacune des six langues de l'interface
- Quand les textes de l'accueil sont lus dans son catalogue
- Alors le titre de la fenêtre (« Accueil »), le titre « Bienvenue dans MALOREAN_VOX », les quatre phrases d'état des autorisations, les trois boutons (« Autoriser le micro », « Ouvrir les réglages du micro », « Ouvrir les réglages d'accessibilité »), le message « Nouvelle version : désactivez puis réactivez MALOREAN_VOX dans Accessibilité. », les deux phrases de conclusion y ont chacun un texte non vide, sans espace au début ni à la fin
- Et chacune des deux phrases de conclusion contient exactement une fois la place du raccourci de dictée, et le nom MALOREAN_VOX figure tel quel, non traduit, dans le titre et le message de nouvelle version
- Et les trois boutons de l'accueil ont trois textes différents
- Et le titre de la fenêtre est « Willkommen » en allemand, « Welcome » en anglais, « Bienvenida » en espagnol, « Accueil » en français, « Benvenuto » en italien et « Boas-vindas » en portugais du Brésil
- Niveau : 1 (catalogues des textes)
- Test : ✅ crates/macos/tests/presentation/accueil.rs

##### interface.parler-la-langue-du-mac.conclusion-avec-le-raccourci
- Étant donné chacune des six langues de l'interface et le raccourci de dictée « ⌃⌥⇧⌘F5 »
- Quand la conclusion de l'accueil est formée
- Alors elle contient « ⌃⌥⇧⌘F5 » exactement une fois, tel quel, et aucune marque de paramètre (`%@`, `{}`) n'y reste
- Niveau : 1 (catalogues des textes)
- Test : ✅ crates/macos/tests/presentation/accueil_vue.rs

##### interface.parler-la-langue-du-mac.accueil-en-italien
- Étant donné l'application construite lancée avec la langue préférée `it-IT` et les deux autorisations accordées
- Quand l'utilisateur choisit « Accueil » dans le menu de l'icône, puis ouvre les Réglages par « Réglages… »
- Alors la fenêtre a le titre « Benvenuto », et elle montre, lus par l'accessibilité, le titre « Benvenuto in MALOREAN_VOX » et la conclusion « Tutto pronto: premi brevemente ⌘ destro per dettare. »
- Et le raccourci de dictée de cette conclusion (« ⌘ destro ») est exactement le libellé du contrôle « Raccourci » lu dans les Réglages en italien
- Niveau : 4 (bout en bout, Réglages et accueil lus par l'accessibilité)
- Test : ✅ crates/infrastructure/tests/mac/accueil.rs

##### interface.parler-la-langue-du-mac.conclusion-comme-les-reglages
- Étant donné chacune des six langues de l'interface, et un raccourci de dictée par essai : « ⌘ droite » (par défaut), « ⌥ gauche », « F5 », « ⌃⌥⇧⌘F5 »
- Quand la conclusion de l'accueil est formée
- Alors elle contient exactement une fois le libellé que montre le contrôle « Raccourci » des Réglages dans cette langue pour ce raccourci de dictée
- Et avec le raccourci par défaut, la conclusion est « All set: tap Right ⌘ to dictate. » en anglais et « Tutto pronto: premi brevemente ⌘ destro per dettare. » en italien
- Niveau : 1 (catalogues des textes, mise en forme du raccourci)
- Test : ✅ crates/macos/tests/presentation/accueil_vue.rs

## Règles de l'ontologie appliquées

Aucune.
