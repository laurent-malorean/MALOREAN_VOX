# Spécification — Dictée

État : **validé par l'utilisateur** (07/12/2026). Remplace la version en texte libre du même jour.

## Objet
L'utilisateur démarre une dictée, parle, l'arrête : le texte reconnu s'écrit d'un bloc dans le champ actif de l'application au premier plan.

## Concepts utilisés
Dictée, Démarrage, Écoute, Moteur de dictée, Texte provisoire, Texte fixé, Texte reconnu, Silence, Niveau du micro, Langue de dictée, Préparation de la langue, Écriture, Champ actif, Application au premier plan, Saisie sécurisée, Destination, Écriture interrompue, Arrêt d'une écriture expirée, Numéro d'écriture, Raccourci de dictée, Menu de l'icône, Icône de la barre des menus, Panneau d'écoute, Voyant, Message, Autorisation, Accueil, Micro, Bip.

## Couverture
206 critères, 206 testés, 0 sans test.

Sauf mention contraire, les messages s'affichent dans le panneau d'écoute, et les textes attendus sont ceux d'un Mac dont la langue préférée est `fr-FR`. « X est écrit » veut dire que l'application cible reçoit X sans espace au début, suivi d'une seule espace, ajoutée seulement si X ne finit pas déjà par une espace (`dictee.ecrire.espace-finale`).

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
- Test : ✅ crates/application/tests/dicter/demarrer.rs, crates/infrastructure/tests/mac/bout_en_bout.rs

