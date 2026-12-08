<!-- Généré par toolbox-checks à partir de doc/specs/ et doc/ontology/ — ne pas modifier.
     Régénérer : python3 tools/toolbox-checks/toolbox_checks.py extract -->

# Extrait de spécification — ecriture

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

## Règles de l'ontologie appliquées

- `ecriture.sans-presse-papiers` : L'écriture ne lit ni ne modifie le presse-papiers.
- `ecriture.rien-si-texte-vide` : Un texte reconnu vide n'est pas écrit.
- `ecriture.refusee-en-saisie-securisee` : En saisie sécurisée, rien n'est écrit.
