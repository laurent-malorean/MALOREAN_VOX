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
- Niveau : 1 (domaine) et 2 (cas d'usage)
- Test : ❌ aucun

##### dictee.finir-la-transcription.provisoire-puis-programme-termine
- Étant donné une dictée en écoute dont le texte fixé est « Bonjour. »
- Quand l'utilisateur arrête la dictée, puis le moteur de dictée envoie le texte provisoire « à tous », puis sa sortie se ferme
- Alors « Bonjour. à tous » est écrit
- Niveau : 1 (domaine)
- Test : ❌ aucun

##### dictee.finir-la-transcription.delai
- Étant donné une dictée en écoute dont le texte fixé est « Bonjour. », arrêtée par l'utilisateur à 10 s
- Quand le moteur de dictée envoie le texte provisoire « à tous » à 11 s et rien d'autre
- Alors rien n'est écrit avant 12 s, et « Bonjour. à tous » est écrit à 12 s
- Niveau : 1 (domaine, horloge de test) et 2 (cas d'usage, horloge de test)
- Test : ❌ aucun

##### dictee.finir-la-transcription.silence
- Étant donné une dictée en écoute dont le dernier texte est arrivé il y a 30 s
- Quand le délai de silence expire, puis le moteur de dictée envoie l'événement « fin »
- Alors le texte reconnu est écrit à l'événement « fin », pas avant
- Niveau : 1 (domaine, horloge de test)
- Test : ❌ aucun

##### dictee.finir-la-transcription.vide
- Étant donné une dictée en écoute sans aucun texte reçu
- Quand l'utilisateur arrête la dictée, puis le moteur de dictée envoie l'événement « fin »
- Alors rien n'est écrit, la dictée revient au repos et aucun message n'apparaît
- Niveau : 1 (domaine)
- Test : ❌ aucun

##### dictee.finir-la-transcription.demandes-pendant-la-fin
- Étant donné une dictée en fin de l'écoute
- Quand l'utilisateur tapote le raccourci de dictée, puis choisit « Quitter », puis le moteur de dictée envoie l'événement « fin »
- Alors aucune nouvelle dictée ne démarre, le texte reconnu est écrit, puis l'application se termine après l'écriture
- Niveau : 1 (domaine)
- Test : ❌ aucun

##### dictee.finir-la-transcription.autre-dictee-ignoree
- Étant donné une dictée en fin de l'écoute
- Quand un texte fixé ou l'événement « fin » arrive d'une autre dictée
- Alors il est ignoré : la dictée reste en fin de l'écoute et rien n'est écrit
- Niveau : 1 (domaine)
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
- Test : ✅ crates/application/tests/dicter/arreter.rs, crates/infrastructure/tests/mac/bout_en_bout.rs

##### dictee.arreter.menu
- Étant donné une dictée en écoute dont le texte fixé est « Bonjour. »
- Quand l'utilisateur choisit « Arrêter la dictée » dans le menu de l'icône
- Alors « Bonjour. » est écrit
- Niveau : 2 (cas d'usage)
- Test : ✅ crates/application/tests/dicter/arreter.rs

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
- Quand l'utilisateur tapote le raccourci de dictée et choisit « Arrêter la dictée » à 10 ms d'intervalle
- Alors « Bonjour. » est écrit une seule fois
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
- Quand l'utilisateur tapote le raccourci de dictée, puis le moteur de dictée envoie le texte fixé « Merci. », puis « fin »
- Alors le faux écrivain reçoit « Bonjour. » une seule fois et jamais « Merci. »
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

#### Critères d'acceptation

##### dictee.arreter-au-silence.trente-secondes
- Étant donné une dictée en écoute dont le dernier texte est arrivé il y a 30 s
- Quand le délai expire
- Alors la dictée s'arrête et le texte reconnu est écrit
- Niveau : 1 (domaine, horloge de test)
- Test : ✅ crates/domain/tests/dictee/silence.rs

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
- Quand l'utilisateur tapote le raccourci de dictée au même instant
- Alors « Bonjour. » est écrit une seule fois
- Niveau : 2 (cas d'usage, horloge de test)
- Test : ✅ crates/application/tests/dicter/arreter.rs

##### dictee.arreter-au-silence.texte-fixe-relance-le-delai
- Étant donné une dictée en écoute dont l'écoute a commencé à 0 s et qui reçoit le texte fixé « Bonjour. » à 20 s
- Quand l'horloge atteint 49 s, puis 50 s
- Alors la dictée est en écoute à 49 s et s'arrête à 50 s
- Niveau : 1 (domaine, horloge de test)
- Test : ✅ crates/domain/tests/dictee/silence.rs

## Règles de l'ontologie appliquées

- `dictee.arret-attend-la-transcription` : Après un arrêt demandé (raccourci, menu de l'icône, silence), le texte reconnu s'écrit quand le moteur de dictée a fini de transcrire la parole déjà entendue (événement « fin » ou programme terminé), au plus 2 s après l'ordre d'arrêt ; passé ce délai, le texte reconnu à ce moment s'écrit.
- `raccourci.bascule` : Le raccourci de dictée démarre une dictée s'il n'y en a pas, et l'arrête sinon.
- `dictee.son-reste-sur-le-mac` : Le son est traité sur le Mac, jamais envoyé ni enregistré sur le disque ; rien n'est gardé après l'écriture.
- `dictee.silence-arrete` : Après trente secondes de silence, la dictée s'arrête.
