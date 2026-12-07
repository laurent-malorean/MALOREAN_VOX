# Spécification — Dictée

État : **brouillon, à valider par l'utilisateur** (07/12/2026). Remplace la version en texte libre du même jour.

## Objet
L'utilisateur démarre une dictée, parle, l'arrête : le texte reconnu s'écrit d'un bloc dans le champ actif de l'application au premier plan.

## Concepts utilisés
Dictée, Écoute, Moteur de dictée, Texte provisoire, Texte fixé, Texte reconnu, Silence, Niveau du micro, Langue de dictée, Préparation de la langue, Écriture, Champ actif, Application au premier plan, Saisie sécurisée, Raccourci de dictée, Menu de l'icône, Icône de la barre des menus, Panneau d'écoute, Message, Autorisation, Accueil, Micro, Bip.

## Couverture
Stratégie : `doc/tests/strategie.md`. 0 critère testé sur 56 (aucun code).

## Exigences

### dictee.demarrer
Règle appliquée : ontologie › raccourci.bascule, dictee.une-seule-a-la-fois

Quand l'utilisateur tapote le raccourci de dictée ou choisit « Démarrer la dictée » alors qu'aucune dictée n'est en cours, le système doit démarrer une dictée.

#### Critères d'acceptation

##### dictee.demarrer.raccourci
- Étant donné les autorisations accordées et aucune dictée en cours
- Quand l'utilisateur tapote le raccourci de dictée
- Alors une dictée démarre et le panneau d'écoute apparaît
- Niveau : 2 (cas d'usage) et 4 (bout en bout)
- Test : ❌ aucun

##### dictee.demarrer.menu
- Étant donné les autorisations accordées et aucune dictée en cours
- Quand l'utilisateur choisit « Démarrer la dictée » dans le menu de l'icône
- Alors une dictée démarre et le panneau d'écoute apparaît
- Niveau : 2 (cas d'usage) et 4 (bout en bout)
- Test : ❌ aucun

##### dictee.demarrer.une-seule
- Étant donné une dictée en écoute
- Quand une seconde demande de démarrage arrive par le raccourci de dictée
- Alors aucune seconde dictée ne démarre : la dictée en cours s'arrête, et il y a au plus une dictée en cours à tout instant
- Niveau : 1 (domaine)
- Test : ❌ aucun

##### dictee.demarrer.deux-tapotements-rapides
- Étant donné aucune dictée en cours et la langue de dictée déjà préparée
- Quand l'utilisateur tapote le raccourci de dictée deux fois, à 300 ms d'intervalle
- Alors une dictée démarre puis s'arrête : le premier tapotement n'est pas perdu
- Et rien n'est écrit (texte reconnu vide) et il n'y a plus de dictée en cours
- Niveau : 2 (cas d'usage, horloge de test)
- Test : ❌ aucun

### dictee.refuser-sans-autorisation
Règle appliquée : ontologie › autorisation.requise-pour-dicter

Si l'utilisateur demande une dictée alors qu'une autorisation n'est pas accordée, alors le système doit refuser de démarrer et ouvrir l'accueil.

#### Critères d'acceptation

##### dictee.refuser-sans-autorisation.micro
- Étant donné l'autorisation micro non accordée
- Quand l'utilisateur tapote le raccourci de dictée
- Alors aucune dictée ne démarre
- Et l'accueil s'ouvre
- Niveau : 2 (cas d'usage)
- Test : ❌ aucun

##### dictee.refuser-sans-autorisation.accessibilite
- Étant donné l'autorisation accessibilité non accordée
- Quand l'utilisateur choisit « Démarrer la dictée » dans le menu de l'icône
- Alors aucune dictée ne démarre
- Et l'accueil s'ouvre
- Niveau : 2 (cas d'usage)
- Test : ❌ aucun

##### dictee.refuser-sans-autorisation.les-deux
- Étant donné les autorisations micro et accessibilité non accordées et les bips activés
- Quand l'utilisateur choisit « Démarrer la dictée » dans le menu de l'icône
- Alors aucune dictée ne démarre, le panneau d'écoute n'apparaît pas et aucun bip n'est joué
- Et l'accueil s'ouvre
- Niveau : 2 (cas d'usage, faux état des autorisations, faux lecteur de sons)
- Test : ❌ aucun

### dictee.montrer-l-ecoute
Règle appliquée : ontologie › panneau-d-ecoute.sans-focus

Tant qu'une dictée est en écoute, le système doit montrer le panneau d'écoute avec un voyant et le niveau du micro.

#### Critères d'acceptation

##### dictee.montrer-l-ecoute.niveau
- Étant donné une dictée en écoute
- Quand le moteur de dictée envoie un niveau du micro
- Alors le panneau d'écoute montre ce niveau
- Et il ne montre aucun texte
- Niveau : 2 (cas d'usage) et 4 (bout en bout)
- Test : ❌ aucun

##### dictee.montrer-l-ecoute.focus-garde
- Étant donné l'utilisateur dans un champ de texte d'une autre application
- Quand une dictée démarre
- Alors cette application reste au premier plan et le curseur reste dans son champ
- Niveau : 4 (bout en bout : l'application cible reste au premier plan)
- Test : ❌ aucun

##### dictee.montrer-l-ecoute.position
- Étant donné l'application cible au premier plan, en plein écran, sur l'écran principal
- Quand une dictée démarre
- Alors le panneau d'écoute est visible au-dessus de l'application cible, centré horizontalement sur cet écran (à 1 point près) et dans sa moitié basse
- Niveau : 4 (bout en bout, position lue par l'accessibilité)
- Test : ❌ aucun

### dictee.montrer-la-preparation
Tant que la préparation de la langue est en cours, le système doit montrer le message « Préparation de la langue… » dans le panneau d'écoute.

#### Critères d'acceptation

##### dictee.montrer-la-preparation.premier-usage
- Étant donné une langue de dictée dont macOS n'a pas encore le modèle
- Quand une dictée démarre
- Alors le panneau d'écoute montre « Préparation de la langue… » jusqu'au début de l'écoute
- Niveau : 2 (cas d'usage, faux moteur qui envoie « préparation »)
- Test : ❌ aucun

##### dictee.montrer-la-preparation.langue-prete
- Étant donné une langue de dictée déjà préparée
- Quand une dictée démarre
- Alors l'écoute commence sans que « Préparation de la langue… » apparaisse
- Niveau : 2 (cas d'usage, faux moteur)
- Test : ❌ aucun

##### dictee.montrer-la-preparation.silence-ne-compte-pas
- Étant donné une préparation de la langue qui dure 60 s
- Quand l'horloge avance de 60 s sans aucun texte
- Alors la dictée ne s'arrête pas : le délai de silence de 30 s ne commence qu'au début de l'écoute
- Niveau : 1 (domaine, horloge de test)
- Test : ❌ aucun

### dictee.echec-de-preparation
Si la préparation de la langue échoue, alors le système doit montrer le message « Impossible de préparer la langue : vérifiez la connexion. » et revenir au repos.

#### Critères d'acceptation

##### dictee.echec-de-preparation.sans-reseau
- Étant donné une langue de dictée à préparer et aucune connexion
- Quand une dictée démarre
- Alors le message « Impossible de préparer la langue : vérifiez la connexion. » apparaît dans le panneau d'écoute
- Et la dictée revient au repos sans rien écrire
- Niveau : 2 (cas d'usage, faux moteur qui échoue)
- Test : ❌ aucun

##### dictee.echec-de-preparation.nouvelle-tentative
- Étant donné une préparation de la langue qui a échoué et la dictée revenue au repos
- Quand l'utilisateur tapote à nouveau le raccourci de dictée
- Alors une nouvelle dictée démarre et « Préparation de la langue… » apparaît de nouveau
- Niveau : 2 (cas d'usage, faux moteur)
- Test : ❌ aucun

### dictee.arreter
Règle appliquée : ontologie › raccourci.bascule, dictee.tout-arret-ecrit, dictee.pas-d-annulation

Quand l'utilisateur tapote le raccourci de dictée ou choisit « Arrêter la dictée » pendant une dictée, le système doit arrêter la dictée et écrire le texte reconnu.

#### Critères d'acceptation

##### dictee.arreter.raccourci
- Étant donné une dictée en écoute dont le texte fixé est « Bonjour. »
- Quand l'utilisateur tapote le raccourci de dictée
- Alors « Bonjour. » est écrit et le panneau d'écoute disparaît
- Niveau : 2 (cas d'usage) et 4 (bout en bout)
- Test : ❌ aucun

##### dictee.arreter.menu
- Étant donné une dictée en écoute dont le texte fixé est « Bonjour. »
- Quand l'utilisateur choisit « Arrêter la dictée » dans le menu de l'icône
- Alors « Bonjour. » est écrit
- Niveau : 2 (cas d'usage)
- Test : ❌ aucun

##### dictee.arreter.provisoire-fixe
- Étant donné une dictée en écoute avec le texte fixé « Bonjour. » et le texte provisoire « à tous »
- Quand l'utilisateur arrête la dictée
- Alors « Bonjour. à tous » est écrit
- Niveau : 1 (domaine)
- Test : ❌ aucun

##### dictee.arreter.plusieurs-textes-fixes
- Étant donné une dictée en écoute qui a reçu le texte fixé « Bonjour. », puis le texte fixé « Comment ça va ? », puis le texte provisoire « à tous »
- Quand l'utilisateur arrête la dictée
- Alors le texte reconnu contient « Bonjour. », « Comment ça va ? » et « à tous », dans cet ordre, chacun une seule fois
- Niveau : 1 (domaine)
- Test : ❌ aucun

##### dictee.arreter.provisoire-corrige
- Étant donné une dictée en écoute qui a reçu le texte provisoire « bon jour », puis le texte provisoire « bonjour »
- Quand l'utilisateur arrête la dictée
- Alors le texte reconnu est « bonjour » : seul le dernier texte provisoire compte
- Niveau : 1 (domaine)
- Test : ❌ aucun

##### dictee.arreter.pendant-la-preparation
- Étant donné une dictée en préparation de la langue
- Quand l'utilisateur tapote le raccourci de dictée
- Alors la dictée s'arrête, rien n'est écrit et il n'y a plus de dictée en cours
- Niveau : 1 (domaine) et 2 (cas d'usage, faux moteur)
- Test : ❌ aucun

##### dictee.arreter.echap-n-annule-pas
- Étant donné une dictée en écoute dont le texte fixé est « Bonjour. »
- Quand l'utilisateur presse Échap
- Alors la dictée continue
- Et quand l'utilisateur tapote ensuite le raccourci de dictée, « Bonjour. » est écrit
- Niveau : 2 (cas d'usage) et 3 (adaptateur : événements simulés)
- Test : ❌ aucun

##### dictee.arreter.arret-simultane
- Étant donné une dictée en écoute dont le texte fixé est « Bonjour. »
- Quand l'utilisateur tapote le raccourci de dictée et choisit « Arrêter la dictée » à 10 ms d'intervalle
- Alors « Bonjour. » est écrit une seule fois
- Niveau : 2 (cas d'usage)
- Test : ❌ aucun

##### dictee.arreter.tapotement-pendant-l-ecriture
- Étant donné l'écriture en cours d'un texte reconnu de 2 000 caractères
- Quand l'utilisateur tapote le raccourci de dictée
- Alors les 2 000 caractères sont écrits une seule fois, sans coupure ni répétition
- Niveau : 2 (cas d'usage, faux écrivain lent) et 3 (adaptateur : application cible)
- Test : ❌ aucun

### dictee.arreter-au-silence
Règle appliquée : ontologie › dictee.silence-arrete, dictee.tout-arret-ecrit

Quand le silence dure trente secondes pendant l'écoute, le système doit arrêter la dictée et écrire le texte reconnu.

#### Critères d'acceptation

##### dictee.arreter-au-silence.trente-secondes
- Étant donné une dictée en écoute dont le dernier texte est arrivé il y a 30 s
- Quand le délai expire
- Alors la dictée s'arrête et le texte reconnu est écrit
- Niveau : 1 (domaine, horloge de test)
- Test : ❌ aucun

##### dictee.arreter-au-silence.niveau-ne-compte-pas
- Étant donné une dictée en écoute qui ne reçoit que des niveaux du micro depuis 30 s
- Quand le délai expire
- Alors la dictée s'arrête
- Niveau : 1 (domaine, horloge de test)
- Test : ❌ aucun

##### dictee.arreter-au-silence.vingt-neuf-secondes
- Étant donné une dictée en écoute dont le dernier texte est arrivé il y a 29 s
- Quand l'horloge avance de 0,9 s
- Alors la dictée est toujours en écoute
- Niveau : 1 (domaine, horloge de test)
- Test : ❌ aucun

##### dictee.arreter-au-silence.parole-relance-le-delai
- Étant donné une dictée en écoute dont l'écoute a commencé à 0 s et qui reçoit le texte provisoire « bonjour » à 20 s
- Quand l'horloge atteint 49 s, puis 50 s
- Alors la dictée est en écoute à 49 s et s'arrête à 50 s
- Niveau : 1 (domaine, horloge de test)
- Test : ❌ aucun

##### dictee.arreter-au-silence.texte-vide-ne-compte-pas
- Étant donné une dictée en écoute dont l'écoute a commencé à 0 s et qui reçoit un texte provisoire vide à 20 s
- Quand l'horloge atteint 30 s
- Alors la dictée s'arrête
- Niveau : 1 (domaine, horloge de test)
- Test : ❌ aucun

##### dictee.arreter-au-silence.sans-aucune-parole
- Étant donné une dictée dont l'écoute a commencé à 0 s et qui ne reçoit aucun texte
- Quand l'horloge atteint 30 s
- Alors la dictée s'arrête, rien n'est écrit et aucun message n'apparaît
- Niveau : 1 (domaine, horloge de test)
- Test : ❌ aucun

##### dictee.arreter-au-silence.arret-simultane
- Étant donné une dictée en écoute dont le texte fixé est « Bonjour. » et dont le délai de silence expire
- Quand l'utilisateur tapote le raccourci de dictée au même instant
- Alors « Bonjour. » est écrit une seule fois
- Niveau : 2 (cas d'usage, horloge de test)
- Test : ❌ aucun

### dictee.arret-du-moteur
Règle appliquée : ontologie › dictee.tout-arret-ecrit

Si le moteur de dictée s'arrête de lui-même pendant l'écoute, alors le système doit écrire le texte reconnu puis montrer le message « La dictée s'est arrêtée. ».

#### Critères d'acceptation

##### dictee.arret-du-moteur.texte-garde
- Étant donné une dictée en écoute dont le texte fixé est « Bonjour. »
- Quand le moteur de dictée envoie un échec
- Alors « Bonjour. » est écrit
- Et le message « La dictée s'est arrêtée. » apparaît
- Niveau : 2 (cas d'usage, faux moteur)
- Test : ❌ aucun

##### dictee.arret-du-moteur.provisoire-garde
- Étant donné une dictée en écoute avec le texte fixé « Bonjour. » et le texte provisoire « à tous »
- Quand le moteur de dictée envoie un échec
- Alors « Bonjour. à tous » est écrit
- Niveau : 2 (cas d'usage, faux moteur)
- Test : ❌ aucun

##### dictee.arret-du-moteur.programme-termine
- Étant donné une dictée en écoute dont le texte fixé est « Bonjour. »
- Quand le programme du moteur de dictée se termine sans envoyer d'événement
- Alors « Bonjour. » est écrit
- Et le message « La dictée s'est arrêtée. » apparaît
- Niveau : 2 (cas d'usage, faux moteur qui ferme sa sortie) et 3 (adaptateur : programme Swift terminé)
- Test : ❌ aucun

##### dictee.arret-du-moteur.message-trois-secondes
- Étant donné le message « La dictée s'est arrêtée. » apparu dans le panneau d'écoute
- Quand l'horloge avance de 2,9 s, puis de 0,1 s
- Alors le message est encore visible à 2,9 s, puis le panneau d'écoute disparaît à 3 s
- Niveau : 2 (cas d'usage, horloge de test)
- Test : ❌ aucun

### dictee.aucun-micro
Si aucun micro n'est disponible au démarrage, alors le système doit montrer le message « Aucun micro disponible. » et revenir au repos.

#### Critères d'acceptation

##### dictee.aucun-micro.debranche
- Étant donné aucun micro disponible
- Quand une dictée démarre
- Alors le message « Aucun micro disponible. » apparaît
- Et la dictée revient au repos
- Niveau : 2 (cas d'usage, faux moteur)
- Test : ❌ aucun

##### dictee.aucun-micro.micro-choisi-debranche
- Étant donné le micro « Micro USB » choisi dans les Réglages, débranché, et le micro de macOS disponible
- Quand une dictée démarre
- Alors la dictée écoute le micro de macOS
- Et les Réglages montrent toujours « Micro USB » comme micro choisi
- Niveau : 2 (cas d'usage, faux catalogue des micros)
- Test : ❌ aucun

### dictee.ecrire
Règle appliquée : ontologie › ecriture.sans-presse-papiers, ecriture.toujours-envoyee, ecriture.vers-le-champ-actif-a-l-arret, dictee.son-reste-sur-le-mac

Quand une dictée s'arrête, le système doit écrire le texte reconnu d'un bloc, à la position du curseur du champ actif.

#### Critères d'acceptation

##### dictee.ecrire.caracteres
- Étant donné le texte reconnu « Déjà là : « œuvre » — ok 😀 »
- Quand la dictée s'arrête
- Alors exactement ce texte est écrit, accents, guillemets et émoji compris
- Niveau : 3 (adaptateur : frappe vers l'application cible)
- Test : ❌ aucun

##### dictee.ecrire.presse-papiers-intact
- Étant donné le presse-papiers contenant « avant »
- Quand une dictée s'arrête et que son texte est écrit
- Alors le presse-papiers contient toujours « avant »
- Niveau : 3 (adaptateur)
- Test : ❌ aucun

##### dictee.ecrire.sans-champ-detecte
- Étant donné macOS ne signalant aucun champ actif
- Quand une dictée s'arrête avec un texte reconnu non vide
- Alors le texte reconnu est envoyé quand même
- Niveau : 2 (cas d'usage)
- Test : ❌ aucun

##### dictee.ecrire.autre-application
- Étant donné une dictée démarrée alors que l'application cible A est au premier plan
- Quand l'application cible B passe au premier plan, avec le curseur dans son champ, puis que la dictée s'arrête
- Alors le texte reconnu s'écrit dans l'application cible B
- Et l'application cible A ne reçoit rien
- Niveau : 4 (bout en bout : deux applications cibles)
- Test : ❌ aucun

##### dictee.ecrire.espace-finale
- Étant donné le texte reconnu « Bonjour. »
- Quand la dictée s'arrête
- Alors l'application cible reçoit « Bonjour. » suivi d'une espace ; deux dictées successives « Bonjour. » et « Merci. » donnent « Bonjour. Merci. » suivi d'une espace
- Et dans les autres critères, « X est écrit » veut dire « X suivi de cette espace »
- Niveau : 2 (cas d'usage, faux écrivain) et 3 (adaptateur : application cible)
- Test : ❌ aucun

##### dictee.ecrire.selection-remplacee
- Étant donné l'application cible contenant « abc def » avec « def » sélectionné
- Quand une dictée s'arrête avec le texte reconnu « Bonjour. »
- Alors l'application cible contient « abc Bonjour. » suivi d'une espace
- Niveau : 3 (adaptateur : application cible)
- Test : ❌ aucun

##### dictee.ecrire.long
- Étant donné un texte reconnu de 2 000 caractères avec accents, guillemets et émoji
- Quand la dictée s'arrête
- Alors exactement ces 2 000 caractères sont écrits, dans l'ordre
- Niveau : 3 (adaptateur : application cible)
- Test : ❌ aucun

##### dictee.ecrire.frappe-pendant-l-ecriture
- Étant donné l'écriture en cours d'un texte reconnu de 2 000 caractères
- Quand l'utilisateur tape « x »
- Alors l'application cible reçoit aussi « x » : la frappe n'est pas bloquée
- Niveau : 3 (adaptateur : application cible, événements simulés)
- Test : ❌ aucun

##### dictee.ecrire.rien-garde
- Étant donné une dictée alimentée par un fichier audio produit par `say`
- Quand la dictée démarre, s'arrête et que son texte est écrit
- Alors aucun fichier n'a été créé ni modifié dans le dossier de l'application ni dans le dossier temporaire de l'utilisateur
- Et le programme du moteur de dictée n'a ouvert aucune connexion réseau
- Niveau : 3 (adaptateur : relevé des fichiers et des connexions du programme du moteur de dictée)
- Test : ❌ aucun

### dictee.rien-si-vide
Règle appliquée : ontologie › ecriture.rien-si-texte-vide

Si le texte reconnu est vide à l'arrêt, alors le système ne doit rien écrire.

#### Critères d'acceptation

##### dictee.rien-si-vide.aucune-parole
- Étant donné une dictée sans aucun texte reconnu
- Quand l'utilisateur l'arrête
- Alors rien n'est écrit, pas même une espace, et aucun message n'apparaît
- Niveau : 1 (domaine)
- Test : ❌ aucun

### dictee.refuser-en-saisie-securisee
Règle appliquée : ontologie › ecriture.refusee-en-saisie-securisee

Si la saisie sécurisée est active à l'arrêt, alors le système ne doit rien écrire et doit montrer le message « Champ de mot de passe : rien n'a été écrit. ».

#### Critères d'acceptation

##### dictee.refuser-en-saisie-securisee.mot-de-passe
- Étant donné la saisie sécurisée active
- Quand une dictée s'arrête avec un texte reconnu non vide
- Alors rien n'est écrit
- Et le message « Champ de mot de passe : rien n'a été écrit. » apparaît
- Niveau : 2 (cas d'usage) et 3 (adaptateur : champ sécurisé dans l'application cible)
- Test : ❌ aucun

##### dictee.refuser-en-saisie-securisee.levee-avant-l-arret
- Étant donné la saisie sécurisée active au démarrage de la dictée, puis levée
- Quand la dictée s'arrête avec le texte reconnu « Bonjour. »
- Alors « Bonjour. » est écrit et aucun message n'apparaît
- Niveau : 2 (cas d'usage, faux état de la saisie sécurisée)
- Test : ❌ aucun

### dictee.biper
Là où les bips sont activés, le système doit jouer un bip au début de l'écoute et un bip à la fin de la dictée.

#### Critères d'acceptation

##### dictee.biper.actives
- Étant donné les bips activés
- Quand une dictée démarre puis s'arrête
- Alors un bip est joué au début de l'écoute et un à la fin
- Niveau : 2 (cas d'usage, faux lecteur de sons)
- Test : ❌ aucun

##### dictee.biper.desactives
- Étant donné les bips désactivés
- Quand une dictée démarre puis s'arrête
- Alors aucun bip n'est joué
- Niveau : 2 (cas d'usage, faux lecteur de sons)
- Test : ❌ aucun

##### dictee.biper.apres-la-preparation
- Étant donné les bips activés et une langue de dictée à préparer
- Quand une dictée démarre
- Alors aucun bip n'est joué pendant la préparation de la langue, et un bip est joué quand l'écoute commence
- Niveau : 2 (cas d'usage, faux moteur, faux lecteur de sons)
- Test : ❌ aucun

##### dictee.biper.silence
- Étant donné les bips activés et une dictée en écoute
- Quand la dictée s'arrête après 30 s de silence
- Alors un bip de fin est joué
- Niveau : 2 (cas d'usage, horloge de test, faux lecteur de sons)
- Test : ❌ aucun

### dictee.montrer-l-etat-dans-l-icone
Tant qu'une dictée est en cours, le système doit montrer l'icône de la barre des menus dans son aspect « dictée en cours » et proposer « Arrêter la dictée » dans le menu de l'icône.

#### Critères d'acceptation

##### dictee.montrer-l-etat-dans-l-icone.en-cours
- Étant donné une dictée en cours
- Quand l'utilisateur ouvre le menu de l'icône
- Alors l'icône a l'aspect « dictée en cours » et le menu propose « Arrêter la dictée »
- Niveau : 4 (bout en bout, lecture du menu par l'accessibilité)
- Test : ❌ aucun

##### dictee.montrer-l-etat-dans-l-icone.preparation
- Étant donné une dictée en préparation de la langue
- Quand l'utilisateur ouvre le menu de l'icône
- Alors l'icône a l'aspect « dictée en cours » et le menu propose « Arrêter la dictée »
- Niveau : 2 (cas d'usage)
- Test : ❌ aucun

##### dictee.montrer-l-etat-dans-l-icone.retour-au-repos
- Étant donné une dictée qui vient de s'arrêter et dont le texte est écrit
- Quand l'utilisateur ouvre le menu de l'icône
- Alors l'icône n'a plus l'aspect « dictée en cours » et le menu propose « Démarrer la dictée »
- Niveau : 2 (cas d'usage) et 4 (bout en bout)
- Test : ❌ aucun

## Critères de succès
- Au calme, l'écoute commence moins de 500 ms après le tapotement (mesuré dans MALOREAN_NOTES : 376 à 443 ms).
- L'écriture fonctionne dans Safari, Chrome, Firefox, Notes, Mail, VS Code, Terminal, Slack et Word.

## Hypothèses
Choix par défaut faits par l'agent le 07/12/2026, à corriger à l'usage :
- Le texte reconnu est toujours suivi d'une espace, pour que deux dictées ne se collent pas.
- S'il y a une sélection dans le champ actif, le texte reconnu la remplace.
- Un message reste 3 s dans le panneau d'écoute.
- Le panneau d'écoute apparaît en bas au centre de l'écran de l'application au premier plan, y compris au-dessus d'une application en plein écran.
- Si le micro choisi est débranché, la dictée utilise le micro de macOS.
- Une frappe de l'utilisateur pendant l'écriture n'est pas bloquée.

## Hors périmètre
- Retouche du texte par une IA, vocabulaire personnalisé, plusieurs langues dans une même dictée.
- Historique des dictées ; texte montré pendant l'écoute.
- Mode « maintenir pour parler ».
- Commandes vocales.
- « Quitter » pendant une dictée : l'application quitte sans écrire, le texte reconnu est perdu (décidé le 07/12/2026).