##### dictee.demarrer.menu
- Étant donné les autorisations accordées et aucune dictée en cours
- Quand l'utilisateur choisit « Démarrer la dictée » dans le menu de l'icône
- Alors une dictée démarre et le panneau d'écoute apparaît
- Niveau : 2 (cas d'usage) et 4 (bout en bout)
- Test : ✅ crates/application/tests/dicter/demarrer.rs, crates/infrastructure/tests/mac/bout_en_bout.rs

##### dictee.demarrer.une-seule
- Étant donné une dictée en écoute
- Quand une seconde demande de démarrage arrive par le raccourci de dictée
- Alors aucune seconde dictée ne démarre : la dictée en cours s'arrête, et il y a au plus une dictée en cours à tout instant
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/dictee/demarrer_et_arreter.rs

##### dictee.demarrer.deux-tapotements-rapides
- Étant donné aucune dictée en cours et la langue de dictée déjà préparée
- Quand l'utilisateur tapote le raccourci de dictée deux fois, à 300 ms d'intervalle
- Alors une dictée passe en démarrage puis s'arrête avant tout événement du moteur de dictée : le premier tapotement n'est pas perdu
- Et rien n'est écrit (texte reconnu vide) et la dictée revient au repos
- Niveau : 2 (cas d'usage, horloge de test)
- Test : ✅ crates/application/tests/dicter/demarrer.rs

##### dictee.demarrer.efface-le-message
- Étant donné le message « La dictée s'est arrêtée. » visible dans le panneau d'écoute depuis 1 s, et un micro disponible
- Quand l'utilisateur tapote le raccourci de dictée
- Alors une dictée démarre et le panneau d'écoute ne montre plus « La dictée s'est arrêtée. »
- Niveau : 2 (cas d'usage, horloge de test)
- Test : ✅ crates/application/tests/dicter/demarrer.rs

##### dictee.demarrer.evenements-de-l-ancienne-dictee
- Étant donné une première dictée arrêtée par le raccourci de dictée après le texte fixé « Bonjour. », écrit, puis une seconde dictée en écoute sans aucun texte
- Quand le moteur de dictée de la première dictée envoie le texte fixé « Vieux. », puis « fin »
- Alors la seconde dictée reste en écoute, sans message
- Et quand l'utilisateur arrête la seconde dictée, rien n'est écrit : « Vieux. » n'appartient à aucune dictée
- Niveau : 2 (cas d'usage, deux faux moteurs)
- Test : ✅ crates/application/tests/dicter/demarrer.rs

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
- Test : ✅ crates/application/tests/dicter/refuser.rs

##### dictee.refuser-sans-autorisation.accessibilite
- Étant donné l'autorisation accessibilité non accordée
- Quand l'utilisateur choisit « Démarrer la dictée » dans le menu de l'icône
- Alors aucune dictée ne démarre
- Et l'accueil s'ouvre
- Niveau : 2 (cas d'usage)
- Test : ✅ crates/application/tests/dicter/refuser.rs

##### dictee.refuser-sans-autorisation.les-deux
- Étant donné les autorisations micro et accessibilité non accordées et les bips activés
- Quand l'utilisateur choisit « Démarrer la dictée » dans le menu de l'icône
- Alors aucune dictée ne démarre, le panneau d'écoute n'apparaît pas et aucun bip n'est joué
- Et l'accueil s'ouvre
- Niveau : 2 (cas d'usage, faux état des autorisations, faux lecteur de sons)
- Test : ✅ crates/application/tests/dicter/refuser.rs

##### dictee.refuser-sans-autorisation.rien-ne-change
- Étant donné l'autorisation micro non accordée, l'autorisation accessibilité accordée et les bips activés
- Quand l'utilisateur tapote le raccourci de dictée
- Alors le faux moteur de dictée n'est jamais lancé, aucun bip n'est joué et rien n'est écrit
- Et la fausse icône reste dans l'état « repos » et le faux menu propose toujours « Démarrer la dictée »
- Niveau : 2 (cas d'usage, faux état des autorisations, faux moteur, faux lecteur de sons, faux d'interface)
- Test : ✅ crates/application/tests/dicter/refuser.rs

##### dictee.refuser-sans-autorisation.accordee-ensuite
- Étant donné une demande de dictée refusée faute d'autorisation micro, puis l'autorisation micro accordée sans relancer l'application
- Quand l'utilisateur tapote le raccourci de dictée
- Alors une dictée démarre et l'accueil n'est pas ouvert une seconde fois
- Niveau : 2 (cas d'usage, faux état des autorisations)
- Test : ✅ crates/application/tests/dicter/refuser.rs

### dictee.montrer-l-ecoute
Règle appliquée : ontologie › panneau-d-ecoute.sans-focus

Tant qu'une dictée est en écoute, le système doit montrer le panneau d'écoute avec un voyant et le niveau du micro.

#### Critères d'acceptation

##### dictee.montrer-l-ecoute.niveau
- Étant donné une dictée en écoute
- Quand le moteur de dictée envoie le niveau du micro 0,4
- Alors le faux panneau d'écoute reçoit le niveau du micro 0,4
- Et il ne reçoit aucun texte provisoire ni fixé
- Niveau : 2 (cas d'usage, faux moteur, faux panneau d'écoute)
- Test : ✅ crates/application/tests/dicter/affichage.rs

##### dictee.montrer-l-ecoute.niveau-reel
- Étant donné une dictée alimentée par un fichier audio produit par `say` qui parle pendant 3 s
- Quand la valeur d'accessibilité de l'élément « Niveau du micro » du panneau d'écoute est relevée pendant les 3 s de parole
- Alors au moins une valeur relevée est supérieure à 0
- Et aucun élément du panneau d'écoute ne contient le texte reconnu
- Niveau : 4 (bout en bout, panneau d'écoute lu par l'accessibilité)
- Test : ✅ crates/infrastructure/tests/mac/bout_en_bout.rs

##### dictee.montrer-l-ecoute.voyant
- Étant donné une dictée en préparation de la langue
- Quand le moteur de dictée annonce le début de l'écoute
- Alors le faux panneau d'écoute montre le voyant, qu'il ne montrait pas pendant la préparation de la langue
- Niveau : 2 (cas d'usage, faux moteur, faux panneau d'écoute)
- Test : ✅ crates/application/tests/dicter/affichage.rs

##### dictee.montrer-l-ecoute.voyant-reel
- Étant donné aucune dictée en cours
- Quand une dictée démarre par le tapotement simulé du raccourci de dictée et que l'écoute commence
- Alors la fenêtre « Panneau d'écoute » contient l'élément « Voyant d'écoute »
- Niveau : 4 (bout en bout, panneau d'écoute lu par l'accessibilité)
- Test : ✅ crates/infrastructure/tests/mac/bout_en_bout.rs

##### dictee.montrer-l-ecoute.focus-garde
- Étant donné l'utilisateur dans un champ de texte d'une autre application
- Quand une dictée démarre
- Alors cette application reste au premier plan et le curseur reste dans son champ
- Niveau : 4 (bout en bout : l'application cible reste au premier plan)
- Test : ✅ crates/infrastructure/tests/mac/bout_en_bout.rs

##### dictee.montrer-l-ecoute.position
- Étant donné l'application cible au premier plan, en plein écran, sur l'écran principal
- Quand une dictée démarre
- Alors la fenêtre « Panneau d'écoute » a un niveau de fenêtre flottant, supérieur à celui de la fenêtre de l'application cible, et son cadre est centré horizontalement sur cet écran (à 1 point près) et dans sa moitié basse
- Niveau : 4 (bout en bout, cadre et niveau de fenêtre lus par l'accessibilité et le serveur de fenêtres)
- Test : ✅ crates/infrastructure/tests/mac/bout_en_bout.rs, crates/macos/tests/presentation/mise_en_page.rs

##### dictee.montrer-l-ecoute.clic-sans-focus
- Étant donné l'application cible au premier plan avec le curseur dans son champ, et une dictée en écoute
- Quand un clic est simulé au centre de la fenêtre « Panneau d'écoute »
- Alors l'application cible reste au premier plan, le curseur reste dans son champ et la dictée reste en écoute
- Niveau : 4 (bout en bout, clic simulé, application au premier plan lue par l'accessibilité)
- Test : ✅ crates/infrastructure/tests/mac/bout_en_bout.rs

##### dictee.montrer-l-ecoute.niveau-hors-bornes
- Étant donné une dictée en écoute
- Quand le moteur de dictée envoie le niveau du micro 1,7, puis -0,2
- Alors le faux panneau d'écoute reçoit le niveau du micro 1, puis 0
- Niveau : 1 (domaine) et 2 (cas d'usage, faux moteur, faux panneau d'écoute)
- Test : ✅ crates/application/tests/dicter/affichage.rs, crates/domain/tests/dictee/niveau_du_micro.rs

##### dictee.montrer-l-ecoute.autre-ecran
- Étant donné deux écrans, l'écran principal de 1 920 × 1 080 points à l'origine et un second de 2 560 × 1 440 points à sa droite, et la fenêtre de l'application au premier plan sur le second
- Quand le cadre du panneau d'écoute est calculé
- Alors il est centré horizontalement sur le second écran (à 1 point près) et dans sa moitié basse
- Niveau : 1 (calcul du cadre, fonction pure)
- Test : ✅ crates/macos/tests/presentation/mise_en_page.rs

### dictee.montrer-le-demarrage
Tant qu'une dictée est en démarrage, le système doit montrer le panneau d'écoute avec le niveau du micro à 0 et sans voyant.

#### Critères d'acceptation

##### dictee.montrer-le-demarrage.sans-voyant
- Étant donné les autorisations accordées, aucune dictée en cours et un faux moteur de dictée qui n'envoie encore aucun événement
- Quand l'utilisateur tapote le raccourci de dictée
- Alors la dictée est en démarrage et le faux panneau d'écoute est visible, avec le niveau du micro 0 et sans voyant
- Niveau : 2 (cas d'usage, faux moteur, faux panneau d'écoute)
- Test : ✅ crates/application/tests/dicter/affichage.rs

### dictee.montrer-la-preparation
Tant que la préparation de la langue est en cours, le système doit montrer le message « Préparation de la langue… » dans le panneau d'écoute.

#### Critères d'acceptation

##### dictee.montrer-la-preparation.premier-usage
- Étant donné une langue de dictée dont macOS n'a pas encore le modèle
- Quand une dictée démarre
- Alors le panneau d'écoute montre « Préparation de la langue… » jusqu'au début de l'écoute
- Niveau : 2 (cas d'usage, faux moteur qui envoie « préparation »)
- Test : ✅ crates/application/tests/dicter/affichage.rs

##### dictee.montrer-la-preparation.langue-prete
- Étant donné une langue de dictée déjà préparée
- Quand une dictée démarre
- Alors l'écoute commence sans que « Préparation de la langue… » apparaisse
- Niveau : 2 (cas d'usage, faux moteur)
- Test : ✅ crates/application/tests/dicter/affichage.rs

##### dictee.montrer-la-preparation.silence-ne-compte-pas
- Étant donné une préparation de la langue qui dure 60 s
- Quand l'horloge avance de 60 s sans aucun texte
- Alors la dictée ne s'arrête pas : le délai de silence de 30 s ne commence qu'au début de l'écoute
- Niveau : 1 (domaine, horloge de test)
- Test : ✅ crates/domain/tests/dictee/silence.rs

##### dictee.montrer-la-preparation.annoncee-deux-fois
- Étant donné une dictée en démarrage
- Quand le moteur de dictée envoie deux fois « préparation de la langue »
- Alors la dictée est en préparation de la langue et le faux panneau d'écoute montre une seule fois « Préparation de la langue… »
- Niveau : 2 (cas d'usage, faux moteur, faux panneau d'écoute)
- Test : ✅ crates/application/tests/dicter/affichage.rs

### dictee.echec-de-preparation
Si le moteur de dictée envoie l'événement « échec de la préparation » (téléchargement du modèle impossible), alors le système doit montrer le message « Impossible de préparer la langue : vérifiez la connexion. » et revenir au repos.

#### Critères d'acceptation

##### dictee.echec-de-preparation.sans-reseau
- Étant donné une langue de dictée à préparer et aucune connexion
- Quand une dictée démarre et que le moteur de dictée envoie « préparation de la langue », puis « échec de la préparation »
- Alors le message « Impossible de préparer la langue : vérifiez la connexion. » apparaît dans le panneau d'écoute
- Et la dictée revient au repos sans rien écrire
- Niveau : 2 (cas d'usage, faux moteur qui envoie « préparation de la langue » puis « échec de la préparation »)
- Test : ✅ crates/application/tests/dicter/moteur.rs

##### dictee.echec-de-preparation.nouvelle-tentative
- Étant donné une préparation de la langue qui a échoué et la dictée revenue au repos
- Quand l'utilisateur tapote à nouveau le raccourci de dictée
- Alors une nouvelle dictée démarre et « Préparation de la langue… » apparaît de nouveau
- Niveau : 2 (cas d'usage, faux moteur)
- Test : ✅ crates/application/tests/dicter/moteur.rs

##### dictee.echec-de-preparation.sans-bip
- Étant donné les bips activés et une langue de dictée à préparer
- Quand une dictée démarre et que le moteur de dictée envoie « préparation de la langue », puis « échec de la préparation »
- Alors aucun bip n'est joué, ni au démarrage ni au retour au repos
- Niveau : 2 (cas d'usage, faux moteur qui envoie « préparation de la langue » puis « échec de la préparation », faux lecteur de sons)
- Test : ✅ crates/application/tests/dicter/moteur.rs

##### dictee.echec-de-preparation.sans-annonce
- Étant donné les bips activés et une dictée qui démarre
- Quand le moteur de dictée envoie « échec de la préparation » sans avoir envoyé « préparation de la langue » auparavant
- Alors le message « Impossible de préparer la langue : vérifiez la connexion. » apparaît dans le panneau d'écoute, et non « La dictée s'est arrêtée. »
- Et aucun bip n'est joué, ni au démarrage ni au retour au repos
- Et la dictée revient au repos sans rien écrire
- Niveau : 2 (cas d'usage, faux moteur qui envoie seulement « échec de la préparation », faux lecteur de sons)
- Test : ✅ crates/application/tests/dicter/moteur.rs

##### dictee.echec-de-preparation.message-entier
- Étant donné l'écran principal du Mac de test et une dictée dont la préparation de la langue échoue
- Quand le message « Impossible de préparer la langue : vérifiez la connexion. » apparaît
- Alors la valeur de l'élément « Message » est ce texte complet, son cadre est entièrement dans la fenêtre « Panneau d'écoute », et ce cadre est entièrement dans l'écran
- Niveau : 4 (bout en bout, cadres lus par l'accessibilité)
- Test : ✅ crates/infrastructure/tests/mac/bout_en_bout.rs

##### dictee.echec-de-preparation.message-allonge
- Étant donné un panneau d'écoute construit avec un message de test de 74 caractères (le plus long message français allongé de 30 %)
- Quand le panneau d'écoute est affiché
- Alors la valeur de l'élément « Message » est le texte complet, sur deux lignes au plus, son cadre est entièrement dans la fenêtre « Panneau d'écoute », et cette fenêtre fait 520 points de large au plus
- Niveau : 3 (adaptateur d'interface, cadres lus par l'accessibilité)
- Test : ✅ crates/macos/tests/appkit/niveau3.rs

### dictee.arreter
Règle appliquée : ontologie › raccourci.bascule, dictee.tout-arret-ecrit, dictee.pas-d-annulation

Quand l'utilisateur tapote le raccourci de dictée ou choisit « Arrêter la dictée » pendant une dictée, le système doit arrêter la dictée et écrire le texte reconnu.

Lecture (changement `fin-de-dictee`) : l'arrêt demandé commence la fin de l'écoute (`dictee.finir-la-transcription`). « Le texte reconnu est écrit » veut dire écrit quand la fin de l'écoute se termine, avec les textes reçus jusque-là. Sauf mention contraire, les critères ci-dessous supposent que le moteur de dictée envoie « fin » juste après l'ordre d'arrêt, sans autre texte.

#### Critères d'acceptation

##### dictee.arreter.raccourci
- Étant donné une dictée en écoute dont le texte fixé est « Bonjour. »
- Quand l'utilisateur tapote le raccourci de dictée, puis le moteur de dictée envoie « fin »
- Alors le panneau d'écoute disparaît dès le tapotement, puis « Bonjour. » est écrit après « fin »
- Niveau : 2 (cas d'usage) et 4 (bout en bout)
- Test : ✅ crates/application/tests/dicter/arreter.rs, crates/domain/tests/dictee/fin_de_l_ecoute.rs, crates/infrastructure/tests/mac/bout_en_bout.rs

##### dictee.arreter.menu
- Étant donné une dictée en écoute dont le texte fixé est « Bonjour. »
- Quand l'utilisateur choisit « Arrêter la dictée » dans le menu de l'icône, puis le moteur de dictée envoie « fin »
- Alors « Bonjour. » est écrit après « fin »
- Niveau : 2 (cas d'usage)
- Test : ✅ crates/application/tests/dicter/arreter.rs, crates/domain/tests/dictee/fin_de_l_ecoute.rs

##### dictee.arreter.provisoire-fixe
- Étant donné une dictée en écoute avec le texte fixé « Bonjour. » et le texte provisoire « à tous »
- Quand l'utilisateur arrête la dictée
- Alors « Bonjour. à tous » est écrit
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/dictee/texte_reconnu.rs

##### dictee.arreter.plusieurs-textes-fixes
- Étant donné une dictée en écoute qui a reçu le texte fixé « Bonjour. », puis le texte fixé « Comment ça va ? », puis le texte provisoire « à tous »
- Quand l'utilisateur arrête la dictée
- Alors le texte reconnu est « Bonjour. Comment ça va ? à tous »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/dictee/texte_reconnu.rs

##### dictee.arreter.provisoire-corrige
- Étant donné une dictée en écoute qui a reçu le texte provisoire « bon jour », puis le texte provisoire « bonjour »
- Quand l'utilisateur arrête la dictée
- Alors le texte reconnu est « bonjour » : seul le dernier texte provisoire compte
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/dictee/texte_reconnu.rs

##### dictee.arreter.jonction-espace-ajoutee
- Étant donné une dictée en écoute qui a reçu le texte fixé « Bonjour. », puis le texte fixé « Merci. », sans espace au début ni à la fin
- Quand l'utilisateur arrête la dictée
- Alors le texte reconnu est « Bonjour. Merci. », avec une seule espace entre les deux
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/dictee/texte_reconnu.rs

##### dictee.arreter.jonction-espace-deja-la
- Étant donné une dictée en écoute qui a reçu le texte fixé « Bonjour. », puis le texte provisoire « à tous » commençant par une espace
- Quand l'utilisateur arrête la dictée
- Alors le texte reconnu est « Bonjour. à tous », avec une seule espace entre « Bonjour. » et « à tous »
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/dictee/texte_reconnu.rs

##### dictee.arreter.jonction-tel-quel
- Étant donné une dictée en écoute qui a reçu le texte fixé « Bonjour. » suivi de deux espaces, puis le texte fixé « Merci. »
- Quand l'utilisateur arrête la dictée
- Alors le texte reconnu est « Bonjour. » suivi de deux espaces puis « Merci. » : aucune espace n'est ajoutée ni retirée
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/dictee/texte_reconnu.rs

##### dictee.arreter.pendant-la-preparation
- Étant donné une dictée en préparation de la langue
- Quand l'utilisateur tapote le raccourci de dictée
- Alors la dictée s'arrête, rien n'est écrit et il n'y a plus de dictée en cours
- Niveau : 1 (domaine) et 2 (cas d'usage, faux moteur)
- Test : ✅ crates/application/tests/dicter/arreter.rs, crates/domain/tests/dictee/demarrer_et_arreter.rs

##### dictee.arreter.pendant-la-preparation-sans-message
- Étant donné une dictée en préparation de la langue
- Quand l'utilisateur tapote le raccourci de dictée
- Alors aucun message n'apparaît dans le panneau d'écoute
- Niveau : 2 (cas d'usage, faux moteur)
- Test : ✅ crates/application/tests/dicter/arreter.rs

##### dictee.arreter.echap-n-annule-pas
- Étant donné une dictée en écoute dont le texte fixé est « Bonjour. »
- Quand l'utilisateur presse Échap
- Alors la dictée continue
- Et quand l'utilisateur tapote ensuite le raccourci de dictée, « Bonjour. » est écrit
- Niveau : 2 (cas d'usage) et 3 (adaptateur : événements simulés)
- Test : ✅ crates/application/tests/dicter/arreter.rs, crates/infrastructure/tests/mac/echap.rs

##### dictee.arreter.arret-simultane
- Étant donné une dictée en écoute dont le texte fixé est « Bonjour. »
- Quand l'utilisateur tapote le raccourci de dictée et choisit « Arrêter la dictée » à 10 ms d'intervalle, puis le moteur de dictée envoie « fin »
- Alors « Bonjour. » est écrit une seule fois, et le moteur de dictée reçoit un seul ordre d'arrêt
- Niveau : 2 (cas d'usage)
- Test : ✅ crates/application/tests/dicter/arreter.rs

##### dictee.arreter.tapotement-pendant-l-ecriture
- Étant donné l'écriture en cours d'un texte reconnu de 2 000 caractères
- Quand l'utilisateur tapote le raccourci de dictée
- Alors les 2 000 caractères sont écrits une seule fois, sans coupure ni répétition
- Niveau : 2 (cas d'usage, faux écrivain lent) et 3 (adaptateur : application cible)
- Test : ✅ crates/application/tests/dicter/arreter.rs, crates/infrastructure/tests/mac/ecriture.rs

##### dictee.arreter.tapotement-pendant-l-ecriture-ignore
- Étant donné l'écriture en cours d'un texte reconnu de 2 000 caractères
- Quand l'utilisateur tapote le raccourci de dictée
- Alors aucune dictée ne démarre : une fois l'écriture finie, il n'y a pas de dictée en cours et le panneau d'écoute n'est plus visible
- Niveau : 2 (cas d'usage, faux écrivain lent)
- Test : ✅ crates/application/tests/dicter/arreter.rs

##### dictee.arreter.provisoire-remplace-par-le-fixe
- Étant donné une dictée en écoute qui a reçu le texte provisoire « bonjour », puis le texte fixé « Bonjour. »
- Quand l'utilisateur arrête la dictée
- Alors le texte reconnu est « Bonjour. » : le texte fixé remplace le texte provisoire en cours
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/dictee/texte_reconnu.rs

##### dictee.arreter.provisoire-efface
- Étant donné une dictée en écoute qui a reçu le texte provisoire « bonjour », puis un texte provisoire vide
- Quand l'utilisateur arrête la dictée
- Alors le texte reconnu est vide et rien n'est écrit
- Niveau : 1 (domaine) et 2 (cas d'usage, faux écrivain)
- Test : ✅ crates/application/tests/dicter/arreter.rs, crates/domain/tests/dictee/texte_reconnu.rs

##### dictee.arreter.unicode-intact
- Étant donné une dictée en écoute qui a reçu le texte fixé « Déjà là : « œuvre » — ok 😀 », puis le texte provisoire « café » écrit avec un « e » suivi de l'accent aigu combinant (U+0065 U+0301)
- Quand l'utilisateur arrête la dictée
- Alors le faux écrivain reçoit ces deux textes, joints par une espace, point de code pour point de code : rien n'est normalisé ni perdu
- Niveau : 1 (domaine) et 2 (cas d'usage, faux écrivain)
- Test : ✅ crates/application/tests/dicter/arreter.rs, crates/domain/tests/dictee/texte_reconnu.rs

##### dictee.arreter.evenement-tardif
- Étant donné les bips activés et une dictée en écoute dont le texte fixé est « Bonjour. »
- Quand l'utilisateur tapote le raccourci de dictée, puis le moteur de dictée envoie « fin », puis le texte fixé « Merci. »
- Alors le faux écrivain reçoit « Bonjour. » une seule fois et jamais « Merci. » : un texte arrivé après « fin » est ignoré
- Et aucun message n'apparaît et un seul bip de fin est joué
- Niveau : 2 (cas d'usage, faux moteur, faux écrivain, faux lecteur de sons)
- Test : ✅ crates/application/tests/dicter/arreter.rs

##### dictee.arreter.moteur-arrete
- Étant donné une dictée en écoute
- Quand la dictée s'arrête, quelle qu'en soit la cause (raccourci de dictée, menu de l'icône, silence, aucun micro, 10 s sans événement)
- Alors le moteur de dictée reçoit l'ordre d'arrêt, et son programme est terminé au plus 2 s après l'arrêt, de force s'il ne s'arrête pas seul
- Niveau : 2 (cas d'usage, faux moteur, horloge de test) et 3 (adaptateur : programme Swift alimenté par un fichier audio)
- Test : ✅ crates/application/tests/dicter/arreter.rs, crates/infrastructure/tests/mac/moteur.rs

##### dictee.arreter.moteur-sans-reseau-ni-fichier
- Règle mise à l'épreuve : ontologie › dictee.son-reste-sur-le-mac
- Étant donné le programme du moteur de dictée lancé seul, alimenté par un fichier audio de 3 s produit par `say`, la langue de dictée déjà prête
- Quand la dictée est en écoute, puis reçoit l'ordre d'arrêt
- Alors, relevé pendant l'écoute et juste avant l'ordre d'arrêt, le programme du moteur de dictée n'a aucune connexion réseau ouverte (ni TCP, ni UDP)
- Et il n'a aucun fichier ouvert en écriture
- Et aucun fichier n'a été créé ni modifié par lui dans le dossier temporaire de l'utilisateur ni dans le dossier où l'application garde ses réglages
- Niveau : 3 (programme du moteur de dictée, relevé de ses fichiers ouverts et de ses connexions, par le lanceur de tests)
- Test : ✅ crates/infrastructure/tests/mac/moteur.rs

##### dictee.arreter.menu-pendant-l-ecriture-ignore
- Étant donné l'écriture en cours d'un texte reconnu de 2 000 caractères
- Quand l'utilisateur choisit « Arrêter la dictée » dans le menu de l'icône
- Alors les 2 000 caractères sont remis au faux écrivain une seule fois, et aucune dictée ne démarre
- Niveau : 2 (cas d'usage, faux écrivain lent)
- Test : ✅ crates/application/tests/dicter/arreter.rs

### dictee.arreter-au-silence
Règle appliquée : ontologie › dictee.silence-arrete, dictee.tout-arret-ecrit

Quand le silence dure trente secondes pendant l'écoute, le système doit arrêter la dictée et écrire le texte reconnu.

Lecture (changement `fin-de-dictee`) : même lecture que `dictee.arreter` : le texte reconnu est écrit à la fin de l'écoute qui suit l'arrêt (`dictee.finir-la-transcription.silence`).

#### Critères d'acceptation

##### dictee.arreter-au-silence.trente-secondes
- Étant donné une dictée en écoute dont le dernier texte est arrivé il y a 30 s
- Quand le délai expire
- Alors la dictée s'arrête : l'ordre d'arrêt part au moteur de dictée et la fin de l'écoute commence (le texte reconnu s'écrit ensuite, voir `dictee.finir-la-transcription.silence`)
- Niveau : 1 (domaine, horloge de test)
- Test : ✅ crates/domain/tests/dictee/fin_de_l_ecoute.rs, crates/domain/tests/dictee/silence.rs

##### dictee.arreter-au-silence.niveau-ne-compte-pas
- Étant donné une dictée en écoute qui ne reçoit que des niveaux du micro depuis 30 s
- Quand le délai expire
- Alors la dictée s'arrête
- Niveau : 1 (domaine, horloge de test)
- Test : ✅ crates/domain/tests/dictee/silence.rs

##### dictee.arreter-au-silence.vingt-neuf-secondes
- Étant donné une dictée en écoute dont le dernier texte est arrivé il y a 29 s
- Quand l'horloge avance de 0,9 s
- Alors la dictée est toujours en écoute
- Niveau : 1 (domaine, horloge de test)
- Test : ✅ crates/domain/tests/dictee/silence.rs

##### dictee.arreter-au-silence.parole-relance-le-delai
- Étant donné une dictée en écoute dont l'écoute a commencé à 0 s et qui reçoit le texte provisoire « bonjour » à 20 s
- Quand l'horloge atteint 49 s, puis 50 s
- Alors la dictée est en écoute à 49 s et s'arrête à 50 s
- Niveau : 1 (domaine, horloge de test)
- Test : ✅ crates/domain/tests/dictee/silence.rs

##### dictee.arreter-au-silence.texte-vide-ne-compte-pas
- Étant donné une dictée en écoute dont l'écoute a commencé à 0 s et qui reçoit un texte provisoire vide à 20 s
- Quand l'horloge atteint 30 s
- Alors la dictée s'arrête
- Niveau : 1 (domaine, horloge de test)
- Test : ✅ crates/domain/tests/dictee/silence.rs

##### dictee.arreter-au-silence.espaces-ne-comptent-pas
- Étant donné une dictée en écoute dont l'écoute a commencé à 0 s et qui reçoit un texte provisoire fait de trois espaces à 20 s
- Quand l'horloge atteint 30 s
- Alors la dictée s'arrête : le texte fait seulement d'espaces n'a pas relancé le délai de silence
- Niveau : 1 (domaine, horloge de test)
- Test : ✅ crates/domain/tests/dictee/silence.rs

##### dictee.arreter-au-silence.sans-aucune-parole
- Étant donné une dictée dont l'écoute a commencé à 0 s et qui ne reçoit aucun texte
- Quand l'horloge atteint 30 s
- Alors la dictée s'arrête, rien n'est écrit et aucun message n'apparaît
- Niveau : 1 (domaine, horloge de test)
- Test : ✅ crates/domain/tests/dictee/silence.rs

##### dictee.arreter-au-silence.arret-simultane
- Étant donné une dictée en écoute dont le texte fixé est « Bonjour. » et dont le délai de silence expire
- Quand l'utilisateur tapote le raccourci de dictée au même instant, puis le moteur de dictée envoie « fin »
- Alors « Bonjour. » est écrit une seule fois, et le moteur de dictée reçoit un seul ordre d'arrêt
- Niveau : 2 (cas d'usage, horloge de test)
- Test : ✅ crates/application/tests/dicter/arreter.rs

##### dictee.arreter-au-silence.texte-fixe-relance-le-delai
- Étant donné une dictée en écoute dont l'écoute a commencé à 0 s et qui reçoit le texte fixé « Bonjour. » à 20 s
- Quand l'horloge atteint 49 s, puis 50 s
- Alors la dictée est en écoute à 49 s et s'arrête à 50 s
- Niveau : 1 (domaine, horloge de test)
- Test : ✅ crates/domain/tests/dictee/silence.rs

### dictee.finir-la-transcription
Règle appliquée : ontologie › dictee.arret-attend-la-transcription, dictee.tout-arret-ecrit, dictee.une-seule-a-la-fois

Quand l'utilisateur arrête la dictée (raccourci de dictée, menu de l'icône) ou que le silence l'arrête, le système doit laisser le moteur de dictée finir de transcrire la parole déjà entendue, au plus 2 s, avant d'écrire le texte reconnu.

#### Critères d'acceptation

##### dictee.finir-la-transcription.attend-la-fin
- Étant donné une dictée en écoute dont le texte fixé est « Bonjour. »
- Quand l'utilisateur tapote le raccourci de dictée, puis le moteur de dictée envoie le texte fixé « À tous. », puis l'événement « fin »
- Alors l'ordre d'arrêt part au moteur de dictée, le panneau d'écoute disparaît et le bip de fin sonne dès le tapotement, rien n'est écrit avant l'événement « fin », puis « Bonjour. À tous. » est écrit
- Et aucun autre bip ne sonne à l'écriture
- Niveau : 1 (domaine) et 2 (cas d'usage)
- Test : ✅ crates/application/tests/dicter/fin_de_l_ecoute.rs, crates/domain/tests/dictee/fin_de_l_ecoute.rs

##### dictee.finir-la-transcription.provisoire-puis-programme-termine
- Étant donné une dictée en écoute dont le texte fixé est « Bonjour. »
- Quand l'utilisateur arrête la dictée, puis le moteur de dictée envoie le texte provisoire « à tous », puis sa sortie se ferme
- Alors « Bonjour. à tous » est écrit
- Et aucun message n'apparaît : l'arrêt avait été demandé, ce n'est pas un arrêt du moteur de dictée
- Niveau : 1 (domaine) et 2 (cas d'usage, faux moteur qui ferme sa sortie)
- Test : ✅ crates/application/tests/dicter/fin_de_l_ecoute.rs, crates/domain/tests/dictee/fin_de_l_ecoute.rs

##### dictee.finir-la-transcription.delai
- Étant donné une dictée en écoute dont le texte fixé est « Bonjour. », arrêtée par l'utilisateur à 10 s
- Quand le moteur de dictée envoie le texte provisoire « à tous » à 11 s et rien d'autre
- Alors rien n'est écrit avant 12 s, et « Bonjour. à tous » est écrit à 12 s
- Niveau : 1 (domaine, horloge de test) et 2 (cas d'usage, horloge de test)
- Test : ✅ crates/application/tests/dicter/fin_de_l_ecoute.rs, crates/domain/tests/dictee/fin_de_l_ecoute.rs

##### dictee.finir-la-transcription.silence
- Étant donné une dictée en écoute dont le dernier texte est arrivé il y a 30 s
- Quand le délai de silence expire, puis le moteur de dictée envoie l'événement « fin »
- Alors le texte reconnu est écrit à l'événement « fin », pas avant
- Niveau : 1 (domaine, horloge de test)
- Test : ✅ crates/application/tests/dicter/fin_de_l_ecoute.rs, crates/domain/tests/dictee/fin_de_l_ecoute.rs

##### dictee.finir-la-transcription.vide
- Étant donné une dictée en écoute sans aucun texte reçu
- Quand l'utilisateur arrête la dictée, puis le moteur de dictée envoie l'événement « fin »
- Alors rien n'est écrit, la dictée revient au repos et aucun message n'apparaît
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/dictee/fin_de_l_ecoute.rs

##### dictee.finir-la-transcription.demandes-pendant-la-fin
- Étant donné une dictée en fin de l'écoute
- Quand l'utilisateur tapote le raccourci de dictée, puis choisit « Quitter », puis le moteur de dictée envoie l'événement « fin »
- Alors aucune nouvelle dictée ne démarre, le texte reconnu est écrit, puis l'application se termine après l'écriture
- Niveau : 1 (domaine)
- Test : ✅ crates/application/tests/dicter/fin_de_l_ecoute.rs, crates/domain/tests/dictee/fin_de_l_ecoute.rs

##### dictee.finir-la-transcription.autre-dictee-ignoree
- Étant donné une dictée en fin de l'écoute
- Quand un texte fixé ou l'événement « fin » arrive d'une autre dictée
- Alors il est ignoré : la dictée reste en fin de l'écoute et rien n'est écrit
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/dictee/fin_de_l_ecoute.rs

##### dictee.finir-la-transcription.pas-d-attente-avant-l-ecoute
- Étant donné une dictée en démarrage, puis une autre en préparation de la langue
- Quand l'utilisateur arrête la dictée, dans chacun des deux cas
- Alors il n'y a pas de fin de l'écoute : la dictée revient au repos tout de suite, rien n'est écrit, aucun message n'apparaît, le bip de fin sonne si les bips sont activés
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/dictee/fin_de_l_ecoute.rs

##### dictee.finir-la-transcription.echec-du-moteur
- Étant donné une dictée en écoute dont le texte fixé est « Bonjour. », arrêtée par l'utilisateur
- Quand le moteur de dictée envoie l'événement « échec » avant « fin »
- Alors « Bonjour. » est écrit tout de suite, sans attendre les 2 s
- Et aucun message n'apparaît : le message « La dictée s'est arrêtée. » est réservé à l'arrêt du moteur de dictée sans arrêt demandé
- Niveau : 1 (domaine) et 2 (cas d'usage, faux moteur)
- Test : ✅ crates/application/tests/dicter/fin_de_l_ecoute.rs, crates/domain/tests/dictee/fin_de_l_ecoute.rs

##### dictee.finir-la-transcription.delai-limite
- Étant donné une dictée en écoute dont le texte fixé est « Bonjour. », arrêtée par l'utilisateur à 10 s
- Quand le moteur de dictée envoie le texte provisoire « à tous » à 11,9 s, puis l'horloge atteint 12 s
- Alors rien n'est écrit à 11,9 s, et « Bonjour. à tous » est écrit à 12 s : un texte arrivé juste avant le délai compte
- Niveau : 1 (domaine, horloge de test)
- Test : ✅ crates/application/tests/dicter/fin_de_l_ecoute.rs, crates/domain/tests/dictee/fin_de_l_ecoute.rs

##### dictee.finir-la-transcription.apres-le-delai-ignore
- Étant donné une dictée en écoute dont le texte fixé est « Bonjour. », arrêtée par l'utilisateur à 10 s, le moteur de dictée muet
- Quand l'horloge atteint 12 s (« Bonjour. » est écrit), puis le moteur de dictée envoie à 12,5 s le texte fixé « Merci. » puis « fin »
- Alors « Bonjour. » a été écrit une seule fois, « Merci. » n'est jamais écrit, aucun message n'apparaît et aucun second bip ne sonne
- Niveau : 2 (cas d'usage, faux moteur tardif, horloge de test)
- Test : ✅ crates/application/tests/dicter/fin_de_l_ecoute.rs

##### dictee.finir-la-transcription.fin-et-delai-simultanes
- Étant donné une dictée en écoute dont le texte fixé est « Bonjour. », arrêtée par l'utilisateur à 10 s
- Quand le moteur de dictée envoie « fin » à 12 s, à l'instant où le délai de 2 s expire
- Alors « Bonjour. » est écrit une seule fois
- Niveau : 1 (domaine, horloge de test) et 2 (cas d'usage, horloge de test)
- Test : ✅ crates/application/tests/dicter/fin_de_l_ecoute.rs, crates/domain/tests/dictee/fin_de_l_ecoute.rs

##### dictee.finir-la-transcription.evenements-sans-effet
- Étant donné une dictée en fin de l'écoute dont le texte fixé est « Bonjour. »
- Quand le moteur de dictée envoie un niveau du micro, « préparation de la langue », « aucun micro », « échec de la préparation » et une ligne illisible
- Alors la dictée reste en fin de l'écoute, rien n'est écrit et aucun message n'apparaît ; elle se termine à « fin », à « échec », à la fermeture du programme ou à 2 s
- Niveau : 1 (domaine) et 2 (cas d'usage, faux moteur)
- Test : ✅ crates/application/tests/dicter/fin_de_l_ecoute.rs, crates/domain/tests/dictee/fin_de_l_ecoute.rs

##### dictee.finir-la-transcription.provisoire-remplace-pendant-la-fin
- Étant donné une dictée en écoute dont le texte fixé est « Bonjour. », arrêtée par l'utilisateur
- Quand le moteur de dictée envoie le texte provisoire « à tout », puis le texte fixé « À tous. », puis « fin »
- Alors « Bonjour. À tous. » est écrit : les textes reçus pendant la fin de l'écoute suivent les mêmes règles que pendant l'écoute
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/dictee/fin_de_l_ecoute.rs

##### dictee.finir-la-transcription.jonction-et-unicode
- Étant donné une dictée en écoute dont le texte fixé est « Bonjour. », arrêtée par l'utilisateur
- Quand le moteur de dictée envoie le texte fixé « café 😀 » écrit avec un « e » suivi de l'accent aigu combinant (U+0065 U+0301), sans espace au début, puis « fin »
- Alors le texte reconnu est « Bonjour. » suivi d'une seule espace puis « café 😀 », point de code pour point de code : rien n'est normalisé ni perdu
- Niveau : 1 (domaine) et 2 (cas d'usage, faux écrivain)
- Test : ✅ crates/application/tests/dicter/fin_de_l_ecoute.rs, crates/domain/tests/dictee/fin_de_l_ecoute.rs

##### dictee.finir-la-transcription.raccourci-et-menu-ignores
- Étant donné une dictée en fin de l'écoute dont le texte fixé est « Bonjour. »
- Quand l'utilisateur tapote le raccourci de dictée, puis choisit « Arrêter la dictée » dans le menu de l'icône, puis le moteur de dictée envoie « fin »
- Alors le moteur de dictée a reçu un seul ordre d'arrêt, « Bonjour. » est écrit une seule fois, et une fois l'écriture finie il n'y a pas de dictée en cours : aucune écoute n'a démarré
- Niveau : 2 (cas d'usage, faux moteur, faux écrivain)
- Test : ✅ crates/application/tests/dicter/fin_de_l_ecoute.rs, crates/domain/tests/dictee/fin_de_l_ecoute.rs

##### dictee.finir-la-transcription.reglages-honores
- Étant donné une dictée en fin de l'écoute dont le texte fixé est « Bonjour. »
- Quand l'utilisateur choisit « Réglages… » dans le menu de l'icône, puis le moteur de dictée envoie « fin »
- Alors la fenêtre des Réglages s'ouvre, et « Bonjour. » est écrit une seule fois : la fin de l'écoute n'est ni arrêtée ni retardée
- Niveau : 2 (cas d'usage, faux moteur, faux écrivain)
- Test : ✅ crates/application/tests/dicter/fin_de_l_ecoute.rs, crates/domain/tests/dictee/fin_de_l_ecoute.rs

##### dictee.finir-la-transcription.quitter-moteur-muet
- Étant donné une dictée en fin de l'écoute dont le texte fixé est « Bonjour. », arrêtée à 10 s, le moteur de dictée muet
- Quand l'utilisateur choisit « Quitter » à 10,5 s
- Alors rien ne se passe avant 12 s ; à 12 s « Bonjour. » est écrit, puis l'application se termine après l'écriture, une seule fois, sans message
- Niveau : 1 (domaine, horloge de test) et 2 (cas d'usage, horloge de test)
- Test : ✅ crates/application/tests/dicter/fin_de_l_ecoute.rs, crates/domain/tests/dictee/fin_de_l_ecoute.rs

##### dictee.finir-la-transcription.quitter-texte-vide
- Étant donné une dictée en fin de l'écoute sans aucun texte reçu
- Quand l'utilisateur choisit « Quitter », puis le moteur de dictée envoie « fin »
- Alors rien n'est écrit, aucun message n'apparaît et l'application se termine
- Niveau : 1 (domaine)
- Test : ✅ crates/application/tests/dicter/fin_de_l_ecoute.rs, crates/domain/tests/dictee/fin_de_l_ecoute.rs

##### dictee.finir-la-transcription.icone
- Étant donné une dictée en fin de l'écoute
- Quand l'utilisateur regarde l'icône de la barre des menus
- Alors elle est dans l'état « dictée en cours », et revient à l'état « repos » à la fin de l'écriture
- Niveau : 2 (cas d'usage, fausse icône)
- Test : ✅ crates/application/tests/dicter/fin_de_l_ecoute.rs, crates/domain/tests/dictee/fin_de_l_ecoute.rs

##### dictee.finir-la-transcription.nouvelle-dictee-apres-la-fin
- Étant donné une dictée revenue au repos après la fin de l'écoute et l'écriture de « Bonjour. »
- Quand l'utilisateur tapote le raccourci de dictée, puis le moteur de dictée de la dictée précédente envoie « fin » ou un texte fixé tardif
- Alors une nouvelle dictée démarre normalement et l'événement tardif est ignoré : il n'a aucun effet sur la nouvelle dictée
- Niveau : 2 (cas d'usage, faux moteur tardif)
- Test : ✅ crates/application/tests/dicter/fin_de_l_ecoute.rs

##### dictee.finir-la-transcription.moteur-finit-apres-l-ordre
- Règle mise à l'épreuve : ontologie › dictee.arret-attend-la-transcription
- Étant donné le programme du moteur de dictée seul, alimenté par un fichier audio de 6 s produit par `say` (« un deux trois quatre cinq six sept huit neuf dix onze douze »), la langue de dictée prête
- Quand l'ordre d'arrêt est envoyé alors que le fichier n'est pas fini d'être lu
- Alors le programme envoie encore au moins un texte avant l'événement « fin », puis l'événement « fin », au plus 2 s après l'ordre d'arrêt
- Niveau : 3 (programme Swift alimenté par un fichier audio)
- Test : ✅ crates/infrastructure/tests/mac/moteur.rs

##### dictee.finir-la-transcription.dernier-mot-ecrit
- Étant donné l'application construite, dont le moteur de dictée est alimenté par un fichier audio produit par `say` à la place du micro (« un deux trois quatre cinq six sept huit neuf dix onze douze »), l'application cible au premier plan
- Quand le raccourci de dictée est tapoté à la fin du fichier audio
- Alors le texte écrit dans l'application cible contient « douze » (le dernier mot dit), et il est écrit 2 s au plus après le tapotement
- Niveau : 4 (bout en bout)
- Test : ✅ crates/infrastructure/tests/mac/bout_en_bout.rs

### dictee.arret-du-moteur
Règle appliquée : ontologie › dictee.tout-arret-ecrit

Si le moteur de dictée s'arrête de lui-même pendant le démarrage, la préparation de la langue ou l'écoute (programme terminé, événement « échec », ou toute autre fin que l'événement « échec de la préparation »), alors le système doit écrire le texte reconnu (vide avant l'écoute, donc rien n'est écrit) puis montrer le message « La dictée s'est arrêtée. ».

#### Critères d'acceptation

##### dictee.arret-du-moteur.texte-garde
- Étant donné une dictée en écoute dont le texte fixé est « Bonjour. »
- Quand le moteur de dictée envoie un échec
- Alors « Bonjour. » est écrit
- Et le message « La dictée s'est arrêtée. » apparaît
- Niveau : 2 (cas d'usage, faux moteur)
- Test : ✅ crates/application/tests/dicter/moteur.rs

##### dictee.arret-du-moteur.provisoire-garde
- Étant donné une dictée en écoute avec le texte fixé « Bonjour. » et le texte provisoire « à tous »
- Quand le moteur de dictée envoie un échec
- Alors « Bonjour. à tous » est écrit
- Niveau : 2 (cas d'usage, faux moteur)
- Test : ✅ crates/application/tests/dicter/moteur.rs

##### dictee.arret-du-moteur.programme-termine
- Étant donné une dictée en écoute dont le texte fixé est « Bonjour. »
- Quand le programme du moteur de dictée se termine sans envoyer d'événement
- Alors « Bonjour. » est écrit
- Et le message « La dictée s'est arrêtée. » apparaît
- Niveau : 2 (cas d'usage, faux moteur qui ferme sa sortie) et 3 (adaptateur : programme Swift terminé)
- Test : ✅ crates/application/tests/dicter/moteur.rs, crates/infrastructure/tests/mac/moteur.rs

##### dictee.arret-du-moteur.message-trois-secondes
- Étant donné le message « La dictée s'est arrêtée. » apparu dans le panneau d'écoute
- Quand l'horloge avance de 2,9 s, puis de 0,1 s
- Alors le message est encore visible à 2,9 s, puis le panneau d'écoute disparaît à 3 s
- Niveau : 2 (cas d'usage, horloge de test)
- Test : ✅ crates/application/tests/dicter/moteur.rs

##### dictee.arret-du-moteur.texte-vide
- Étant donné une dictée en écoute sans aucun texte reconnu
- Quand le moteur de dictée envoie un échec
- Alors rien n'est écrit, pas même une espace
- Et le message « La dictée s'est arrêtée. » apparaît
- Niveau : 2 (cas d'usage, faux moteur)
- Test : ✅ crates/application/tests/dicter/moteur.rs

##### dictee.arret-du-moteur.ligne-illisible
- Étant donné une dictée en écoute dont le texte fixé est « Bonjour. »
- Quand le moteur de dictée envoie une ligne illisible `{"type": `, puis le texte fixé « Merci. », puis l'utilisateur arrête la dictée
- Alors la dictée reste en écoute après la ligne illisible, sans message
- Et « Bonjour. Merci. » est écrit
- Niveau : 2 (cas d'usage, faux moteur qui envoie une ligne illisible)
- Test : ✅ crates/infrastructure/tests/moteur/lignes.rs

##### dictee.arret-du-moteur.muet-au-demarrage
- Étant donné une dictée démarrée à 0 s dont le moteur de dictée n'envoie aucun événement
- Quand l'horloge atteint 9,9 s, puis 10 s
- Alors la dictée est toujours en démarrage à 9,9 s
- Et à 10 s elle revient au repos, rien n'est écrit et le message « La dictée s'est arrêtée. » apparaît
- Niveau : 2 (cas d'usage, faux moteur muet, horloge de test)
- Test : ✅ crates/application/tests/dicter/moteur.rs

##### dictee.arret-du-moteur.pendant-la-preparation
- Étant donné une dictée en préparation de la langue
- Quand le programme du moteur de dictée se termine sans envoyer d'événement de fin
- Alors la dictée revient au repos et rien n'est écrit, pas même une espace
- Et le message « La dictée s'est arrêtée. » apparaît
- Niveau : 2 (cas d'usage, faux moteur qui annonce la préparation puis ferme sa sortie)
- Test : ✅ crates/application/tests/dicter/moteur.rs

##### dictee.arret-du-moteur.echec-pendant-la-preparation
- Étant donné une dictée en préparation de la langue
- Quand le moteur de dictée envoie l'événement « échec », et non « échec de la préparation »
- Alors la dictée revient au repos et rien n'est écrit, pas même une espace
- Et le message « La dictée s'est arrêtée. » apparaît, et non « Impossible de préparer la langue : vérifiez la connexion. »
- Niveau : 2 (cas d'usage, faux moteur qui envoie « préparation de la langue » puis « échec »)
- Test : ✅ crates/application/tests/dicter/moteur.rs

##### dictee.arret-du-moteur.preparation-annoncee
- Étant donné une dictée démarrée à 0 s dont le moteur de dictée annonce la préparation de la langue à 1 s, puis n'envoie plus rien
- Quand l'horloge atteint 60 s
- Alors la dictée est toujours en préparation de la langue et aucun message « La dictée s'est arrêtée. » n'apparaît
- Niveau : 2 (cas d'usage, faux moteur, horloge de test)
- Test : ✅ crates/application/tests/dicter/moteur.rs

##### dictee.arret-du-moteur.micro-debranche
- Étant donné une dictée en écoute dont le texte fixé est « Bonjour. »
- Quand le micro utilisé est débranché : le moteur de dictée envoie l'événement « échec »
- Alors « Bonjour. » est écrit
- Et le message « La dictée s'est arrêtée. » apparaît
- Niveau : 2 (cas d'usage, faux moteur qui envoie « échec » pendant l'écoute)
- Test : ✅ crates/application/tests/dicter/moteur.rs

##### dictee.arret-du-moteur.fin-inattendue
- Étant donné une dictée en écoute dont le texte fixé est « Bonjour. », sans arrêt demandé
- Quand le moteur de dictée envoie « fin »
- Alors « Bonjour. » est écrit
- Et le message « La dictée s'est arrêtée. » apparaît
- Niveau : 2 (cas d'usage, faux moteur)
- Test : ✅ crates/application/tests/dicter/moteur.rs

##### dictee.arret-du-moteur.lancement-impossible
- Étant donné les autorisations accordées, les bips activés et un programme du moteur de dictée impossible à lancer
- Quand l'utilisateur tapote le raccourci de dictée
- Alors la dictée revient au repos sans rien écrire et le message « La dictée s'est arrêtée. » apparaît
- Et un seul bip est joué : le bip de fin
- Niveau : 2 (cas d'usage, faux lanceur en échec, faux lecteur de sons) et 3 (adaptateur : chemin du programme absent)
- Test : ✅ crates/application/tests/dicter/moteur.rs, crates/infrastructure/tests/moteur/vox_moteur.rs

##### dictee.arret-du-moteur.muet-puis-tardif
- Étant donné une dictée démarrée à 0 s dont le moteur de dictée n'envoie aucun événement, revenue au repos à 10 s
- Quand le moteur de dictée envoie « début de l'écoute » à 11 s
- Alors la dictée reste au repos : aucun voyant, aucun bip, aucune écoute
- Et le moteur de dictée a reçu l'ordre d'arrêt à 10 s
- Niveau : 2 (cas d'usage, faux moteur tardif, horloge de test)
- Test : ✅ crates/application/tests/dicter/moteur.rs

##### dictee.arret-du-moteur.lignes-inattendues
- Étant donné une dictée en écoute dont le texte fixé est « Bonjour. »
- Quand le moteur de dictée envoie une ligne vide, une ligne de type inconnu `{"type":"bidule"}`, un texte fixé dont le texte est le nombre `42`, un niveau du micro dont la valeur est le texte `"fort"`, un texte provisoire sans texte, puis le texte fixé « Merci. », puis l'utilisateur arrête la dictée
- Alors chaque ligne inattendue est ignorée comme une ligne illisible : la dictée reste en écoute, sans message, et le niveau du micro reste inchangé
- Et « Bonjour. Merci. » est écrit
- Niveau : 2 (cas d'usage, faux moteur qui envoie des lignes inattendues)
- Test : ✅ crates/infrastructure/tests/moteur/lignes.rs

##### dictee.arret-du-moteur.echec-de-preparation-pendant-l-ecoute
- Étant donné une dictée en écoute dont le texte fixé est « Bonjour. »
- Quand le moteur de dictée envoie « échec de la préparation »
- Alors c'est un arrêt du moteur de dictée : « Bonjour. » est écrit
- Et le message « La dictée s'est arrêtée. » apparaît, et non « Impossible de préparer la langue : vérifiez la connexion. »
- Niveau : 2 (cas d'usage, faux moteur)
- Test : ✅ crates/application/tests/dicter/moteur.rs

##### dictee.arret-du-moteur.aucun-micro-pendant-l-ecoute
- Étant donné une dictée en écoute dont le texte fixé est « Bonjour. »
- Quand le moteur de dictée envoie « aucun micro »
- Alors c'est un arrêt du moteur de dictée : « Bonjour. » est écrit
- Et le message « La dictée s'est arrêtée. » apparaît, et non « Aucun micro disponible. »
- Niveau : 2 (cas d'usage, faux moteur)
- Test : ✅ crates/application/tests/dicter/moteur.rs

### dictee.aucun-micro
Si le moteur de dictée envoie l'événement « aucun micro » au démarrage, alors le système doit montrer le message « Aucun micro disponible. » et revenir au repos. C'est le moteur de dictée qui constate l'absence de micro, pas l'application.

#### Critères d'acceptation

##### dictee.aucun-micro.debranche
- Étant donné un faux moteur de dictée qui envoie l'événement « aucun micro » comme premier événement
- Quand une dictée démarre
- Alors le message « Aucun micro disponible. » apparaît, et non « La dictée s'est arrêtée. »
- Et la dictée revient au repos depuis le démarrage, sans écoute et sans rien écrire
- Niveau : 2 (cas d'usage, faux moteur qui envoie « aucun micro »)
- Test : ✅ crates/application/tests/dicter/moteur.rs

##### dictee.aucun-micro.micro-choisi-debranche
- Étant donné un faux catalogue des micros où « Micro USB », d'identifiant `micro-usb-1`, est absent (débranché), et ce micro choisi dans les Réglages
- Quand une dictée démarre
- Alors le faux moteur de dictée ne reçoit aucun identifiant de micro : il ouvrira le micro par défaut de macOS
- Et les Réglages montrent toujours « Micro USB (débranché) » comme micro choisi
- Niveau : 2 (cas d'usage, faux catalogue des micros, faux moteur)
- Test : ✅ crates/application/tests/dicter/demarrer.rs

##### dictee.aucun-micro.apres-la-preparation
- Étant donné une dictée en préparation de la langue
- Quand le moteur de dictée envoie « aucun micro »
- Alors le message « Aucun micro disponible. » apparaît et la dictée revient au repos sans écoute et sans rien écrire
- Niveau : 2 (cas d'usage, faux moteur qui envoie « préparation de la langue » puis « aucun micro »)
- Test : ✅ crates/application/tests/dicter/moteur.rs

### dictee.ecrire
Règle appliquée : ontologie › ecriture.sans-presse-papiers, ecriture.toujours-envoyee, ecriture.vers-le-champ-actif-a-l-arret, ecriture.jamais-hors-de-la-destination, dictee.son-reste-sur-le-mac

Quand une dictée s'arrête, le système doit écrire le texte reconnu d'un bloc, à la position du curseur du champ actif.

#### Critères d'acceptation

##### dictee.ecrire.caracteres
- Étant donné le texte reconnu « Déjà là : « œuvre » — ok 😀 »
- Quand la dictée s'arrête
- Alors l'application cible reçoit exactement « Déjà là : « œuvre » — ok 😀 » suivi d'une espace, accents, guillemets et émoji compris
- Niveau : 3 (adaptateur : frappe vers l'application cible)
- Test : ✅ crates/infrastructure/tests/mac/ecriture.rs

##### dictee.ecrire.presse-papiers-intact
- Étant donné le presse-papiers contenant « avant »
- Quand une dictée s'arrête et que son texte est écrit
- Alors le presse-papiers contient toujours « avant »
- Niveau : 3 (adaptateur)
- Test : ✅ crates/infrastructure/tests/mac/ecriture.rs

##### dictee.ecrire.presse-papiers-temoin
- Étant donné le presse-papiers contenant exactement le texte témoin « témoin VOX 42 — œ 😀 », et l'application cible au premier plan
- Quand trois dictées successives s'arrêtent avec les textes reconnus « Bonjour. », « Merci. » et « Au revoir. », et que chaque texte est écrit
- Alors après chacune des trois écritures, le presse-papiers contient exactement « témoin VOX 42 — œ 😀 », ni plus ni moins
- Niveau : 3 (adaptateur : frappe vers l'application cible, presse-papiers lu après chaque écriture)
- Test : ✅ crates/infrastructure/tests/mac/ecriture.rs

##### dictee.ecrire.sans-champ-qui-a-le-focus
- Étant donné l'application cible au premier plan sans aucun champ de texte qui a le focus, et qui relève les frappes reçues par sa fenêtre
- Quand une dictée s'arrête avec le texte reconnu « Bonjour. »
- Alors la frappe de « Bonjour. » suivi d'une espace est quand même envoyée : l'application cible la relève
- Et aucun message n'apparaît
- Niveau : 3 (adaptateur : frappe vers l'application cible)
- Test : ✅ crates/infrastructure/tests/mac/ecriture.rs

##### dictee.ecrire.autre-application
- Étant donné une dictée démarrée alors que l'application cible A est au premier plan
- Quand l'application cible B passe au premier plan, avec le curseur dans son champ, puis que la dictée s'arrête
- Alors le texte reconnu s'écrit dans l'application cible B
- Et l'application cible A ne reçoit rien
- Niveau : 4 (bout en bout : deux applications cibles)
- Test : ✅ crates/infrastructure/tests/mac/bout_en_bout.rs

##### dictee.ecrire.espace-finale
- Étant donné le texte reconnu « Bonjour. »
- Quand la dictée s'arrête
- Alors l'application cible reçoit « Bonjour. » suivi d'une espace ; deux dictées successives « Bonjour. » et « Merci. » donnent « Bonjour. Merci. » suivi d'une espace
- Et dans les autres critères, « X est écrit » veut dire « X suivi de cette espace »
- Niveau : 2 (cas d'usage, faux écrivain) et 3 (adaptateur : application cible)
- Test : ✅ crates/application/tests/dicter/ecrire.rs, crates/domain/tests/ecriture/arret.rs, crates/infrastructure/tests/mac/ecriture.rs

##### dictee.ecrire.sans-espace-au-debut
- Étant donné une dictée dont le seul texte fixé est « Bonjour. » précédé de deux espaces
- Quand la dictée s'arrête
- Alors l'application cible reçoit « Bonjour. » suivi d'une espace : 9 caractères, sans aucune espace au début
- Niveau : 1 (domaine) et 2 (cas d'usage, faux écrivain)
- Test : ✅ crates/application/tests/dicter/ecrire.rs, crates/domain/tests/ecriture/texte_a_ecrire.rs

##### dictee.ecrire.espace-finale-deja-la
- Étant donné une dictée dont le seul texte provisoire est « Bonjour. » suivi d'une espace
- Quand la dictée s'arrête
- Alors l'application cible reçoit « Bonjour. » suivi d'une seule espace : 9 caractères, jamais deux espaces à la fin
- Niveau : 1 (domaine) et 2 (cas d'usage, faux écrivain)
- Test : ✅ crates/application/tests/dicter/ecrire.rs, crates/domain/tests/ecriture/texte_a_ecrire.rs

##### dictee.ecrire.selection-remplacee
- Étant donné l'application cible contenant « abc def » avec « def » sélectionné
- Quand une dictée s'arrête avec le texte reconnu « Bonjour. »
- Alors l'application cible contient « abc Bonjour. » suivi d'une espace
- Niveau : 3 (adaptateur : application cible)
- Test : ✅ crates/infrastructure/tests/mac/ecriture.rs

##### dictee.ecrire.long
- Étant donné un texte reconnu de 2 000 caractères avec accents, guillemets et émoji, comptés en points de code Unicode, avec des accents précomposés et des émoji d'un seul point de code, pour que points de code et graphèmes donnent le même compte (le texte de l'essai du 07/12/2026 fait 2 067 unités UTF-16), et aucune frappe de l'utilisateur
- Quand la dictée s'arrête
- Alors l'application cible reçoit exactement ces 2 000 caractères, dans l'ordre, suivis d'une espace : 2 001 caractères
- Niveau : 3 (adaptateur : application cible)
- Test : ✅ crates/infrastructure/tests/mac/ecriture.rs

##### dictee.ecrire.frappe-pendant-l-ecriture
- Étant donné l'écriture en cours d'un texte reconnu de 2 000 caractères
- Quand l'utilisateur tape « x »
- Alors l'application cible reçoit les 2 000 caractères dans l'ordre, suivis d'une espace, et un seul « x » en plus, à une position quelconque : la frappe n'est pas bloquée
- Niveau : 3 (adaptateur : application cible, événements simulés)
- Test : ✅ crates/infrastructure/tests/mac/ecriture.rs

##### dictee.ecrire.rien-garde
- Étant donné une dictée alimentée par un fichier audio produit par `say`
- Quand la dictée démarre, s'arrête et que son texte est écrit
- Alors aucun fichier n'a été créé ni modifié dans le dossier où l'application garde ses réglages, ni dans le dossier de l'application installée, ni dans le dossier temporaire de l'utilisateur
- Et le programme du moteur de dictée n'a ouvert aucune connexion réseau
- Niveau : 3 (adaptateur : relevé des fichiers et des connexions du programme du moteur de dictée)
- Test : ✅ crates/infrastructure/tests/mac/bout_en_bout.rs

##### dictee.ecrire.retour-a-la-ligne
- Étant donné l'application cible au premier plan, avec le curseur dans un champ de plusieurs lignes qui compte les frappes de la touche Entrée, et le texte reconnu « Ligne un. » suivi d'un retour à la ligne, puis « Ligne deux. »
- Quand la dictée s'arrête
- Alors l'application cible reçoit « Ligne un. Ligne deux. » suivi d'une espace : le retour à la ligne est écrit comme une espace
- Et le champ ne contient aucun retour à la ligne, et aucune frappe de la touche Entrée n'a été reçue
- Niveau : 1 (domaine), 2 (cas d'usage, faux écrivain) et 3 (adaptateur : application cible)
- Test : ✅ crates/application/tests/dicter/ecrire.rs, crates/domain/tests/ecriture/texte_a_ecrire.rs, crates/infrastructure/tests/mac/ecriture.rs

##### dictee.ecrire.retours-a-la-ligne-groupes
- Étant donné, pour chaque cas, le texte reconnu « a », puis une suite de séparateurs, puis « b », la suite valant tour à tour : deux retours à la ligne (LF LF) ; un retour chariot suivi d'un retour à la ligne (CR LF) ; un retour chariot seul (CR) ; un séparateur de ligne Unicode (U+2028) ; un séparateur de paragraphe Unicode (U+2029) ; une espace, un retour à la ligne et une espace ; une tabulation
- Quand la dictée s'arrête
- Alors, dans chaque cas, le faux écrivain reçoit « a b » suivi d'une espace : 4 caractères, toute suite de retours à la ligne, de tabulations et des espaces qui les entourent devient une seule espace
- Et deux espaces qui se suivent sans retour à la ligne ni tabulation, comme dans « a  b », restent telles quelles
- Niveau : 1 (domaine) et 2 (cas d'usage, faux écrivain)
- Test : ✅ crates/application/tests/dicter/ecrire.rs, crates/domain/tests/ecriture/texte_a_ecrire.rs

##### dictee.ecrire.retour-a-la-ligne-aux-bords
- Étant donné, pour chaque cas, le texte reconnu « Bonjour. » précédé d'un retour à la ligne, puis le texte reconnu « Bonjour. » suivi d'un retour à la ligne
- Quand la dictée s'arrête
- Alors, dans les deux cas, le faux écrivain reçoit « Bonjour. » suivi d'une seule espace : 9 caractères, sans espace au début et jamais deux espaces à la fin
- Niveau : 1 (domaine) et 2 (cas d'usage, faux écrivain)
- Test : ✅ crates/application/tests/dicter/ecrire.rs, crates/domain/tests/ecriture/texte_a_ecrire.rs

##### dictee.ecrire.retour-a-la-ligne-a-la-jonction
- Étant donné une dictée en écoute qui a reçu le texte fixé « Bonjour. » suivi d'un retour à la ligne, puis le texte provisoire « Merci. »
- Quand l'utilisateur arrête la dictée
- Alors le faux écrivain reçoit « Bonjour. Merci. » suivi d'une espace : une seule espace à la jonction, jamais deux
- Niveau : 1 (domaine) et 2 (cas d'usage, faux écrivain)
- Test : ✅ crates/application/tests/dicter/ecrire.rs, crates/domain/tests/ecriture/texte_a_ecrire.rs

##### dictee.ecrire.caracteres-de-controle
- Étant donné le texte reconnu « a », le caractère nul (U+0000), « b », le caractère d'échappement (U+001B), « c », le caractère d'effacement (U+007F), « d »
- Quand la dictée s'arrête
- Alors le faux écrivain reçoit « abcd » suivi d'une espace : les caractères de contrôle autres que les retours à la ligne et la tabulation sont retirés, sans espace à leur place
- Niveau : 1 (domaine) et 2 (cas d'usage, faux écrivain)
- Test : ✅ crates/application/tests/dicter/ecrire.rs, crates/domain/tests/ecriture/texte_a_ecrire.rs

##### dictee.ecrire.graphemes-composes
- Étant donné le texte reconnu fait, dans l'ordre, de « café » écrit avec un « e » suivi de l'accent aigu combinant (U+0065 U+0301), de l'émoji « 👩‍💻 » (trois points de code joints), de l'émoji « 👍🏽 » (avec sa couleur de peau), du drapeau « 🇫🇷 » et d'une espace fine insécable (U+202F) suivie de « : »
- Quand la dictée s'arrête
- Alors l'application cible reçoit exactement ces points de code, dans l'ordre, suivis d'une espace : rien n'est normalisé, coupé ni remplacé, et l'espace fine insécable reste une espace fine insécable
- Niveau : 3 (adaptateur : application cible)
- Test : ✅ crates/infrastructure/tests/mac/ecriture.rs

##### dictee.ecrire.emoji-a-cheval
- Étant donné un texte reconnu de 2 000 caractères fait de motifs « aaaaaaaaaaaaaaaaaaa😀 » (19 « a » puis un émoji hors du plan de base), puis le même texte décalé d'un caractère par un « a » au début, pour que chaque émoji tombe à toutes les positions possibles d'un découpage de la frappe en morceaux
- Quand la dictée s'arrête, une fois pour chacun des deux textes
- Alors l'application cible reçoit exactement chaque texte suivi d'une espace : aucun émoji coupé en deux, aucun caractère de remplacement (U+FFFD), aucun caractère perdu ni doublé
- Niveau : 3 (adaptateur : application cible)
- Test : ✅ crates/infrastructure/tests/mac/ecriture.rs

##### dictee.ecrire.disposition-du-clavier
- Étant donné la disposition du clavier de macOS réglée tour à tour sur « Français » (AZERTY), « ABC » (QWERTY) et « Dvorak »
- Quand une dictée s'arrête avec le texte reconnu « azerty qwerty AZ 1234 @#&§ ;:!? »
- Alors, pour chacune des trois dispositions, l'application cible reçoit exactement ce texte suivi d'une espace : la frappe ne dépend pas de la disposition du clavier
- Niveau : 3 (adaptateur : application cible, disposition du clavier changée par le test puis remise)
- Test : ✅ crates/infrastructure/tests/mac/ecriture.rs

##### dictee.ecrire.touche-de-modification-tenue
- Étant donné l'application cible au premier plan, avec le curseur dans son champ, qui relève les raccourcis reçus, et la touche ⌘ (puis, à un second essai, Maj, puis Option) tenue enfoncée par un événement simulé pendant toute l'écriture
- Quand une dictée s'arrête avec le texte reconnu « Bonjour. »
- Alors l'application cible reçoit exactement « Bonjour. » suivi d'une espace, sans majuscule ni caractère de remplacement en plus
- Et aucun raccourci n'est déclenché dans l'application cible : la frappe simulée ne porte aucune touche de modification
- Niveau : 3 (adaptateur : application cible, événements simulés)
- Test : ✅ crates/infrastructure/tests/mac/ecriture.rs

##### dictee.ecrire.presse-papiers-riche
- Étant donné le presse-papiers contenant à la fois une image PNG et un texte riche (RTF) « avant », et son compteur de changements relevé
- Quand une dictée s'arrête avec le texte reconnu « Bonjour. » et que ce texte est écrit
- Alors le presse-papiers contient les mêmes types, dans le même ordre, avec les mêmes octets, et son compteur de changements n'a pas bougé
- Niveau : 3 (adaptateur : application cible, presse-papiers relevé avant et après)
- Test : ✅ crates/infrastructure/tests/mac/ecriture.rs

##### dictee.ecrire.presse-papiers-vide
- Étant donné le presse-papiers vide, et son compteur de changements relevé
- Quand une dictée s'arrête avec le texte reconnu « Bonjour. » et que ce texte est écrit
- Alors le presse-papiers est toujours vide et son compteur de changements n'a pas bougé
- Niveau : 3 (adaptateur : application cible)
- Test : ✅ crates/infrastructure/tests/mac/ecriture.rs

##### dictee.ecrire.echec-de-la-frappe
- Étant donné une dictée en écoute dont le texte fixé est « Bonjour. », et un faux écrivain qui échoue
- Quand l'utilisateur arrête la dictée
- Alors l'écriture est tentée une seule fois, jamais rejouée, et la dictée revient au repos
- Et le message « Le texte n'a pas pu être écrit. » apparaît
- Et une nouvelle dictée peut démarrer ensuite
- Niveau : 2 (cas d'usage, faux écrivain qui échoue)
- Test : ✅ crates/application/tests/dicter/ecrire.rs, crates/domain/tests/ecriture/resultat.rs

##### dictee.ecrire.echec-de-la-frappe-apres-arret-du-moteur
- Étant donné une dictée en écoute dont le texte fixé est « Bonjour. », et un faux écrivain qui échoue
- Quand le moteur de dictée s'arrête de lui-même (événement « échec »)
- Alors seul le message « Le texte n'a pas pu être écrit. » apparaît, à la place de « La dictée s'est arrêtée. »
- Niveau : 2 (cas d'usage, faux moteur, faux écrivain qui échoue)
- Test : ✅ crates/application/tests/dicter/ecrire.rs, crates/domain/tests/ecriture/resultat.rs

##### dictee.ecrire.programme-du-clavier-absent
- Étant donné le programme qui frappe le texte (`vox-clavier`) terminé de force pendant l'écoute
- Quand la dictée s'arrête avec le texte reconnu « Bonjour. »
- Alors l'application cible ne reçoit rien, la dictée revient au repos et le message « Le texte n'a pas pu être écrit. » apparaît
- Et l'application MALOREAN_VOX tourne toujours
- Niveau : 3 (adaptateur : programme du clavier terminé par le test)
- Test : ✅ crates/infrastructure/tests/mac/ecriture.rs

##### dictee.ecrire.programme-du-clavier-termine-pendant-la-frappe
- Étant donné le programme qui frappe en train de frapper un texte reconnu de 2 000 caractères vers l'application cible, qui a déjà reçu son premier morceau, sur l'horloge réelle
- Quand le programme est terminé de force par le test, puis relancé par l'application
- Alors l'application cible a reçu un début du texte seulement, et jamais la suite : le nouveau lancement ne reçoit pas le texte, l'écriture n'est jamais rejouée
- Et la dictée revient au repos avec le message « Le texte n'a pas pu être écrit. » au plus tard à 30 s du début de l'écriture, et l'application MALOREAN_VOX tourne toujours
- Niveau : 3 (adaptateur : programme qui frappe terminé par le test en pleine frappe)
- Test : ✅ crates/infrastructure/tests/mac/ecriture_arretee.rs

##### dictee.ecrire.frappe-sans-reponse
- Étant donné un faux écrivain qui ne répond pas, sur l'horloge de test
- Quand une dictée s'arrête avec le texte reconnu « Bonjour. »
- Alors la dictée reste en écriture jusqu'à 29,9 s, puis à 30 s revient au repos avec le message « Le texte n'a pas pu être écrit. »
- Et une réponse du faux écrivain arrivée à 31 s est ignorée : aucun second message, l'état ne change pas
- Niveau : 2 (cas d'usage, faux écrivain muet, horloge de test)
- Test : ✅ crates/application/tests/dicter/ecrire.rs, crates/domain/tests/ecriture/resultat.rs

##### dictee.ecrire.une-seule-frappe-par-dictee
- Étant donné deux dictées successives, arrêtées avec les textes reconnus « Bonjour. » puis « Merci. »
- Quand chaque texte est écrit
- Alors le faux écrivain reçoit exactement deux écritures, dans l'ordre, une par dictée, et chacune d'un bloc
- Niveau : 2 (cas d'usage, faux écrivain)
- Test : ✅ crates/application/tests/dicter/ecrire.rs

### dictee.ecrire-vers-la-destination
Règle appliquée : ontologie › ecriture.jamais-hors-de-la-destination, ecriture.vers-le-champ-actif-a-l-arret, ecriture.toujours-envoyee

Pendant l'écriture, si l'application au premier plan, relue avant un morceau, n'est plus la destination ou ne peut pas être lue, alors le système doit arrêter la frappe sans frapper le reste du texte, ni ailleurs ni plus tard, et montrer le message « Écriture interrompue : l'application a changé. ». Si la destination ne peut pas être lue au début de l'écriture, alors le système ne doit rien frapper et doit montrer le message « Le texte n'a pas pu être écrit. ».

#### Critères d'acceptation

##### dictee.ecrire-vers-la-destination.sans-changement
- Étant donné l'application cible au premier plan, avec le curseur dans son champ, un texte reconnu de 2 000 caractères, et aucune autre application qui passe au premier plan pendant l'écriture
- Quand la dictée s'arrête
- Alors l'application cible reçoit les 2 000 caractères dans l'ordre, suivis d'une espace, et aucun message n'apparaît : relire la destination avant chaque morceau n'arrête pas une écriture normale
- Niveau : 3 (adaptateur : programme qui frappe réel, application cible)
- Test : ✅ crates/infrastructure/tests/mac/destination.rs

##### dictee.ecrire-vers-la-destination.changement-d-application
- Étant donné l'application cible A au premier plan, avec le curseur dans son champ, l'application cible B ouverte avec le curseur dans son champ, et un texte reconnu de 2 000 caractères
- Quand la dictée s'arrête, puis que B passe au premier plan pendant l'écriture, après que A a reçu son premier morceau et avant la fin
- Alors A a reçu un début du texte, dans l'ordre, plus court que le texte entier
- Et ce que A puis B ont reçu, mis bout à bout, est un début du texte, plus court que le texte entier : aucun caractère sauté, aucun en double, rien d'après le point d'arrêt
- Et la quantité reçue par B (zéro ou plus) est relevée par le test et notée dans le plan de test, sans seuil : c'est la limite de macOS (voir « Limites de macOS »)
- Et le message « Écriture interrompue : l'application a changé. » apparaît
- Niveau : 4 (bout en bout : deux applications cibles, changement d'application piloté par le test)
- Test : ✅ crates/infrastructure/tests/mac/bout_en_bout.rs

##### dictee.ecrire-vers-la-destination.pas-de-reprise
- Étant donné une écriture interrompue parce que l'application cible B est passée au premier plan pendant l'écriture vers l'application cible A, et les caractères reçus par A et par B relevés 1 s après le message
- Quand A revient au premier plan, puis 2 s passent
- Alors ni A ni B n'a reçu un caractère de plus : la frappe ne reprend pas, ni dans A ni dans B
- Niveau : 4 (bout en bout : deux applications cibles)
- Test : ✅ crates/infrastructure/tests/mac/bout_en_bout.rs

##### dictee.ecrire-vers-la-destination.illisible-au-debut
- Étant donné le programme qui frappe, dont la lecture de l'application au premier plan est rendue illisible par le test dès le début de l'écriture, et l'application cible au premier plan avec le curseur dans son champ
- Quand une dictée s'arrête avec le texte reconnu « Bonjour. »
- Alors l'application cible ne reçoit rien
- Et le message « Le texte n'a pas pu être écrit. » apparaît
- Niveau : 3 (adaptateur : programme qui frappe réel, lecture de l'application au premier plan remplacée par le test)
- Test : ✅ crates/infrastructure/tests/mac/destination.rs

##### dictee.ecrire-vers-la-destination.illisible-pendant-l-ecriture
- Étant donné le programme qui frappe, dont la lecture de l'application au premier plan devient illisible à partir du troisième morceau, et l'application cible au premier plan avec le curseur dans son champ
- Quand une dictée s'arrête avec un texte reconnu de 100 caractères du plan de base (100 unités UTF-16)
- Alors l'application cible reçoit exactement les 40 premiers caractères (les deux premiers morceaux), et rien d'autre
- Et le message « Écriture interrompue : l'application a changé. » apparaît
- Niveau : 3 (adaptateur : programme qui frappe réel, lecture de l'application au premier plan remplacée par le test)
- Test : ✅ crates/infrastructure/tests/mac/destination.rs

##### dictee.ecrire-vers-la-destination.changement-avant-le-premier-morceau
- Étant donné le programme qui frappe, dont la lecture de l'application au premier plan rend l'application cible A au début de l'écriture, puis une autre application B à partir de la lecture suivante, celle d'avant le premier morceau
- Quand une dictée s'arrête avec le texte reconnu « Bonjour. »
- Alors ni A ni B ne reçoit aucun caractère : la destination est relue aussi avant le premier morceau
- Et le message « Écriture interrompue : l'application a changé. » apparaît, et non « Le texte n'a pas pu être écrit. »
- Niveau : 3 (adaptateur : programme qui frappe réel, lecture de l'application au premier plan remplacée par le test)
- Test : ✅ crates/infrastructure/tests/mac/destination.rs

##### dictee.ecrire-vers-la-destination.limite-d-un-morceau
- Étant donné le programme qui frappe, dont la lecture de l'application au premier plan devient illisible à partir du deuxième morceau, et l'application cible au premier plan avec le curseur dans son champ
- Quand une dictée s'arrête, une fois avec un texte reconnu de 19 caractères du plan de base (écrit : 20 unités UTF-16 avec l'espace finale, un seul morceau), une fois avec un texte reconnu de 20 caractères du plan de base (écrit : 21 unités, deux morceaux)
- Alors dans le premier cas, l'application cible reçoit les 19 caractères suivis d'une espace, et aucun message n'apparaît
- Et dans le second cas, l'application cible reçoit exactement les 20 premiers caractères, rien d'autre, et le message « Écriture interrompue : l'application a changé. » apparaît
- Niveau : 3 (adaptateur : programme qui frappe réel, lecture de l'application au premier plan remplacée par le test)
- Test : ✅ crates/infrastructure/tests/mac/destination.rs

##### dictee.ecrire-vers-la-destination.interruption-sans-emoji-coupe
- Étant donné un texte reconnu fait de 5 motifs « aaaaaaaaaaaaaaaaaaa😀 » (19 « a » puis un émoji hors du plan de base), puis le même texte décalé d'un « a » au début, et le programme qui frappe dont la lecture de l'application au premier plan devient illisible à partir du morceau k, k valant tour à tour chaque numéro de morceau de l'écriture
- Quand une dictée s'arrête, pour chaque texte et chaque k
- Alors l'application cible reçoit exactement les morceaux d'avant le morceau k, c'est-à-dire un début exact du texte écrit : aucun émoji coupé en deux, aucun caractère de remplacement (U+FFFD), aucun caractère perdu ni doublé
- Et le message « Écriture interrompue : l'application a changé. » apparaît dès que k est au plus le dernier morceau
- Niveau : 3 (adaptateur : programme qui frappe réel, lecture de l'application au premier plan remplacée par le test)
- Test : ✅ crates/infrastructure/tests/mac/destination.rs

##### dictee.ecrire-vers-la-destination.meme-nom-autre-processus
- Étant donné deux instances de l'application cible, A1 et A2, de même nom et de même identifiant d'application, A1 au premier plan avec le curseur dans son champ, et un texte reconnu de 2 000 caractères
- Quand la dictée s'arrête, puis que A2 passe au premier plan pendant l'écriture
- Alors A1 a reçu un début du texte seulement, et le message « Écriture interrompue : l'application a changé. » apparaît : la destination est identifiée par son processus, jamais par son nom
- Et la quantité reçue par A2 est relevée par le test et notée dans le plan de test, sans seuil (limite de macOS)
- Niveau : 3 (adaptateur : programme qui frappe réel, deux instances de l'application cible)
- Test : ✅ crates/infrastructure/tests/mac/destination.rs

##### dictee.ecrire-vers-la-destination.destination-fermee
- Étant donné l'application cible A au premier plan avec le curseur dans son champ, l'application cible B ouverte, et un texte reconnu de 2 000 caractères
- Quand la dictée s'arrête, puis que A est terminée par le test pendant l'écriture, après son premier morceau
- Alors la frappe s'arrête : la quantité reçue par B (zéro ou plus) est relevée par le test et notée dans le plan de test, sans seuil, et B ne reçoit jamais la suite du texte après l'arrêt
- Et le message « Écriture interrompue : l'application a changé. » apparaît
- Et le programme qui frappe est toujours en route : l'écriture suivante, vers B au premier plan, est reçue en entier
- Niveau : 3 (adaptateur : programme qui frappe réel, applications cibles pilotées par le test)
- Test : ✅ crates/infrastructure/tests/mac/destination.rs

##### dictee.ecrire-vers-la-destination.nouvelle-destination-a-chaque-ecriture
- Étant donné une première écriture « Bonjour. » reçue en entier par l'application cible A au premier plan, puis l'application cible B passée au premier plan avant la dictée suivante
- Quand la dictée suivante s'arrête avec le texte reconnu de 2 000 caractères
- Alors B reçoit les 2 000 caractères, suivis d'une espace, et A ne reçoit rien de plus : la destination est lue au début de chaque écriture, jamais gardée de l'écriture d'avant (`ecriture.vers-le-champ-actif-a-l-arret`)
- Et aucun message n'apparaît
- Niveau : 3 (adaptateur : programme qui frappe réel, deux applications cibles)
- Test : ✅ crates/infrastructure/tests/mac/destination.rs

##### dictee.ecrire-vers-la-destination.panneau-sans-fausse-interruption
- Étant donné le panneau d'écoute visible pendant la dictée et la fin de l'écoute, l'application cible A au premier plan avec le curseur dans son champ, et un texte reconnu de 2 000 caractères
- Quand la dictée s'arrête par le raccourci de dictée simulé et que le texte s'écrit
- Alors A reçoit les 2 000 caractères suivis d'une espace, et aucun message d'écriture interrompue n'apparaît
- Et l'application au premier plan relevée avant, pendant et après l'écriture est toujours A : l'apparition du panneau ne change pas la destination (`panneau-d-ecoute.sans-focus`)
- Niveau : 4 (bout en bout : application construite, application cible, premier plan relevé par le test)
- Test : ✅ crates/infrastructure/tests/mac/bout_en_bout.rs

##### dictee.ecrire-vers-la-destination.reponse-tardive
- Étant donné un faux écrivain pilotable, sur l'horloge de test, et une dictée en écoute dont le texte fixé est « Bonjour. »
- Quand l'utilisateur arrête la dictée, et que le faux écrivain rend « écriture interrompue » à 29,9 s (premier cas), ou à 31 s (second cas)
- Alors premier cas : la dictée revient au repos avec le message « Écriture interrompue : l'application a changé. », et aucun message de délai n'apparaît ensuite
- Et second cas : la dictée est revenue au repos à 30 s avec le message « Le texte n'a pas pu être écrit. », et la réponse de 31 s est ignorée : aucun second message, l'état ne change pas
- Niveau : 2 (cas d'usage, faux écrivain, horloge de test)
- Test : ✅ crates/application/tests/dicter/interrompue.rs

##### dictee.ecrire-vers-la-destination.avant-quitter
- Étant donné une dictée en fin de l'écoute dont le texte fixé est « Bonjour. », « Quitter » choisi pendant la fin de l'écoute, et un faux écrivain qui rend « écriture interrompue »
- Quand le moteur de dictée envoie « fin »
- Alors l'écriture est tentée une seule fois, jamais rejouée, puis l'application se termine une seule fois, sans message : l'issue « interrompue » ne bloque pas « Quitter »
- Niveau : 2 (cas d'usage, faux moteur, faux écrivain)
- Test : ✅ crates/application/tests/dicter/interrompue.rs

##### dictee.ecrire-vers-la-destination.message-dans-le-panneau
- Étant donné la langue de l'interface réglée tour à tour sur allemand, anglais, espagnol, français, italien et portugais du Brésil
- Quand le message de l'écriture interrompue est affiché dans le panneau d'écoute
- Alors pour chaque langue, la valeur de l'élément « Message » est le texte complet, sur deux lignes au plus, son cadre est entièrement dans la fenêtre « Panneau d'écoute » et dans l'écran, et cette fenêtre fait 520 points de large au plus
- Niveau : 3 (adaptateur d'interface, cadres lus par l'accessibilité)
- Test : ✅ crates/macos/tests/appkit/niveau3.rs

##### dictee.ecrire-vers-la-destination.changement-de-champ
- Étant donné l'application cible au premier plan avec deux champs, le curseur dans le premier, et un texte reconnu de 2 000 caractères
- Quand le focus passe dans le second champ de la même application pendant l'écriture
- Alors l'écriture continue : les deux champs, lus bout à bout, contiennent les 2 000 caractères dans l'ordre, suivis d'une espace, et aucun message n'apparaît (le champ actif n'est pas observable : seule l'application compte)
- Niveau : 3 (adaptateur : programme qui frappe réel, application cible à deux champs)
- Test : ✅ crates/infrastructure/tests/mac/destination.rs

##### dictee.ecrire-vers-la-destination.message
- Étant donné une dictée en écoute dont le texte fixé est « Bonjour. », un faux écrivain qui rend « écriture interrompue », et l'horloge de test
- Quand l'utilisateur arrête la dictée
- Alors l'écriture est tentée une seule fois, jamais rejouée, et la dictée est au repos dès l'apparition du message
- Et le message « Écriture interrompue : l'application a changé. » est visible à 2,9 s et a disparu à 3 s
- Et une nouvelle dictée peut démarrer ensuite, et son écriture ne contient que son propre texte reconnu
- Niveau : 1 (domaine) et 2 (cas d'usage, faux écrivain, horloge de test)
- Test : ✅ crates/application/tests/dicter/interrompue.rs, crates/domain/tests/ecriture/resultat.rs, crates/infrastructure/tests/clavier/contrat_frappe.rs

##### dictee.ecrire-vers-la-destination.apres-arret-du-moteur
- Étant donné une dictée en écoute dont le texte fixé est « Bonjour. », et un faux écrivain qui rend « écriture interrompue »
- Quand le moteur de dictée s'arrête de lui-même (événement « échec »)
- Alors seul le message « Écriture interrompue : l'application a changé. » apparaît, à la place de « La dictée s'est arrêtée. »
- Niveau : 1 (domaine) et 2 (cas d'usage, faux moteur, faux écrivain)
- Test : ✅ crates/application/tests/dicter/interrompue.rs, crates/domain/tests/ecriture/resultat.rs

##### dictee.ecrire-vers-la-destination.six-langues
- Étant donné la langue de l'interface réglée tour à tour sur allemand, anglais, espagnol, français, italien et portugais du Brésil
- Quand le message de l'écriture interrompue est montré
- Alors il vaut, dans cet ordre : « Schreiben unterbrochen: Die App wurde gewechselt. », « Writing interrupted: the app changed. », « Escritura interrumpida: la app ha cambiado. », « Écriture interrompue : l'application a changé. », « Scrittura interrotta: l'app è cambiata. », « Escrita interrompida: o app mudou. »
- Niveau : 2 (présentation : textes de l'interface)
- Test : ✅ crates/macos/tests/presentation/textes.rs

### dictee.arreter-une-ecriture-expiree
Règle appliquée : ontologie › ecriture.jamais-apres-expiration, dictee.une-seule-a-la-fois

Si une écriture n'a pas répondu 30 s après son début, alors le système doit l'arrêter : elle ne doit jamais commencer si elle n'a pas commencé, sa frappe doit s'arrêter avant le morceau suivant si elle est en cours, et aucune nouvelle écriture ne doit partir avant que son arrêt soit confirmé ou que le programme qui frappe ait été terminé.

#### Critères d'acceptation

##### dictee.arreter-une-ecriture-expiree.ordre-d-arret
- Étant donné un faux écrivain qui ne répond pas, sur l'horloge de test
- Quand une dictée s'arrête avec le texte reconnu « Bonjour. », puis que l'horloge atteint 30 s
- Alors le faux écrivain reçoit l'ordre d'arrêt de cette écriture, une seule fois, à 30 s et pas à 29,9 s
- Et la dictée revient au repos avec le message « Le texte n'a pas pu être écrit. » (critère `dictee.ecrire.frappe-sans-reponse`) ; la confirmation de l'arrêt, quand elle arrive, ne montre aucun message et ne change pas l'état
- Niveau : 2 (cas d'usage, faux écrivain muet, horloge de test)
- Test : ✅ crates/application/tests/dicter/expiree.rs, crates/domain/tests/ecriture/resultat.rs, crates/infrastructure/tests/clavier/contrat_frappe.rs

##### dictee.arreter-une-ecriture-expiree.pas-commencee
- Étant donné le programme qui frappe en train de frapper un texte de 2 000 caractères vers l'application cible, et une deuxième écriture « Merci. » reçue derrière lui, pas encore commencée
- Quand il reçoit l'ordre d'arrêt de la deuxième écriture, puis finit la première
- Alors l'application cible ne reçoit jamais « Merci. »
- Et le programme qui frappe confirme l'arrêt de la deuxième écriture, et rend la fin de la première
- Niveau : 3 (adaptateur : programme qui frappe réel, application cible)
- Test : ✅ crates/infrastructure/tests/mac/ecriture_arretee.rs

##### dictee.arreter-une-ecriture-expiree.en-cours
- Étant donné le programme qui frappe en train de frapper un texte de 2 000 caractères vers l'application cible, qui a déjà reçu son premier morceau
- Quand il reçoit l'ordre d'arrêt de cette écriture
- Alors il confirme l'arrêt, et l'application cible a reçu un début du texte, dans l'ordre, plus court que le texte entier
- Et le nombre de caractères reçus par l'application cible ne change plus entre 1 s et 3 s après la confirmation
- Niveau : 3 (adaptateur : programme qui frappe réel, application cible)
- Test : ✅ crates/infrastructure/tests/mac/ecriture_arretee.rs

##### dictee.arreter-une-ecriture-expiree.deja-finie
- Étant donné le programme qui frappe qui a fini l'écriture « Bonjour. » et rendu sa fin
- Quand il reçoit l'ordre d'arrêt de cette écriture
- Alors il ne frappe rien et ne rend aucune autre réponse pour elle
- Et côté application, la fin reçue avant ou après l'ordre d'arrêt vaut confirmation : l'écriture suivante peut partir
- Niveau : 3 (adaptateur : programme qui frappe réel) et 2 (lien du clavier, faux programme qui frappe)
- Test : ✅ crates/infrastructure/tests/clavier/arret.rs, crates/infrastructure/tests/clavier/contrat_frappe.rs, crates/infrastructure/tests/mac/ecriture_arretee.rs

##### dictee.arreter-une-ecriture-expiree.numero-deja-recu
- Étant donné le programme qui frappe qui a frappé l'écriture n° 3 « Bonjour. » vers l'application cible
- Quand il reçoit de nouveau une écriture n° 3 « Bonjour. », puis une écriture n° 3 « Merci. », puis une écriture n° 2 « Salut. »
- Alors l'application cible a reçu « Bonjour. » une seule fois, et jamais « Merci. » ni « Salut. » : un numéro inférieur ou égal au plus grand déjà reçu n'est jamais exécuté
- Niveau : 3 (adaptateur : programme qui frappe réel, application cible)
- Test : ✅ crates/infrastructure/tests/mac/ecriture_arretee.rs

##### dictee.arreter-une-ecriture-expiree.nouvelle-ecriture-attend
- Étant donné une écriture « Bonjour. » expirée, son ordre d'arrêt envoyé au faux programme qui frappe, sans confirmation
- Quand l'écrivain reçoit l'écriture « Merci. » d'une dictée suivante
- Alors « Merci. » n'est pas envoyé au faux programme qui frappe tant que l'arrêt n'est pas confirmé
- Et dès la confirmation de l'arrêt de « Bonjour. », « Merci. » est envoyé, une seule fois, avec un numéro plus grand
- Niveau : 2 (lien du clavier, faux programme qui frappe)
- Test : ✅ crates/infrastructure/tests/clavier/arret.rs, crates/infrastructure/tests/clavier/lignes.rs

##### dictee.arreter-une-ecriture-expiree.programme-muet
- Étant donné une écriture « Bonjour. » expirée, son ordre d'arrêt envoyé au faux programme qui frappe, qui ne répond plus, sur l'horloge de test, et l'écriture « Merci. » qui attend
- Quand l'horloge atteint 2 s après l'ordre d'arrêt
- Alors le faux programme qui frappe est terminé de force, à 2 s et pas à 1,9 s, puis un nouveau lancement est demandé par le chemin de relance de l'écoute du clavier
- Et « Merci. » est envoyé au nouveau lancement seulement, une seule fois, et « Bonjour. » ne lui est jamais envoyé
- Niveau : 2 (lien du clavier, faux programme qui frappe, horloge de test)
- Test : ✅ crates/infrastructure/tests/clavier/arret.rs, crates/infrastructure/tests/clavier/ecrivain.rs

##### dictee.arreter-une-ecriture-expiree.reponse-ancienne-ignoree
- Étant donné une écriture « Bonjour. » expirée et arrêtée, puis l'écriture « Merci. » d'une dictée suivante en cours
- Quand une réponse portant le numéro de l'écriture « Bonjour. » arrive (fin, confirmation ou échec)
- Alors l'écriture « Merci. » continue : la dictée reste en écriture, aucun message n'apparaît
- Niveau : 2 (lien du clavier et cas d'usage, faux programme qui frappe)
- Test : ✅ crates/application/tests/dicter/expiree.rs, crates/infrastructure/tests/clavier/arret.rs

##### dictee.arreter-une-ecriture-expiree.reponse-avant-expiration
- Étant donné un faux écrivain pilotable, sur l'horloge de test, et une dictée arrêtée avec le texte reconnu « Bonjour. »
- Quand le faux écrivain répond à 29,9 s, tour à tour par « écrit », « saisie sécurisée », « échec » et « interrompue » (un cas par réponse), puis l'horloge atteint 40 s
- Alors dans chacun des quatre cas, le faux écrivain ne reçoit jamais d'ordre d'arrêt : une écriture qui a répondu avant 30 s n'est pas expirée
- Et l'écriture suivante peut partir sans attendre
- Niveau : 2 (cas d'usage et lien du clavier, faux programme qui frappe, horloge de test)
- Test : ✅ crates/application/tests/dicter/expiree.rs, crates/domain/tests/ecriture/resultat.rs, crates/infrastructure/tests/clavier/arret.rs

##### dictee.arreter-une-ecriture-expiree.confirmation-en-double
- Étant donné une écriture « Bonjour. » expirée, son ordre d'arrêt envoyé au faux programme qui frappe, et l'écriture « Merci. » qui attend
- Quand le faux programme rend la confirmation de l'arrêt puis la fin de « Bonjour. » (premier cas), ou la fin puis la confirmation (second cas), ou deux fois la confirmation (troisième cas)
- Alors « Merci. » est envoyée une seule fois, à la première réponse qui compte, et la seconde réponse n'a aucun effet : pas d'envoi de plus, pas de message, l'état ne change pas
- Niveau : 2 (lien du clavier, faux programme qui frappe)
- Test : ✅ crates/infrastructure/tests/clavier/arret.rs

##### dictee.arreter-une-ecriture-expiree.reponse-illisible
- Étant donné l'écriture « Merci. » en cours, dont la dictée est en écriture, sur l'horloge de test
- Quand le faux programme qui frappe envoie une ligne illisible, une réponse sans numéro, une réponse dont le numéro est celui d'une écriture jamais envoyée, et des réponses dont le numéro est un texte, un nombre négatif ou un nombre décimal
- Alors chaque réponse est ignorée : la dictée reste en écriture, aucun message n'apparaît, aucun ordre d'arrêt n'est envoyé et l'application tourne toujours
- Et la fin correcte de « Merci. » reçue ensuite ramène la dictée au repos normalement
- Niveau : 2 (lien du clavier, faux programme qui frappe)
- Test : ✅ crates/infrastructure/tests/clavier/contrat_frappe.rs, crates/infrastructure/tests/clavier/lignes.rs

##### dictee.arreter-une-ecriture-expiree.ordre-d-arret-illisible
- Étant donné le programme qui frappe en train de frapper un texte de 2 000 caractères vers l'application cible, qui a déjà reçu son premier morceau
- Quand il reçoit un ordre d'arrêt sans numéro, un ordre d'arrêt dont le numéro est un texte, un nombre négatif ou un nombre décimal, puis un ordre d'arrêt d'un numéro jamais reçu
- Alors aucun de ces ordres n'arrête la frappe : l'application cible reçoit les 2 000 caractères suivis d'une espace, et le programme rend la fin de l'écriture
- Et le programme tourne toujours : l'écriture suivante, de numéro supérieur, est frappée en entier
- Niveau : 3 (adaptateur : programme qui frappe réel, application cible)
- Test : ✅ crates/infrastructure/tests/mac/ecriture_arretee.rs

##### dictee.arreter-une-ecriture-expiree.numero-apres-relance
- Étant donné le programme qui frappe qui a exécuté l'écriture n° 5, puis a été terminé et relancé
- Quand le nouveau lancement reçoit l'écriture n° 1 « Bonjour. » vers l'application cible
- Alors l'application cible reçoit « Bonjour. » : le numéro est propre à un lancement du programme, le nouveau lancement n'a rien reçu avant
- Niveau : 3 (adaptateur : programme qui frappe réel, application cible)
- Test : ✅ crates/infrastructure/tests/mac/ecriture_arretee.rs

##### dictee.arreter-une-ecriture-expiree.relance-epuisee
- Étant donné une écriture « Bonjour. » expirée, son ordre d'arrêt envoyé au faux programme qui frappe, qui ne répond plus, trois relances déjà faites dans la dernière minute, l'écriture « Merci. » d'une dictée suivante qui attend, sur l'horloge de test
- Quand l'horloge atteint 2 s après l'ordre d'arrêt, puis 31 s après le début de l'écriture « Merci. »
- Alors le faux programme qui frappe est terminé de force à 2 s, aucune relance n'est demandée, et ni « Bonjour. » ni « Merci. » n'est envoyée à aucun programme
- Et la dictée de « Merci. » est revenue au repos au plus tard à 30 s du début de son écriture, avec le message « Le texte n'a pas pu être écrit. », et une confirmation arrivée ensuite ne la fait jamais partir
- Et le même résultat vaut quand la relance demandée échoue
- Niveau : 2 (lien du clavier, faux programme qui frappe, horloge de test)
- Test : ✅ crates/infrastructure/tests/clavier/arret.rs

##### dictee.arreter-une-ecriture-expiree.fermeture-de-l-application
- Étant donné le programme qui frappe en train de frapper un texte de 2 000 caractères vers l'application cible, qui a déjà reçu son premier morceau
- Quand son entrée est fermée, comme le fait la fermeture de l'application MALOREAN_VOX
- Alors le programme se termine en moins de 2 s, et le nombre de caractères reçus par l'application cible ne change plus entre 1 s et 3 s après sa fin : un début du texte, plus court que le texte entier, aucune reprise
- Niveau : 3 (adaptateur : programme qui frappe réel, application cible)
- Test : ✅ crates/infrastructure/tests/mac/ecriture_arretee.rs

##### dictee.arreter-une-ecriture-expiree.ecoute-intacte
- Étant donné le programme qui frappe en train de frapper un texte de 2 000 caractères, dont l'identifiant de processus est relevé, et l'écoute du clavier en route
- Quand il reçoit l'ordre d'arrêt de cette écriture et le confirme
- Alors la confirmation arrive moins de 2 s après l'ordre d'arrêt : le programme n'est pas terminé de force ni relancé, son identifiant de processus est le même
- Et un tapotement simulé du raccourci de dictée est toujours vu par l'écoute du clavier : un arrêt confirmé ne coupe pas le raccourci
- Niveau : 3 (adaptateur : programme qui frappe réel, raccourci par événements simulés)
- Test : ✅ crates/infrastructure/tests/mac/ecriture_arretee.rs

### dictee.rien-si-vide
Règle appliquée : ontologie › ecriture.rien-si-texte-vide

Si le texte reconnu est vide à l'arrêt, alors le système ne doit rien écrire.

#### Critères d'acceptation

##### dictee.rien-si-vide.aucune-parole
- Étant donné une dictée sans aucun texte reconnu
- Quand l'utilisateur l'arrête
- Alors rien n'est écrit, pas même une espace, et aucun message n'apparaît
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/ecriture/arret.rs, crates/domain/tests/ecriture/texte_a_ecrire.rs

##### dictee.rien-si-vide.seulement-des-espaces
- Étant donné une dictée dont le seul texte fixé est fait de trois espaces
- Quand l'utilisateur l'arrête
- Alors rien n'est écrit, pas même une espace, et aucun message n'apparaît
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/ecriture/arret.rs, crates/domain/tests/ecriture/texte_a_ecrire.rs

##### dictee.rien-si-vide.seulement-des-retours-a-la-ligne
- Étant donné une dictée dont le seul texte fixé est fait de deux retours à la ligne, d'une tabulation et d'une espace
- Quand l'utilisateur l'arrête
- Alors rien n'est écrit, pas même une espace, et aucun message n'apparaît
- Niveau : 1 (domaine) et 2 (cas d'usage, faux écrivain)
- Test : ✅ crates/application/tests/dicter/ecrire.rs, crates/domain/tests/ecriture/texte_a_ecrire.rs

##### dictee.rien-si-vide.espaces-insecables
- Étant donné une dictée dont le seul texte fixé est fait d'une espace insécable (U+00A0) et d'une espace fine insécable (U+202F)
- Quand l'utilisateur l'arrête
- Alors rien n'est écrit, pas même une espace, et aucun message n'apparaît
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/ecriture/arret.rs, crates/domain/tests/ecriture/texte_a_ecrire.rs

##### dictee.rien-si-vide.seulement-des-caracteres-de-controle
- Étant donné une dictée dont le seul texte fixé est fait du caractère nul (U+0000) et du caractère d'échappement (U+001B)
- Quand l'utilisateur l'arrête
- Alors rien n'est écrit, pas même une espace, et aucun message n'apparaît
- Niveau : 1 (domaine)
- Test : ✅ crates/domain/tests/ecriture/arret.rs, crates/domain/tests/ecriture/texte_a_ecrire.rs

##### dictee.rien-si-vide.ecrivain-jamais-appele
- Étant donné une dictée en écoute sans aucun texte reconnu
- Quand l'utilisateur l'arrête
- Alors le faux écrivain n'est jamais appelé, pas même avec un texte vide, et la dictée revient au repos
- Niveau : 2 (cas d'usage, faux écrivain)
- Test : ✅ crates/application/tests/dicter/ecrire.rs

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
- Test : ✅ crates/application/tests/dicter/saisie_securisee.rs, crates/domain/tests/ecriture/resultat.rs, crates/infrastructure/tests/mac/ecriture.rs

##### dictee.refuser-en-saisie-securisee.levee-avant-l-arret
- Étant donné la saisie sécurisée active au démarrage de la dictée, puis levée
- Quand la dictée s'arrête avec le texte reconnu « Bonjour. »
- Alors « Bonjour. » est écrit et aucun message n'apparaît
- Niveau : 2 (cas d'usage, faux état de la saisie sécurisée)
- Test : ✅ crates/application/tests/dicter/saisie_securisee.rs

##### dictee.refuser-en-saisie-securisee.texte-vide
- Étant donné la saisie sécurisée active
- Quand une dictée s'arrête sans aucun texte reconnu
- Alors rien n'est écrit et aucun message n'apparaît
- Niveau : 2 (cas d'usage, faux état de la saisie sécurisée)
- Test : ✅ crates/application/tests/dicter/saisie_securisee.rs

##### dictee.refuser-en-saisie-securisee.activee-pendant-la-fin-de-l-ecoute
- Étant donné la saisie sécurisée inactive à l'arrêt de la dictée, une dictée en fin de l'écoute dont le texte fixé est « Bonjour. »
- Quand la saisie sécurisée devient active, puis le moteur de dictée envoie « fin »
- Alors le faux écrivain n'est jamais appelé
- Et le message « Champ de mot de passe : rien n'a été écrit. » apparaît : la saisie sécurisée est lue au moment de l'écriture, juste avant la frappe, pas à l'ordre d'arrêt
- Niveau : 2 (cas d'usage, faux moteur, faux état de la saisie sécurisée)
- Test : ✅ crates/application/tests/dicter/fin_de_l_ecoute.rs

##### dictee.refuser-en-saisie-securisee.activee-pendant-l-ecoute
- Étant donné la saisie sécurisée inactive au démarrage de la dictée, puis activée pendant l'écoute
- Quand la dictée s'arrête avec le texte reconnu « Bonjour. »
- Alors le faux écrivain n'est jamais appelé
- Et le message « Champ de mot de passe : rien n'a été écrit. » apparaît : la saisie sécurisée est lue au moment de l'arrêt, juste avant la frappe
- Niveau : 2 (cas d'usage, faux état de la saisie sécurisée)
- Test : ✅ crates/application/tests/dicter/saisie_securisee.rs

##### dictee.refuser-en-saisie-securisee.apparue-pendant-la-frappe
- Étant donné le programme qui frappe, dont la lecture de la saisie sécurisée devient active à partir du troisième morceau, et l'application cible au premier plan avec le curseur dans son champ
- Quand une dictée s'arrête avec un texte reconnu de 100 caractères du plan de base (100 unités UTF-16)
- Alors l'application cible reçoit exactement les 40 premiers caractères (les deux premiers morceaux), et rien d'autre
- Et le message « Champ de mot de passe : rien n'a été écrit. » apparaît (le début déjà frappé reste où il est arrivé)
- Niveau : 3 (adaptateur : programme qui frappe réel, lecture de la saisie sécurisée remplacée par le test)
- Test : ✅ crates/infrastructure/tests/mac/destination.rs

##### dictee.refuser-en-saisie-securisee.illisible-pendant-la-frappe
- Étant donné le programme qui frappe, dont la lecture de la saisie sécurisée devient illisible à partir du troisième morceau, et l'application cible au premier plan avec le curseur dans son champ
- Quand une dictée s'arrête avec un texte reconnu de 100 caractères du plan de base
- Alors l'application cible reçoit exactement les 40 premiers caractères, et rien d'autre : un état illisible compte comme une saisie sécurisée active
- Et le message « Champ de mot de passe : rien n'a été écrit. » apparaît
- Niveau : 3 (adaptateur : programme qui frappe réel, lecture de la saisie sécurisée remplacée par le test)
- Test : ✅ crates/infrastructure/tests/mac/destination.rs

##### dictee.refuser-en-saisie-securisee.avant-le-changement-d-application
- Étant donné le programme qui frappe, dont la lecture de la saisie sécurisée devient active et dont la lecture de l'application au premier plan rend une autre application, toutes deux à partir du troisième morceau
- Quand une dictée s'arrête avec un texte reconnu de 100 caractères du plan de base
- Alors l'application cible reçoit exactement les 40 premiers caractères, et rien d'autre
- Et le message est « Champ de mot de passe : rien n'a été écrit. » et non « Écriture interrompue : l'application a changé. » : la saisie sécurisée est relue la première, avant l'application au premier plan
- Niveau : 3 (adaptateur : programme qui frappe réel, deux lectures remplacées par le test)
- Test : ✅ crates/infrastructure/tests/mac/destination.rs

##### dictee.refuser-en-saisie-securisee.etat-lu
- Étant donné l'application cible au premier plan avec un champ de mot de passe et un champ ordinaire
- Quand le focus passe dans le champ de mot de passe, puis dans le champ ordinaire
- Alors l'application lit la saisie sécurisée active dans le premier cas, inactive dans le second
- Niveau : 3 (adaptateur : saisie sécurisée, application cible)
- Test : ✅ crates/infrastructure/tests/mac/ecriture.rs

##### dictee.refuser-en-saisie-securisee.champ-reste-vide
- Étant donné l'application cible au premier plan, avec le focus dans son champ de mot de passe vide, et qui relève toutes les frappes reçues par sa fenêtre
- Quand une dictée s'arrête par le menu de l'icône avec le texte reconnu « secret »
- Alors le champ de mot de passe est toujours vide et la fenêtre n'a reçu aucune frappe
- Et le message « Champ de mot de passe : rien n'a été écrit. » apparaît
- Et le presse-papiers n'a pas changé
- Niveau : 3 (adaptateur : saisie sécurisée, application cible)
- Test : ✅ crates/infrastructure/tests/mac/ecriture.rs

##### dictee.refuser-en-saisie-securisee.tenue-par-une-autre-application
- Étant donné la saisie sécurisée activée par un programme d'aide du test qui n'est pas au premier plan, et l'application cible au premier plan avec le curseur dans son champ ordinaire
- Quand une dictée s'arrête par le menu de l'icône avec le texte reconnu « Bonjour. »
- Alors l'application cible ne reçoit rien
- Et le message « Champ de mot de passe : rien n'a été écrit. » apparaît
- Niveau : 3 (adaptateur : saisie sécurisée tenue par un programme d'aide, application cible)
- Test : ✅ crates/infrastructure/tests/mac/ecriture.rs

##### dictee.refuser-en-saisie-securisee.message-trois-secondes
- Étant donné la saisie sécurisée active et l'horloge de test
- Quand une dictée s'arrête avec le texte reconnu « Bonjour. »
- Alors le message « Champ de mot de passe : rien n'a été écrit. » est visible à 2,9 s et a disparu à 3 s, et la dictée est au repos dès son apparition
- Niveau : 2 (cas d'usage, faux état de la saisie sécurisée, horloge de test)
- Test : ✅ crates/application/tests/dicter/saisie_securisee.rs

##### dictee.refuser-en-saisie-securisee.apres-arret-du-moteur
- Étant donné la saisie sécurisée active et une dictée en écoute dont le texte fixé est « Bonjour. »
- Quand le moteur de dictée s'arrête de lui-même (événement « échec »)
- Alors rien n'est écrit, et seul le message « Champ de mot de passe : rien n'a été écrit. » apparaît, à la place de « La dictée s'est arrêtée. »
- Niveau : 2 (cas d'usage, faux moteur, faux état de la saisie sécurisée)
- Test : ✅ crates/application/tests/dicter/saisie_securisee.rs, crates/domain/tests/ecriture/resultat.rs

##### dictee.refuser-en-saisie-securisee.etat-illisible
- Étant donné un faux état de la saisie sécurisée qui échoue à la lecture
- Quand une dictée s'arrête avec le texte reconnu « Bonjour. »
- Alors rien n'est écrit et le message « Champ de mot de passe : rien n'a été écrit. » apparaît : un état illisible est traité comme une saisie sécurisée active
- Niveau : 2 (cas d'usage, faux état de la saisie sécurisée qui échoue)
- Test : ✅ crates/application/tests/dicter/saisie_securisee.rs

### dictee.biper
Là où les bips sont activés, le système doit jouer un bip au début de l'écoute et un bip à chaque fin de dictée, quelle qu'en soit la cause, sauf l'échec de la préparation de la langue (événement « échec de la préparation » du moteur de dictée).

#### Critères d'acceptation

##### dictee.biper.actives
- Étant donné les bips activés
- Quand une dictée démarre puis s'arrête
- Alors un bip est joué au début de l'écoute et un à la fin
- Niveau : 2 (cas d'usage, faux lecteur de sons)
- Test : ✅ crates/application/tests/dicter/bips.rs

##### dictee.biper.desactives
- Étant donné les bips désactivés
- Quand une dictée démarre puis s'arrête
- Alors aucun bip n'est joué
- Niveau : 2 (cas d'usage, faux lecteur de sons)
- Test : ✅ crates/application/tests/dicter/bips.rs

##### dictee.biper.apres-la-preparation
- Étant donné les bips activés et une langue de dictée à préparer
- Quand une dictée démarre
- Alors aucun bip n'est joué pendant la préparation de la langue, et un bip est joué quand l'écoute commence
- Niveau : 2 (cas d'usage, faux moteur, faux lecteur de sons)
- Test : ✅ crates/application/tests/dicter/bips.rs

##### dictee.biper.silence
- Étant donné les bips activés et une dictée en écoute
- Quand la dictée s'arrête après 30 s de silence
- Alors un bip de fin est joué
- Niveau : 2 (cas d'usage, horloge de test, faux lecteur de sons)
- Test : ✅ crates/application/tests/dicter/bips.rs

##### dictee.biper.arret-pendant-la-preparation
- Étant donné les bips activés et une dictée en préparation de la langue
- Quand l'utilisateur tapote le raccourci de dictée
- Alors un seul bip est joué : le bip de fin
- Niveau : 2 (cas d'usage, faux moteur, faux lecteur de sons)
- Test : ✅ crates/application/tests/dicter/bips.rs

##### dictee.biper.arret-du-moteur
- Étant donné les bips activés et une dictée en écoute dont le texte fixé est « Bonjour. »
- Quand le moteur de dictée envoie un échec
- Alors deux bips en tout sont joués : celui du début de l'écoute, puis le bip de fin
- Niveau : 2 (cas d'usage, faux moteur, faux lecteur de sons)
- Test : ✅ crates/application/tests/dicter/bips.rs

##### dictee.biper.arret-du-moteur-pendant-la-preparation
- Étant donné les bips activés et une dictée en préparation de la langue
- Quand le programme du moteur de dictée se termine sans envoyer d'événement de fin
- Alors un seul bip est joué : le bip de fin
- Niveau : 2 (cas d'usage, faux moteur qui annonce la préparation puis ferme sa sortie, faux lecteur de sons)
- Test : ✅ crates/application/tests/dicter/bips.rs

##### dictee.biper.arret-en-demarrage
- Étant donné les bips activés, aucune dictée en cours et la langue de dictée déjà préparée
- Quand l'utilisateur tapote le raccourci de dictée deux fois, à 300 ms d'intervalle, avant tout événement du moteur de dictée
- Alors un seul bip est joué : le bip de fin
- Niveau : 2 (cas d'usage, horloge de test, faux lecteur de sons)
- Test : ✅ crates/application/tests/dicter/bips.rs

##### dictee.biper.aucun-micro
- Étant donné les bips activés et un faux moteur de dictée qui envoie l'événement « aucun micro » comme premier événement
- Quand une dictée démarre et revient au repos avec le message « Aucun micro disponible. »
- Alors un seul bip est joué : le bip de fin
- Niveau : 2 (cas d'usage, faux moteur qui envoie « aucun micro », faux lecteur de sons)
- Test : ✅ crates/application/tests/dicter/bips.rs

##### dictee.biper.saisie-securisee
- Étant donné les bips activés, la saisie sécurisée active et une dictée en écoute dont le texte fixé est « Bonjour. »
- Quand l'utilisateur tapote le raccourci de dictée
- Alors rien n'est écrit, et le bip de fin est joué après le bip du début de l'écoute
- Niveau : 2 (cas d'usage, faux état de la saisie sécurisée, faux lecteur de sons)
- Test : ✅ crates/application/tests/dicter/saisie_securisee.rs

##### dictee.biper.texte-vide
- Étant donné les bips activés et une dictée en écoute sans aucun texte reconnu
- Quand l'utilisateur tapote le raccourci de dictée
- Alors rien n'est écrit, et le bip de fin est joué après le bip du début de l'écoute
- Niveau : 2 (cas d'usage, faux lecteur de sons)
- Test : ✅ crates/application/tests/dicter/bips.rs

##### dictee.biper.son-impossible
- Étant donné les bips activés et un faux lecteur de sons qui échoue à chaque bip
- Quand une dictée démarre, reçoit le texte fixé « Bonjour. », puis l'utilisateur tapote le raccourci de dictée
- Alors la dictée passe en écoute puis « Bonjour. » est écrit, et aucun message n'apparaît
- Niveau : 2 (cas d'usage, faux lecteur de sons en échec)
- Test : ✅ crates/application/tests/dicter/bips.rs

### dictee.montrer-l-etat-dans-l-icone
Tant qu'une dictée est en cours, le système doit montrer l'icône de la barre des menus dans son aspect « dictée en cours », avec la description d'accessibilité « MALOREAN_VOX — dictée en cours », et proposer « Arrêter la dictée » dans le menu de l'icône.

#### Critères d'acceptation

##### dictee.montrer-l-etat-dans-l-icone.en-cours
- Étant donné une dictée en écoute
- Quand l'utilisateur ouvre le menu de l'icône
- Alors la description d'accessibilité de l'icône est « MALOREAN_VOX — dictée en cours » et le menu propose « Arrêter la dictée »
- Niveau : 4 (bout en bout, icône et menu lus par l'accessibilité)
- Test : ✅ crates/infrastructure/tests/mac/bout_en_bout.rs

##### dictee.montrer-l-etat-dans-l-icone.preparation
- Étant donné une dictée en préparation de la langue
- Quand l'utilisateur ouvre le menu de l'icône
- Alors la fausse icône a reçu l'état « dictée en cours » et le faux menu propose « Arrêter la dictée »
- Niveau : 2 (cas d'usage, faux d'interface)
- Test : ✅ crates/application/tests/dicter/affichage.rs

##### dictee.montrer-l-etat-dans-l-icone.retour-au-repos
- Étant donné une dictée qui vient de s'arrêter et dont le texte est écrit
- Quand l'utilisateur ouvre le menu de l'icône
- Alors la description d'accessibilité de l'icône est « MALOREAN_VOX » et le menu propose « Démarrer la dictée »
- Niveau : 2 (cas d'usage, faux d'interface) et 4 (bout en bout, icône et menu lus par l'accessibilité)
- Test : ✅ crates/application/tests/dicter/affichage.rs, crates/infrastructure/tests/mac/bout_en_bout.rs

##### dictee.montrer-l-etat-dans-l-icone.demarrage
- Étant donné les autorisations accordées et un faux moteur de dictée qui n'envoie encore aucun événement
- Quand l'utilisateur tapote le raccourci de dictée
- Alors la fausse icône a reçu l'état « dictée en cours » et le faux menu propose « Arrêter la dictée »
- Niveau : 2 (cas d'usage, faux d'interface)
- Test : ✅ crates/application/tests/dicter/affichage.rs

##### dictee.montrer-l-etat-dans-l-icone.pendant-l-ecriture
- Étant donné l'écriture en cours d'un texte reconnu de 2 000 caractères par un faux écrivain lent
- Quand l'écriture se termine
- Alors la fausse icône est dans l'état « dictée en cours » tant que le faux écrivain n'a pas fini, puis dans l'état « repos », et le faux menu propose alors « Démarrer la dictée »
- Niveau : 2 (cas d'usage, faux écrivain lent, faux d'interface)
- Test : ✅ crates/application/tests/dicter/affichage.rs

##### dictee.montrer-l-etat-dans-l-icone.retour-au-repos-apres-un-echec
- Étant donné une dictée en cours
- Quand elle revient au repos par l'échec de la préparation de la langue, par l'événement « aucun micro », par l'arrêt du moteur de dictée ou par 10 s sans événement (un cas par essai)
- Alors dans chaque cas la fausse icône est dans l'état « repos » et le faux menu propose « Démarrer la dictée »
- Niveau : 2 (cas d'usage, faux moteur, horloge de test, faux d'interface)
- Test : ✅ crates/application/tests/dicter/affichage.rs

## Critères de succès
- Au calme, l'écoute commence moins de 500 ms après le tapotement (mesuré dans MALOREAN_NOTES : 376 à 443 ms). Mesure : niveau 4, temps entre le tapotement simulé et l'apparition de l'élément « Voyant d'écoute ».
- L'écriture fonctionne dans Safari, Chrome, Firefox, Notes, Mail, VS Code, Terminal, Slack et Word. Mesure : constaté à l'essai du 07/12/2026 ; les tests automatiques ne pilotent que l'application cible de test.

## Choix validés
Validés le 07/12/2026 par l'agent, droit donné par l'utilisateur ; chacun est prouvé par son critère.

Choix par défaut faits par l'agent le 07/12/2026, à corriger à l'usage :
- Le texte reconnu est écrit sans espace au début et suivi d'une seule espace, pour que deux dictées ne se collent pas : l'espace finale n'est ajoutée que s'il ne finit pas déjà par une espace.
- S'il y a une sélection dans le champ actif, le texte reconnu la remplace.
- Un message reste 3 s dans le panneau d'écoute.
- Le panneau d'écoute apparaît en bas au centre de l'écran de l'application au premier plan, y compris au-dessus d'une application en plein écran.
- Si le micro choisi est débranché, la dictée utilise le micro de macOS : le moteur de dictée ne reçoit aucun identifiant de micro et ouvre le micro par défaut de macOS.
- Une frappe de l'utilisateur pendant l'écriture n'est pas bloquée.

Choix par défaut retenus le 07/12/2026 (détails délégués par l'utilisateur) :
- Un tapotement du raccourci de dictée pendant l'écriture est ignoré.
- Si le moteur de dictée s'arrête de lui-même avec un texte reconnu vide, le message « La dictée s'est arrêtée. » apparaît quand même.
- En saisie sécurisée, un texte reconnu vide ne donne aucun message.
- Si la préparation de la langue échoue, aucun bip de fin n'est joué.
- Seul l'événement « échec de la préparation » du moteur de dictée est un échec de la préparation de la langue. Pendant la préparation, le programme du moteur de dictée terminé ou l'événement « échec » est un arrêt du moteur de dictée : message « La dictée s'est arrêtée. », bip de fin si les bips sont activés.
- Un arrêt pendant la préparation de la langue n'écrit rien et ne montre aucun message ; le bip de fin est joué si les bips sont activés.
- Une ligne illisible envoyée par le moteur de dictée est ignorée.
- Si le moteur de dictée n'envoie aucun événement pendant 10 s avant le début de l'écoute, hors préparation de la langue annoncée, c'est traité comme l'arrêt du moteur de dictée.
- Un micro débranché pendant l'écoute est signalé par l'événement « échec » du moteur de dictée et traité comme l'arrêt du moteur de dictée : le texte reconnu est écrit et le message « La dictée s'est arrêtée. » apparaît.
- Une nouvelle dictée efface le message visible dans le panneau d'écoute.
- Un texte reconnu fait seulement d'espaces est vide.
- Un texte provisoire fait seulement d'espaces ne compte pas comme parole pour le silence.
- Si les bips sont activés, le bip de fin est joué à chaque fin de dictée, quelle qu'en soit la cause (arrêt demandé, silence, arrêt du moteur de dictée, aucun micro, saisie sécurisée, texte vide), sauf l'échec de la préparation de la langue.
- Une écriture laisse le presse-papiers exactement tel qu'il était.
- Les textes fixés puis le texte provisoire sont joints tels que le moteur de dictée les donne, avec une seule espace ajoutée entre deux morceaux quand aucun des deux n'en a déjà une à la jonction.
- La dictée écrit dans le champ actif quel qu'il soit, y compris un champ des Réglages de MALOREAN_VOX.

Choix par défaut ajoutés par le QA le 07/12/2026 (détails délégués par l'utilisateur), chacun prouvé par son critère :
- Un texte fixé remplace le texte provisoire en cours ; un texte provisoire vide efface le précédent (comportement de `vox-moteur` repris de MALOREAN_NOTES).
- Les textes du moteur de dictée sont gardés point de code pour point de code, sans normalisation Unicode.
- Un événement arrivé après l'arrêt d'une dictée, ou venu du moteur de dictée d'une dictée précédente, est ignoré.
- Après tout arrêt, le moteur de dictée reçoit l'ordre d'arrêt ; son programme est terminé au plus 2 s après, de force s'il ne s'arrête pas seul.
- Une ligne lisible mais inattendue du moteur de dictée (ligne vide, type inconnu, champ manquant ou de mauvais type) est ignorée comme une ligne illisible.
- Un niveau du micro hors de 0 à 1 est ramené à la borne la plus proche.
- « Échec de la préparation » ou « aucun micro » reçu pendant l'écoute est un arrêt du moteur de dictée : le texte reconnu est écrit et le message « La dictée s'est arrêtée. » apparaît.
- « Aucun micro » reçu pendant la préparation de la langue est traité comme au démarrage : message « Aucun micro disponible. ».
- « Échec de la préparation » reçu avant toute annonce de « préparation de la langue » est un échec de la préparation de la langue : message « Impossible de préparer la langue : vérifiez la connexion. », aucun bip (choix de l'architecte, 07/12/2026).
- Un programme du moteur de dictée impossible à lancer est un arrêt du moteur de dictée au démarrage.
- Un bip impossible à jouer n'arrête pas la dictée et ne montre aucun message.
- « Arrêter la dictée » choisi pendant l'écriture est ignoré, comme le tapotement du raccourci de dictée.
- Un message du panneau d'écoute n'est jamais tronqué : il passe sur deux lignes, dans un panneau de 520 points de large au plus (`doc/design/ecrans.md`).
- Le panneau d'écoute apparaît sur l'écran où se trouve la fenêtre de l'application au premier plan.
- L'icône de la barre des menus reste dans l'état « dictée en cours » jusqu'à la fin de l'écriture.

Choix par défaut ajoutés par le QA du changement `fin-de-dictee` le 08/12/2026 (détails délégués par l'utilisateur), chacun prouvé par son critère :
- Après un arrêt demandé, la fin de l'écoute ne montre aucun message : « La dictée s'est arrêtée. » est réservé à l'arrêt du moteur de dictée sans arrêt demandé (`dictee.finir-la-transcription.echec-du-moteur`, `dictee.finir-la-transcription.provisoire-puis-programme-termine`).
- Pendant la fin de l'écoute, « aucun micro », « échec de la préparation », « préparation de la langue », les niveaux du micro et les lignes illisibles sont ignorés ; seuls « fin », « échec », la fermeture du programme et le délai de 2 s la terminent (`dictee.finir-la-transcription.evenements-sans-effet`).
- Pendant la fin de l'écoute, l'icône reste dans l'état « dictée en cours » (`dictee.finir-la-transcription.icone`).
- Un arrêt demandé pendant le démarrage ou la préparation de la langue ne passe pas par la fin de l'écoute : aucune parole n'a encore été entendue (`dictee.finir-la-transcription.pas-d-attente-avant-l-ecoute`).
- Le texte s'écrit dans le champ actif au moment de l'écriture, donc à la fin de l'écoute (au plus 2 s après l'arrêt) : la règle de l'ontologie `ecriture.vers-le-champ-actif-a-l-arret` est lue ainsi ; sa formulation « au moment de l'arrêt » est à ajuster (voir `doc/changes/fin-de-dictee/test-plan.md`).

Choix par défaut ajoutés par le QA de l'écriture le 07/12/2026 (détails délégués par l'utilisateur), chacun prouvé par son critère :
- Un retour à la ligne est écrit comme une espace, pour ne jamais envoyer un message sans le vouloir : toute suite de retours à la ligne (LF, CR, CR LF, U+2028, U+2029), de tabulations et des espaces qui les entourent devient une seule espace ; les autres espaces restent telles quelles (`dictee.ecrire.retour-a-la-ligne`, `dictee.ecrire.retours-a-la-ligne-groupes`, `dictee.ecrire.retour-a-la-ligne-aux-bords`, `dictee.ecrire.retour-a-la-ligne-a-la-jonction`).
- Les autres caractères de contrôle sont retirés du texte écrit (`dictee.ecrire.caracteres-de-controle`).
- Un texte reconnu fait seulement de blancs (espaces, espaces insécables, retours à la ligne, tabulations) ou de caractères de contrôle est vide (`dictee.rien-si-vide.seulement-des-retours-a-la-ligne`, `dictee.rien-si-vide.espaces-insecables`, `dictee.rien-si-vide.seulement-des-caracteres-de-controle`). Une espace insécable au milieu du texte est écrite telle quelle (`dictee.ecrire.graphemes-composes`).
- La frappe ne dépend ni de la disposition du clavier ni d'une touche de modification tenue (`dictee.ecrire.disposition-du-clavier`, `dictee.ecrire.touche-de-modification-tenue`).
- Une écriture qui échoue, ou sans réponse au bout de 30 s, n'est jamais rejouée (pour ne jamais écrire deux fois) : la dictée revient au repos et le message « Le texte n'a pas pu être écrit. » apparaît, à la place de « La dictée s'est arrêtée. » ; une réponse tardive est ignorée (`dictee.ecrire.echec-de-la-frappe`, `dictee.ecrire.echec-de-la-frappe-apres-arret-du-moteur`, `dictee.ecrire.frappe-sans-reponse`, `dictee.ecrire.programme-du-clavier-absent`).
- La saisie sécurisée est lue au moment de l'écriture, après la fin de l'écoute, juste avant la frappe (`dictee.refuser-en-saisie-securisee.activee-pendant-la-fin-de-l-ecoute`) ; elle compte quelle que soit l'application qui la tient ; un état illisible compte comme active (`dictee.refuser-en-saisie-securisee.activee-pendant-l-ecoute`, `dictee.refuser-en-saisie-securisee.tenue-par-une-autre-application`, `dictee.refuser-en-saisie-securisee.etat-illisible`).
- Le message de la saisie sécurisée remplace « La dictée s'est arrêtée. » après un arrêt du moteur de dictée (`dictee.refuser-en-saisie-securisee.apres-arret-du-moteur`).

Choix par défaut ajoutés par le changement `frappe-sure` le 08/12/2026 (détails délégués par l'utilisateur), chacun prouvé par son critère :
- La destination est l'application au premier plan au début de l'écriture, lue par le programme qui frappe juste après la saisie sécurisée, identifiée par son processus ; seule l'application est surveillée, jamais le champ, qui n'est pas observable partout (`dictee.ecrire-vers-la-destination.changement-de-champ`).
- Avant chaque morceau, la saisie sécurisée est relue d'abord, puis l'application au premier plan ; la première qui empêche la frappe donne le message (`dictee.ecrire-vers-la-destination.changement-d-application`).
- Une application au premier plan illisible pendant l'écriture compte comme un changement d'application : même arrêt, même message (`dictee.ecrire-vers-la-destination.illisible-pendant-l-ecriture`).
- Une destination illisible au début de l'écriture est un échec : rien n'est frappé, message « Le texte n'a pas pu être écrit. » (`dictee.ecrire-vers-la-destination.illisible-au-debut`).
- Le reste d'une écriture interrompue est perdu : jamais redirigé, jamais réécrit, même quand la destination revient au premier plan (`dictee.ecrire-vers-la-destination.pas-de-reprise`).
- Nouveau texte, dans le patron existant des messages du panneau d'écoute (3 s, à la place de « La dictée s'est arrêtée. ») : « Écriture interrompue : l'application a changé. » ; allemand « Schreiben unterbrochen: Die App wurde gewechselt. », anglais « Writing interrupted: the app changed. », espagnol « Escritura interrumpida: la app ha cambiado. », italien « Scrittura interrotta: l'app è cambiata. », portugais du Brésil « Escrita interrompida: o app mudou. » (« app » comme dans les textes existants de ces cinq langues) (`dictee.ecrire-vers-la-destination.message`, `dictee.ecrire-vers-la-destination.six-langues`).
- À 30 s sans réponse, l'application envoie l'ordre d'arrêt de l'écriture, désignée par son numéro ; elle attend la confirmation 2 s, puis termine de force et relance le programme qui frappe (`dictee.arreter-une-ecriture-expiree.ordre-d-arret`, `dictee.arreter-une-ecriture-expiree.programme-muet`). Les 2 s reprennent le délai déjà utilisé pour terminer le programme du moteur de dictée.
- La relance du programme qui frappe passe par le chemin de relance existant de l'écoute du clavier (1 s après, au plus 3 relances par minute) : le raccourci de dictée ne répond pas pendant ce temps (`dictee.arreter-une-ecriture-expiree.programme-muet`).
- Une écriture qui attend l'arrêt d'une écriture expirée attend dans son propre délai de 30 s, sans délai supplémentaire (`dictee.arreter-une-ecriture-expiree.nouvelle-ecriture-attend`).
- La fin d'une écriture, reçue avant ou après son ordre d'arrêt, vaut confirmation (`dictee.arreter-une-ecriture-expiree.deja-finie`).
- Un numéro d'écriture inférieur ou égal au plus grand déjà reçu par le programme qui frappe n'est jamais exécuté (`dictee.arreter-une-ecriture-expiree.numero-deja-recu`).
- Le message à 30 s reste « Le texte n'a pas pu être écrit. », même si un début du texte a été frappé : à ce moment l'application ne le sait pas ; la confirmation de l'arrêt ne montre rien (`dictee.arreter-une-ecriture-expiree.ordre-d-arret`).
- Hypothèses mineures du QA (08/12/2026), chacune prouvée par son critère : un ordre d'arrêt illisible ou d'un numéro jamais reçu est ignoré sans réponse et ne change rien (`dictee.arreter-une-ecriture-expiree.ordre-d-arret-illisible`) ; une réponse illisible, sans numéro ou d'un numéro jamais envoyé est ignorée comme une ligne illisible du moteur de dictée (`dictee.arreter-une-ecriture-expiree.reponse-illisible`) ; une écriture qui a répondu avant 30 s ne reçoit jamais d'ordre d'arrêt (`dictee.arreter-une-ecriture-expiree.reponse-avant-expiration`) ; sans relance possible, l'écriture qui attend n'est jamais envoyée et revient en échec au plus tard à son propre délai de 30 s (`dictee.arreter-une-ecriture-expiree.relance-epuisee`) ; une écriture interrompue pendant « Quitter » ne bloque pas la sortie, sans message (`dictee.ecrire-vers-la-destination.avant-quitter`) ; la destination est relue avant le premier morceau comme avant les autres (`dictee.ecrire-vers-la-destination.changement-avant-le-premier-morceau`) ; saisie sécurisée relue avant l'application au premier plan (`dictee.refuser-en-saisie-securisee.avant-le-changement-d-application`).
- Les commandes et réponses entre l'application et son programme qui frappe changent : contrat interne, livré dans la même application, jamais enregistré ; aucune donnée de l'utilisateur ne change de format.

Limites de macOS relevées par le changement `frappe-sure` le 08/12/2026 (ce que l'application ne garantit pas) :
- Relire l'application au premier plan puis poster un morceau n'est pas atomique : un changement d'application entre les deux n'est pas vu, et ce morceau (20 unités UTF-16 au plus) peut arriver dans la nouvelle application.
- Une frappe simulée postée entre dans la file d'événements de macOS et va à l'application qui reçoit le clavier au moment de sa livraison, pas de son envoi ; une frappe déjà postée n'est jamais reprise, ni par l'arrêt, ni par la fin forcée du programme qui frappe.
- L'application au premier plan vue par le programme qui frappe suit l'activation annoncée par macOS, qui peut suivre le clic de l'utilisateur d'un instant. La quantité de texte reçue malgré tout par la nouvelle application n'est pas connue : elle est mesurée par `dictee.ecrire-vers-la-destination.changement-d-application` et notée dans le plan de test.
- Un changement de champ, de fenêtre ou d'onglet dans la même application n'est pas vu (`dictee.ecrire-vers-la-destination.changement-de-champ`).

Décidé le 07/12/2026 :
- Pendant le démarrage (avant le premier événement du moteur de dictée), le panneau d'écoute montre le niveau du micro à 0, sans voyant (design validé, `doc/design/ecrans.md`).
- Absence de micro : c'est le moteur de dictée qui la constate, par l'événement « aucun micro » ; l'application montre alors « Aucun micro disponible. ».
- Micro de macOS : le moteur de dictée ne reçoit aucun identifiant de micro et ouvre le micro par défaut de macOS.
- « Quitter » pendant une dictée : l'application quitte sans écrire, le texte reconnu est perdu (critère `menu.proposer.quitter-pendant-la-dictee`).

## Hors périmètre
- Retouche du texte par une IA, vocabulaire personnalisé, plusieurs langues dans une même dictée.
- Historique des dictées ; texte montré pendant l'écoute.
- Mode « maintenir pour parler ».
- Commandes vocales.
- Saisie sécurisée apparue pendant la frappe : comportement inchangé (frappe arrêtée, message « Champ de mot de passe : rien n'a été écrit. »), même si un début du texte a pu partir avant.
- Toute reprise ou correction du texte déjà frappé dans une autre application.
