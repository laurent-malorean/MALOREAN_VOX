# Spécification — Accueil, Réglages et menu de l'icône

État : **validé par l'utilisateur** (07/12/2026).

## Objet
Guider l'utilisateur pour accorder les autorisations, lui laisser régler la dictée, et donner accès à tout par l'icône de la barre des menus.

## Concepts utilisés
Accueil, Autorisation, Nouvelle version, Message, Réglages, Langue de dictée, Moteur de dictée, Micro, Bip, Lancement à l'ouverture de session, Raccourci de dictée, Icône de la barre des menus, Menu de l'icône, Langue de l'interface.

## Couverture
148 critères, 120 testés, 28 sans test.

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
- Étant donné les Réglages de MALOREAN_VOX au premier plan, les bips et le lancement à l'ouverture de session décochés, et le focus sur un contrôle qui n'est pas un champ de texte : un cas par essai, la case « Bips au début et à la fin de la dictée », la case « Lancer à l'ouverture de session », le bouton « Rétablir le raccourci par défaut » avec le raccourci de dictée « ⌘ droite », le menu « Langue de dictée », le menu « Micro », le bouton « Ouvrir l'accueil »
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

### reglages.choisir-la-langue-de-dictee
Règle appliquée : ontologie › langue-de-dictee.fixe-pendant-la-dictee

Le système doit proposer comme langue de dictée les langues que macOS sait transcrire, la langue du Mac par défaut.

#### Critères d'acceptation

