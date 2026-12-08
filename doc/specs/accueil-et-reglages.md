# Spécification — Accueil, Réglages et menu de l'icône

État : **validé par l'utilisateur** (07/12/2026).

## Objet
Guider l'utilisateur pour accorder les autorisations, lui laisser régler la dictée, et donner accès à tout par l'icône de la barre des menus.

## Concepts utilisés
Accueil, Autorisation, Nouvelle version, Message, Réglages, Langue de dictée, Moteur de dictée, Micro, Bip, Lancement à l'ouverture de session, Raccourci de dictée, Icône de la barre des menus, Menu de l'icône, Langue de l'interface.

## Couverture
223 critères, 223 testés, 0 sans test.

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
- Test : ✅ crates/application/tests/accueil/nouvelle_version.rs, crates/domain/tests/accueil/vue.rs, crates/macos/tests/presentation/accueil_vue.rs

##### accueil.nouvelle-version.bouton
- Étant donné l'accueil ouvert avec le message « Nouvelle version : désactivez puis réactivez MALOREAN_VOX dans Accessibilité. »
- Quand l'utilisateur clique sur « Ouvrir les réglages d'accessibilité »
- Alors la page « Confidentialité et sécurité › Accessibilité » des Réglages système est demandée au faux ouvreur des Réglages système
- Niveau : 2 (cas d'usage, faux ouvreur des Réglages système)
- Test : ✅ crates/application/tests/accueil/nouvelle_version.rs, crates/domain/tests/accueil/clics.rs, crates/macos/tests/presentation/reglages_systeme.rs

##### accueil.nouvelle-version.premiere-installation
- Étant donné aucun fichier des réglages et l'autorisation accessibilité non accordée
- Quand l'application se lance
- Alors l'accueil s'ouvre sans le message « Nouvelle version : désactivez puis réactivez MALOREAN_VOX dans Accessibilité. »
- Niveau : 2 (cas d'usage, faux état des autorisations, faux d'interface)
- Test : ✅ crates/application/tests/accueil/nouvelle_version.rs, crates/domain/tests/accueil/vue.rs

##### accueil.nouvelle-version.retenir
- Étant donné un fichier des réglages sans « déjà autorisé », l'application lancée et l'autorisation accessibilité non accordée
- Quand l'autorisation accessibilité devient accordée pendant que l'application tourne
- Alors le fichier des réglages garde « déjà autorisé », sans attendre une relance
- Niveau : 2 (cas d'usage, faux état des autorisations qui change) et 3 (adaptateur : fichier des réglages)
- Test : ✅ crates/application/tests/accueil/nouvelle_version.rs, crates/domain/tests/accueil/suivi.rs, crates/infrastructure/tests/reglages/deja_autorise.rs

##### accueil.nouvelle-version.retenir-au-lancement
- Étant donné un fichier des réglages sans « déjà autorisé », et l'autorisation accessibilité accordée alors que l'application était fermée
- Quand l'application se lance
- Alors le fichier des réglages garde « déjà autorisé »
- Niveau : 2 (cas d'usage, faux état des autorisations) et 3 (adaptateur : fichier des réglages)
- Test : ✅ crates/application/tests/accueil/nouvelle_version.rs, crates/domain/tests/accueil/suivi.rs, crates/infrastructure/tests/reglages/deja_autorise.rs

##### accueil.nouvelle-version.reautorisee
- Étant donné l'accueil ouvert avec le message « Nouvelle version : désactivez puis réactivez MALOREAN_VOX dans Accessibilité. »
- Quand l'autorisation accessibilité devient accordée
- Alors l'accueil ne montre plus ce message et montre l'autorisation accessibilité accordée en 2 s au plus
- Niveau : 2 (cas d'usage, faux état des autorisations qui change, horloge de test)
- Test : ✅ crates/application/tests/accueil/nouvelle_version.rs, crates/domain/tests/accueil/vue.rs

##### accueil.nouvelle-version.micro-aussi-manquant
- Étant donné un fichier des réglages qui garde « déjà autorisé », l'autorisation accessibilité non accordée et l'autorisation micro jamais demandée
- Quand l'application se lance
- Alors l'accueil s'ouvre et montre le message « Nouvelle version : désactivez puis réactivez MALOREAN_VOX dans Accessibilité. » dans la ligne de l'autorisation accessibilité
- Et la ligne du micro montre « Micro : non accordée. Pour entendre votre voix. » avec le bouton « Autoriser le micro »
- Niveau : 2 (cas d'usage, faux état des autorisations, faux d'interface)
- Test : ✅ crates/application/tests/accueil/nouvelle_version.rs, crates/domain/tests/accueil/vue.rs

##### accueil.nouvelle-version.accessibilite-accordee
- Étant donné un fichier des réglages qui garde « déjà autorisé », l'autorisation accessibilité accordée et l'autorisation micro refusée
- Quand l'application se lance
- Alors l'accueil s'ouvre sans le message « Nouvelle version : désactivez puis réactivez MALOREAN_VOX dans Accessibilité. »
- Niveau : 2 (cas d'usage, faux état des autorisations, faux d'interface)
- Test : ✅ crates/application/tests/accueil/nouvelle_version.rs, crates/domain/tests/accueil/vue.rs

##### accueil.nouvelle-version.message-a-chaque-lancement
- Étant donné un fichier des réglages qui garde « déjà autorisé », l'autorisation accessibilité non accordée, l'application lancée avec le message, puis quittée sans que l'autorisation soit accordée
- Quand l'application se lance de nouveau, l'autorisation accessibilité toujours non accordée
- Alors l'accueil montre de nouveau le message « Nouvelle version : désactivez puis réactivez MALOREAN_VOX dans Accessibilité. »
- Et le fichier des réglages garde toujours « déjà autorisé » : l'application ne l'efface jamais
- Niveau : 2 (cas d'usage, faux fichier des réglages, faux état des autorisations, faux d'interface)
- Test : ✅ crates/application/tests/accueil/nouvelle_version.rs, crates/application/tests/regler/deja_autorise.rs, crates/domain/tests/reglages/lecture.rs, crates/domain/tests/reglages/proprietes.rs

##### accueil.nouvelle-version.valeur-mal-formee
- Étant donné un fichier des réglages lisible qui contient les bips activés et « déjà autorisé » avec une valeur mal formée (le texte `"oui"` à la place d'un booléen), et l'autorisation accessibilité non accordée
- Quand l'application se lance
- Alors l'accueil s'ouvre sans le message « Nouvelle version : désactivez puis réactivez MALOREAN_VOX dans Accessibilité. », les bips sont activés et le fichier n'est pas mis de côté
- Niveau : 2 (cas d'usage, faux fichier des réglages, faux état des autorisations, faux d'interface)
- Test : ✅ crates/application/tests/accueil/nouvelle_version.rs, crates/application/tests/regler/deja_autorise.rs, crates/domain/tests/reglages/lecture.rs, crates/infrastructure/tests/reglages/deja_autorise.rs

##### accueil.nouvelle-version.retenir-garde-les-reglages
- Étant donné un fichier des réglages sans « déjà autorisé », qui contient les bips activés, le raccourci de dictée « F5 », la langue de dictée `en-US` et le champ inconnu `"theme": "sombre"`, et l'autorisation accessibilité non accordée
- Quand l'autorisation accessibilité devient accordée pendant que l'application tourne
- Alors le fichier des réglages garde « déjà autorisé », les bips activés, « F5 », `en-US` et `"theme": "sombre"` inchangé
- Niveau : 2 (cas d'usage, faux fichier des réglages, faux état des autorisations qui change) et 3 (adaptateur : fichier des réglages)
- Test : ✅ crates/application/tests/accueil/nouvelle_version.rs, crates/application/tests/regler/deja_autorise.rs, crates/infrastructure/tests/reglages/deja_autorise.rs

##### accueil.nouvelle-version.retenir-une-seule-fois
- Étant donné un fichier des réglages sans « déjà autorisé » et l'autorisation accessibilité non accordée au lancement
- Quand l'autorisation accessibilité devient accordée, puis l'horloge de test avance de 60 s pendant que macOS la dit toujours accordée
- Alors le fichier des réglages est écrit une seule fois pour « déjà autorisé »
- Niveau : 2 (cas d'usage, faux fichier des réglages, faux état des autorisations qui change, horloge de test)
- Test : ✅ crates/application/tests/accueil/nouvelle_version.rs, crates/application/tests/regler/deja_autorise.rs, crates/domain/tests/accueil/suivi.rs

##### accueil.nouvelle-version.retenir-pendant-un-changement
- Étant donné les Réglages ouverts, les bips désactivés, un fichier des réglages sans « déjà autorisé » et l'autorisation accessibilité non accordée
- Quand l'utilisateur coche « Bips au début et à la fin de la dictée » au moment où l'autorisation accessibilité devient accordée (un cas par ordre d'arrivée : le geste d'abord, l'accord d'abord)
- Alors le fichier des réglages garde à la fois les bips activés et « déjà autorisé » : aucun des deux changements n'est perdu
- Niveau : 2 (cas d'usage, faux fichier des réglages, faux état des autorisations qui change)
- Test : ✅ crates/application/tests/accueil/nouvelle_version.rs, crates/application/tests/regler/deja_autorise.rs

##### accueil.nouvelle-version.retenir-fichier-verrouille
- Étant donné un fichier des réglages sans « déjà autorisé », en lecture seule, et l'autorisation accessibilité non accordée au lancement
- Quand l'autorisation accessibilité devient accordée pendant que l'application tourne
- Alors l'accueil la montre accordée en 2 s au plus, l'écoute du clavier est mise en route, aucun message ne s'affiche dans l'accueil
- Et le fichier des réglages est inchangé, octet pour octet
- Niveau : 2 (cas d'usage, faux fichier des réglages qui refuse l'écriture, faux état des autorisations qui change, horloge de test)
- Test : ✅ crates/application/tests/accueil/nouvelle_version.rs, crates/application/tests/regler/deja_autorise.rs

##### accueil.nouvelle-version.retenir-apres-mise-de-cote
- Étant donné un fichier des réglages de contenu `{pas du json`, mis de côté au lancement, et l'autorisation accessibilité non accordée
- Quand l'autorisation accessibilité devient accordée pendant que l'application tourne
- Alors un nouveau fichier des réglages est écrit avec « déjà autorisé » et les valeurs par défaut, et le fichier mis de côté garde `{pas du json`, octet pour octet
- Niveau : 2 (cas d'usage, faux fichier des réglages, faux état des autorisations qui change) et 3 (adaptateur : fichier des réglages)
- Test : ✅ crates/application/tests/accueil/nouvelle_version.rs, crates/application/tests/regler/deja_autorise.rs, crates/infrastructure/tests/reglages/deja_autorise.rs

##### accueil.nouvelle-version.retenir-arret-brutal
- Étant donné un fichier des réglages sans « déjà autorisé » qui contient les bips activés
- Quand l'application est arrêtée brutalement pendant l'écriture de « déjà autorisé »
- Alors le fichier des réglages est entier : soit l'ancien (bips activés, sans « déjà autorisé »), soit le nouveau (bips activés et « déjà autorisé »), jamais un mélange ni un fichier vide
- Niveau : 3 (adaptateur : fichier des réglages, arrêt brutal simulé)
- Test : ✅ crates/infrastructure/tests/reglages/deja_autorise.rs

##### accueil.nouvelle-version.valeur-fausse
- Étant donné un fichier des réglages lisible qui contient les bips activés et « déjà autorisé » à la valeur `false`, et l'autorisation accessibilité non accordée
- Quand l'application se lance, puis l'autorisation accessibilité devient accordée pendant que l'application tourne
- Alors l'accueil s'ouvre sans le message « Nouvelle version : désactivez puis réactivez MALOREAN_VOX dans Accessibilité. », le fichier n'est pas mis de côté et les bips sont activés
- Et après l'accord, le fichier des réglages garde « déjà autorisé » à la valeur `true` et les bips activés
- Niveau : 2 (cas d'usage, faux fichier des réglages, faux état des autorisations qui change) et 3 (adaptateur : fichier des réglages)
- Test : ✅ crates/domain/tests/reglages/lecture.rs

##### accueil.nouvelle-version.valeur-mal-formee-remplacee
- Étant donné un fichier des réglages lisible qui contient « déjà autorisé » avec la valeur mal formée `"oui"`, et l'autorisation accessibilité non accordée au lancement
- Quand l'autorisation accessibilité devient accordée pendant que l'application tourne
- Alors le fichier des réglages garde « déjà autorisé » à la valeur `true` : la valeur `"oui"` n'y figure plus
- Niveau : 3 (adaptateur : fichier des réglages, cas d'usage réel)
- Test : ✅ crates/infrastructure/tests/reglages/deja_autorise.rs

##### accueil.nouvelle-version.jamais-ecrit-a-faux
- Étant donné aucun fichier des réglages, l'autorisation accessibilité non accordée pendant tout le lancement, et les Réglages ouverts
- Quand l'utilisateur coche « Bips au début et à la fin de la dictée »
- Alors le fichier des réglages écrit contient les bips activés et ne contient aucun champ « déjà autorisé » : l'application n'écrit jamais « jamais autorisé »
- Niveau : 1 (domaine : réglages vers le fichier) et 3 (adaptateur : fichier des réglages)
- Test : ✅ crates/domain/tests/reglages/lecture.rs

##### accueil.nouvelle-version.champ-casse-differente
- Étant donné un fichier des réglages lisible qui contient le champ `"Accessibility_Granted_Before": true` (casse différente du nom attendu) et l'autorisation accessibilité non accordée
- Quand l'application se lance
- Alors l'accueil s'ouvre sans le message « Nouvelle version : désactivez puis réactivez MALOREAN_VOX dans Accessibilité. » : ce champ est un champ inconnu, sans effet
- Et au prochain enregistrement, il est gardé tel quel dans le fichier des réglages
- Niveau : 3 (adaptateur : fichier des réglages, cas d'usage réel)
- Test : ✅ crates/infrastructure/tests/reglages/deja_autorise.rs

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
- Test : ✅ crates/infrastructure/tests/reglages/fichier_temporaire.rs, crates/infrastructure/tests/reglages/mise_de_cote.rs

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
- Test : ✅ crates/infrastructure/tests/reglages/fichier_temporaire.rs, crates/infrastructure/tests/reglages/mise_de_cote.rs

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
- « Accueil » dans le menu de l'icône ne touche pas la dictée en cours ; un double choix n'ouvre qu'un accueil (`menu.proposer.accueil-*`).

Décisions de l'architecte et du designer du changement `reglages`, reportées par le QA le 07/12/2026 (droits délégués par l'utilisateur), chacune prouvée par son critère :
- Le message « Impossible d'enregistrer les réglages. » s'affiche sous le contrôle dont le changement n'a pas pu être enregistré : « Raccourci », « Langue de dictée », « Micro » ou la case des bips (`reglages.appliquer.fichier-verrouille`, `.fichier-verrouille-sous-le-controle-change`, `reglages.lire-un-fichier-illisible.lecture-refusee`).
- Les Réglages s'ouvrent sans focus sur un contrôle : un Espace machinal ne met pas le contrôle « Raccourci » en attente d'un geste ; le premier Tab va au contrôle « Raccourci » (`reglages.ouvrir-une-seule-fenetre.sans-focus-a-l-ouverture`).
- Le champ « Essai de la dictée » sert à essayer la dictée : son contenu n'est jamais enregistré et il est vidé à la fermeture des Réglages (`reglages.recevoir-la-dictee.essai-jamais-enregistre`).
- Les raccourcis d'édition ⌘A, ⌘C, ⌘V, ⌘X et ⌘Z marchent dans le champ « Essai de la dictée » comme dans tout champ de macOS ; ⌘W ferme les Réglages, sauf pendant l'attente d'un geste, où il est un geste (`reglages.recevoir-la-dictee.raccourcis-d-edition*`, `reglages.ouvrir-une-seule-fenetre.cmd-w-ferme`, `raccourci.choisir.cmd-w-pendant-l-attente`).
- L'état « approbation demandée » de macOS compte comme non inscrit : case décochée ; une inscription qui finit dans cet état est un refus, avec le message « Impossible d'activer le lancement à l'ouverture de session. », sans ouvrir les Réglages système (`reglages.lancer-a-l-ouverture-de-session.approbation-requise`, `.approbation-demandee-a-l-ouverture`).
- Le lancement à l'ouverture de session n'est pas gardé dans le fichier des réglages : seul macOS dit son état. Un tel champ trouvé dans le fichier est un champ inconnu, gardé tel quel et sans effet sur la case (`reglages.lancer-a-l-ouverture-de-session.fichier-sans-effet`).
- Le fichier des réglages est limité à 1 Mo, soit 1 000 000 octets (`reglages.lire-un-fichier-illisible.trop-gros`, `.taille-limite`).

Choix du QA du changement `accueil`, retenus le 07/12/2026 (détails mineurs délégués par l'utilisateur), chacun prouvé par son critère :
- L'application ne demande jamais d'elle-même l'accès au micro ni n'ouvre les Réglages système : seuls les boutons de l'accueil le font (`accueil.montrer-au-lancement.aucune-demande-au-lancement`, `menu.proposer.accueil-sans-autorisation`).
- Sans l'autorisation accessibilité, l'application reste lancée (icône et menu de l'icône utilisables) sans écoute du clavier ; avec elle, l'écoute du clavier est mise en route dès le lancement, une seule fois pour toute la vie de l'application (`accueil.montrer-au-lancement.sans-ecoute-du-clavier`, `.ecoute-du-clavier-si-accordee`, `accueil.suivre.ecoute-du-clavier-une-seule-fois`).
- Une demande de dictée refusée ou « Accueil » dans le menu de l'icône alors que l'accueil est déjà ouvert ramène cet accueil au premier plan : il n'y a jamais deux accueils (`accueil.montrer-au-lancement.demande-de-dictee-accueil-ouvert`, `menu.proposer.accueil-deja-ouvert`).
- « Déjà autorisé » n'est jamais effacé par l'application ; une valeur mal formée vaut « jamais autorisé » ; il est écrit une seule fois quand l'autorisation accessibilité devient accordée, avec tous les autres réglages et les champs inconnus, sans perdre un changement simultané ; s'il ne peut pas être écrit (fichier verrouillé), rien n'est montré à l'utilisateur et le message de nouvelle version manquera seulement au lancement d'une prochaine nouvelle version (`accueil.nouvelle-version.message-a-chaque-lancement`, `.valeur-mal-formee`, `.retenir-*`).
- Le message de nouvelle version suit l'état au moment où l'accueil s'affiche : montré à chaque ouverture tant que l'autorisation accessibilité n'est pas accordée, retiré dès qu'elle l'est (`menu.proposer.accueil-nouvelle-version-rouverte`, `accueil.nouvelle-version.reautorisee`).
- Les boutons de l'accueil ignorent un clic qui suit de moins d'1 s le précédent sur le même bouton ; « Autoriser le micro » ignore tout clic tant que macOS n'a pas répondu à la demande en cours (`accueil.guider.double-clic`, `.second-clic-plus-tard`, `.demande-micro-sans-reponse`).
- Si macOS n'ouvre pas la page des Réglages système, l'accueil reste tel quel, sans message ; un nouveau clic réessaie (`accueil.guider.ouverture-des-reglages-systeme-en-echec`).
- L'accueil s'ouvre sans bouton par défaut ni focus sur un bouton : un Retour ou un Espace machinal ne demande rien (`accueil.guider.sans-bouton-par-defaut`). ⌘W le ferme (`accueil.guider.cmd-w-ferme`).
- Le suivi des autorisations tourne tant qu'une autorisation n'est pas accordée, que l'accueil soit ouvert ou fermé ; il s'arrête dès que les deux sont accordées et ne tourne pas si elles le sont au lancement. Un accord vu pendant que l'accueil est fermé met en route ce qui en dépend sans rouvrir l'accueil ; l'accueil rouvert montre l'état du moment (`accueil.suivre.ferme-pendant-le-suivi`, `.rouvert-a-jour`, `.arrete-quand-tout-est-accorde`, `.sans-interrogation-si-tout-accorde`).
- Une mise en route de l'écoute du clavier qui échoue après l'accord est refaite chaque seconde jusqu'à réussir, même quand les autorisations ne sont plus interrogées (`accueil.suivre.ecoute-du-clavier-reessayee`).
- La conclusion montre toujours le raccourci de dictée en vigueur, mise à jour en 2 s au plus quand il change, accueil ouvert ; elle reste vide tant qu'une autorisation manque (`accueil.conclure.raccourci-change-accueil-ouvert`, `.raccourci-du-fichier-refuse`, `.raccourci-en-attente`, `.vide-tant-qu-il-manque`).
- Choisir « Accueil » dans le menu de l'icône pendant l'attente d'un geste ouvre l'accueil, qui prend le premier plan : l'attente prend fin sans changer le raccourci de dictée (`menu.proposer.accueil-pendant-l-attente-d-un-geste`, `raccourci.annuler-l-attente.perte-du-premier-plan`).

Décisions de l'architecte et du designer du changement `accueil`, reportées par le QA le 07/12/2026 (droits délégués par l'utilisateur), chacune prouvée par son critère ou, à défaut, par la vérification manuelle nommée :
- « Déjà autorisé » est un booléen du fichier des réglages, écrit seulement à vrai. Absent, faux ou mal formé (par exemple le texte `"oui"`), il vaut « jamais autorisé », sans mise de côté du fichier ; la valeur lue est remplacée par vrai dès que l'autorisation accessibilité est vue accordée ; un champ de nom voisin qui ne diffère que par la casse est un champ inconnu, gardé et sans effet (`accueil.nouvelle-version.valeur-mal-formee`, `.valeur-fausse`, `.valeur-mal-formee-remplacee`, `.jamais-ecrit-a-faux`, `.champ-casse-differente`).
- « Ouvrir les réglages d'accessibilité » inscrit d'abord MALOREAN_VOX dans la liste Accessibilité des Réglages système, puis ouvre la page « Confidentialité et sécurité › Accessibilité » ; macOS peut alors montrer sa propre demande. Rien n'est inscrit au lancement (`accueil.guider.accessibilite`, `.accessibilite-sans-autre-demande`, `accueil.montrer-au-lancement.aucune-demande-au-lancement` ; inscription réelle : vérification manuelle « Première installation réelle »).
- « Tout est prêt » dépend des seules autorisations : il s'affiche même si la mise en route de l'écoute du clavier a échoué, et celle-ci est refaite chaque seconde jusqu'à réussir (`accueil.conclure.pret-meme-si-l-ecoute-du-clavier-echoue`, `accueil.suivre.ecoute-du-clavier-reessayee`).
- La conclusion écrit le raccourci de dictée exactement comme le contrôle « Raccourci » des Réglages dans la langue de l'interface (« ⌘ droite », « Right ⌘ », « ⌘ rechts », « ⌘ derecha », « ⌘ destro », « ⌘ direita ») (`interface.parler-la-langue-du-mac.conclusion-comme-les-reglages`, `.accueil-en-italien`).
- Titre de la fenêtre de l'accueil : « Willkommen », « Welcome », « Bienvenida », « Accueil », « Benvenuto », « Boas-vindas » (`interface.parler-la-langue-du-mac.accueil-dans-les-six-langues`).
- Chaque ouverture de l'accueil (lancement, demande de dictée refusée, « Accueil » dans le menu de l'icône) fait passer MALOREAN_VOX au premier plan avec l'accueil devant ses autres fenêtres, sans focus sur un bouton ; une mise à jour de l'accueil ne le fait jamais passer au premier plan ni ne prend le focus (`accueil.guider.premier-plan-a-l-ouverture`, `accueil.suivre.mise-a-jour-sans-premier-plan`).
- Quand le bouton qui a le focus disparaît (autorisation accordée), le focus passe au bouton de l'autre ligne s'il est visible, sinon à aucun élément ; une mise à jour qui ne masque pas le bouton qui a le focus le lui laisse (`accueil.guider.focus-apres-mise-a-jour`).
- Un clic sur un bouton que l'accueil vient de retirer est ignoré ; une réponse de macOS à la demande d'accès au micro arrivée accueil fermé ne le rouvre pas ; les frappes simulées de l'écriture n'actionnent aucun bouton de l'accueil (`accueil.guider.clic-sur-un-bouton-retire`, `.reponse-micro-accueil-ferme`, `.frappe-de-la-dictee`).
- Accueil visible, VoiceOver annonce le changement d'état d'une autorisation, puis l'apparition ou le changement de la conclusion ; rien n'est annoncé à l'ouverture ni accueil fermé. Sans critère automatique : vérification manuelle « VoiceOver et clavier dans l'accueil ».

Choix du QA du changement `reglages-autorisations`, retenus le 08/12/2026 (détails mineurs délégués), chacun prouvé par son critère :
- L'accueil n'est plus ouvert par les Réglages (retrait de l'exigence `reglages.rouvrir-l-accueil`, décision de navigation de l'humain). L'entrée « Accueil » du menu de l'icône le rouvre : une seule fenêtre, ramenée au premier plan, à tout moment (`menu.proposer.accueil*`). Les critères de l'accueil et des Réglages qui ouvraient l'accueil « depuis les Réglages » l'ouvrent par ce menu.
- Place et texte de l'entrée : après « Réglages… », avant le séparateur de « Quitter » ; texte identique au titre de la fenêtre de l'accueil dans chaque langue ; sans points de suspension (comme « À propos de » dans les menus d'Apple : elle ouvre une fenêtre sans rien demander de plus) ; aucun équivalent clavier (`menu.proposer.ordre`, `interface.parler-la-langue-du-mac.menu-dans-les-six-langues`).
- « Accueil » choisi après « Quitter » est ignoré : l'application se termine, aucune fenêtre ne s'ouvre (`menu.proposer.accueil-apres-quitter`).
- « Accueil » choisi pendant l'attente d'un geste ouvre l'accueil, qui prend le premier plan ; l'attente d'un geste prend fin par la perte du premier plan des Réglages (`menu.proposer.accueil-pendant-l-attente-d-un-geste`).
- Le suivi des autorisations met aussi à jour la section « Autorisations » des Réglages (`reglages.montrer-les-autorisations.*`, fiche `reglages-autorisations.md`).

## Hors périmètre
- Retrait d'une autorisation pendant que l'application tourne.
- Choix de la langue de l'interface dans les Réglages (elle suit le Mac).
- Signature Apple et notarisation.
