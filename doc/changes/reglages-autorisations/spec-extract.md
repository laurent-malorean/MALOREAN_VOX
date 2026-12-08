<!-- Généré par toolbox-checks à partir de doc/specs/ et doc/ontology/ — ne pas modifier.
     Régénérer : python3 tools/toolbox-checks/toolbox_checks.py extract -->

# Extrait de spécification — reglages-autorisations

## Exigences

### reglages.rouvrir-l-accueil
Quand l'utilisateur choisit « Ouvrir l'accueil » dans les Réglages, le système doit ouvrir l'accueil.

#### Critères d'acceptation

##### reglages.rouvrir-l-accueil.bouton
- Étant donné les Réglages ouverts
- Quand l'utilisateur choisit « Ouvrir l'accueil »
- Alors l'accueil s'ouvre
- Niveau : 2 (cas d'usage)
- Test : ✅ crates/application/tests/accueil/rouvrir.rs, crates/application/tests/dicter/reglages.rs

##### reglages.rouvrir-l-accueil.pendant-la-dictee
- Étant donné les Réglages ouverts et une dictée en écoute
- Quand l'utilisateur choisit « Ouvrir l'accueil »
- Alors le port d'affichage reçoit une seule demande d'ouverture de l'accueil, et la dictée reste en écoute : rien n'est écrit et le faux moteur de dictée ne reçoit aucun ordre d'arrêt
- Niveau : 2 (cas d'usage, faux affichage, faux moteur)
- Test : ✅ crates/application/tests/accueil/rouvrir.rs, crates/application/tests/dicter/reglages.rs

##### reglages.rouvrir-l-accueil.double-clic
- Étant donné les Réglages ouverts et l'accueil fermé
- Quand l'utilisateur clique deux fois de suite, à 100 ms d'intervalle, sur « Ouvrir l'accueil »
- Alors une seule fenêtre d'accueil est ouverte
- Niveau : 4 (bout en bout, fenêtres lues par l'accessibilité ; prouvé avec la fonction Accueil)
- Test : ✅ crates/infrastructure/tests/mac/accueil.rs, crates/macos/tests/appkit/accueil.rs

##### reglages.rouvrir-l-accueil.deja-ouvert
- Étant donné l'application construite lancée avec les deux autorisations accordées, l'accueil ouvert depuis les Réglages, puis caché derrière la fenêtre d'une autre application au premier plan
- Quand l'utilisateur ramène les Réglages au premier plan par « Réglages… » et choisit de nouveau « Ouvrir l'accueil »
- Alors MALOREAN_VOX est au premier plan avec la fenêtre « Accueil » devant, une seule fenêtre d'accueil est ouverte, et la fenêtre « Réglages » reste ouverte
- Niveau : 4 (bout en bout, fenêtres lues par l'accessibilité)
- Test : ✅ crates/infrastructure/tests/mac/accueil.rs, crates/macos/tests/appkit/accueil.rs

##### reglages.rouvrir-l-accueil.au-clavier
- Étant donné l'application construite lancée avec les deux autorisations accordées, les Réglages ouverts au premier plan et l'accueil fermé
- Quand l'utilisateur presse Tab jusqu'au bouton « Ouvrir l'accueil », puis Espace
- Alors une fenêtre « Accueil » s'ouvre devant les Réglages, la fenêtre « Réglages » reste ouverte et aucun réglage ne change
- Niveau : 4 (bout en bout, fenêtres lues par l'accessibilité, événements simulés)
- Test : ✅ crates/infrastructure/tests/mac/accueil.rs

##### reglages.rouvrir-l-accueil.pendant-l-attente-d-un-geste
- Étant donné les Réglages ouverts, le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur clique sur « Ouvrir l'accueil »
- Alors l'attente d'un geste prend fin sans changer le raccourci de dictée (« ⌘ droite », aucun message), et l'accueil s'ouvre
- Niveau : 2 (cas d'usage, faux d'interface)
- Test : ✅ crates/application/tests/accueil/rouvrir.rs, crates/application/tests/surveiller/mise_en_route.rs

##### reglages.rouvrir-l-accueil.sans-autorisation
- Étant donné les Réglages ouverts, l'autorisation micro jamais demandée et l'autorisation accessibilité non accordée, l'accueil fermé par l'utilisateur après le lancement
- Quand l'utilisateur choisit « Ouvrir l'accueil »
- Alors l'accueil s'ouvre et montre les deux autorisations non accordées avec les boutons « Autoriser le micro » et « Ouvrir les réglages d'accessibilité », et aucune demande d'accès au micro n'est faite par ce choix
- Niveau : 2 (cas d'usage, faux état des autorisations, faux service des autorisations, faux d'interface)
- Test : ✅ crates/application/tests/accueil/rouvrir.rs

##### reglages.rouvrir-l-accueil.nouvelle-version-rouverte
- Étant donné un fichier des réglages qui garde « déjà autorisé », l'autorisation accessibilité non accordée, l'accueil ouvert au lancement avec le message « Nouvelle version : désactivez puis réactivez MALOREAN_VOX dans Accessibilité. », puis fermé par l'utilisateur
- Quand l'utilisateur choisit « Ouvrir l'accueil » dans les Réglages
- Alors l'accueil montre de nouveau ce message, tant que l'autorisation accessibilité n'est pas accordée
- Niveau : 2 (cas d'usage, faux fichier des réglages, faux état des autorisations, faux d'interface)
- Test : ✅ crates/application/tests/accueil/rouvrir.rs

### menu.proposer
Le système doit proposer dans le menu de l'icône « Démarrer la dictée » (ou « Arrêter la dictée » pendant une dictée), « Réglages… » et « Quitter ».

#### Critères d'acceptation

##### menu.proposer.repos
- Étant donné aucune dictée en cours
- Quand l'utilisateur ouvre le menu de l'icône
- Alors il voit « Démarrer la dictée », « Réglages… » et « Quitter »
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
- Alors le menu, lu par l'accessibilité, contient exactement, dans cet ordre : « Démarrer la dictée », un séparateur, « Réglages… », un séparateur, « Quitter »
- Et aucun élément n'a d'équivalent clavier
- Niveau : 4 (bout en bout, menu lu par l'accessibilité)
- Test : ✅ crates/infrastructure/tests/mac/menu.rs

##### menu.proposer.pendant-la-dictee
- Étant donné une dictée en écoute
- Quand l'utilisateur ouvre le menu de l'icône
- Alors le menu contient, dans cet ordre, « Arrêter la dictée », « Réglages… » et « Quitter » : seul le premier élément a changé, à la même place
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
- Et la fausse icône reste dans l'état « repos », et le faux menu propose toujours « Démarrer la dictée », « Réglages… » et « Quitter »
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
- Alors la fenêtre « Réglages », lue par l'accessibilité, contient les contrôles nommés « Raccourci », « Rétablir le raccourci par défaut », « Langue de dictée », « Micro », « Essai de la dictée », « Bips au début et à la fin de la dictée », « Lancer à l'ouverture de session » et « Ouvrir l'accueil »
- Niveau : 4 (bout en bout, Réglages lus par l'accessibilité)
- Test : ✅ crates/infrastructure/tests/mac/reglages.rs

##### reglages.appliquer.enregistrement-entier
- Étant donné un fichier des réglages avec les bips désactivés
- Quand l'utilisateur active les bips et que l'application est arrêtée brutalement à chaque étape possible de l'enregistrement, puis relancée
- Alors à chaque relance le fichier des réglages est lisible et entier, avec les bips soit désactivés (ancien fichier) soit activés (nouveau fichier)
- Et aucun fichier n'est mis de côté
- Niveau : 3 (adaptateur : fichier des réglages, arrêt brutal simulé)
- Test : ✅ crates/infrastructure/tests/reglages/enregistrer.rs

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

## Règles de l'ontologie appliquées

Aucune.
