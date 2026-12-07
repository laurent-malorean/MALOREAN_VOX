<!-- Généré par toolbox-checks à partir de doc/specs/ et doc/ontology/ — ne pas modifier.
     Régénérer : python3 tools/toolbox-checks/toolbox_checks.py extract -->

# Extrait de spécification — ecriture

## Exigences

### dictee.ecrire
Règle appliquée : ontologie › ecriture.sans-presse-papiers, ecriture.toujours-envoyee, ecriture.vers-le-champ-actif-a-l-arret, dictee.son-reste-sur-le-mac

Quand une dictée s'arrête, le système doit écrire le texte reconnu d'un bloc, à la position du curseur du champ actif.

#### Critères d'acceptation

##### dictee.ecrire.caracteres
- Étant donné le texte reconnu « Déjà là : « œuvre » — ok 😀 »
- Quand la dictée s'arrête
- Alors l'application cible reçoit exactement « Déjà là : « œuvre » — ok 😀 » suivi d'une espace, accents, guillemets et émoji compris
- Niveau : 3 (adaptateur : frappe vers l'application cible)
- Test : ❌ aucun

##### dictee.ecrire.presse-papiers-intact
- Étant donné le presse-papiers contenant « avant »
- Quand une dictée s'arrête et que son texte est écrit
- Alors le presse-papiers contient toujours « avant »
- Niveau : 3 (adaptateur)
- Test : ❌ aucun

##### dictee.ecrire.presse-papiers-temoin
- Étant donné le presse-papiers contenant exactement le texte témoin « témoin VOX 42 — œ 😀 », et l'application cible au premier plan
- Quand trois dictées successives s'arrêtent avec les textes reconnus « Bonjour. », « Merci. » et « Au revoir. », et que chaque texte est écrit
- Alors après chacune des trois écritures, le presse-papiers contient exactement « témoin VOX 42 — œ 😀 », ni plus ni moins
- Niveau : 3 (adaptateur : frappe vers l'application cible, presse-papiers lu après chaque écriture)
- Test : ❌ aucun

##### dictee.ecrire.sans-champ-qui-a-le-focus
- Étant donné l'application cible au premier plan sans aucun champ de texte qui a le focus, et qui relève les frappes reçues par sa fenêtre
- Quand une dictée s'arrête avec le texte reconnu « Bonjour. »
- Alors la frappe de « Bonjour. » suivi d'une espace est quand même envoyée : l'application cible la relève
- Et aucun message n'apparaît
- Niveau : 3 (adaptateur : frappe vers l'application cible)
- Test : ❌ aucun

##### dictee.ecrire.autre-application
- Étant donné une dictée démarrée alors que l'application cible A est au premier plan
- Quand l'application cible B passe au premier plan, avec le curseur dans son champ, puis que la dictée s'arrête
- Alors le texte reconnu s'écrit dans l'application cible B
- Et l'application cible A ne reçoit rien
- Niveau : 4 (bout en bout : deux applications cibles)
- Test : ❌ aucun

##### dictee.ecrire.reglages-de-vox
- Étant donné les Réglages de MALOREAN_VOX au premier plan, avec le curseur dans un de leurs champs de texte
- Quand une dictée s'arrête avec le texte reconnu « Bonjour. »
- Alors « Bonjour. » est écrit dans ce champ des Réglages
- Niveau : 4 (bout en bout, Réglages lus par l'accessibilité)
- Test : ❌ aucun

##### dictee.ecrire.espace-finale
- Étant donné le texte reconnu « Bonjour. »
- Quand la dictée s'arrête
- Alors l'application cible reçoit « Bonjour. » suivi d'une espace ; deux dictées successives « Bonjour. » et « Merci. » donnent « Bonjour. Merci. » suivi d'une espace
- Et dans les autres critères, « X est écrit » veut dire « X suivi de cette espace »
- Niveau : 2 (cas d'usage, faux écrivain) et 3 (adaptateur : application cible)
- Test : ❌ aucun

##### dictee.ecrire.sans-espace-au-debut
- Étant donné une dictée dont le seul texte fixé est « Bonjour. » précédé de deux espaces
- Quand la dictée s'arrête
- Alors l'application cible reçoit « Bonjour. » suivi d'une espace : 9 caractères, sans aucune espace au début
- Niveau : 1 (domaine) et 2 (cas d'usage, faux écrivain)
- Test : ❌ aucun

##### dictee.ecrire.espace-finale-deja-la
- Étant donné une dictée dont le seul texte provisoire est « Bonjour. » suivi d'une espace
- Quand la dictée s'arrête
- Alors l'application cible reçoit « Bonjour. » suivi d'une seule espace : 9 caractères, jamais deux espaces à la fin
- Niveau : 1 (domaine) et 2 (cas d'usage, faux écrivain)
- Test : ❌ aucun

##### dictee.ecrire.selection-remplacee
- Étant donné l'application cible contenant « abc def » avec « def » sélectionné
- Quand une dictée s'arrête avec le texte reconnu « Bonjour. »
- Alors l'application cible contient « abc Bonjour. » suivi d'une espace
- Niveau : 3 (adaptateur : application cible)
- Test : ❌ aucun

##### dictee.ecrire.long
- Étant donné un texte reconnu de 2 000 caractères avec accents, guillemets et émoji, comptés en points de code Unicode, avec des accents précomposés et des émoji d'un seul point de code, pour que points de code et graphèmes donnent le même compte (le texte de l'essai du 07/12/2026 fait 2 067 unités UTF-16), et aucune frappe de l'utilisateur
- Quand la dictée s'arrête
- Alors l'application cible reçoit exactement ces 2 000 caractères, dans l'ordre, suivis d'une espace : 2 001 caractères
- Niveau : 3 (adaptateur : application cible)
- Test : ❌ aucun

##### dictee.ecrire.frappe-pendant-l-ecriture
- Étant donné l'écriture en cours d'un texte reconnu de 2 000 caractères
- Quand l'utilisateur tape « x »
- Alors l'application cible reçoit les 2 000 caractères dans l'ordre, suivis d'une espace, et un seul « x » en plus, à une position quelconque : la frappe n'est pas bloquée
- Niveau : 3 (adaptateur : application cible, événements simulés)
- Test : ❌ aucun

##### dictee.ecrire.rien-garde
- Étant donné une dictée alimentée par un fichier audio produit par `say`
- Quand la dictée démarre, s'arrête et que son texte est écrit
- Alors aucun fichier n'a été créé ni modifié dans le dossier où l'application garde ses réglages, ni dans le dossier de l'application installée, ni dans le dossier temporaire de l'utilisateur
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

##### dictee.rien-si-vide.seulement-des-espaces
- Étant donné une dictée dont le seul texte fixé est fait de trois espaces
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

##### dictee.refuser-en-saisie-securisee.texte-vide
- Étant donné la saisie sécurisée active
- Quand une dictée s'arrête sans aucun texte reconnu
- Alors rien n'est écrit et aucun message n'apparaît
- Niveau : 2 (cas d'usage, faux état de la saisie sécurisée)
- Test : ❌ aucun

## Règles de l'ontologie appliquées

- `ecriture.sans-presse-papiers` : L'écriture ne lit ni ne modifie le presse-papiers.
- `ecriture.rien-si-texte-vide` : Un texte reconnu vide n'est pas écrit.
- `ecriture.refusee-en-saisie-securisee` : En saisie sécurisée, rien n'est écrit.
