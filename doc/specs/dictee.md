# Spécification — Dictée

État : **brouillon, à valider par l'utilisateur** (07/12/2026). Remplace la version en texte libre du même jour.

## Objet
L'utilisateur démarre une dictée, parle, l'arrête : le texte reconnu s'écrit d'un bloc dans le champ actif de l'application au premier plan.

## Concepts utilisés
Dictée, Écoute, Moteur de dictée, Texte provisoire, Texte fixé, Texte reconnu, Silence, Niveau du micro, Langue de dictée, Préparation de la langue, Écriture, Champ actif, Application au premier plan, Saisie sécurisée, Raccourci de dictée, Menu de l'icône, Icône de la barre des menus, Panneau d'écoute, Message, Autorisation, Accueil, Micro, Bip.

## Couverture
Stratégie : `doc/tests/strategie.md`. 0 critère testé (aucun code).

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

### dictee.montrer-la-preparation
Tant que la préparation de la langue est en cours, le système doit montrer le message « Préparation de la langue… » dans le panneau d'écoute.

#### Critères d'acceptation

##### dictee.montrer-la-preparation.premier-usage
- Étant donné une langue de dictée dont macOS n'a pas encore le modèle
- Quand une dictée démarre
- Alors le panneau d'écoute montre « Préparation de la langue… » jusqu'au début de l'écoute
- Niveau : 2 (cas d'usage, faux moteur qui envoie « préparation »)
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

### dictee.ecrire
Règle appliquée : ontologie › ecriture.sans-presse-papiers, ecriture.toujours-envoyee, ecriture.vers-le-champ-actif-a-l-arret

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
- Étant donné une dictée démarrée dans Notes
- Quand l'utilisateur passe à Mail, place le curseur dans un message, puis arrête la dictée
- Alors le texte reconnu s'écrit dans Mail
- Niveau : 4 (bout en bout : deux applications cibles)
- Test : ❌ aucun

### dictee.rien-si-vide
Règle appliquée : ontologie › ecriture.rien-si-texte-vide

Si le texte reconnu est vide à l'arrêt, alors le système ne doit rien écrire.

#### Critères d'acceptation

##### dictee.rien-si-vide.aucune-parole
- Étant donné une dictée sans aucun texte reconnu
- Quand l'utilisateur l'arrête
- Alors rien n'est écrit et aucun message n'apparaît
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

### dictee.montrer-l-etat-dans-l-icone
Tant qu'une dictée est en cours, le système doit montrer l'icône de la barre des menus dans son aspect « dictée en cours » et proposer « Arrêter la dictée » dans le menu de l'icône.

#### Critères d'acceptation

##### dictee.montrer-l-etat-dans-l-icone.en-cours
- Étant donné une dictée en cours
- Quand l'utilisateur ouvre le menu de l'icône
- Alors l'icône a l'aspect « dictée en cours » et le menu propose « Arrêter la dictée »
- Niveau : 4 (bout en bout, lecture du menu par l'accessibilité)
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
