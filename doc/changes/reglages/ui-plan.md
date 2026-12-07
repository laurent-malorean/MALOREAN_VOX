# Plan d'interface — reglages

Rédigé par le designer le 07/12/2026, droit de trancher les détails donné par l'utilisateur (proposition du changement). Base : plan validé des écrans de la V1 (`doc/design/ecrans.md`, composant « Réglages ») et maquettes validées (`doc/design/maquettes.html`, section « 4. Réglages »), plan d'interface du changement `icone-et-menu` pour la continuité (textes du menu, identifiants `vox.menu.*`). Ce plan précise la fenêtre des Réglages ; il ne change ni l'icône, ni le menu, ni le panneau d'écoute, ni l'accueil.

## Écrans et composants touchés

- Fenêtre « Réglages » : construite par ce changement (une seule instance, cachée à la fermeture).
- Contrôle « Raccourci » : composant nouveau déjà validé dans `ecrans.md` (enregistreur de raccourci).
- Champ « Essai de la dictée » : ajouté par le plan technique, absent de la maquette, placé ici.
- Zones de message : sous « Raccourci » (existante), sous « Langue de dictée », sous « Micro », sous la case des bips (nouvelles), sous « Lancer à l'ouverture de session » (existante, deux messages au lieu d'un).
- Texte d'un raccourci de dictée (« ⌘ droite », « ⌃⇧D », « F5 »…) : une seule mise en forme, reprise plus tard par la conclusion de l'accueil.

## Patrons et composants réutilisés

