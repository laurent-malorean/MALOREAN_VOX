<!-- Généré par toolbox-checks à partir de doc/specs/ et doc/ontology/ — ne pas modifier.
     Régénérer : python3 tools/toolbox-checks/toolbox_checks.py extract -->

# Extrait de spécification — reglages-attente-equitable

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

## Règles de l'ontologie appliquées

Aucune.
