<!-- Généré par toolbox-checks à partir de doc/specs/ et doc/ontology/ — ne pas modifier.
     Régénérer : python3 tools/toolbox-checks/toolbox_checks.py extract -->

# Extrait de spécification — frappe-sure

## Exigences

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
- Test : ❌ aucun

##### dictee.ecrire-vers-la-destination.changement-d-application
- Étant donné l'application cible A au premier plan, avec le curseur dans son champ, l'application cible B ouverte avec le curseur dans son champ, et un texte reconnu de 2 000 caractères
- Quand la dictée s'arrête, puis que B passe au premier plan pendant l'écriture, après que A a reçu son premier morceau et avant la fin
- Alors A a reçu un début du texte, dans l'ordre, plus court que le texte entier
- Et ce que A puis B ont reçu, mis bout à bout, est un début du texte, plus court que le texte entier : aucun caractère sauté, aucun en double, rien d'après le point d'arrêt
- Et la quantité reçue par B (zéro ou plus) est relevée par le test et notée dans le plan de test, sans seuil : c'est la limite de macOS (voir « Limites de macOS »)
- Et le message « Écriture interrompue : l'application a changé. » apparaît
- Niveau : 4 (bout en bout : deux applications cibles, changement d'application piloté par le test)
- Test : ❌ aucun

##### dictee.ecrire-vers-la-destination.pas-de-reprise
- Étant donné une écriture interrompue parce que l'application cible B est passée au premier plan pendant l'écriture vers l'application cible A, et les caractères reçus par A et par B relevés 1 s après le message
- Quand A revient au premier plan, puis 2 s passent
- Alors ni A ni B n'a reçu un caractère de plus : la frappe ne reprend pas, ni dans A ni dans B
- Niveau : 4 (bout en bout : deux applications cibles)
- Test : ❌ aucun

##### dictee.ecrire-vers-la-destination.illisible-au-debut
- Étant donné le programme qui frappe, dont la lecture de l'application au premier plan est rendue illisible par le test dès le début de l'écriture, et l'application cible au premier plan avec le curseur dans son champ
- Quand une dictée s'arrête avec le texte reconnu « Bonjour. »
- Alors l'application cible ne reçoit rien
- Et le message « Le texte n'a pas pu être écrit. » apparaît
- Niveau : 3 (adaptateur : programme qui frappe réel, lecture de l'application au premier plan remplacée par le test)
- Test : ❌ aucun

##### dictee.ecrire-vers-la-destination.illisible-pendant-l-ecriture
- Étant donné le programme qui frappe, dont la lecture de l'application au premier plan devient illisible à partir du troisième morceau, et l'application cible au premier plan avec le curseur dans son champ
- Quand une dictée s'arrête avec un texte reconnu de 100 caractères du plan de base (100 unités UTF-16)
- Alors l'application cible reçoit exactement les 40 premiers caractères (les deux premiers morceaux), et rien d'autre
- Et le message « Écriture interrompue : l'application a changé. » apparaît
- Niveau : 3 (adaptateur : programme qui frappe réel, lecture de l'application au premier plan remplacée par le test)
- Test : ❌ aucun

##### dictee.ecrire-vers-la-destination.changement-de-champ
- Étant donné l'application cible au premier plan avec deux champs, le curseur dans le premier, et un texte reconnu de 2 000 caractères
- Quand le focus passe dans le second champ de la même application pendant l'écriture
- Alors l'écriture continue : les deux champs, lus bout à bout, contiennent les 2 000 caractères dans l'ordre, suivis d'une espace, et aucun message n'apparaît (le champ actif n'est pas observable : seule l'application compte)
- Niveau : 3 (adaptateur : programme qui frappe réel, application cible à deux champs)
- Test : ❌ aucun

##### dictee.ecrire-vers-la-destination.message
- Étant donné une dictée en écoute dont le texte fixé est « Bonjour. », un faux écrivain qui rend « écriture interrompue », et l'horloge de test
- Quand l'utilisateur arrête la dictée
- Alors l'écriture est tentée une seule fois, jamais rejouée, et la dictée est au repos dès l'apparition du message
- Et le message « Écriture interrompue : l'application a changé. » est visible à 2,9 s et a disparu à 3 s
- Et une nouvelle dictée peut démarrer ensuite, et son écriture ne contient que son propre texte reconnu
- Niveau : 1 (domaine) et 2 (cas d'usage, faux écrivain, horloge de test)
- Test : ❌ aucun

##### dictee.ecrire-vers-la-destination.apres-arret-du-moteur
- Étant donné une dictée en écoute dont le texte fixé est « Bonjour. », et un faux écrivain qui rend « écriture interrompue »
- Quand le moteur de dictée s'arrête de lui-même (événement « échec »)
- Alors seul le message « Écriture interrompue : l'application a changé. » apparaît, à la place de « La dictée s'est arrêtée. »
- Niveau : 1 (domaine) et 2 (cas d'usage, faux moteur, faux écrivain)
- Test : ❌ aucun

##### dictee.ecrire-vers-la-destination.six-langues
- Étant donné la langue de l'interface réglée tour à tour sur allemand, anglais, espagnol, français, italien et portugais du Brésil
- Quand le message de l'écriture interrompue est montré
- Alors il vaut, dans cet ordre : « Schreiben unterbrochen: Die App wurde gewechselt. », « Writing interrupted: the app changed. », « Escritura interrumpida: la app ha cambiado. », « Écriture interrompue : l'application a changé. », « Scrittura interrotta: l'app è cambiata. », « Escrita interrompida: o app mudou. »
- Niveau : 2 (présentation : textes de l'interface)
- Test : ❌ aucun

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
- Test : ❌ aucun

##### dictee.arreter-une-ecriture-expiree.pas-commencee
- Étant donné le programme qui frappe en train de frapper un texte de 2 000 caractères vers l'application cible, et une deuxième écriture « Merci. » reçue derrière lui, pas encore commencée
- Quand il reçoit l'ordre d'arrêt de la deuxième écriture, puis finit la première
- Alors l'application cible ne reçoit jamais « Merci. »
- Et le programme qui frappe confirme l'arrêt de la deuxième écriture, et rend la fin de la première
- Niveau : 3 (adaptateur : programme qui frappe réel, application cible)
- Test : ❌ aucun

##### dictee.arreter-une-ecriture-expiree.en-cours
- Étant donné le programme qui frappe en train de frapper un texte de 2 000 caractères vers l'application cible, qui a déjà reçu son premier morceau
- Quand il reçoit l'ordre d'arrêt de cette écriture
- Alors il confirme l'arrêt, et l'application cible a reçu un début du texte, dans l'ordre, plus court que le texte entier
- Et le nombre de caractères reçus par l'application cible ne change plus entre 1 s et 3 s après la confirmation
- Niveau : 3 (adaptateur : programme qui frappe réel, application cible)
- Test : ❌ aucun

##### dictee.arreter-une-ecriture-expiree.deja-finie
- Étant donné le programme qui frappe qui a fini l'écriture « Bonjour. » et rendu sa fin
- Quand il reçoit l'ordre d'arrêt de cette écriture
- Alors il ne frappe rien et ne rend aucune autre réponse pour elle
- Et côté application, la fin reçue avant ou après l'ordre d'arrêt vaut confirmation : l'écriture suivante peut partir
- Niveau : 3 (adaptateur : programme qui frappe réel) et 2 (lien du clavier, faux programme qui frappe)
- Test : ❌ aucun

##### dictee.arreter-une-ecriture-expiree.numero-deja-recu
- Étant donné le programme qui frappe qui a frappé l'écriture n° 3 « Bonjour. » vers l'application cible
- Quand il reçoit de nouveau une écriture n° 3 « Bonjour. », puis une écriture n° 3 « Merci. », puis une écriture n° 2 « Salut. »
- Alors l'application cible a reçu « Bonjour. » une seule fois, et jamais « Merci. » ni « Salut. » : un numéro inférieur ou égal au plus grand déjà reçu n'est jamais exécuté
- Niveau : 3 (adaptateur : programme qui frappe réel, application cible)
- Test : ❌ aucun

##### dictee.arreter-une-ecriture-expiree.nouvelle-ecriture-attend
- Étant donné une écriture « Bonjour. » expirée, son ordre d'arrêt envoyé au faux programme qui frappe, sans confirmation
- Quand l'écrivain reçoit l'écriture « Merci. » d'une dictée suivante
- Alors « Merci. » n'est pas envoyé au faux programme qui frappe tant que l'arrêt n'est pas confirmé
- Et dès la confirmation de l'arrêt de « Bonjour. », « Merci. » est envoyé, une seule fois, avec un numéro plus grand
- Niveau : 2 (lien du clavier, faux programme qui frappe)
- Test : ❌ aucun

##### dictee.arreter-une-ecriture-expiree.programme-muet
- Étant donné une écriture « Bonjour. » expirée, son ordre d'arrêt envoyé au faux programme qui frappe, qui ne répond plus, sur l'horloge de test, et l'écriture « Merci. » qui attend
- Quand l'horloge atteint 2 s après l'ordre d'arrêt
- Alors le faux programme qui frappe est terminé de force, à 2 s et pas à 1,9 s, puis un nouveau lancement est demandé par le chemin de relance de l'écoute du clavier
- Et « Merci. » est envoyé au nouveau lancement seulement, une seule fois, et « Bonjour. » ne lui est jamais envoyé
- Niveau : 2 (lien du clavier, faux programme qui frappe, horloge de test)
- Test : ❌ aucun

##### dictee.arreter-une-ecriture-expiree.reponse-ancienne-ignoree
- Étant donné une écriture « Bonjour. » expirée et arrêtée, puis l'écriture « Merci. » d'une dictée suivante en cours
- Quand une réponse portant le numéro de l'écriture « Bonjour. » arrive (fin, confirmation ou échec)
- Alors l'écriture « Merci. » continue : la dictée reste en écriture, aucun message n'apparaît
- Niveau : 2 (lien du clavier et cas d'usage, faux programme qui frappe)
- Test : ❌ aucun

## Règles de l'ontologie appliquées

- `ecriture.sans-presse-papiers` : L'écriture ne lit ni ne modifie le presse-papiers.
- `ecriture.jamais-hors-de-la-destination` : Aucun morceau n'est frappé quand l'application au premier plan, relue juste avant lui, n'est pas la destination ou ne peut pas être lue ; la frappe s'arrête alors pour de bon : le reste du texte n'est jamais redirigé ni réécrit. Garantie limitée par macOS : la relecture et la frappe ne sont pas atomiques, et une frappe déjà postée n'est pas reprise (voir `doc/specs/dictee.md`, « Limites de macOS »).
- `ecriture.jamais-apres-expiration` : Une écriture expirée (30 s sans réponse) ne commence jamais si elle n'a pas commencé, s'arrête avant son morceau suivant si elle est en cours, et n'est jamais rejouée ; aucune nouvelle écriture ne part tant qu'elle n'est pas arrêtée (confirmation, ou programme qui frappe terminé). Un numéro d'écriture déjà reçu n'est jamais exécuté une seconde fois.
