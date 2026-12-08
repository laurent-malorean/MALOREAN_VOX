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

### raccourci.choisir
Quand l'utilisateur presse un geste dans le contrôle « Raccourci » des Réglages, le système doit en faire le raccourci de dictée.

#### Critères d'acceptation

##### raccourci.choisir.combinaison
- Étant donné le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Ctrl+Maj+D
- Alors le raccourci de dictée devient « ⌃⇧D » et s'applique tout de suite
- Niveau : 1 (domaine) et 4 (bout en bout, Réglages pilotés par l'accessibilité)
- Test : ✅ crates/domain/tests/raccourci/choisir.rs, crates/infrastructure/tests/mac/reglages.rs

##### raccourci.choisir.touche-de-fonction
- Étant donné le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse F5
- Alors le raccourci de dictée devient « F5 »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/choisir.rs

##### raccourci.choisir.touche-de-fonction-avec-maj
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Maj+F5
- Alors le raccourci de dictée devient « ⇧F5 », sans message sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/choisir.rs

##### raccourci.choisir.touche-de-fonction-avec-option
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Option+F5
- Alors le raccourci de dictée devient « ⌥F5 », sans message sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/choisir.rs

##### raccourci.choisir.touche-seule
- Étant donné le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur tapote ⌥ gauche
- Alors le raccourci de dictée devient « ⌥ gauche »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/choisir.rs

##### raccourci.choisir.touche-speciale-avec-ctrl
- Étant donné le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Ctrl+Retour
- Alors le raccourci de dictée devient « ⌃Retour », sans message sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/choisir.rs

##### raccourci.choisir.pas-de-bascule-pendant-l-attente
- Étant donné le raccourci de dictée « ⌘ droite », aucune dictée en cours et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur tapote ⌘ droite
- Alors aucune dictée ne démarre et le panneau d'écoute n'apparaît pas
- Niveau : 2 (cas d'usage) et 4 (bout en bout, Réglages pilotés par l'accessibilité, événements simulés)
- Test : ✅ crates/application/tests/surveiller/choisir.rs, crates/infrastructure/tests/mac/reglages.rs

##### raccourci.choisir.s-applique-tout-de-suite
- Étant donné le raccourci de dictée « ⌘ droite », changé en « F5 » dans les Réglages
- Quand l'utilisateur tapote ⌘ droite, puis presse F5, sans relancer l'application
- Alors ⌘ droite ne déclenche rien et F5 bascule la dictée
- Niveau : 2 (cas d'usage) et 3 (adaptateur : événements simulés)
- Test : ✅ crates/application/tests/surveiller/choisir.rs, crates/infrastructure/tests/mac/raccourci_choisi.rs

##### raccourci.choisir.garde-apres-relance
- Étant donné le raccourci de dictée « F5 » choisi dans les Réglages
- Quand l'utilisateur relance l'application
- Alors le raccourci de dictée est toujours « F5 »
- Niveau : 3 (adaptateur : fichier des réglages)
- Test : ✅ crates/infrastructure/tests/reglages/enregistrer.rs

##### raccourci.choisir.touche-de-fonction-avec-maj-et-option
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Maj+Option+F5
- Alors le raccourci de dictée devient « ⌥⇧F5 », sans message sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/choisir.rs

##### raccourci.choisir.touche-de-fonction-avec-cmd
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Cmd+F5
- Alors le raccourci de dictée devient « ⌘F5 », sans message sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/choisir.rs

##### raccourci.choisir.ponctuation-avec-cmd
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Cmd+virgule
- Alors le raccourci de dictée devient « ⌘, », sans message sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/choisir.rs

##### raccourci.choisir.autre-touche-avec-ctrl
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Ctrl+Suppr (la touche d'effacement arrière, ⌫)
- Alors le raccourci de dictée devient « ⌃Suppr », sans message sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/choisir.rs

##### raccourci.choisir.fin-de-l-attente
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse F5, puis F6
- Alors le raccourci de dictée devient « F5 » et le reste : après F5, le contrôle montre « F5 », n'est plus en attente d'un geste et garde le focus
- Niveau : 2 (cas d'usage, faux d'interface)
- Test : ✅ crates/application/tests/surveiller/choisir.rs

##### raccourci.choisir.au-clavier
- Étant donné le raccourci de dictée « ⌘ droite » et le focus sur le contrôle « Raccourci », atteint par la touche Tab
- Quand l'utilisateur presse Espace, puis Ctrl+Maj+D
- Alors Espace met le contrôle en attente d'un geste (« Pressez un raccourci… ») sans changer le raccourci de dictée, puis le raccourci de dictée devient « ⌃⇧D »
- Niveau : 2 (cas d'usage, faux d'interface) et 4 (bout en bout, Réglages pilotés par l'accessibilité, événements simulés)
- Test : ✅ crates/application/tests/surveiller/choisir.rs, crates/infrastructure/tests/mac/reglages.rs

##### raccourci.choisir.modificateurs-puis-touche
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse ⌃ gauche, puis ⇧ gauche 80 ms après, puis D 80 ms après, puis relâche les trois touches
- Alors le raccourci de dictée devient « ⌃⇧D », et à aucun moment « ⌃ gauche » : les modificateurs pressés d'abord ne forment pas un geste à eux seuls
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/choisir.rs

##### raccourci.choisir.modificateur-maintenu
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse ⌥ gauche, le maintient 800 ms, puis le relâche sans autre touche
- Alors le raccourci de dictée reste « ⌘ droite », aucun message n'apparaît, et le contrôle reste en attente d'un geste
- Niveau : 1 (domaine) et 2 (cas d'usage, horloge de test)
- Test : ✅ crates/application/tests/surveiller/choisir.rs, crates/domain/tests/raccourci/choisir.rs

##### raccourci.choisir.deux-modificateurs-maintenus
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse ⌘ gauche et ⇧ gauche ensemble, les maintient 800 ms, puis les relâche sans autre touche
- Alors le raccourci de dictée reste « ⌘ droite », aucun message n'apparaît sous le contrôle « Raccourci », et le contrôle reste en attente d'un geste : une pression de F5 qui suit fait du raccourci de dictée « F5 »
- Niveau : 1 (domaine) et 2 (cas d'usage, horloge de test)
- Test : ✅ crates/application/tests/surveiller/choisir.rs, crates/domain/tests/raccourci/choisir.rs

##### raccourci.choisir.ordre-des-modificateurs
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse ⌘, puis ⇧, puis ⌥, puis ⌃, puis F5
- Alors le raccourci de dictée devient « ⌃⌥⇧⌘F5 » : les modificateurs s'affichent dans l'ordre ⌃⌥⇧⌘, quel que soit l'ordre de leur pression
- Niveau : 1 (domaine : même raccourci quel que soit l'ordre de pression, ordre gardé dans le fichier) et 1 (présentation : libellé « ⌃⌥⇧⌘F5 »)
- Test : ✅ crates/domain/tests/raccourci/choisir.rs, crates/macos/tests/presentation/reglages.rs

##### raccourci.choisir.cmd-w-pendant-l-attente
- Étant donné le raccourci de dictée « ⌘ droite », les Réglages au premier plan et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Cmd+W
- Alors le raccourci de dictée devient « ⌘W », sans message sous le contrôle « Raccourci »
- Et les Réglages restent ouverts : pendant l'attente d'un geste, ⌘W est un geste et ne ferme pas la fenêtre
- Niveau : 2 (cas d'usage, faux d'interface) et 4 (bout en bout, Réglages lus par l'accessibilité, événements simulés)
- Test : ✅ crates/application/tests/surveiller/choisir.rs, crates/domain/tests/raccourci/choisir.rs, crates/infrastructure/tests/mac/reglages.rs, crates/macos/tests/appkit/reglages_clavier.rs

##### raccourci.choisir.cote-de-la-touche-seule
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur tapote ⌘ gauche, puis, hors des Réglages, tapote ⌘ droite, puis ⌘ gauche
- Alors le raccourci de dictée devient « ⌘ gauche » ; le tapotement de ⌘ droite ne démarre aucune dictée, celui de ⌘ gauche en démarre une
- Niveau : 2 (cas d'usage)
- Test : ✅ crates/application/tests/surveiller/choisir.rs

##### raccourci.choisir.verrouillage-des-majuscules
- Étant donné le verrouillage des majuscules actif et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Ctrl+D
- Alors le raccourci de dictée devient « ⌃D », le même qu'avec le verrouillage des majuscules inactif
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/choisir.rs

##### raccourci.choisir.meme-raccourci
- Étant donné le raccourci de dictée « ⌘ droite », aucune dictée en cours et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur tapote ⌘ droite
- Alors le raccourci de dictée reste « ⌘ droite », sans message, et le contrôle n'est plus en attente d'un geste
- Niveau : 2 (cas d'usage, faux d'interface)
- Test : ✅ crates/application/tests/surveiller/choisir.rs

##### raccourci.choisir.pendant-la-dictee
- Étant donné le raccourci de dictée « ⌘ droite » et une dictée en écoute, démarrée par ce raccourci, avec le texte fixé « Bonjour. »
- Quand l'utilisateur choisit F5 dans le contrôle « Raccourci », puis tapote ⌘ droite, puis presse F5
- Alors le choix de F5 n'arrête pas la dictée, le tapotement de ⌘ droite ne l'arrête pas, et la pression de F5 qui suit l'arrête et écrit « Bonjour. »
- Niveau : 2 (cas d'usage, faux moteur, faux écrivain)
- Test : ✅ crates/application/tests/dicter/raccourci.rs

### raccourci.refuser-une-touche-de-texte
Si l'utilisateur choisit une lettre ou un chiffre sans ⌘ ni ⌃ (seul, ou avec Maj, Option ou les deux), alors le système doit refuser ce raccourci et montrer « Ce raccourci taperait du texte : ajoutez ⌘ ou ⌃. ».

#### Critères d'acceptation

##### raccourci.refuser-une-touche-de-texte.lettre
- Étant donné le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Maj+A
- Alors le raccourci de dictée ne change pas
- Et le message « Ce raccourci taperait du texte : ajoutez ⌘ ou ⌃. » apparaît sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/refuser.rs

##### raccourci.refuser-une-touche-de-texte.seule
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse A seule
- Alors le raccourci de dictée reste « ⌘ droite »
- Et le message « Ce raccourci taperait du texte : ajoutez ⌘ ou ⌃. » apparaît sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/refuser.rs

##### raccourci.refuser-une-touche-de-texte.option
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Option+E
- Alors le raccourci de dictée reste « ⌘ droite »
- Et le message « Ce raccourci taperait du texte : ajoutez ⌘ ou ⌃. » apparaît sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/refuser.rs

##### raccourci.refuser-une-touche-de-texte.maj-et-option
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Maj+Option+A
- Alors le raccourci de dictée reste « ⌘ droite »
- Et le message « Ce raccourci taperait du texte : ajoutez ⌘ ou ⌃. » apparaît sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/refuser.rs

##### raccourci.refuser-une-touche-de-texte.reste-en-attente
- Étant donné le raccourci de dictée « ⌘ droite » et Maj+A refusé dans le contrôle « Raccourci »
- Quand l'utilisateur presse ensuite F5, sans cliquer de nouveau sur le contrôle
- Alors le raccourci de dictée devient « F5 »
- Et le message sous le contrôle « Raccourci » disparaît
- Niveau : 2 (cas d'usage)
- Test : ✅ crates/application/tests/surveiller/choisir.rs

##### raccourci.refuser-une-touche-de-texte.non-garde
- Étant donné le raccourci de dictée « ⌘ droite » et Maj+A refusé dans le contrôle « Raccourci »
- Quand l'utilisateur relance l'application
- Alors le raccourci de dictée est toujours « ⌘ droite »
- Niveau : 3 (adaptateur : fichier des réglages)
- Test : ✅ crates/infrastructure/tests/reglages/enregistrer.rs

##### raccourci.refuser-une-touche-de-texte.chiffre
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse une touche de chiffre seule : un cas par essai, 1 de la rangée du haut, 5 du pavé numérique
- Alors le raccourci de dictée reste « ⌘ droite »
- Et le message « Ce raccourci taperait du texte : ajoutez ⌘ ou ⌃. » apparaît sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/refuser.rs

##### raccourci.refuser-une-touche-de-texte.lettre-accentuee
- Étant donné un clavier AZERTY, le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse la touche « é » seule
- Alors le raccourci de dictée reste « ⌘ droite »
- Et le message « Ce raccourci taperait du texte : ajoutez ⌘ ou ⌃. » apparaît sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/refuser.rs

### raccourci.refuser-une-touche-speciale-seule
Si l'utilisateur choisit Échap, Espace, Retour, Tab ou une flèche sans ⌘ ni ⌃ (seul, ou avec Maj, Option ou les deux), alors le système doit refuser ce raccourci et montrer « Cette touche ne peut pas servir seule : ajoutez ⌘ ou ⌃. ».

#### Critères d'acceptation

##### raccourci.refuser-une-touche-speciale-seule.echap-seule
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Échap seule
- Alors le raccourci de dictée reste « ⌘ droite »
- Et le message « Cette touche ne peut pas servir seule : ajoutez ⌘ ou ⌃. » apparaît sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/refuser.rs

##### raccourci.refuser-une-touche-speciale-seule.espace-avec-maj
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Maj+Espace
- Alors le raccourci de dictée reste « ⌘ droite »
- Et le message « Cette touche ne peut pas servir seule : ajoutez ⌘ ou ⌃. » apparaît sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/refuser.rs

##### raccourci.refuser-une-touche-speciale-seule.retour-seul
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Retour seul
- Alors le raccourci de dictée reste « ⌘ droite »
- Et le message « Cette touche ne peut pas servir seule : ajoutez ⌘ ou ⌃. » apparaît sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/refuser.rs

##### raccourci.refuser-une-touche-speciale-seule.tab-avec-option
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Option+Tab
- Alors le raccourci de dictée reste « ⌘ droite »
- Et le message « Cette touche ne peut pas servir seule : ajoutez ⌘ ou ⌃. » apparaît sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/refuser.rs

##### raccourci.refuser-une-touche-speciale-seule.fleche-avec-option
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Option+flèche gauche
- Alors le raccourci de dictée reste « ⌘ droite »
- Et le message « Cette touche ne peut pas servir seule : ajoutez ⌘ ou ⌃. » apparaît sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/refuser.rs

##### raccourci.refuser-une-touche-speciale-seule.espace-avec-maj-et-option
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Maj+Option+Espace
- Alors le raccourci de dictée reste « ⌘ droite »
- Et le message « Cette touche ne peut pas servir seule : ajoutez ⌘ ou ⌃. » apparaît sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/refuser.rs

##### raccourci.refuser-une-touche-speciale-seule.fleche-seule
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse flèche haut seule
- Alors le raccourci de dictée reste « ⌘ droite »
- Et le message « Cette touche ne peut pas servir seule : ajoutez ⌘ ou ⌃. » apparaît sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/refuser.rs

### raccourci.refuser-un-geste-hors-des-formes
Si l'utilisateur fait dans le contrôle « Raccourci » un geste qui n'est ni une touche seule, ni une touche de fonction (F1 à F12), ni une combinaison, ni un des refus ci-dessus, alors le système doit refuser ce geste (F13 à F19 comprises, seules ou avec des modificateurs), montrer « Ce geste ne peut pas servir de raccourci. » et laisser le contrôle « Raccourci » en attente d'un geste.

#### Critères d'acceptation

##### raccourci.refuser-un-geste-hors-des-formes.deux-modificateurs-tapotes
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur tapote ⌘ gauche et ⇧ gauche ensemble : il les presse puis les relâche en 200 ms, sans autre touche
- Alors le raccourci de dictée reste « ⌘ droite »
- Et le message « Ce geste ne peut pas servir de raccourci. » apparaît sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/refuser.rs

##### raccourci.refuser-un-geste-hors-des-formes.suppr-seule
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Suppr seule (la touche d'effacement arrière, ⌫)
- Alors le raccourci de dictée reste « ⌘ droite »
- Et le message « Ce geste ne peut pas servir de raccourci. » apparaît sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/refuser.rs

##### raccourci.refuser-un-geste-hors-des-formes.f13
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse F13
- Alors le raccourci de dictée reste « ⌘ droite »
- Et le message « Ce geste ne peut pas servir de raccourci. » apparaît sous le contrôle « Raccourci »
- Et le contrôle « Raccourci » reste en attente d'un geste : une pression de F5 qui suit, sans cliquer de nouveau sur le contrôle, fait du raccourci de dictée « F5 »
- Niveau : 1 (domaine) et 2 (cas d'usage, pour l'attente)
- Test : ✅ crates/application/tests/surveiller/choisir.rs, crates/domain/tests/raccourci/refuser.rs

##### raccourci.refuser-un-geste-hors-des-formes.reste-en-attente
- Étant donné le raccourci de dictée « ⌘ droite » et ⌘ gauche et ⇧ gauche tapotés ensemble, refusés dans le contrôle « Raccourci »
- Quand l'utilisateur presse ensuite F5, sans cliquer de nouveau sur le contrôle
- Alors le raccourci de dictée devient « F5 »
- Et le message sous le contrôle « Raccourci » disparaît
- Niveau : 2 (cas d'usage)
- Test : ✅ crates/application/tests/surveiller/choisir.rs

##### raccourci.refuser-un-geste-hors-des-formes.ponctuation-seule
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse la virgule seule
- Alors le raccourci de dictée reste « ⌘ droite »
- Et le message « Ce geste ne peut pas servir de raccourci. » apparaît sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/refuser.rs

##### raccourci.refuser-un-geste-hors-des-formes.f19-avec-cmd
- Étant donné le raccourci de dictée « ⌘ droite » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur presse Cmd+F19
- Alors le raccourci de dictée reste « ⌘ droite »
- Et le message « Ce geste ne peut pas servir de raccourci. » apparaît sous le contrôle « Raccourci »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/refuser.rs

##### raccourci.refuser-un-geste-hors-des-formes.message-remplace
- Étant donné le raccourci de dictée « ⌘ droite » et Maj+A refusé dans le contrôle « Raccourci », avec le message « Ce raccourci taperait du texte : ajoutez ⌘ ou ⌃. »
- Quand l'utilisateur presse ensuite F13
- Alors un seul message est affiché sous le contrôle « Raccourci » : « Ce geste ne peut pas servir de raccourci. »
- Niveau : 2 (cas d'usage, faux d'interface)
- Test : ✅ crates/application/tests/surveiller/choisir.rs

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
- Test : ✅ crates/application/tests/surveiller/choisir.rs, crates/infrastructure/tests/mac/raccourci_choisi.rs

##### raccourci.refuser-un-raccourci-de-macos.autre-application
- Étant donné « ⌃⇧D » pris par une autre application, et absent du faux catalogue des raccourcis de macOS
- Quand l'utilisateur presse Ctrl+Maj+D dans le contrôle « Raccourci »
- Alors le raccourci de dictée devient « ⌃⇧D », sans message sous le contrôle « Raccourci »
- Niveau : 2 (cas d'usage, faux catalogue des raccourcis de macOS)
- Test : ✅ crates/application/tests/surveiller/choisir.rs

##### raccourci.refuser-un-raccourci-de-macos.reste-en-attente
- Étant donné le raccourci de dictée « ⌘ droite » et ⌘Espace refusé dans le contrôle « Raccourci » car pris par macOS
- Quand l'utilisateur presse ensuite F5, sans cliquer de nouveau sur le contrôle
- Alors le raccourci de dictée devient « F5 »
- Et le message sous le contrôle « Raccourci » disparaît
- Niveau : 2 (cas d'usage, faux catalogue des raccourcis de macOS)
- Test : ✅ crates/application/tests/surveiller/choisir.rs

##### raccourci.refuser-un-raccourci-de-macos.desactive-dans-macos
- Étant donné le raccourci de Spotlight « ⌘Espace » désactivé dans macOS (inactif dans le faux catalogue des raccourcis de macOS)
- Quand l'utilisateur presse ⌘Espace dans le contrôle « Raccourci »
- Alors le raccourci de dictée devient « ⌘Espace », sans message sous le contrôle « Raccourci »
- Niveau : 2 (cas d'usage, faux catalogue des raccourcis de macOS)
- Test : ✅ crates/application/tests/surveiller/choisir.rs

##### raccourci.refuser-un-raccourci-de-macos.modificateurs-differents
- Étant donné « ⌘Espace » actif dans le faux catalogue des raccourcis de macOS, et « ⇧⌘Espace » absent
- Quand l'utilisateur presse Maj+Cmd+Espace dans le contrôle « Raccourci »
- Alors le raccourci de dictée devient « ⇧⌘Espace », sans message sous le contrôle « Raccourci »
- Niveau : 2 (cas d'usage, faux catalogue des raccourcis de macOS)
- Test : ✅ crates/application/tests/surveiller/choisir.rs

##### raccourci.refuser-un-raccourci-de-macos.dans-le-fichier
- Étant donné un fichier des réglages lisible qui contient les bips activés et le raccourci de dictée « ⌘Espace », actif dans le faux catalogue des raccourcis de macOS
- Quand l'application se lance
- Alors le raccourci de dictée en vigueur est « ⌘ droite » (valeur par défaut), les bips sont activés, et le fichier n'est pas mis de côté
- Et « ⌘Espace » reste dans le fichier des réglages, inchangé, tant que l'utilisateur ne choisit pas un autre raccourci
- Niveau : 2 (cas d'usage, faux catalogue des raccourcis de macOS)
- Test : ✅ crates/application/tests/regler/raccourci.rs

##### raccourci.refuser-un-raccourci-de-macos.catalogue-illisible
- Étant donné un faux catalogue des raccourcis de macOS qui ne peut pas être lu
- Quand l'utilisateur presse Ctrl+Maj+D dans le contrôle « Raccourci »
- Alors le raccourci de dictée devient « ⌃⇧D », sans message sous le contrôle « Raccourci »
- Niveau : 2 (cas d'usage, faux catalogue des raccourcis de macOS en échec)
- Test : ✅ crates/application/tests/surveiller/choisir.rs

### raccourci.annuler-l-attente
Quand l'utilisateur clique ailleurs dans les Réglages, ou clique une seconde fois sur le contrôle « Raccourci », pendant que ce contrôle attend un geste, le système doit mettre fin à l'attente sans changer le raccourci de dictée.

#### Critères d'acceptation

##### raccourci.annuler-l-attente.clic-ailleurs
- Étant donné le raccourci de dictée « ⌘ droite », aucune dictée en cours et le contrôle « Raccourci » en attente d'un geste, qui montre « Pressez un raccourci… »
- Quand l'utilisateur clique ailleurs dans les Réglages, puis tapote ⌘ droite
- Alors le contrôle « Raccourci » n'est plus en attente d'un geste et montre « ⌘ droite »
- Et le raccourci de dictée reste « ⌘ droite » : le tapotement de ⌘ droite démarre une dictée
- Niveau : 2 (cas d'usage, faux d'interface)
- Test : ✅ crates/application/tests/surveiller/choisir.rs

##### raccourci.annuler-l-attente.second-clic
- Étant donné le raccourci de dictée « ⌘ droite », aucune dictée en cours et le contrôle « Raccourci » en attente d'un geste, qui montre « Pressez un raccourci… »
- Quand l'utilisateur clique de nouveau sur le contrôle « Raccourci », puis tapote ⌘ droite
- Alors le contrôle « Raccourci » n'est plus en attente d'un geste et montre « ⌘ droite »
- Et le raccourci de dictée reste « ⌘ droite » : le tapotement de ⌘ droite démarre une dictée
- Niveau : 2 (cas d'usage, faux d'interface) et 4 (bout en bout, Réglages pilotés par l'accessibilité, événements simulés)
- Test : ✅ crates/application/tests/surveiller/choisir.rs, crates/infrastructure/tests/mac/reglages.rs

##### raccourci.annuler-l-attente.fermeture
- Étant donné le raccourci de dictée « ⌘ droite », aucune dictée en cours et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur ferme les Réglages, puis tapote ⌘ droite
- Alors le tapotement de ⌘ droite démarre une dictée
- Et, aux Réglages rouverts, le contrôle « Raccourci » montre « ⌘ droite » et n'est pas en attente d'un geste
- Niveau : 2 (cas d'usage, faux d'interface) et 4 (bout en bout, Réglages pilotés par l'accessibilité, événements simulés)
- Test : ✅ crates/application/tests/surveiller/choisir.rs, crates/infrastructure/tests/mac/reglages.rs

##### raccourci.annuler-l-attente.perte-du-premier-plan
- Étant donné le raccourci de dictée « ⌘ droite », aucune dictée en cours et le contrôle « Raccourci » en attente d'un geste
- Quand une autre application passe au premier plan, puis l'utilisateur y tapote ⌘ droite
- Alors le contrôle « Raccourci » n'est plus en attente d'un geste, le raccourci de dictée reste « ⌘ droite », et le tapotement démarre une dictée
- Niveau : 2 (cas d'usage, faux d'interface) et 4 (bout en bout, événements simulés)
- Test : ✅ crates/application/tests/surveiller/choisir.rs, crates/infrastructure/tests/mac/reglages.rs

### raccourci.retablir
Quand l'utilisateur choisit « Rétablir le raccourci par défaut », le système doit remettre le raccourci de dictée à « ⌘ droite ».

#### Critères d'acceptation

##### raccourci.retablir.defaut
- Étant donné le raccourci de dictée « F5 »
- Quand l'utilisateur choisit « Rétablir le raccourci par défaut »
- Alors le raccourci de dictée redevient « ⌘ droite »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/raccourci/retablir.rs

##### raccourci.retablir.deja-par-defaut
- Étant donné le raccourci de dictée « ⌘ droite »
- Quand l'utilisateur choisit « Rétablir le raccourci par défaut »
- Alors le raccourci de dictée reste « ⌘ droite », sans message, et une dictée démarre toujours au tapotement de ⌘ droite
- Niveau : 1 (domaine) et 2 (cas d'usage)
- Test : ✅ crates/application/tests/surveiller/choisir.rs, crates/domain/tests/raccourci/retablir.rs

##### raccourci.retablir.pendant-l-attente
- Étant donné le raccourci de dictée « F5 » et le contrôle « Raccourci » en attente d'un geste
- Quand l'utilisateur choisit « Rétablir le raccourci par défaut »
- Alors le contrôle « Raccourci » n'est plus en attente d'un geste et montre « ⌘ droite », et le raccourci de dictée est « ⌘ droite »
- Niveau : 2 (cas d'usage, faux d'interface)
- Test : ✅ crates/application/tests/surveiller/choisir.rs

##### raccourci.retablir.efface-le-message
- Étant donné le raccourci de dictée « F5 » et Maj+A refusé dans le contrôle « Raccourci », avec son message
- Quand l'utilisateur choisit « Rétablir le raccourci par défaut »
- Alors le raccourci de dictée est « ⌘ droite » et le message sous le contrôle « Raccourci » disparaît
- Niveau : 2 (cas d'usage, faux d'interface)
- Test : ✅ crates/application/tests/surveiller/choisir.rs

##### raccourci.retablir.s-applique-et-se-garde
- Étant donné le raccourci de dictée « F5 »
- Quand l'utilisateur choisit « Rétablir le raccourci par défaut », presse F5, tapote ⌘ droite, puis relance l'application
- Alors F5 ne déclenche rien, le tapotement de ⌘ droite démarre une dictée, et après la relance le raccourci de dictée est toujours « ⌘ droite »
- Niveau : 2 (cas d'usage) et 3 (adaptateur : fichier des réglages)
- Test : ✅ crates/application/tests/surveiller/choisir.rs, crates/infrastructure/tests/reglages/enregistrer.rs

## Règles de l'ontologie appliquées

- `langue-de-dictee.fixe-pendant-la-dictee` : La langue de dictée d'une dictée ne change pas pendant celle-ci.
- `reglages.illisibles-mis-de-cote` : Un fichier des réglages illisible n'est jamais réécrit : il est mis de côté et les valeurs par défaut s'appliquent.
- `raccourci.pas-celui-de-macos` : Un raccourci de dictée ne peut pas être un raccourci déjà pris par macOS. Un raccourci pris par une autre application est accepté.
