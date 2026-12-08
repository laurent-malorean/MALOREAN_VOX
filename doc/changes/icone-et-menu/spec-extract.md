<!-- Généré par toolbox-checks à partir de doc/specs/ et doc/ontology/ — ne pas modifier.
     Régénérer : python3 tools/toolbox-checks/toolbox_checks.py extract -->

# Extrait de spécification — icone-et-menu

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
