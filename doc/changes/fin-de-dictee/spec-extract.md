<!-- Généré par toolbox-checks à partir de doc/specs/ et doc/ontology/ — ne pas modifier.
     Régénérer : python3 tools/toolbox-checks/toolbox_checks.py extract -->

# Extrait de spécification — fin-de-dictee

## Exigences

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

## Règles de l'ontologie appliquées

- `dictee.arret-attend-la-transcription` : Après un arrêt demandé (raccourci, menu de l'icône, silence), le texte reconnu s'écrit quand le moteur de dictée a fini de transcrire la parole déjà entendue (événement « fin » ou programme terminé), au plus 2 s après l'ordre d'arrêt ; passé ce délai, le texte reconnu à ce moment s'écrit.
- `raccourci.bascule` : Le raccourci de dictée démarre une dictée s'il n'y en a pas, et l'arrête sinon.
- `dictee.son-reste-sur-le-mac` : Le son est traité sur le Mac, jamais envoyé ni enregistré sur le disque ; rien n'est gardé après l'écriture.
- `dictee.silence-arrete` : Après trente secondes de silence, la dictée s'arrête.
- `ecriture.refusee-en-saisie-securisee` : En saisie sécurisée, rien n'est écrit.