- Patron suivi : fenêtre de réglages de macOS 26 (loi de Jakob), telle que validée : une page sans onglets, groupes arrondis, libellé à gauche, contrôle à droite, chaque changement appliqué tout de suite, aucun bouton « Enregistrer ».
- Composants AppKit standard : `NSWindow` (titre, bouton de fermeture ; réduction et agrandissement désactivés ; taille fixe), `NSBox` personnalisé pour chaque groupe (coins de 10 pt), `NSTextField` en libellé, `NSPopUpButton` (menus locaux), `NSButton` en case à cocher et en bouton poussoir, `NSTextField` éditable (champ d'essai), `NSImageView` avec un symbole SF (pictogramme des messages).
- Composant nouveau, déjà validé : le contrôle « Raccourci » (vue AppKit dessinée comme un champ arrondi non éditable, patron des enregistreurs de Clavier › Raccourcis). Aucun autre composant nouveau.
- Écarts à la maquette validée, tous de dimension ou de contraste, sans nouveau patron :
  - Hauteur de la fenêtre : 580 pt au lieu de 460 pt (champ d'essai et trois zones de message en plus ; calcul plus bas).
  - Largeur des contrôles : 296 pt (toute la colonne des contrôles) au lieu de 240 pt (menus) et 160 pt (contrôle « Raccourci »). Raison : « Premi un'abbreviazione… » (italien, 24 caractères, +30 % = 31, environ 211 pt) ne tient pas dans 160 pt ; une seule arête gauche pour les contrôles et leurs messages (loi de continuité) ; un message sous un contrôle commence à son bord gauche.
  - Couleur des textes d'aide et de l'attente : `labelColor` au lieu de `secondaryLabelColor`. Raison : `secondaryLabelColor` sur fond clair donne environ 4:1, sous le seuil de 4,5:1 du texte courant.
  - Les messages ne sont pas écrits en orange : texte en `labelColor`, précédé du pictogramme d'avertissement en `systemOrange`. Raison : texte orange sur fond clair sous 4,5:1 ; le sens est porté par le texte, la forme du pictogramme le double.
  - Groupe « Langue et micro » : trois lignes (« Essai de la dictée » ajouté).
- Fondations (tokens sémantiques, jamais de couleur brute) : `windowBackgroundColor` (fond), `quaternarySystemFill` et `separatorColor` (fond et bord des groupes), `labelColor` (tout texte, messages compris), `controlBackgroundColor` (fond du contrôle « Raccourci » et du champ d'essai), `controlAccentColor` (contour d'attente), `keyboardFocusIndicatorColor` (anneau de focus standard), `systemOrange` (pictogramme des messages seulement). Police système : 13 pt (libellés, contrôles, champ), 11 pt (messages et aide). Espacements : multiples de 4 pt. Clair, sombre, contraste augmenté et transparence réduite suivent le système.

## Fenêtre « Réglages »

### Contenu attendu

Quatre groupes arrondis, de haut en bas. Aucun titre de groupe visible (comme la maquette validée).

1. Groupe « Raccourci » : ligne « Raccourci » + contrôle « Raccourci » ; zone de message ; bouton « Rétablir le raccourci par défaut », aligné à droite.
2. Groupe « Langue et micro » : ligne « Langue de dictée » + menu local ; zone de message ; ligne « Micro » + menu local ; zone de message ; ligne « Essai de la dictée » + champ d'essai.
3. Groupe « Sons et démarrage » : case « Bips au début et à la fin de la dictée » ; zone de message ; case « Lancer à l'ouverture de session » ; zone de message.
4. Groupe « Accueil » : bouton « Ouvrir l'accueil », phrase d'aide « Autorisations micro et accessibilité » à sa droite.

Place du champ d'essai, choix et raison : troisième ligne du groupe « Langue et micro », juste sous « Micro ». On l'utilise juste après avoir choisi la langue de dictée ou le micro (loi de proximité) ; un cinquième groupe aurait coûté 28 pt de plus (marges et écart) sans gain. Conséquence : il est cinquième dans l'ordre de tabulation, pas dernier (l'ordre de tabulation suit l'ordre de lecture). Écart au plan technique, qui le proposait en dernier.

### Taille et place

- **Taille fixe 560 × 580 pt** (contenu), plus la barre de titre (28 pt) : 608 pt au total. Centrée à la première ouverture ; ensuite la fenêtre garde la place où l'utilisateur l'a laissée (même instance, cachée à la fermeture). Ni redimensionnable, ni réduite, ni agrandie.
- Plus petit écran visé : 1024 × 640 pt (réglage « Texte plus grand » d'un MacBook Air 13 pouces) ; zone utile sous la barre des menus : 616 pt sans encoche, 628 pt sur un écran de 1024 × 665 avec encoche. 608 pt tiennent dans les deux, sans contrôle caché. Plus grand écran : la fenêtre garde sa taille.
- Grille horizontale : marge de 20 pt, groupes de 520 pt, marge interne de 16 pt, largeur utile 488 pt. Colonne des libellés 180 pt, écart 12 pt, colonne des contrôles 296 pt. Les contrôles (menus locaux, contrôle « Raccourci », champ d'essai) font 296 pt de large ; leurs messages commencent à leur bord gauche, sur 296 pt. Les cases et leurs messages occupent toute la largeur utile (488 pt) ; un message de case commence au bord gauche du libellé de la case (retrait de 22 pt), sur 466 pt.
- Hauteurs (lignes de 40 pt : contrôle de 24 pt et 8 pt de part et d'autre ; zone de message de deux lignes : 2 × 14 + 2 = 30 pt ; d'une ligne : 16 pt) :
  - marge haute 20
  - groupe « Raccourci » 114 : ligne 40, zone de message 30, ligne du bouton 36, fond 8
  - écart 12
  - groupe « Langue et micro » 216 : ligne 40, zone 30, ligne 40, zone 30, ligne d'essai 76 (8 + champ de 60 + 8)
  - écart 12
  - groupe « Sons et démarrage » 126 : ligne 40, zone d'une ligne 16, ligne 40, zone 30
  - écart 12
  - groupe « Accueil » 44 : 8 + deux lignes d'aide de 14 + 8 (le bouton de 24 pt est centré verticalement)
  - marge basse 20
  - total 576 pt, arrondi à 580 pt.
  - Les écarts entre groupes passent de 16 à 12 pt pour tenir sur le plus petit écran.
- Toutes les zones de message sont toujours réservées : un message n'agrandit jamais la fenêtre et ne déplace aucun contrôle.
- Langue la plus longue, textes allongés de 30 % (6,8 pt par caractère en 13 pt, 5,5 pt en 11 pt, base des maquettes, à remesurer sur le dessin réel par le test de place des traductions) :
  - Libellés de ligne : le plus long est « Idioma del dictado » ou « Lingua di dettatura » (19 caractères, +30 % = 25, environ 170 pt) : tient dans 180 pt. Au-delà, le libellé passe sur deux lignes dans la ligne de 40 pt, jamais tronqué.
  - Contrôle « Raccourci » en attente : « Premi un'abbreviazione… » (24, +30 % = 31, environ 211 pt + 16 pt de marges) : tient dans 296 pt.
  - Messages sous « Raccourci » (296 pt, deux lignes) : le plus long est l'allemand « Dieser Kurzbefehl würde Text eingeben: ⌘ oder ⌃ hinzufügen. » (60, +30 % = 78, environ 429 pt + 16 pt de pictogramme et d'écart) : deux lignes de 280 pt.
  - « Impossible d'enregistrer les réglages. » sous les menus (296 pt, deux lignes réservées) : le plus long est l'allemand (49, +30 % = 64, environ 352 pt) : deux lignes. Sous la case des bips (466 pt, une ligne) : 368 pt, une ligne.
  - Messages sous « Lancer à l'ouverture de session » (466 pt, deux lignes) : le plus long est le français « Impossible de désactiver le lancement à l'ouverture de session. » (65, +30 % = 85, environ 467 pt + 16) : deux lignes.
  - Case des bips : la plus longue est l'allemand (44, +30 % = 57, environ 388 pt + 22 pt de case) : une ligne dans 488 pt. Le texte italien est raccourci pour cela (voir « Textes »).
  - « Rétablir le raccourci par défaut » : le plus long est l'italien (36, +30 % = 47, environ 320 pt + 20 pt de marges) : tient dans 488 pt.
  - Groupe « Accueil » : bouton allemand « Willkommensfenster öffnen » (25, +30 % = 33, environ 244 pt avec marges) ; aide sur 488 − 244 − 12 = 232 pt : l'allemand (41, +30 % = 54, environ 297 pt) passe sur deux lignes, réservées.
  - Noms de langues (jamais traduits, chacun dans sa langue, donc sans allongement) : 39 caractères visibles dans le menu fermé ; « English (United Kingdom) » (24) tient.
  - Noms de micros (venus du Mac, longueur libre, jusqu'à 80 caractères dans les tests de contrat) : menu fermé tronqué **au milieu** (`byTruncatingMiddle`), pour garder la fin « (débranché) » visible ; nom entier dans la liste ouverte, dans la bulle d'aide du menu et dans la valeur d'accessibilité.

### États de la fenêtre

- Valeurs par défaut : « ⌘ droite », « Français (France) » (Mac en `fr-FR`), « Micro de macOS », champ d'essai vide, bips décochés, lancement décoché, aucun message.
- Ouverture : contenu montré tout de suite depuis les réglages en mémoire ; les listes des langues et des micros arrivent ensuite (lecture hors du fil principal) et ne changent que le contenu des listes, jamais la place des contrôles (largeurs fixes). Aucun message à l'ouverture : la fenêtre rouverte est remise à zéro (attente annulée, messages retirés, champ d'essai vidé) (`reglages.ouvrir-une-seule-fenetre.rouverte-a-jour`).
- Focus à l'ouverture : aucun contrôle n'a le focus (premier répondant : la fenêtre). Raison : un premier focus sur le contrôle « Raccourci » ferait d'un Espace machinal le début d'une attente. Le premier Tab va au contrôle « Raccourci ».
- Désactivé : aucun contrôle n'est jamais désactivé, ni pendant une dictée (`reglages.choisir-la-langue-de-dictee.pendant-la-dictee`, `reglages.choisir-le-micro.change-pendant-la-dictee`), ni sans fichier enregistrable, ni quand le raccourci est déjà celui par défaut (`raccourci.retablir.deja-par-defaut`).
- Chargement : pas d'indicateur (voir « Actions asynchrones »).
- Fermeture : bouton de fermeture, ou ⌘W hors attente d'un geste. Annule l'attente (`raccourci.annuler-l-attente.fermeture`), vide le champ d'essai, retire les messages.

## Pour chaque composant

### Contrôle « Raccourci »

- Contenu attendu : une valeur d'une ligne, courte (2 à 12 caractères : « ⌘ droite », « F5 », « ⌃⇧D », « ⌥⇧F5 », « ⌘, », « ⌃Retour », « ⇧⌘Espace »), ou, en attente, « Pressez un raccourci… ». Texte centré.
- Taille et place : 296 × 24 pt, colonne des contrôles, ligne « Raccourci ».
- États :
  - Repos : valeur en `labelColor` sur `controlBackgroundColor`, bord `separatorColor`.
  - Focus (Tab) : anneau de focus standard.
  - En attente d'un geste : contour `controlAccentColor` de 3 pt, texte « Pressez un raccourci… » en `labelColor`. L'état se lit dans le texte, pas dans la couleur seule. Toute touche est un geste (Tab, Échap, Retour, ⌘W compris) ; on sort de l'attente par un geste accepté, « Rétablir le raccourci par défaut », un second clic sur le contrôle, un clic ailleurs dans les Réglages, la perte du premier plan ou la fermeture (`raccourci.annuler-l-attente.*`).
  - Geste refusé : reste en attente, message sous le contrôle (un seul à la fois, le dernier remplace le précédent, `raccourci.refuser-un-geste-hors-des-formes.message-remplace`).
  - Geste accepté : nouvelle valeur aussitôt, fin de l'attente, focus gardé (`raccourci.choisir.fin-de-l-attente`), message retiré.
  - Enregistrement impossible : nouvelle valeur montrée (appliquée), message « Impossible d'enregistrer les réglages. » sous le contrôle.
  - Vide : sans objet (il y a toujours un raccourci de dictée).
- Clavier et accessibilité :
  - Toujours dans la boucle de tabulation, comme un champ de texte, quel que soit le réglage « Navigation au clavier » de macOS. Raison : il a l'aspect d'un champ, et `raccourci.choisir.au-clavier` l'atteint par Tab sans dépendre d'un réglage du Mac de test.
  - Espace ou clic : met en attente, sans changer le raccourci (`raccourci.choisir.au-clavier`).
  - Rôle bouton ; nom « Raccourci » ; valeur = le texte affiché (« ⌘ droite », ou « Pressez un raccourci… ») ; aide d'accessibilité « Cliquez, ou appuyez sur Espace, puis pressez le nouveau raccourci. ». VoiceOver lit les symboles (⌘ « Commande », ⌃ « Contrôle »…).
  - Identifiant : `vox.reglages.raccourci`.
- Ordre des modificateurs à l'affichage, **tranché : ⌃⌥⇧⌘, celui d'Apple** (menus, Clavier › Raccourcis). Raison : loi de Jakob et consistance externe ; l'utilisateur lit ailleurs dans macOS « ⌥⇧F5 », pas « ⇧⌥F5 ». La spécification ne pose aucune règle d'ordre, seulement des exemples ; un seul exemple change (voir « Changements demandés »).
- Mise en forme d'un raccourci (une seule fonction, partagée avec la conclusion de l'accueil) :
  - Touche seule : texte paramétré du catalogue, « { $modificateur } droite » / « { $modificateur } gauche » (fr), l'ordre des mots suit la langue (« Right ⌘ » en anglais). Le modificateur s'écrit par son symbole.
  - Touche de fonction et combinaison : symboles des modificateurs dans l'ordre ⌃⌥⇧⌘, sans espace, puis la touche. Lettre : majuscule (« ⌃⇧D », « ⌘É ») ; autre caractère tel quel (« ⌘, ») ; F1 à F12 : « F5 » ; flèches ←→↑↓ ; touches nommées par leur nom traduit (« Espace », « Retour », « Suppr », « Tab », « Échap »). C'est une notation, comme dans les menus d'Apple, pas une phrase : la juxtaposition symbole + touche n'est pas une concaténation de phrase.

### Zone de message (cinq zones, même composant)

- Contenu attendu : une phrase, de 23 à 65 caractères selon la langue (+30 % : 85), précédée d'un pictogramme.
- Taille et place : directement sous son contrôle ; sous les contrôles de la colonne : 296 pt, deux lignes réservées ; sous la case des bips : 466 pt, une ligne réservée ; sous la case du lancement : 466 pt, deux lignes réservées. Pictogramme SF `exclamationmark.triangle.fill` de 12 × 12 pt, `systemOrange`, écart de 4 pt ; texte 11 pt `labelColor`, retour à la ligne par mots, jamais tronqué.
- Messages par zone :
  - Sous « Raccourci » : les quatre refus et « Impossible d'enregistrer les réglages. », un seul à la fois.
  - Sous « Langue de dictée », sous « Micro », sous la case des bips : « Impossible d'enregistrer les réglages. » (`reglages.appliquer.fichier-verrouille`, `reglages.lire-un-fichier-illisible.lecture-refusee`, `.mise-de-cote-impossible`).
  - Sous « Lancer à l'ouverture de session » : « Impossible d'activer le lancement à l'ouverture de session. » ou « Impossible de désactiver le lancement à l'ouverture de session. », un seul à la fois.
- Règle de placement : le message va sous le contrôle dont le changement l'a causé, jamais ailleurs. Il reste jusqu'au prochain changement réussi de ce même contrôle ou la fermeture des Réglages. Un échec d'enregistrement sur un autre contrôle ne retire pas les messages déjà montrés : chacun reste sous son contrôle (plusieurs zones peuvent montrer un message en même temps).
- États : vide (zone réservée, rien de dessiné, absente de l'arbre d'accessibilité) ; rempli. Pas de chargement, pas de désactivé.
- Accessibilité : texte statique, nom = le message ; placé dans l'ordre de lecture juste après son contrôle ; annoncé par VoiceOver à son apparition (annonce d'accessibilité, priorité haute). Pictogramme caché à l'accessibilité (décoratif, le texte porte le sens). Identifiants : `vox.reglages.raccourci.message`, `vox.reglages.langue-de-dictee.message`, `vox.reglages.micro.message`, `vox.reglages.bips.message`, `vox.reglages.lancer-a-l-ouverture-de-session.message`.

### Bouton « Rétablir le raccourci par défaut »

- Contenu attendu : libellé d'une ligne (23 à 36 caractères).
- Taille et place : bouton poussoir standard, largeur au libellé, aligné à droite de la largeur utile, sous la zone de message du raccourci.
- États : toujours actif, aussi pendant l'attente (`raccourci.retablir.pendant-l-attente`) et quand le raccourci est déjà « ⌘ droite » (`deja-par-defaut`, sans message). Un clic pendant l'attente vaut geste : il n'est pas compté comme « clic ailleurs ».
- Clavier et accessibilité : Tab (si « Navigation au clavier » est activée, règle standard des boutons de macOS), Espace pour activer ; nom = le libellé ; identifiant `vox.reglages.retablir-le-raccourci`. Pas bouton par défaut (Retour ne l'active pas).

### Menu local « Langue de dictée »

- Contenu attendu : une liste de quelques dizaines de langues que macOS sait transcrire, chacune nommée dans sa propre langue, première lettre en capitale (« Deutsch (Deutschland) », « English (United States) », « Français (France) »), triées par ordre alphabétique du nom affiché (comparaison de la langue de l'interface, sans tenir compte de la casse ni des accents). Valeur choisie : une ligne.
- Taille et place : 296 × 24 pt ; liste ouverte de la largeur du plus long nom, positionnée par AppKit sur l'élément choisi.
- États :
  - Rempli : la langue de dictée en vigueur (`reglages.choisir-la-langue-de-dictee.defaut`, `.choix-plus-transcrit` : la langue effectivement utilisée).
  - Catalogue vide : « English (United States) », seule dans la liste (`.catalogue-vide`).
  - Catalogue pas encore arrivé à l'ouverture : la langue en vigueur seule ; la liste complète la remplace à son arrivée, sans changer la valeur.
  - Erreur : message d'enregistrement dessous.
- Clavier et accessibilité : Tab (règle standard), Espace ou flèches pour ouvrir, saisie des premières lettres dans la liste ouverte. Nom « Langue de dictée » (lié au libellé de la ligne), valeur = la langue affichée. Identifiant `vox.reglages.langue-de-dictee`.

### Menu local « Micro »

- Contenu attendu : « Micro de macOS », un séparateur, puis les micros branchés (quelques-uns), noms venus du Mac (accents, émoji, jusqu'à 80 caractères). Noms identiques numérotés « Micro USB (2) » ; micro choisi absent : « Micro USB (débranché) ».
- Taille et place : 296 × 24 pt ; troncature au milieu dans le menu fermé ; noms entiers dans la liste ouverte ; bulle d'aide = nom entier.
- États : aucun micro branché : « Micro de macOS » seul, sans séparateur (`aucun-micro-branche`) ; micro choisi débranché ; liste relue à chaque ouverture (`liste-relue-a-l-ouverture`) ; un micro débranché pendant que la liste est ouverte apparaît à la prochaine ouverture ; erreur : message d'enregistrement dessous.
- Clavier et accessibilité : comme « Langue de dictée ». Nom « Micro », valeur = le micro affiché. Identifiant `vox.reglages.micro`.

### Champ « Essai de la dictée »

- Contenu attendu : le texte d'une ou deux dictées d'essai, une à trois phrases (typiquement 20 à 150 caractères). Jamais enregistré ; vidé à la fermeture des Réglages.
- Taille et place : `NSTextField` éditable, standard, avec retour à la ligne par mots ; 296 × 60 pt (trois lignes de 13 pt visibles, environ 42 caractères par ligne, environ 126 caractères visibles), colonne des contrôles, troisième ligne du groupe « Langue et micro ». Libellé « Essai de la dictée » en haut de sa colonne, aligné sur la première ligne du champ. Au-delà de trois lignes, le champ défile verticalement pour garder le curseur visible. Raison de trois lignes et non une : une phrase dictée de 60 à 150 caractères ne tiendrait pas dans une ligne de 296 pt et défilerait de côté, illisible.
- États : vide (sans texte indicatif : la couleur des textes indicatifs est sous 4,5:1, et le libellé suffit) ; rempli ; focus (anneau standard, curseur) ; aucun état d'erreur, de chargement ni de désactivé.
- Clavier et accessibilité : toujours dans la boucle de tabulation (champ de texte). Tab passe au contrôle suivant ; Retour termine la saisie sans saut de ligne (comportement de `NSTextField`). Raccourcis d'édition standard d'un champ de macOS : ⌘A, ⌘C, ⌘V, ⌘X, ⌘Z (voir « Points signalés »). Rôle champ de texte, nom « Essai de la dictée » (lié au libellé), valeur = le texte. Identifiant `vox.reglages.essai-de-la-dictee`. Reçoit la dictée comme tout champ (`reglages.recevoir-la-dictee.champ-de-texte`).

### Case « Bips au début et à la fin de la dictée »

- Contenu attendu : libellé d'une ligne (34 à 44 caractères).
- Taille et place : case standard, libellé cliquable en entier, toute la largeur utile, une ligne.
- États : cochée, décochée ; erreur : message d'enregistrement dessous, la case garde la valeur choisie (appliquée pour ce lancement, `fichier-verrouille`).
- Clavier et accessibilité : Tab (règle standard), Espace pour cocher. Nom = le libellé. Identifiant `vox.reglages.bips`.

### Case « Lancer à l'ouverture de session »

- Contenu attendu : libellé d'une ligne (13 à 31 caractères).
- Taille et place : case standard, toute la largeur utile.
- États : cochée, décochée (état réel de l'inscription auprès de macOS, relu à chaque ouverture, `etat-reel`) ; en cours (après un clic, avant la réponse de macOS) : la case montre l'état demandé et reste active ; refus : la case revient à l'état réel et le message d'activation ou de désactivation s'affiche dessous ; succès : message retiré (`message-efface`). Approbation demandée par macOS : même rendu que le refus d'activation (plan technique).
- Clavier et accessibilité : comme la case des bips. Identifiant `vox.reglages.lancer-a-l-ouverture-de-session`.

### Bouton « Ouvrir l'accueil » et phrase d'aide

- Contenu attendu : libellé d'une ligne (12 à 25 caractères) ; aide d'une à deux lignes (36 à 41 caractères).
- Taille et place : bouton poussoir standard, largeur au libellé, à gauche ; aide en 11 pt `labelColor` à 12 pt à sa droite, sur la largeur restante, deux lignes réservées.
- États : toujours actif, aussi pendant une dictée (`reglages.rouvrir-l-accueil.pendant-la-dictee`). Pas de chargement : le clic poste une demande.
- Clavier et accessibilité : Tab (règle standard), Espace. Nom « Ouvrir l'accueil », aide d'accessibilité = la phrase d'aide (le texte statique de l'aide est caché à l'accessibilité pour ne pas être lu deux fois). Identifiant `vox.reglages.ouvrir-l-accueil`. Pas bouton par défaut.

## Clavier et accessibilité de la fenêtre

- Fenêtre : titre et nom accessible « Réglages » ; identifiant `vox.reglages`.
- Ordre de tabulation et de lecture (identiques, de haut en bas) : contrôle « Raccourci », « Rétablir le raccourci par défaut », « Langue de dictée », « Micro », « Essai de la dictée », case des bips, case « Lancer à l'ouverture de session », « Ouvrir l'accueil ». Chaque zone de message est lue juste après son contrôle. Les menus locaux, cases et boutons suivent le réglage « Navigation au clavier » de macOS (usage d'Apple) ; le contrôle « Raccourci » et le champ d'essai sont toujours atteignables. Le test de niveau 4 `reglages.appliquer.libelles` lit les contrôles par l'accessibilité, sans dépendre de ce réglage.
- Noms accessibles, uniques dans chacune des six langues (vérifié sur les textes ci-dessous) : « Raccourci », « Rétablir le raccourci par défaut », « Langue de dictée », « Micro », « Essai de la dictée », « Bips au début et à la fin de la dictée », « Lancer à l'ouverture de session », « Ouvrir l'accueil ».
- Identifiants d'accessibilité (fixes, jamais traduits, ajoutés à la liste des identifiants distincts) :
  - `vox.reglages` (fenêtre)
  - `vox.reglages.raccourci`, `vox.reglages.raccourci.message`
  - `vox.reglages.retablir-le-raccourci`
  - `vox.reglages.langue-de-dictee`, `vox.reglages.langue-de-dictee.message`
  - `vox.reglages.micro`, `vox.reglages.micro.message`
  - `vox.reglages.essai-de-la-dictee`
  - `vox.reglages.bips`, `vox.reglages.bips.message`
  - `vox.reglages.lancer-a-l-ouverture-de-session`, `vox.reglages.lancer-a-l-ouverture-de-session.message`
  - `vox.reglages.ouvrir-l-accueil`
- Raccourcis : aucun nouveau. ⌘W ferme la fenêtre (usage standard d'une fenêtre de macOS, déjà validé dans `ecrans.md`), sauf pendant l'attente d'un geste, où il est un geste. Pas de bouton par défaut, pas d'Échap pour fermer (usage des fenêtres de réglages d'Apple).
- Focus visible : anneau de focus standard d'AppKit sur chaque contrôle ; contour d'accent de 3 pt pour l'attente du contrôle « Raccourci ».
- Cibles : contrôles de taille standard d'au moins 24 pt de haut, mesurés sur le dessin réel (sinon `controlSize = .large`) ; cases cliquables sur tout leur libellé ; lignes de 40 pt, donc cibles espacées d'au moins 24 pt.
- Contraste : tout texte en `labelColor` sur fond de groupe ou de contrôle (au moins 4,5:1 en clair et en sombre) ; aucune information par la couleur seule (attente : texte ; message : texte et forme du pictogramme ; cases : coche).
- Frappes de la dictée : quand le focus n'est pas dans le champ d'essai, une frappe tapée par l'application ne coche aucune case, n'ouvre aucune liste, n'active aucun bouton et n'est pas prise pour un geste (`reglages.recevoir-la-dictee.aucun-reglage-change`, `.controle-raccourci-en-attente`) : garanti par le plan technique, rien de visible.

## Textes

Catalogue Fluent de chaque langue (`crates/macos/locales/<langue>/vox.ftl`). Aucun texte écrit en dur, aucune phrase construite par concaténation ; chaque texte non vide, sans espace au début ni à la fin ; points de suspension en un caractère `…`. Termes de macOS dans chaque langue quand ils existent (« Kurzbefehl », « Atajo », « Abbreviazione », « Atalho » ; « Bedienungshilfen », « Accessibilità »).

- `reglages-titre` — de « Einstellungen » ; en « Settings » ; es « Ajustes » ; fr « Réglages » ; it « Impostazioni » ; pt-BR « Ajustes »
- `reglages-raccourci` — de « Kurzbefehl » ; en « Shortcut » ; es « Atajo » ; fr « Raccourci » ; it « Abbreviazione » ; pt-BR « Atalho »
- `reglages-raccourci-aide` (aide d'accessibilité) — de « Klicken oder die Leertaste drücken, dann den neuen Kurzbefehl drücken. » ; en « Click or press Space, then press the new shortcut. » ; es « Haz clic o pulsa Espacio y luego pulsa el nuevo atajo. » ; fr « Cliquez, ou appuyez sur Espace, puis pressez le nouveau raccourci. » ; it « Fai clic o premi Spazio, poi premi la nuova abbreviazione. » ; pt-BR « Clique ou pressione Espaço e depois pressione o novo atalho. »
- `reglages-raccourci-en-attente` — de « Kurzbefehl drücken… » ; en « Press a shortcut… » ; es « Pulsa un atajo… » ; fr « Pressez un raccourci… » ; it « Premi un'abbreviazione… » ; pt-BR « Pressione um atalho… »
- `reglages-retablir-le-raccourci` — de « Standardkurzbefehl wiederherstellen » ; en « Restore Default Shortcut » ; es « Restaurar atajo predeterminado » ; fr « Rétablir le raccourci par défaut » ; it « Ripristina abbreviazione predefinita » ; pt-BR « Restaurar atalho padrão »
- `reglages-langue-de-dictee` — de « Diktiersprache » ; en « Dictation Language » ; es « Idioma del dictado » ; fr « Langue de dictée » ; it « Lingua di dettatura » ; pt-BR « Idioma do ditado »
- `reglages-micro` — de « Mikrofon » ; en « Microphone » ; es « Micrófono » ; fr « Micro » ; it « Microfono » ; pt-BR « Microfone »
- `reglages-micro-de-macos` — de « macOS-Mikrofon » ; en « macOS Microphone » ; es « Micrófono de macOS » ; fr « Micro de macOS » ; it « Microfono di macOS » ; pt-BR « Microfone do macOS »
- `reglages-micro-debranche` (paramètre `$micro`) — de « { $micro } (getrennt) » ; en « { $micro } (disconnected) » ; es « { $micro } (desconectado) » ; fr « { $micro } (débranché) » ; it « { $micro } (scollegato) » ; pt-BR « { $micro } (desconectado) »
- `reglages-micro-numerote` (paramètres `$micro`, `$numero`) — « { $micro } ({ $numero }) » dans les six langues
- `reglages-essai-de-la-dictee` — de « Diktat testen » ; en « Try Dictation » ; es « Probar el dictado » ; fr « Essai de la dictée » ; it « Prova la dettatura » ; pt-BR « Testar o ditado »
- `reglages-bips` — de « Signaltöne zu Beginn und am Ende des Diktats » ; en « Beep at start and end of dictation » ; es « Pitidos al inicio y al final del dictado » ; fr « Bips au début et à la fin de la dictée » ; it « Bip all'inizio e alla fine della dettatura » ; pt-BR « Bipes no início e no fim do ditado »
- `reglages-lancer-a-l-ouverture-de-session` — de « Beim Anmelden öffnen » ; en « Launch at Login » ; es « Abrir al iniciar sesión » ; fr « Lancer à l'ouverture de session » ; it « Apri al login » ; pt-BR « Abrir ao iniciar sessão »
- `reglages-ouvrir-l-accueil` — de « Willkommensfenster öffnen » ; en « Open Welcome » ; es « Abrir bienvenida » ; fr « Ouvrir l'accueil » ; it « Apri benvenuto » ; pt-BR « Abrir boas-vindas »
- `reglages-ouvrir-l-accueil-aide` — de « Zugriff auf Mikrofon und Bedienungshilfen » ; en « Microphone and Accessibility permissions » ; es « Permisos de micrófono y accesibilidad » ; fr « Autorisations micro et accessibilité » ; it « Autorizzazioni microfono e accessibilità » ; pt-BR « Permissões de microfone e acessibilidade »
- `message-raccourci-texte` — de « Dieser Kurzbefehl würde Text eingeben: ⌘ oder ⌃ hinzufügen. » ; en « This shortcut would type text: add ⌘ or ⌃. » ; es « Este atajo escribiría texto: añade ⌘ o ⌃. » ; fr « Ce raccourci taperait du texte : ajoutez ⌘ ou ⌃. » ; it « Questa abbreviazione scriverebbe testo: aggiungi ⌘ o ⌃. » ; pt-BR « Este atalho digitaria texto: adicione ⌘ ou ⌃. »
- `message-raccourci-touche-seule` — de « Diese Taste kann nicht allein dienen: ⌘ oder ⌃ hinzufügen. » ; en « This key can't be used alone: add ⌘ or ⌃. » ; es « Esta tecla no puede usarse sola: añade ⌘ o ⌃. » ; fr « Cette touche ne peut pas servir seule : ajoutez ⌘ ou ⌃. » ; it « Questo tasto non può essere usato da solo: aggiungi ⌘ o ⌃. » ; pt-BR « Esta tecla não pode ser usada sozinha: adicione ⌘ ou ⌃. »
- `message-raccourci-hors-des-formes` — de « Diese Eingabe kann kein Kurzbefehl sein. » ; en « This can't be used as a shortcut. » ; es « Esto no puede usarse como atajo. » ; fr « Ce geste ne peut pas servir de raccourci. » ; it « Questo gesto non può essere un'abbreviazione. » ; pt-BR « Isso não pode ser usado como atalho. »
- `message-raccourci-de-macos` — de « Dieser Kurzbefehl wird bereits von macOS verwendet. » ; en « This shortcut is already used by macOS. » ; es « macOS ya usa este atajo. » ; fr « Ce raccourci est déjà pris par macOS. » ; it « Questa abbreviazione è già usata da macOS. » ; pt-BR « Este atalho já é usado pelo macOS. »
- `message-enregistrement-impossible` — de « Die Einstellungen konnten nicht gesichert werden. » ; en « Couldn't save settings. » ; es « No se pudieron guardar los ajustes. » ; fr « Impossible d'enregistrer les réglages. » ; it « Impossibile salvare le impostazioni. » ; pt-BR « Não foi possível salvar os ajustes. »
- `message-activation-impossible` — de « Das Öffnen beim Anmelden konnte nicht aktiviert werden. » ; en « Couldn't turn on Launch at Login. » ; es « No se pudo activar la apertura al iniciar sesión. » ; fr « Impossible d'activer le lancement à l'ouverture de session. » ; it « Impossibile attivare l'apertura al login. » ; pt-BR « Não foi possível ativar a abertura ao iniciar sessão. »
- `message-desactivation-impossible` — de « Das Öffnen beim Anmelden konnte nicht deaktiviert werden. » ; en « Couldn't turn off Launch at Login. » ; es « No se pudo desactivar la apertura al iniciar sesión. » ; fr « Impossible de désactiver le lancement à l'ouverture de session. » ; it « Impossibile disattivare l'apertura al login. » ; pt-BR « Não foi possível desativar a abertura ao iniciar sessão. »
- `raccourci-touche-seule-gauche` (paramètre `$modificateur`, un symbole) — de « { $modificateur } links » ; en « Left { $modificateur } » ; es « { $modificateur } izquierda » ; fr « { $modificateur } gauche » ; it « { $modificateur } sinistro » ; pt-BR « { $modificateur } esquerda »
- `raccourci-touche-seule-droite` — de « { $modificateur } rechts » ; en « Right { $modificateur } » ; es « { $modificateur } derecha » ; fr « { $modificateur } droite » ; it « { $modificateur } destro » ; pt-BR « { $modificateur } direita »
- `touche-espace` — de « Leertaste » ; en « Space » ; es « Espacio » ; fr « Espace » ; it « Spazio » ; pt-BR « Espaço »
- `touche-retour` — de « Return » ; en « Return » ; es « Retorno » ; fr « Retour » ; it « Invio » ; pt-BR « Return »
- `touche-suppr` (effacement arrière, ⌫) — de « Rückschritt » ; en « Delete » ; es « Eliminar » ; fr « Suppr » ; it « Cancella » ; pt-BR « Apagar »
- `touche-tab` — « Tab » dans les six langues
- `touche-echap` — de « Esc » ; en « Esc » ; es « Esc » ; fr « Échap » ; it « Esc » ; pt-BR « Esc »
- Non traduits : symboles ⌃⌥⇧⌘, flèches ←→↑↓, F1 à F12, noms des langues (venus de macOS, chacun dans sa langue), noms des micros.
- Tient avec un texte 30 % plus long : calculs ci-dessus ; couvert par le test de place des traductions du plan technique (étape 10).

## Actions asynchrones

- Ouverture : la fenêtre se montre tout de suite ; les listes de langues et de micros arrivent ensuite, sans indicateur, sans déplacement (largeurs fixes). Une liste qui arrive après la fermeture n'est pas montrée ; la réouverture relit.
- Ouverture du menu local « Micro » : la liste est relue à chaque ouverture ; elle doit apparaître sans délai perceptible (seuil de 200 ms du plan technique, au-delà lecture hors du fil principal et liste de la dernière lecture).
- Double clic sur « Ouvrir l'accueil » : deux demandes ; une seule fenêtre d'accueil, garantie par la fonction Accueil (`reglages.rouvrir-l-accueil.double-clic`). Le bouton n'est pas désactivé entre deux clics.
- Double clic sur une case : chaque clic est une demande, dans l'ordre (`deux-clics-rapides`) ; pour le lancement à l'ouverture de session, un seul affichage final, l'état réel.
- Réponse tardive de macOS pour le lancement après la fermeture : rien n'est montré ; l'état réel est relu à la réouverture (`reponse-tardive`).
- Changement de choix rapproché (bips puis langue en moins de 10 ms) : chaque contrôle montre aussitôt sa valeur ; un message d'enregistrement éventuel va sous chacun.
- Second clic sur le contrôle « Raccourci » : annule l'attente (ce n'est pas un double clic qui la relance).
- Pas de fenêtre à onglets ; aucune zone de chargement à réserver en dehors des zones de message.

## Règles appliquées

- Loi de Jakob et consistance externe : patron des réglages de macOS 26 ; ordre des modificateurs d'Apple (⌃⌥⇧⌘) ; termes de macOS dans chaque langue ; ⌘W pour fermer ; aucun bouton « Enregistrer ».
- Loi de Hick : une page, huit contrôles (le champ d'essai s'ajoute aux sept validés), en quatre groupes.
- Proximité et espace blanc : un groupe par sujet ; champ d'essai sous la langue et le micro qu'il sert à essayer ; chaque message sous le contrôle qui l'a causé.
- Continuité : une seule arête gauche pour les contrôles de la colonne et leurs messages ; une seule largeur de contrôle (296 pt).
- Hiérarchie typographique : 13 pt pour les libellés et contrôles, 11 pt pour messages et aide ; aucun titre dans la fenêtre (titre de fenêtre seulement).
- Contraste et théorie des couleurs : couleurs système uniquement ; texte en `labelColor` partout (4,5:1 au moins) ; orange réservé au pictogramme ; aucune information par la couleur seule.
- Loi de Fitts : cibles d'au moins 24 pt ; cases cliquables sur tout le libellé.
- Architecture de l'interface : taille fixe calculée sur la langue la plus longue +30 % et le plus petit écran ; zones de message toujours réservées ; pictogrammes à taille explicite ; noms accessibles uniques et identifiants stables ; textes au catalogue sans concaténation ; l'interface ne porte pas de règle (elle poste les choix, montre ce que renvoient les cas d'usage, ne désactive rien d'elle-même) ; aucun raccourci nouveau.
- Règle critique `panneau-d-ecoute.sans-focus` : non touchée.

## Changements demandés à la spécification et au plan technique

- Spécification (QA) :
  - `raccourci.choisir.touche-de-fonction-avec-maj-et-option` : « ⇧⌥F5 » devient « ⌥⇧F5 » (ordre d'Apple). Les autres exemples ne changent pas (« ⌃⇧D », « ⇧⌘Espace », « ⇧F5 », « ⌥F5 », « ⌘F5 » sont déjà dans l'ordre d'Apple). Ajouter en hypothèse : « Les modificateurs s'affichent dans l'ordre ⌃⌥⇧⌘. »
  - `reglages.appliquer.libelles` : ajouter « Essai de la dictée » à la liste des contrôles (déjà demandé par l'architecte).
  - Hypothèse à écrire : « Impossible d'enregistrer les réglages. » s'affiche sous le contrôle dont le changement n'a pas pu être enregistré (« Raccourci », « Langue de dictée », « Micro » ou la case des bips) ; critère facultatif pour le micro.
  - Hypothèse à écrire : les Réglages s'ouvrent sans focus sur un contrôle ; le champ d'essai est vidé à la fermeture.
- Plan technique (architecte) :
  - Décision « Ordre des modificateurs à l'affichage » : ⌃⌥⇧⌘ ; à l'étape 10, « ⇧⌥F5 » devient « ⌥⇧F5 » dans la liste des libellés testés. Le texte du fichier des réglages (`Ctrl`, `Shift`, `Option`, `Cmd`) est un format interne et peut rester tel quel.
  - Champ d'essai : `NSTextField` à retour à la ligne, 296 × 60 pt (trois lignes), troisième ligne du groupe « Langue et micro », cinquième dans l'ordre de tabulation (au lieu d'une ligne, dernier).
  - Fenêtre : 560 × 580 pt ; contrôles de la colonne à 296 pt ; zones de message réservées sous « Langue de dictée » et « Micro » (deux lignes) et sous la case des bips (une ligne).
  - Contrôle « Raccourci » toujours dans la boucle de tabulation ; aucun focus à l'ouverture.
  - Identifiants `vox.reglages.*` et clés de texte : listes ci-dessus (à reporter dans `accessibility_ids.rs`, `ALL` compris, et dans les six catalogues).
  - Raccourcis d'édition du champ d'essai et ⌘W : à assurer sans barre des menus visible (application accessoire) ; voir « Points signalés ».

## Points signalés

- Raccourcis d'édition dans le champ d'essai (⌘A, ⌘C, ⌘V, ⌘X, ⌘Z) : comportement standard de tout champ de macOS, absent de la spécification. Une application accessoire n'a pas de menu « Édition » visible : il faut les acheminer (menu principal non affiché, ou fenêtre qui les transmet). Ce n'est pas un raccourci nouveau ; choix retenu : ils marchent comme partout, à confirmer par l'architecte pour la façon. Pendant l'attente d'un geste, ils restent des gestes du contrôle « Raccourci ».
- Contraste : la maquette validée montrait l'attente et l'aide en couleur secondaire, et les messages en orange ; ce plan les passe en `labelColor` (accessibilité, 4,5:1). Rendu légèrement différent des maquettes validées, sans nouveau patron.
- Traductions des libellés et messages : proposées ici, à relire par une personne de chaque langue si possible (en particulier « Apri benvenuto », « Willkommensfenster öffnen » : à aligner sur le titre réel de l'accueil quand la fonction Accueil le fixera).
- Aucun nouveau patron, aucune nouvelle palette, navigation ou geste, aucun raccourci nouveau.