##### reglages.choisir-la-langue-de-dictee.defaut
- Étant donné la langue préférée du Mac `fr-FR` et aucun choix de l'utilisateur
- Quand l'utilisateur ouvre les Réglages
- Alors la langue de dictée est « Français (France) »
- Niveau : 2 (cas d'usage)
- Test : ✅ crates/application/tests/regler/langue.rs

##### reglages.choisir-la-langue-de-dictee.liste
- Étant donné un faux catalogue des langues de dictée qui sait transcrire exactement `fr-FR`, `de-DE` et `en-US`
- Quand l'utilisateur ouvre la liste des langues de dictée dans les Réglages
- Alors la liste proposée contient exactement `fr-FR`, `de-DE` et `en-US`, ni plus ni moins
- Niveau : 2 (cas d'usage, faux catalogue des langues de dictée, faux d'interface)
- Test : ✅ crates/application/tests/regler/langue.rs

##### reglages.choisir-la-langue-de-dictee.ordre-alphabetique
- Étant donné un faux catalogue des langues de dictée qui rend, dans cet ordre, `fr-FR`, `en-US` et `de-DE`
- Quand l'utilisateur ouvre la liste des langues de dictée dans les Réglages
- Alors la liste montre, dans cet ordre, « Deutsch (Deutschland) », « English (United States) » et « Français (France) »
- Niveau : 2 (cas d'usage, faux catalogue des langues de dictée, faux d'interface)
- Test : ✅ crates/application/tests/regler/langue.rs

##### reglages.choisir-la-langue-de-dictee.catalogue-de-macos
- Étant donné les langues que macOS sait transcrire sur ce Mac, lues directement auprès de macOS par le test
- Quand le catalogue des langues de dictée de l'application est interrogé
- Alors il rend exactement ces langues, ni plus ni moins
- Niveau : 3 (adaptateur : vrai catalogue des langues de dictée de macOS)
- Test : ✅ crates/infrastructure/tests/moteur/langues.rs

##### reglages.choisir-la-langue-de-dictee.transmise-au-moteur
- Étant donné la langue de dictée `en-US` choisie dans les Réglages
- Quand une dictée démarre
- Alors le faux moteur de dictée reçoit la langue de dictée `en-US`
- Niveau : 2 (cas d'usage, faux moteur)
- Test : ✅ crates/application/tests/dicter/reglages.rs

##### reglages.choisir-la-langue-de-dictee.variante
- Étant donné macOS qui sait transcrire `fr-FR`, `de-DE` et `en-US`, la seule langue préférée du Mac `fr-BE`, et aucun choix de l'utilisateur
- Quand l'utilisateur ouvre les Réglages
- Alors la langue de dictée est `fr-FR`
- Niveau : 2 (cas d'usage, faux catalogue des langues de dictée)
- Test : ✅ crates/application/tests/regler/langue.rs

##### reglages.choisir-la-langue-de-dictee.pendant-la-dictee
- Étant donné une dictée en cours avec la langue de dictée `fr-FR`
- Quand l'utilisateur choisit la langue de dictée `en-US`
- Alors la dictée en cours reste en `fr-FR` et la suivante sera en `en-US`
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/dictee/langue.rs

##### reglages.choisir-la-langue-de-dictee.choix-garde
- Étant donné la langue de dictée « English (United States) » choisie par l'utilisateur sur un Mac dont la langue préférée est `fr-FR`
- Quand la langue du Mac passe à l'allemand et que l'application se relance
- Alors la langue de dictée est toujours « English (United States) »
- Niveau : 2 (cas d'usage)
- Test : ✅ crates/application/tests/regler/langue.rs

##### reglages.choisir-la-langue-de-dictee.premiere-langue-transcrite
- Étant donné macOS qui sait transcrire `fr-FR`, `de-DE` et `en-US`, les langues préférées du Mac « breton » puis « allemand (Allemagne) », et aucun choix de l'utilisateur
- Quand l'utilisateur ouvre les Réglages
- Alors la langue de dictée est `de-DE`
- Niveau : 2 (cas d'usage, faux catalogue des langues de dictée)
- Test : ✅ crates/application/tests/regler/langue.rs

##### reglages.choisir-la-langue-de-dictee.anglais-a-defaut
- Étant donné macOS qui sait transcrire `fr-FR`, `de-DE` et `en-US`, la seule langue préférée du Mac « breton », et aucun choix de l'utilisateur
- Quand l'utilisateur ouvre les Réglages
- Alors la langue de dictée est `en-US`
- Niveau : 2 (cas d'usage, faux catalogue des langues de dictée)
- Test : ✅ crates/application/tests/regler/langue.rs

##### reglages.choisir-la-langue-de-dictee.choix-plus-transcrit
- Étant donné la langue de dictée `it-IT` enregistrée dans le fichier des réglages, la langue préférée du Mac `fr-FR`, et un faux catalogue des langues de dictée qui sait transcrire exactement `fr-FR`, `de-DE` et `en-US`
- Quand l'utilisateur ouvre les Réglages, puis démarre une dictée
- Alors la langue de dictée affichée est « Français (France) » et le faux moteur de dictée reçoit `fr-FR`
- Et le fichier des réglages n'est pas mis de côté
- Niveau : 2 (cas d'usage, faux catalogue des langues de dictée, faux moteur)
- Test : ✅ crates/application/tests/dicter/reglages.rs

##### reglages.choisir-la-langue-de-dictee.choix-plus-transcrit-garde
- Étant donné la langue de dictée `it-IT` enregistrée, que le faux catalogue des langues de dictée ne sait pas transcrire au lancement
- Quand l'utilisateur active seulement les bips, puis l'application se relance avec un faux catalogue qui sait de nouveau transcrire `it-IT`
- Alors la langue de dictée est `it-IT` : un choix de l'utilisateur n'est jamais remplacé par un défaut dans le fichier des réglages
- Niveau : 2 (cas d'usage, faux catalogue des langues de dictée) et 3 (adaptateur : fichier des réglages)
- Test : ✅ crates/application/tests/regler/langue.rs, crates/infrastructure/tests/reglages/enregistrer.rs

##### reglages.choisir-la-langue-de-dictee.identifiant-casse-differente
- Étant donné un fichier des réglages lisible qui contient les bips activés et la langue de dictée `en-us` (casse différente de `en-US`), la langue préférée du Mac `fr-FR`, et macOS qui sait transcrire `fr-FR` et `en-US`
- Quand l'application se lance
- Alors la langue de dictée utilisée est `fr-FR` (l'identifiant d'une langue de dictée se compare exactement), les bips sont activés et le fichier n'est pas mis de côté
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/reglages/lecture.rs

##### reglages.choisir-la-langue-de-dictee.catalogue-vide
- Étant donné un faux catalogue des langues de dictée vide (macOS ne sait transcrire aucune langue) et la langue préférée du Mac `fr-FR`
- Quand l'utilisateur ouvre les Réglages, puis la liste des langues de dictée
- Alors la langue de dictée est « English (United States) », seule dans la liste, et les Réglages s'ouvrent sans erreur
- Niveau : 2 (cas d'usage, faux catalogue des langues de dictée, faux d'interface)
- Test : ✅ crates/application/tests/regler/langue.rs

### reglages.choisir-le-micro
Le système doit proposer les micros branchés, celui de macOS par défaut.

#### Critères d'acceptation

##### reglages.choisir-le-micro.liste
- Étant donné un faux catalogue des micros qui contient exactement deux micros branchés : « Micro USB » (identifiant `micro-usb-1`) et « Casque Bluetooth » (identifiant `casque-bt-1`), et aucun choix de l'utilisateur
- Quand l'utilisateur ouvre les Réglages
- Alors la liste propose exactement « Micro de macOS », choisi par défaut, « Micro USB » et « Casque Bluetooth »
- Niveau : 2 (cas d'usage, faux catalogue des micros)
- Test : ✅ crates/application/tests/regler/micros.rs

##### reglages.choisir-le-micro.choisi-debranche
- Étant donné le micro « Micro USB » choisi dans les Réglages, puis débranché
- Quand l'utilisateur ouvre les Réglages
- Alors le micro choisi affiché est « Micro USB (débranché) »
- Et une dictée qui démarre ne transmet aucun identifiant de micro au faux moteur de dictée, qui ouvrira le micro par défaut de macOS
- Niveau : 2 (cas d'usage, faux catalogue des micros, faux moteur)
- Test : ✅ crates/application/tests/dicter/reglages.rs, crates/application/tests/regler/micros.rs

##### reglages.choisir-le-micro.choisi-branche
- Étant donné un faux catalogue des micros qui contient « Micro USB », d'identifiant `micro-usb-1`, branché, et ce micro choisi dans les Réglages
- Quand une dictée démarre
- Alors le faux moteur de dictée reçoit l'identifiant de micro `micro-usb-1`
- Niveau : 2 (cas d'usage, faux catalogue des micros, faux moteur)
- Test : ✅ crates/application/tests/dicter/reglages.rs

##### reglages.choisir-le-micro.micro-ouvert-par-le-moteur
- Étant donné l'identifiant de l'appareil d'entrée par défaut du Mac de test, lu auprès de macOS par le test
- Quand le programme du moteur de dictée démarre avec cet identifiant de micro
- Alors il ouvre ce micro et rapporte, par l'événement « micro ouvert », exactement cet identifiant
- Niveau : 3 (adaptateur : programme Swift, appareil d'entrée par défaut du Mac de test choisi explicitement par son identifiant, aucun second micro requis)
- Test : ✅ crates/infrastructure/tests/mac/micro.rs

##### reglages.choisir-le-micro.micro-de-macos-ouvert-par-le-moteur
- Étant donné l'identifiant de l'appareil d'entrée par défaut du Mac de test, lu auprès de macOS par le test
- Quand le programme du moteur de dictée démarre sans identifiant de micro
- Alors il ouvre le micro par défaut de macOS et rapporte, par l'événement « micro ouvert », exactement cet identifiant
- Niveau : 3 (adaptateur : programme Swift, aucun second micro requis)
- Test : ✅ crates/infrastructure/tests/mac/micro.rs

##### reglages.choisir-le-micro.aucun-micro-branche
- Étant donné un faux catalogue des micros vide
- Quand l'utilisateur ouvre la liste des micros dans les Réglages
- Alors la liste propose exactement « Micro de macOS », choisi
- Niveau : 2 (cas d'usage, faux catalogue des micros)
- Test : ✅ crates/application/tests/regler/micros.rs

##### reglages.choisir-le-micro.noms-identiques
- Étant donné un faux catalogue des micros qui contient, dans cet ordre, deux micros nommés « Micro USB », d'identifiants `micro-usb-1` et `micro-usb-2`
- Quand l'utilisateur ouvre la liste des micros, choisit le second, puis démarre une dictée
- Alors la liste propose « Micro de macOS », « Micro USB » et « Micro USB (2) », trois noms distincts
- Et le faux moteur de dictée reçoit l'identifiant de micro `micro-usb-2`
- Niveau : 2 (cas d'usage, faux catalogue des micros, faux moteur)
- Test : ✅ crates/application/tests/dicter/reglages.rs, crates/application/tests/regler/micros.rs

##### reglages.choisir-le-micro.nom-unicode
- Étant donné un faux catalogue des micros qui contient « Micro de Léa 🎙 », d'identifiant `micro-lea`
- Quand l'utilisateur ouvre la liste des micros
- Alors la liste propose « Micro de Léa 🎙 », exactement
- Niveau : 2 (cas d'usage, faux catalogue des micros)
- Test : ✅ crates/application/tests/regler/micros.rs

##### reglages.choisir-le-micro.rebranche
- Étant donné le micro « Micro USB », d'identifiant `micro-usb-1`, choisi dans les Réglages, débranché puis rebranché
- Quand l'utilisateur ouvre les Réglages, puis démarre une dictée
- Alors le micro choisi affiché est « Micro USB », sans mention « (débranché) », et le faux moteur de dictée reçoit l'identifiant de micro `micro-usb-1`
- Niveau : 2 (cas d'usage, faux catalogue des micros, faux moteur)
- Test : ✅ crates/application/tests/dicter/reglages.rs, crates/application/tests/regler/micros.rs

##### reglages.choisir-le-micro.debranche-pendant-la-dictee
- Étant donné le micro « Micro USB », d'identifiant `micro-usb-1`, choisi, et une dictée en écoute avec ce micro, avec le texte fixé « Bonjour. »
- Quand le micro est débranché : le faux catalogue ne le contient plus et le faux moteur de dictée envoie l'événement « échec »
- Alors « Bonjour. » est écrit et le message « La dictée s'est arrêtée. » apparaît dans le panneau d'écoute
- Et la dictée suivante ne transmet aucun identifiant de micro au faux moteur de dictée, et les Réglages montrent « Micro USB (débranché) »
- Niveau : 2 (cas d'usage, faux catalogue des micros, faux moteur)
- Test : ✅ crates/application/tests/dicter/reglages.rs

##### reglages.choisir-le-micro.change-pendant-la-dictee
- Étant donné le micro de macOS, un faux catalogue qui contient « Micro USB » (identifiant `micro-usb-1`), et une dictée en écoute
- Quand l'utilisateur choisit « Micro USB » dans les Réglages
- Alors la dictée en cours continue sans être relancée : le faux moteur de dictée n'a été lancé qu'une fois, sans identifiant de micro
- Et la dictée suivante transmet l'identifiant de micro `micro-usb-1`
- Niveau : 2 (cas d'usage, faux catalogue des micros, faux moteur)
- Test : ✅ crates/application/tests/dicter/reglages.rs

##### reglages.choisir-le-micro.liste-relue-a-l-ouverture
- Étant donné les Réglages ouverts et un faux catalogue des micros vide
- Quand « Casque Bluetooth » est branché (ajouté au faux catalogue), puis l'utilisateur ouvre la liste des micros
- Alors la liste propose « Micro de macOS » et « Casque Bluetooth » : la liste est relue à chaque ouverture
- Niveau : 2 (cas d'usage, faux catalogue des micros, faux d'interface)
- Test : ✅ crates/application/tests/regler/micros.rs

##### reglages.choisir-le-micro.retour-au-micro-de-macos
- Étant donné « Micro USB », d'identifiant `micro-usb-1`, branché et choisi
- Quand l'utilisateur choisit « Micro de macOS », relance l'application, puis démarre une dictée
- Alors le micro affiché est « Micro de macOS » et le faux moteur de dictée ne reçoit aucun identifiant de micro, alors que « Micro USB » est toujours branché
- Niveau : 2 (cas d'usage, faux catalogue des micros, faux moteur) et 3 (adaptateur : fichier des réglages)
- Test : ✅ crates/application/tests/dicter/reglages.rs, crates/application/tests/regler/micros.rs, crates/infrastructure/tests/reglages/enregistrer.rs

### reglages.lancer-a-l-ouverture-de-session
Là où le lancement à l'ouverture de session est activé, le système doit démarrer l'application à l'ouverture de la session macOS.

#### Critères d'acceptation

##### reglages.lancer-a-l-ouverture-de-session.defaut
- Étant donné aucun fichier des réglages et un faux service de lancement qui dit l'application non inscrite
- Quand les Réglages s'ouvrent
- Alors la case « Lancer à l'ouverture de session » est décochée, sans message
- Et le service de lancement ne reçoit aucune demande d'inscription ni de retrait
- Niveau : 2 (cas d'usage, faux service de lancement)
- Test : ✅ crates/application/tests/lancer/etat.rs, crates/domain/tests/reglages/lancement.rs

##### reglages.lancer-a-l-ouverture-de-session.activer
- Étant donné « Lancer à l'ouverture de session » décoché
- Quand l'utilisateur le coche
- Alors l'application est inscrite auprès de macOS pour démarrer à l'ouverture de session
- Niveau : 2 (cas d'usage, faux service de lancement)
- Test : ✅ crates/application/tests/lancer/basculer.rs

##### reglages.lancer-a-l-ouverture-de-session.desactiver
- Étant donné « Lancer à l'ouverture de session » coché
- Quand l'utilisateur le décoche
- Alors l'application n'est plus inscrite auprès de macOS pour démarrer à l'ouverture de session
- Niveau : 2 (cas d'usage, faux service de lancement)
- Test : ✅ crates/application/tests/lancer/basculer.rs

##### reglages.lancer-a-l-ouverture-de-session.echec
- Étant donné « Lancer à l'ouverture de session » décoché et macOS qui refuse l'inscription
- Quand l'utilisateur le coche
- Alors la case revient décochée
- Et le message « Impossible d'activer le lancement à l'ouverture de session. » s'affiche sous la case « Lancer à l'ouverture de session »
- Niveau : 2 (cas d'usage, faux service de lancement qui refuse)
- Test : ✅ crates/application/tests/lancer/basculer.rs

##### reglages.lancer-a-l-ouverture-de-session.approbation-requise
- Étant donné « Lancer à l'ouverture de session » décoché et un faux service de lancement qui accepte l'inscription mais rend ensuite l'état « approbation demandée » (MALOREAN_VOX désactivé dans Réglages système › Général › Ouverture)
- Quand l'utilisateur coche la case
- Alors la case revient décochée
- Et le message « Impossible d'activer le lancement à l'ouverture de session. » s'affiche sous la case « Lancer à l'ouverture de session »
- Et aucune autre fenêtre ne s'ouvre (pas d'ouverture des Réglages système)
- Niveau : 2 (cas d'usage, faux service de lancement)
- Test : ✅ crates/application/tests/lancer/basculer.rs

##### reglages.lancer-a-l-ouverture-de-session.approbation-demandee-a-l-ouverture
- Étant donné un faux service de lancement qui rend l'état « approbation demandée »
- Quand l'utilisateur ouvre les Réglages
- Alors la case « Lancer à l'ouverture de session » est décochée, sans message
- Niveau : 2 (cas d'usage, faux service de lancement)
- Test : ✅ crates/application/tests/lancer/etat.rs

##### reglages.lancer-a-l-ouverture-de-session.echec-de-la-desactivation
- Étant donné « Lancer à l'ouverture de session » coché et macOS qui refuse de retirer l'inscription
- Quand l'utilisateur le décoche
- Alors la case revient cochée
- Et le message « Impossible de désactiver le lancement à l'ouverture de session. » s'affiche sous la case « Lancer à l'ouverture de session »
- Niveau : 2 (cas d'usage, faux service de lancement qui refuse)
- Test : ✅ crates/application/tests/lancer/basculer.rs

##### reglages.lancer-a-l-ouverture-de-session.message-efface
- Étant donné le message « Impossible d'activer le lancement à l'ouverture de session. » sous la case décochée, et macOS qui accepte désormais l'inscription
- Quand l'utilisateur coche la case
- Alors la case est cochée, l'application est inscrite, et le message disparaît
- Niveau : 2 (cas d'usage, faux service de lancement)
- Test : ✅ crates/application/tests/lancer/basculer.rs

##### reglages.lancer-a-l-ouverture-de-session.etat-reel
- Étant donné le lancement à l'ouverture de session activé dans les Réglages, puis l'application retirée par l'utilisateur dans les Réglages système (le faux service de lancement la dit non inscrite)
- Quand l'utilisateur ouvre les Réglages
- Alors la case « Lancer à l'ouverture de session » est décochée : elle montre l'état réel de l'inscription auprès de macOS
- Niveau : 2 (cas d'usage, faux service de lancement)
- Test : ✅ crates/application/tests/lancer/etat.rs

##### reglages.lancer-a-l-ouverture-de-session.fichier-sans-effet
- Étant donné un fichier des réglages lisible qui contient, en plus des bips activés, un champ de lancement à l'ouverture de session activé, et un faux service de lancement qui dit l'application non inscrite
- Quand l'application se lance, l'utilisateur ouvre les Réglages, puis active « Bips au début et à la fin de la dictée » de nouveau après les avoir désactivés
- Alors la case « Lancer à l'ouverture de session » est décochée : seul macOS dit l'état du lancement à l'ouverture de session
- Et le faux service de lancement n'a reçu aucune demande d'inscription
- Et le fichier réécrit garde ce champ tel quel, comme tout champ inconnu
- Niveau : 2 (cas d'usage, faux service de lancement) et 3 (adaptateur : fichier des réglages)
- Test : ✅ crates/application/tests/lancer/etat.rs, crates/infrastructure/tests/reglages/enregistrer.rs

##### reglages.lancer-a-l-ouverture-de-session.reponse-tardive
- Étant donné « Lancer à l'ouverture de session » décoché et un faux service de lancement qui accepte l'inscription mais ne répond qu'après 5 s
- Quand l'utilisateur coche la case, ferme les Réglages avant la réponse, puis les rouvre après la réponse
- Alors la case est cochée et aucun message n'est affiché
- Niveau : 2 (cas d'usage, faux service de lancement en retard, horloge de test)
- Test : ✅ crates/application/tests/lancer/basculer.rs

##### reglages.lancer-a-l-ouverture-de-session.deux-clics-rapides
- Étant donné « Lancer à l'ouverture de session » décoché
- Quand l'utilisateur coche puis décoche la case à 100 ms d'intervalle
- Alors la case est décochée, l'application n'est pas inscrite, et le faux service de lancement a reçu l'inscription puis le retrait, dans cet ordre
- Niveau : 2 (cas d'usage, faux service de lancement)
- Test : ✅ crates/application/tests/lancer/basculer.rs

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
- Test : ✅ crates/domain/tests/reglages/lecture.rs, crates/domain/tests/reglages/mise_de_cote.rs, crates/infrastructure/tests/reglages/lecture.rs

##### reglages.lire-un-fichier-illisible.vide
- Étant donné un fichier des réglages de 0 octet
- Quand l'application se lance
- Alors le fichier est mis de côté, non réécrit, et les valeurs par défaut s'appliquent
- Niveau : 1 (domaine) et 3 (adaptateur)
- Test : ✅ crates/domain/tests/reglages/lecture.rs, crates/infrastructure/tests/reglages/lecture.rs

##### reglages.lire-un-fichier-illisible.tronque
- Étant donné un fichier des réglages tronqué au milieu : `{"beeps": tru`
- Quand l'application se lance
- Alors le fichier est mis de côté, non réécrit, et les bips sont désactivés (valeur par défaut)
- Niveau : 1 (domaine) et 3 (adaptateur)
- Test : ✅ crates/domain/tests/reglages/lecture.rs, crates/infrastructure/tests/reglages/lecture.rs

##### reglages.lire-un-fichier-illisible.mis-de-cote-intact
- Étant donné un fichier des réglages illisible mis de côté au lancement
- Quand l'utilisateur active les bips dans les Réglages
- Alors le fichier mis de côté garde exactement son contenu d'origine, octet pour octet
- Niveau : 3 (adaptateur)
- Test : ✅ crates/infrastructure/tests/reglages/mise_de_cote.rs

##### reglages.lire-un-fichier-illisible.deux-fois
- Étant donné un premier fichier des réglages illisible déjà mis de côté sous le nom `reglages.illisible-20261207-140305`
- Quand un second fichier des réglages illisible, de contenu `{pas du json non plus`, est trouvé au lancement suivant, l'horloge de test au 08/12/2026 09:15:00
- Alors les deux fichiers sont gardés côte à côte, `reglages.illisible-20261207-140305` et `reglages.illisible-20261208-091500`, chacun avec son contenu d'origine
- Niveau : 3 (adaptateur)
- Test : ✅ crates/infrastructure/tests/reglages/mise_de_cote.rs

##### reglages.lire-un-fichier-illisible.valeur-absente
- Étant donné un fichier des réglages lisible qui ne contient que le choix « bips activés »
- Quand l'application se lance
- Alors les bips sont activés, les autres réglages ont leur valeur par défaut, et le fichier n'est pas mis de côté
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/reglages/lecture.rs

##### reglages.lire-un-fichier-illisible.valeur-invalide
- Étant donné un fichier des réglages lisible qui contient les bips activés, la langue de dictée `en-US` et le raccourci de dictée « Maj+A », refusé
- Quand l'application se lance
- Alors le raccourci de dictée est « ⌘ droite » (valeur par défaut), les bips sont activés et la langue de dictée est `en-US`
- Et le fichier n'est pas mis de côté
- Niveau : 1 (domaine) et 3 (adaptateur : fichier des réglages)
- Test : ✅ crates/domain/tests/reglages/lecture.rs, crates/infrastructure/tests/reglages/lecture.rs

##### reglages.lire-un-fichier-illisible.pas-un-objet
- Étant donné un fichier des réglages dont le contenu est du JSON valide qui n'est pas un objet : un cas par essai, `[]`, `null`, `42`, `"bips"`
- Quand l'application se lance
- Alors le fichier est mis de côté, non réécrit, et les valeurs par défaut s'appliquent
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/reglages/lecture.rs, crates/infrastructure/tests/reglages/lecture.rs

##### reglages.lire-un-fichier-illisible.mauvais-type
- Étant donné un fichier des réglages lisible qui contient la langue de dictée `en-US` et, pour les bips, la valeur `"oui"` au lieu d'un booléen
- Quand l'application se lance
- Alors les bips sont désactivés (valeur par défaut), la langue de dictée est `en-US`, et le fichier n'est pas mis de côté
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/reglages/lecture.rs

##### reglages.lire-un-fichier-illisible.encodage-invalide
- Étant donné un fichier des réglages dont les octets ne sont pas de l'UTF-8 valide (`FF FE 00 7B`)
- Quand l'application se lance
- Alors le fichier est mis de côté avec ses octets inchangés, et les valeurs par défaut s'appliquent
- Niveau : 1 (domaine) et 3 (adaptateur)
- Test : ✅ crates/domain/tests/reglages/lecture.rs, crates/infrastructure/tests/reglages/lecture.rs

##### reglages.lire-un-fichier-illisible.trop-gros
- Étant donné un fichier des réglages de 2 Mo (la limite est de 1 Mo, soit 1 000 000 octets)
- Quand l'application se lance
- Alors le fichier est mis de côté, non réécrit, les valeurs par défaut s'appliquent, et l'icône de la barre des menus apparaît en 2 s au plus après le lancement
- Niveau : 3 (adaptateur : fichier des réglages)
- Test : ✅ crates/infrastructure/tests/mac/reglages.rs, crates/infrastructure/tests/reglages/lecture.rs

##### reglages.lire-un-fichier-illisible.taille-limite
- Étant donné un fichier des réglages au contenu valide (bips activés) complété par des espaces, un cas par essai : 1 000 000 octets exactement ; 1 000 001 octets
- Quand l'application se lance
- Alors à 1 000 000 octets le fichier est lu, les bips sont activés et le fichier n'est pas mis de côté
- Et à 1 000 001 octets le fichier est mis de côté, non réécrit, et les bips sont désactivés (valeur par défaut)
- Niveau : 1 (fonction pure de l'adaptateur qui classe le fichier, sans disque) et 3 (adaptateur : fichier des réglages)
- Test : ✅ crates/infrastructure/tests/reglages/lecture.rs

##### reglages.lire-un-fichier-illisible.meme-seconde
- Étant donné un fichier `reglages.illisible-20261207-140305` déjà présent, un fichier des réglages illisible de contenu `{autre`, et l'horloge de test au 07/12/2026 14:03:05
- Quand l'application se lance
- Alors le fichier illisible est mis de côté sous le nom `reglages.illisible-20261207-140305-2`, et `reglages.illisible-20261207-140305` garde son contenu d'origine : rien n'est écrasé
- Niveau : 3 (adaptateur, horloge de test)
- Test : ✅ crates/infrastructure/tests/reglages/mise_de_cote.rs

##### reglages.lire-un-fichier-illisible.mise-de-cote-impossible
- Étant donné un fichier des réglages illisible dans un dossier en lecture seule
- Quand l'application se lance, puis l'utilisateur active les bips
- Alors les valeurs par défaut s'appliquent, puis les bips sont activés pour ce lancement
- Et le message « Impossible d'enregistrer les réglages. » s'affiche sous la case « Bips au début et à la fin de la dictée »
- Et le fichier illisible reste à sa place, octet pour octet : il n'est jamais réécrit
- Niveau : 3 (adaptateur : dossier en lecture seule)
- Test : ✅ crates/infrastructure/tests/reglages/mise_de_cote.rs

##### reglages.lire-un-fichier-illisible.lecture-refusee
- Étant donné un fichier des réglages au contenu valide (bips activés) que l'application n'a pas le droit de lire
- Quand l'application se lance, puis l'utilisateur choisit la langue de dictée `en-US`
- Alors les valeurs par défaut s'appliquent, puis la langue de dictée `en-US` s'applique pour ce lancement
- Et le message « Impossible d'enregistrer les réglages. » s'affiche sous le menu « Langue de dictée »
- Et le fichier n'est ni mis de côté ni réécrit : son contenu et ses droits sont inchangés
- Niveau : 3 (adaptateur : fichier sans droit de lecture)
- Test : ✅ crates/infrastructure/tests/reglages/lecture.rs

##### reglages.lire-un-fichier-illisible.arret-brutal-pendant-la-mise-de-cote
- Étant donné un fichier des réglages illisible de contenu `{pas du json`
- Quand l'application est arrêtée brutalement à chaque étape possible de la mise de côté, puis relancée
- Alors à chaque relance le contenu `{pas du json` existe exactement une fois, soit à la place du fichier des réglages (il est alors mis de côté), soit dans un fichier `reglages.illisible-…` : il n'est jamais perdu ni réécrit
- Niveau : 3 (adaptateur : fichier des réglages, arrêt brutal simulé)
- Test : ✅ crates/infrastructure/tests/reglages/mise_de_cote.rs

### reglages.rouvrir-l-accueil
Quand l'utilisateur choisit « Ouvrir l'accueil » dans les Réglages, le système doit ouvrir l'accueil.

#### Critères d'acceptation

##### reglages.rouvrir-l-accueil.bouton
- Étant donné les Réglages ouverts
- Quand l'utilisateur choisit « Ouvrir l'accueil »
- Alors l'accueil s'ouvre
- Niveau : 2 (cas d'usage)
- Test : ✅ crates/application/tests/dicter/reglages.rs

##### reglages.rouvrir-l-accueil.pendant-la-dictee
- Étant donné les Réglages ouverts et une dictée en écoute
- Quand l'utilisateur choisit « Ouvrir l'accueil »
- Alors le port d'affichage reçoit une seule demande d'ouverture de l'accueil, et la dictée reste en écoute : rien n'est écrit et le faux moteur de dictée ne reçoit aucun ordre d'arrêt
- Niveau : 2 (cas d'usage, faux affichage, faux moteur)
- Test : ✅ crates/application/tests/dicter/reglages.rs

##### reglages.rouvrir-l-accueil.double-clic
- Étant donné les Réglages ouverts et l'accueil fermé
- Quand l'utilisateur clique deux fois de suite, à 100 ms d'intervalle, sur « Ouvrir l'accueil »
- Alors une seule fenêtre d'accueil est ouverte
- Niveau : 4 (bout en bout, fenêtres lues par l'accessibilité ; prouvé avec la fonction Accueil)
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
- Test : ✅ crates/infrastructure/tests/mac/reglages.rs

##### reglages.ouvrir-une-seule-fenetre.ramenee-au-premier-plan
- Étant donné les Réglages ouverts, cachés derrière la fenêtre d'une autre application au premier plan
- Quand l'utilisateur choisit « Réglages… » dans le menu de l'icône
- Alors MALOREAN_VOX passe au premier plan avec la fenêtre des Réglages devant, et une seule fenêtre de Réglages est ouverte
- Niveau : 4 (bout en bout, fenêtres lues par l'accessibilité)
- Test : ✅ crates/infrastructure/tests/mac/reglages.rs

##### reglages.ouvrir-une-seule-fenetre.rouverte-a-jour
- Étant donné les Réglages ouverts, le raccourci de dictée « ⌘ droite », Maj+A refusé dans le contrôle « Raccourci » avec son message
- Quand l'utilisateur ferme les Réglages, puis les rouvre par « Réglages… »
- Alors le contrôle « Raccourci » montre « ⌘ droite », n'est pas en attente d'un geste, et aucun message n'est affiché
- Niveau : 2 (cas d'usage, faux d'interface)
- Test : ✅ crates/application/tests/surveiller/choisir.rs

##### reglages.ouvrir-une-seule-fenetre.sans-focus-a-l-ouverture
- Étant donné le raccourci de dictée « ⌘ droite » et les Réglages fermés
- Quand l'utilisateur ouvre les Réglages par « Réglages… », presse Espace, puis presse Tab
- Alors à l'ouverture aucun contrôle n'a le focus ; Espace ne met pas le contrôle « Raccourci » en attente d'un geste et ne change aucun réglage ; Tab donne le focus au contrôle « Raccourci »
- Niveau : 4 (bout en bout, Réglages lus par l'accessibilité, événements simulés)
- Test : ✅ crates/infrastructure/tests/mac/reglages.rs

##### reglages.ouvrir-une-seule-fenetre.cmd-w-ferme
- Étant donné les Réglages au premier plan, le contrôle « Raccourci » qui n'est pas en attente d'un geste, un cas par essai : aucun focus ; le curseur dans le champ « Essai de la dictée » qui contient « Bonjour. »
- Quand l'utilisateur presse Cmd+W, puis rouvre les Réglages par « Réglages… »
- Alors les Réglages se ferment, sans changer aucun réglage ; rouverts, une seule fenêtre de Réglages est ouverte et le champ « Essai de la dictée » est vide
- Niveau : 4 (bout en bout, fenêtres lues par l'accessibilité, événements simulés)
- Test : ✅ crates/infrastructure/tests/mac/reglages.rs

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
- Alors « Démarrer la dictée », « Arrêter la dictée », « Réglages… » et « Quitter » y ont chacun un texte non vide, sans espace au début ni à la fin
- Et le texte de « Réglages… » finit par des points de suspension (`…`, un seul caractère), comme tout élément de menu qui ouvre une fenêtre
- Niveau : 1 (catalogues des textes)
- Test : ✅ crates/macos/tests/presentation/textes.rs

##### interface.parler-la-langue-du-mac.menu-en-anglais-a-defaut
- Étant donné l'application construite lancée avec la langue préférée `ja-JP` et aucune dictée en cours
- Quand l'utilisateur ouvre le menu de l'icône
- Alors le premier élément du menu, lu par l'accessibilité, est « Start Dictation »
- Niveau : 4 (bout en bout, menu lu par l'accessibilité)
- Test : ✅ crates/infrastructure/tests/mac/menu.rs

## Critères de succès
- Un nouvel utilisateur dicte son premier texte en suivant l'accueil, sans autre aide.

## Choix validés
Validés le 07/12/2026 par l'agent, droit donné par l'utilisateur ; ceux qui ont un critère sont prouvés par lui, ceux établis par l'essai sont rejoués au test final de l'application.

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

Choix par défaut ajoutés par le QA du changement `icone-et-menu` le 07/12/2026 (détails délégués par l'utilisateur), chacun prouvé par son critère :
- Le menu de l'icône a trois éléments séparés par deux séparateurs, sans équivalent clavier ; pendant une dictée, seul le premier change (`menu.proposer.ordre`, `menu.proposer.pendant-la-dictee`).
- Un choix fait dans un menu ouvert avant un changement d'état vaut pour l'état au moment du choix : « Arrêter la dictée » au repos et « Démarrer la dictée » pendant une dictée sont ignorés (`menu.proposer.arreter-perime`, `menu.proposer.demarrer-perime`).
- « Réglages… » ne touche pas la dictée en cours et ne dépend pas des autorisations (`menu.proposer.reglages-pendant-la-dictee`, `menu.proposer.reglages-sans-autorisation`).
- « Quitter » pendant une dictée (démarrage, préparation de la langue, écoute) n'écrit rien, ne joue aucun bip, ne montre aucun message ; le moteur de dictée reçoit l'ordre d'arrêt et son programme est terminé au plus 2 s après, de force s'il le faut ; l'application se termine en 3 s au plus et ne laisse aucun programme du moteur de dictée ni de l'écoute du clavier (`menu.proposer.quitter-*`).
- « Quitter » pendant l'écriture laisse finir l'écriture (30 s au plus, délai de l'écriture) avant de terminer l'application, pour ne jamais laisser un texte à moitié écrit (`menu.proposer.quitter-pendant-l-ecriture`, `menu.proposer.quitter-pendant-l-ecriture-sans-reponse`).
- Après « Quitter », toute autre demande est ignorée (`menu.proposer.quitter-puis-raccourci`).
- Langue de l'interface : un identifiant de langue préférée illisible est sauté ; la casse, le soulignement et les espaces autour de l'identifiant ne comptent pas ; `pt` seul est le portugais du Brésil (`interface.parler-la-langue-du-mac.identifiant-illisible`, `.ancien-format`, `.espace-finale`, `.portugais-seul`).
- La langue de l'interface est choisie au lancement : un changement de la langue du Mac pendant que l'application tourne vaut au lancement suivant. Sans critère : changer la langue du Mac de test pendant un test toucherait tout le Mac ; à reprendre si un test peut le faire sans effet de bord.

Choix du QA du changement `reglages`, retenus le 07/12/2026 (détails mineurs délégués par l'utilisateur), chacun prouvé par son critère :
- Un réglage qui ne peut pas être enregistré (fichier ou dossier des réglages en lecture seule, fichier sans droit de lecture) s'applique quand même pendant ce lancement ; le message « Impossible d'enregistrer les réglages. » s'affiche sous le contrôle changé ; le fichier des réglages n'est jamais modifié (`reglages.appliquer.fichier-verrouille`, `reglages.lire-un-fichier-illisible.mise-de-cote-impossible`, `.lecture-refusee`).
- Un fichier des réglages que l'application n'a pas le droit de lire n'est pas illisible au sens de la règle `reglages.illisibles-mis-de-cote` : son contenu peut être bon, il reste en place, sans être mis de côté ni réécrit (`reglages.lire-un-fichier-illisible.lecture-refusee`).
- Est illisible, donc mis de côté : un fichier vide, tronqué, qui n'est pas du JSON, du JSON qui n'est pas un objet, des octets qui ne sont pas de l'UTF-8, ou un fichier de plus de 1 Mo (1 000 000 octets ; un fichier de 1 000 000 octets exactement est lu), mis de côté sans être lu en entier (`reglages.lire-un-fichier-illisible.*`). Une valeur de mauvais type est une valeur invalide : elle seule prend sa valeur par défaut.
- Deux mises de côté dans la même seconde ne s'écrasent pas : la seconde prend le suffixe `-2` (puis `-3`…) (`reglages.lire-un-fichier-illisible.meme-seconde`).
- L'application lit le fichier des réglages au lancement seulement. Une modification par un autre programme vaut au lancement suivant ; si l'utilisateur change un réglage avant, l'enregistrement de l'application l'emporte en entier (`reglages.appliquer.modification-externe`, `.modification-externe-puis-changement`).
- Un champ inconnu du fichier des réglages (écrit par une version plus récente) est gardé tel quel à chaque enregistrement (`reglages.appliquer.champ-inconnu-garde`).
- Chaque bip suit le réglage au moment où il est dû : des bips activés pendant une dictée donnent le bip de fin (`reglages.appliquer.bips-pendant-la-dictee`).
- Changer de micro pendant une dictée ne la relance pas : le nouveau micro vaut pour la dictée suivante, comme la langue de dictée (`reglages.choisir-le-micro.change-pendant-la-dictee`). La liste des micros est relue à chaque ouverture ; deux micros de même nom sont distingués par « (2) », « (3) »… dans l'ordre de macOS (`reglages.choisir-le-micro.noms-identiques`).
- Une langue de dictée enregistrée que macOS ne sait plus transcrire reste enregistrée ; la langue de dictée par défaut est utilisée et affichée tant que macOS ne sait pas la transcrire. L'identifiant d'une langue de dictée se compare exactement, casse comprise (ontologie, identité de la Langue de dictée). Sans aucune langue transcrite par macOS, la liste ne montre que « English (United States) » (`reglages.choisir-la-langue-de-dictee.choix-plus-transcrit*`, `.identifiant-casse-differente`, `.catalogue-vide`).
- La case « Lancer à l'ouverture de session » montre l'état réel de l'inscription auprès de macOS, relu à chaque ouverture des Réglages. Si macOS refuse le retrait, la case revient cochée avec le message « Impossible de désactiver le lancement à l'ouverture de session. ». Un geste réussi dans la case efface le message (`reglages.lancer-a-l-ouverture-de-session.*`).
- La frappe de l'écriture dans les Réglages de MALOREAN_VOX ne change aucun réglage, n'actionne aucun bouton et n'est jamais prise pour un geste par le contrôle « Raccourci » en attente (`reglages.recevoir-la-dictee.aucun-reglage-change`, `.controle-raccourci-en-attente`).
- « Réglages… » ramène au premier plan les Réglages déjà ouverts ; rouverts, ils montrent les valeurs en cours, sans attente ni message (`reglages.ouvrir-une-seule-fenetre.*`).
- « Ouvrir l'accueil » ne touche pas la dictée en cours ; un double clic n'ouvre qu'un accueil (`reglages.rouvrir-l-accueil.*`).

Décisions de l'architecte et du designer du changement `reglages`, reportées par le QA le 07/12/2026 (droits délégués par l'utilisateur), chacune prouvée par son critère :
- Le message « Impossible d'enregistrer les réglages. » s'affiche sous le contrôle dont le changement n'a pas pu être enregistré : « Raccourci », « Langue de dictée », « Micro » ou la case des bips (`reglages.appliquer.fichier-verrouille`, `.fichier-verrouille-sous-le-controle-change`, `reglages.lire-un-fichier-illisible.lecture-refusee`).
- Les Réglages s'ouvrent sans focus sur un contrôle : un Espace machinal ne met pas le contrôle « Raccourci » en attente d'un geste ; le premier Tab va au contrôle « Raccourci » (`reglages.ouvrir-une-seule-fenetre.sans-focus-a-l-ouverture`).
- Le champ « Essai de la dictée » sert à essayer la dictée : son contenu n'est jamais enregistré et il est vidé à la fermeture des Réglages (`reglages.recevoir-la-dictee.essai-jamais-enregistre`).
- Les raccourcis d'édition ⌘A, ⌘C, ⌘V, ⌘X et ⌘Z marchent dans le champ « Essai de la dictée » comme dans tout champ de macOS ; ⌘W ferme les Réglages, sauf pendant l'attente d'un geste, où il est un geste (`reglages.recevoir-la-dictee.raccourcis-d-edition*`, `reglages.ouvrir-une-seule-fenetre.cmd-w-ferme`, `raccourci.choisir.cmd-w-pendant-l-attente`).
- L'état « approbation demandée » de macOS compte comme non inscrit : case décochée ; une inscription qui finit dans cet état est un refus, avec le message « Impossible d'activer le lancement à l'ouverture de session. », sans ouvrir les Réglages système (`reglages.lancer-a-l-ouverture-de-session.approbation-requise`, `.approbation-demandee-a-l-ouverture`).
- Le lancement à l'ouverture de session n'est pas gardé dans le fichier des réglages : seul macOS dit son état. Un tel champ trouvé dans le fichier est un champ inconnu, gardé tel quel et sans effet sur la case (`reglages.lancer-a-l-ouverture-de-session.fichier-sans-effet`).
- Le fichier des réglages est limité à 1 Mo, soit 1 000 000 octets (`reglages.lire-un-fichier-illisible.trop-gros`, `.taille-limite`).

## Hors périmètre
- Retrait d'une autorisation pendant que l'application tourne.
- Choix de la langue de l'interface dans les Réglages (elle suit le Mac).
- Signature Apple et notarisation.
