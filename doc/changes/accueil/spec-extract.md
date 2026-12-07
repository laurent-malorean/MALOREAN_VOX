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
- Alors aucune dictée ne démarre, et le port d'affichage reçoit pour chaque demande une demande d'ouverture de l'accueil, qui ramène au premier plan l'accueil déjà ouvert (une seule fenêtre d'accueil : `reglages.rouvrir-l-accueil.deja-ouvert`)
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
- Quand l'utilisateur ouvre l'accueil depuis les Réglages
- Alors la fenêtre « Accueil », lue par l'accessibilité, ne contient aucun des boutons « Autoriser le micro », « Ouvrir les réglages du micro » et « Ouvrir les réglages d'accessibilité »
- Niveau : 4 (bout en bout, Réglages et accueil pilotés et lus par l'accessibilité)
- Test : ✅ crates/infrastructure/tests/mac/accueil.rs, crates/macos/tests/appkit/accueil.rs

##### accueil.guider.titre
- Étant donné l'application construite lancée avec les deux autorisations accordées (héritées du lanceur de tests)
- Quand l'utilisateur ouvre l'accueil depuis les Réglages
- Alors une fenêtre de titre « Accueil » s'ouvre, et elle montre, lu par l'accessibilité, le titre « Bienvenue dans MALOREAN_VOX »
- Niveau : 4 (bout en bout, Réglages et accueil pilotés et lus par l'accessibilité)
- Test : ✅ crates/infrastructure/tests/mac/accueil.rs

##### accueil.guider.lu-par-l-accessibilite
- Étant donné l'application construite lancée avec les deux autorisations accordées (héritées du lanceur de tests)
- Quand l'utilisateur ouvre l'accueil depuis les Réglages
- Alors la fenêtre « Accueil », lue par l'accessibilité, contient dans cet ordre les textes « Bienvenue dans MALOREAN_VOX », « Micro : accordée. Pour entendre votre voix. », « Accessibilité : accordée. Pour écrire le texte et reconnaître le raccourci de dictée dans les autres applications. » et « Tout est prêt : tapotez ⌘ droite pour dicter. »
- Et aucun élément de la fenêtre n'a un nom accessible vide
- Niveau : 4 (bout en bout, Réglages et accueil pilotés et lus par l'accessibilité)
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
- Étant donné l'application construite lancée avec les deux autorisations accordées, les Réglages ouverts et l'accueil ouvert depuis les Réglages, au premier plan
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
- Quand l'utilisateur clique sur « Autoriser le micro », ferme l'accueil, puis la réponse « accordée » arrive, puis l'utilisateur ouvre l'accueil depuis les Réglages
- Alors la réponse ne rouvre pas l'accueil : entre la fermeture et le choix « Ouvrir l'accueil », le port d'affichage ne reçoit aucune demande d'ouverture de l'accueil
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
- Quand l'utilisateur accorde l'autorisation micro dans les Réglages système, puis ouvre l'accueil depuis les Réglages 1 s plus tard
- Alors l'accueil montre dès son ouverture « Micro : accordée. Pour entendre votre voix. », sans bouton dans cette ligne
- Niveau : 2 (cas d'usage, faux état des autorisations qui change, faux d'interface, horloge de test)
- Test : ✅ crates/application/tests/accueil/suivre.rs

##### accueil.suivre.ecoute-du-clavier-une-seule-fois
- Étant donné l'accueil ouvert et l'autorisation accessibilité non accordée
- Quand l'autorisation accessibilité devient accordée, puis l'horloge de test avance de 60 s, l'accueil est fermé puis rouvert depuis les Réglages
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
- Quand l'utilisateur ouvre l'accueil depuis les Réglages
- Alors l'accueil affiche directement « Tout est prêt : tapotez ⌘ droite pour dicter. »
- Niveau : 2 (cas d'usage)
- Test : ✅ crates/application/tests/accueil/conclure.rs, crates/domain/tests/accueil/vue.rs

##### accueil.conclure.deja-pret-bout-en-bout
- Étant donné l'application construite lancée avec les deux autorisations accordées (héritées du lanceur de tests) et le raccourci de dictée par défaut « ⌘ droite »
- Quand l'utilisateur ouvre l'accueil depuis les Réglages
- Alors l'accueil, lu par l'accessibilité, affiche « Tout est prêt : tapotez ⌘ droite pour dicter. »
- Niveau : 4 (bout en bout, Réglages et accueil pilotés et lus par l'accessibilité)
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
- Quand l'utilisateur ouvre l'accueil depuis les Réglages
- Alors l'accueil dit « Tout est prêt : pressez ⌃⌥⇧⌘F5 pour dicter. »
- Niveau : 2 (cas d'usage, faux d'interface)
- Test : ✅ crates/application/tests/accueil/conclure.rs, crates/domain/tests/accueil/vue.rs, crates/macos/tests/presentation/accueil_vue.rs

##### accueil.conclure.raccourci-du-fichier-refuse
- Étant donné un fichier des réglages qui contient le raccourci de dictée « ⌘Espace », actif dans le faux catalogue des raccourcis de macOS, et les deux autorisations accordées
- Quand l'utilisateur ouvre l'accueil depuis les Réglages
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

##### interface.parler-la-langue-du-mac.accueil-dans-les-six-langues
- Étant donné chacune des six langues de l'interface
- Quand les textes de l'accueil sont lus dans son catalogue
- Alors le titre de la fenêtre (« Accueil »), le titre « Bienvenue dans MALOREAN_VOX », les quatre phrases d'état des autorisations, les trois boutons (« Autoriser le micro », « Ouvrir les réglages du micro », « Ouvrir les réglages d'accessibilité »), le message « Nouvelle version : désactivez puis réactivez MALOREAN_VOX dans Accessibilité. », les deux phrases de conclusion et le bouton « Ouvrir l'accueil » des Réglages y ont chacun un texte non vide, sans espace au début ni à la fin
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
- Quand l'utilisateur ouvre l'accueil depuis les Réglages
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
