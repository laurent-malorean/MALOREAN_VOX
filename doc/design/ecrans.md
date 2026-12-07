# Plan d'interface — écrans de la V1

État : **validé par l'utilisateur** (07/12/2026), avec les choix par défaut de la rubrique « Points tranchés ». Maquettes : `doc/design/maquettes.html` (chaque écran, chaque état, clair et sombre).

Sources : `doc/specs/dictee.md`, `doc/specs/raccourci.md`, `doc/specs/accueil-et-reglages.md`, `doc/ontology/ontology.md`, décision `archive/2026-12-07-cadrage-v1`. Textes cités entre guillemets français : exacts des specs, pour un Mac en `fr-FR`. Un texte marqué **(proposé)** n'existe pas dans les specs : il attend une validation (voir « Points ouverts »).

## Écrans et composants touchés

- Icône de la barre des menus : repos, dictée en cours (démarrage, préparation de la langue, écoute, écriture).
- Menu de l'icône : repos, pendant une dictée.
- Panneau d'écoute : démarrage, préparation de la langue, écoute avec niveau du micro, chacun des quatre messages.
- Accueil : aucune autorisation accordée, micro refusé, une autorisation accordée, nouvelle version, tout est prêt.
- Réglages : valeurs par défaut, contrôle « Raccourci » en attente d'un geste, quatre messages de refus, micro débranché, listes ouvertes, échec du lancement à l'ouverture de session.

## Patrons et composants réutilisés

L'application n'a pas encore d'interface : il n'existe aucun composant maison à reprendre. Tout est assemblé avec les composants standard d'AppKit, dans l'apparence de macOS 26 (loi de Jakob : l'utilisateur connaît déjà ces contrôles).

- Icône : `NSStatusItem` avec une image « modèle » (monochrome, recolorée par macOS en clair, en sombre et sur fond coloré).
- Menu : `NSMenu` standard, séparateurs standard.
- Panneau d'écoute : `NSPanel` non activant, de niveau flottant, fond `NSVisualEffectView` (matériau « HUD »), coins arrondis en capsule. Indicateur de chargement standard (`NSProgressIndicator`, petit, indéterminé).
- Accueil et Réglages : `NSWindow` standard (titre, bouton de fermeture ; réduction et agrandissement désactivés), contenu en groupes arrondis comme les Réglages système de macOS 26 (patron « réglages » d'Apple), cases à cocher, menus local (`NSPopUpButton`), boutons poussoirs.

Écarts et nouveautés, à valider par l'utilisateur :

- **Contrôle « Raccourci »** : AppKit n'en fournit pas. Nouveau composant, dessiné comme un champ arrondi (aspect d'un `NSTextField` non éditable) qui passe « en attente d'un geste » au clic. Justification : les specs l'exigent, et c'est le patron des enregistreurs de raccourcis des Réglages système (Clavier › Raccourcis).
- **Niveau du micro** : barres verticales dessinées, exposées à l'accessibilité comme un indicateur de niveau (rôle de `NSLevelIndicator`, valeur de 0 à 1). Justification : un `NSLevelIndicator` standard est trop large et trop « jauge » pour une capsule de 40 pt de haut.
- **Dessin de l'icône** : nouveau pictogramme (voir « Icône de la barre des menus »). Rien n'est repris de Handy.

Largeurs de texte : nombres de caractères comptés sur les textes des specs ; largeurs en points estimées à 6,8 pt par caractère en 13 pt et 5,5 pt en 11 pt, à remesurer sur le dessin réel (pseudo-traduction +30 %).

Fondations (tokens sémantiques, jamais de couleur brute) : couleurs système d'AppKit uniquement — `labelColor`, `secondaryLabelColor`, `windowBackgroundColor`, `controlAccentColor`, `systemRed` (voyant), `systemGreen` (autorisation accordée), `systemOrange` (autorisation non accordée, messages). Police système (SF Pro) : corps 13 pt, petites légendes 11 pt, titre de l'accueil 20 pt gras. Espacements : multiples de 4 pt (4, 8, 12, 16, 20).

## Pour chaque composant

### 1. Icône de la barre des menus

- Contenu attendu : un pictogramme, aucun texte.
- Taille et place : image modèle de 18 × 18 pt dans une zone de barre des menus standard (22 pt de haut). Place choisie par macOS.
- États :
  - Repos : micro au contour seul.
  - Dictée en cours : micro plein, avec une onde de chaque côté. Même aspect du démarrage à la fin de l'écriture, préparation de la langue comprise (`dictee.montrer-l-etat-dans-l-icone.preparation`). La différence passe par la forme, pas par la couleur (l'image reste monochrome).
  - Vide, erreur, chargement, désactivé : sans objet.
- Clavier et accessibilité : description d'accessibilité « MALOREAN_VOX » au repos, « MALOREAN_VOX — dictée en cours » pendant une dictée (`dictee.montrer-l-etat-dans-l-icone.*`). Atteignable comme toute icône de la barre des menus (VoiceOver, navigation clavier de macOS).
- Textes : les deux descriptions dans le catalogue de traduction ; le nom MALOREAN_VOX ne se traduit pas.

### 2. Menu de l'icône

- Contenu attendu : trois éléments, une ligne chacun. Au repos : « Démarrer la dictée », séparateur, « Réglages… », séparateur, « Quitter » (`menu.proposer.repos`). Pendant une dictée, le premier élément devient « Arrêter la dictée » (`dictee.montrer-l-etat-dans-l-icone.en-cours`), à la même place.
- Taille et place : largeur automatique d'AppKit (plus long libellé + marges). Pire cas allemand +30 % : environ 20 caractères, sans difficulté.
- États : repos ; pendant une dictée. Aucun élément désactivé : « Démarrer la dictée » reste actif sans autorisation, car il ouvre alors l'accueil (`dictee.refuser-sans-autorisation.*`).
- Clavier et accessibilité : flèches haut et bas, Retour, Échap (comportement standard de `NSMenu`). Libellés lus tels quels. Aucun équivalent clavier affiché : la spec n'en prévoit pas, et le raccourci de dictée (« ⌘ droite » tapoté) ne peut pas s'écrire comme équivalent de menu.
- Textes : catalogue de traduction ; en italien, le premier élément est « Avvia dettatura » (`interface.parler-la-langue-du-mac.menu-en-italien`).

### 3. Panneau d'écoute

Fenêtre d'accessibilité « Panneau d'écoute ». Ne prend jamais le focus (`panneau-d-ecoute.sans-focus`, `dictee.montrer-l-ecoute.focus-garde`) : aucun élément du panneau n'est cliquable ni atteignable à la touche Tab.

- Contenu attendu, selon l'état :
  - Démarrage (avant le premier événement du moteur de dictée) : barres du niveau à plat, sans voyant **(proposé, voir points ouverts)**.
  - Préparation de la langue : indicateur de chargement + « Préparation de la langue… », sans voyant (`dictee.montrer-la-preparation.premier-usage`, `dictee.montrer-l-ecoute.voyant`).
  - Écoute : voyant (pastille rouge de 10 pt) + niveau du micro (12 barres de 3 pt, espacées de 3 pt, hauteur de 4 à 20 pt selon le niveau). Jamais de texte reconnu (`dictee.montrer-l-ecoute.niveau-reel`).
  - Message (une phrase, 3 s, puis le panneau disparaît, `dictee.arret-du-moteur.message-trois-secondes`) : pictogramme d'avertissement + l'un des textes exacts :
    - « Impossible de préparer la langue : vérifiez la connexion. » (`dictee.echec-de-preparation.sans-reseau`)
    - « La dictée s'est arrêtée. » (`dictee.arret-du-moteur.*`)
    - « Aucun micro disponible. » (`dictee.aucun-micro.debranche`)
    - « Champ de mot de passe : rien n'a été écrit. » (`dictee.refuser-en-saisie-securisee.mot-de-passe`)
  - Écriture et repos : panneau absent (`dictee.arreter.raccourci`).
- Taille et place :
  - Hauteur 40 pt pour une ligne, 58 pt pour deux lignes ; coins en capsule (rayon = moitié de la hauteur).
  - Largeur ajustée au contenu : 168 pt en écoute et en démarrage ; texte + 56 pt (marges de 16 pt, pictogramme de 16 pt, écart de 8 pt) en préparation et pour un message ; au plus 520 pt, au-delà le texte passe sur deux lignes.
  - Pire cas : le plus long message français (57 caractères, environ 390 pt en 13 pt) donne un panneau de 446 pt ; allongé de 30 % (74 caractères, environ 505 pt), il passe sur deux lignes dans 520 pt. Jamais de troncature.
  - Place : centré horizontalement sur l'écran de l'application au premier plan, son bas à 56 pt au-dessus du bas de la zone visible de cet écran (au-dessus du Dock), donc dans la moitié basse (`dictee.montrer-l-ecoute.position`). Recentré à chaque changement de largeur. Au-dessus d'une application en plein écran.
- États : démarrage, préparation, écoute (niveau de 0 à 1), message ; pas de désactivé. Une nouvelle dictée remplace le message visible (`dictee.demarrer.efface-le-message`).
- Clavier et accessibilité : élément « Voyant d'écoute » présent pendant l'écoute seulement ; élément « Niveau du micro », valeur = le niveau (0 à 1) ; élément « Message », valeur = le texte du message. Le voyant n'est pas porté par la couleur seule : sa présence même est l'information, et les barres bougent. Animation du voyant : aucune (pas de pulsation) ; les barres suivent le niveau dix fois par seconde, sans lissage décoratif. Contraste du texte : `labelColor` sur matériau HUD, au moins 4,5:1 en clair et en sombre.
- Textes : catalogue de traduction ; aucune phrase construite par concaténation.

### 4. Accueil

Fenêtre « Accueil » **(titre proposé)**, standard, déplaçable, fermable (bouton rouge et ⌘W), ni réduction ni agrandissement.

- Contenu attendu, de haut en bas :
  - Pictogramme de l'application (64 pt) et titre « Bienvenue dans MALOREAN_VOX » **(proposé)**.
  - Un groupe arrondi avec deux lignes d'autorisation, micro puis accessibilité. Chaque ligne : pastille d'état (✓ vert si accordée, point d'exclamation orange sinon : forme + couleur + texte), phrase d'état exacte, bouton sous la phrase.
    - « Micro : accordée. Pour entendre votre voix. » / « Micro : non accordée. Pour entendre votre voix. »
    - « Accessibilité : accordée. Pour écrire le texte et reconnaître le raccourci de dictée dans les autres applications. » / « Accessibilité : non accordée. Pour écrire le texte et reconnaître le raccourci de dictée dans les autres applications. » (`accueil.guider.etats` ; les formes « non accordée » du micro et « accordée » de l'accessibilité suivent le même modèle, à confirmer)
    - Boutons **(libellés proposés)** : micro jamais demandé « Autoriser le micro » (`accueil.guider.micro`) ; micro refusé « Ouvrir les réglages du micro » (`accueil.guider.micro-refuse`) ; accessibilité « Ouvrir les réglages d'accessibilité » (`accueil.guider.accessibilite`, `accueil.nouvelle-version.bouton`). Autorisation accordée : bouton masqué, la ligne raccourcit **(proposé)**.
  - Nouvelle version : encadré d'avertissement dans la ligne accessibilité, au-dessus du bouton : « Nouvelle version : désactivez puis réactivez MALOREAN_VOX dans Accessibilité. » (`accueil.nouvelle-version.message`). Absent à la première installation (`accueil.nouvelle-version.premiere-installation`), retiré dès l'accord (`accueil.nouvelle-version.reautorisee`).
  - Ligne de conclusion sous le groupe : « Tout est prêt : tapotez ⌘ droite pour dicter. » (touche seule) ou « Tout est prêt : pressez F5 pour dicter. » / « … pressez ⌃⇧D … » (touche de fonction, combinaison) (`accueil.conclure.*`). Vide tant qu'une autorisation manque.
- Taille et place : **taille fixe 560 × 460 pt** (contenu), centrée à l'ouverture. Colonne de texte de 448 pt (560 − 2 × 20 de marge − 16 pastille − 12 écart − 2 × 12 de marge du groupe). Pire cas : la phrase accessibilité (118 caractères, +30 % = 153 caractères, environ 1 040 pt) tient sur 3 lignes ; l'encadré nouvelle version (77 caractères, +30 % = 100) sur 2 lignes. La taille fixe compte le pire cas (encadré nouvelle version visible). La ligne de conclusion a une hauteur réservée et reste ancrée en bas de la fenêtre : l'arrivée d'un accord ne la déplace pas ; seule la ligne de l'autorisation accordée raccourcit (bouton et encadré retirés). Hauteur : 20 de marge + en-tête 104 (pictogramme 64, écart 12, titre 28) + 20 + groupe 253 (ligne micro 78 : 12 + 1 ligne de 18 + 8 + bouton 28 + 12 ; séparateur 1 ; ligne accessibilité 174 : 12 + 3 lignes de 18 + 8 + encadré 52 + 8 + bouton 28 + 12) + 16 + conclusion 24 + 20 de marge = 457, arrondi à 460 pt.
- États :
  - Aucune autorisation accordée (première installation).
  - Micro refusé, accessibilité non accordée.
  - Une accordée (micro accordé, accessibilité non accordée).
  - Nouvelle version (micro accordé, accessibilité non accordée, encadré visible).
  - Tout est prêt (les deux accordées, conclusion visible) ; aussi à l'ouverture depuis les Réglages quand tout est déjà accordé (`accueil.conclure.deja-pret`).
  - Mise à jour d'un état en 2 s au plus, sans action de l'utilisateur (`accueil.suivre.*`) : seule la ligne concernée et la conclusion changent.
- Clavier et accessibilité : ordre de tabulation = ordre de lecture (bouton micro, puis bouton accessibilité). Bouton par défaut (Retour) : aucun **(proposé)**, pour qu'un Retour machinal n'ouvre pas les Réglages système. Noms accessibles uniques : les deux boutons ont des libellés différents. Phrases d'état et conclusion lues comme textes statiques ; un changement d'état est annoncé par VoiceOver (notification d'accessibilité « valeur changée » sur la phrase). Focus visible standard d'AppKit.
- Textes : catalogue de traduction ; la conclusion existe en deux phrases complètes (« tapotez » / « pressez ») avec le raccourci inséré par un paramètre, jamais par concaténation de morceaux de phrase.
- Asynchrone : un double clic sur un bouton ne demande qu'une fois la page des Réglages système ou l'accès au micro (`accueil.guider.micro` : « une fois ») ; un accord qui arrive après la fermeture de l'accueil ne rouvre rien.

### 5. Réglages

Fenêtre « Réglages », une seule à la fois (`reglages.ouvrir-une-seule-fenetre.depuis-le-menu`, anciennement `menu.proposer.reglages-une-seule-fenetre`), standard, fermable (bouton rouge et ⌘W hors attente d'un geste), ni réduction ni agrandissement. Pas d'onglets : cinq réglages et deux boutons tiennent sur une page (loi de Hick : au plus 7 contrôles). Chaque changement s'applique tout de suite, aucun bouton « Enregistrer » (`reglages.appliquer.*`).

- Contenu attendu, quatre groupes arrondis :
  1. **Raccourci**
     - Ligne : libellé « Raccourci » à gauche, contrôle « Raccourci » à droite (160 × 24 pt), qui montre le raccourci de dictée (« ⌘ droite », « F5 », « ⌃⇧D », « ⌥⇧F5 »…).
     - Zone de message réservée sous le contrôle (2 lignes de 11 pt) : « Ce raccourci taperait du texte : ajoutez ⌘ ou ⌃. », « Cette touche ne peut pas servir seule : ajoutez ⌘ ou ⌃. », « Ce geste ne peut pas servir de raccourci. », « Ce raccourci est déjà pris par macOS. ». Le message reste jusqu'au geste suivant dans le contrôle ou la fermeture des Réglages.
     - Bouton « Rétablir le raccourci par défaut », aligné à droite (`raccourci.retablir.defaut`).
  2. **Langue et micro**
     - « Langue de dictée » **(libellé proposé, terme de l'ontologie)** : menu local des langues que macOS sait transcrire, chacune nommée dans sa propre langue (« Français (France) », « English (United States) », « Deutsch (Deutschland) », d'après `reglages.choisir-la-langue-de-dictee.defaut` et `.choix-garde`).
     - « Micro » **(libellé proposé)** : menu local « Micro de macOS », séparateur, puis les micros branchés (« Micro USB », « Casque Bluetooth ») (`reglages.choisir-le-micro.liste`). Micro choisi débranché : élément choisi « Micro USB (débranché) », affiché tel quel (`reglages.choisir-le-micro.choisi-debranche`).
  3. **Sons et démarrage**
     - Case « Bips au début et à la fin de la dictée » **(libellé proposé)**.
     - Case « Lancer à l'ouverture de session ». Zone de message réservée dessous (2 lignes de 11 pt) : « Impossible d'activer le lancement à l'ouverture de session. » (`reglages.lancer-a-l-ouverture-de-session.echec`), case revenue décochée.
  4. **Accueil**
     - Bouton « Ouvrir l'accueil » (`reglages.rouvrir-l-accueil.bouton`), à gauche d'une phrase d'aide « Autorisations micro et accessibilité » **(proposée, facultative)**.
- Taille et place : **taille fixe 560 × 460 pt** (contenu), centrée à la première ouverture.
  - Largeur : 20 pt de marge, groupes de 520 pt, 16 pt de marge interne. Colonne des libellés 180 pt, écart 12 pt, colonne des contrôles 296 pt (menus locaux de 240 pt et contrôle « Raccourci » de 160 pt, alignés à droite ; message du raccourci aligné à gauche de cette colonne).
  - Langue la plus longue (allemand, +30 %) : le plus long libellé de ligne (« Langue de dictée », 16 caractères, +30 % = 21, environ 145 pt) tient dans 180 pt ; le plus long nom de langue attendu (« English (United States) », 23 caractères, environ 165 pt + 24 pt de flèches) tient dans 240 pt ; un nom plus long est tronqué au milieu par le menu local, et entier dans la liste ouverte. Case « Lancer à l'ouverture de session » (31 caractères, +30 % = 40, environ 275 pt) : sur toute la largeur de la ligne (488 pt). Messages du raccourci (au plus 55 caractères, +30 % = 72, environ 395 pt en 11 pt) : deux lignes dans la colonne de 296 pt, toujours réservées. Message du lancement (59 caractères, +30 % = 77, environ 420 pt) : une ligne sous la case, dans 468 pt ; deux lignes réservées par sécurité.
  - Hauteur : 20 + groupe raccourci (40 + 30 + 36 + 8 = 114) + 16 + groupe langue et micro (2 × 40 = 80) + 16 + groupe sons et démarrage (40 + 40 + 30 = 110) + 16 + groupe accueil (48) + 20 = 440 pt, arrondie à 460 pt (marge pour la pseudo-traduction +30 %). Les zones de message sont toujours réservées : un message n'agrandit jamais la fenêtre.
- États :
  - Valeurs par défaut (`reglages.appliquer.valeurs-par-defaut`) : « ⌘ droite », « Français (France) », « Micro de macOS », bips décochés, lancement décoché.
  - Contrôle « Raccourci » en attente d'un geste : contour d'accent épais, texte « Pressez un raccourci… » **(proposé)** en `secondaryLabelColor`. Un geste accepté le remplace aussitôt et met fin à l'attente ; un geste refusé laisse l'attente et montre le message (`raccourci.refuser-*.reste-en-attente`). Pendant l'attente, le raccourci de dictée ne bascule pas la dictée (`raccourci.choisir.pas-de-bascule-pendant-l-attente`).
  - Raccourci choisi (« ⌃⇧D », « ⇧F5 »…), sans message.
  - Chacun des quatre messages de refus sous le contrôle « Raccourci ».
  - Liste des langues ouverte ; liste des micros ouverte ; micro choisi débranché.
  - Échec du lancement à l'ouverture de session.
  - Bips et lancement cochés.
  - Vide, chargement : sans objet (les listes sont lues à l'ouverture). Désactivé : aucun contrôle n'est désactivé pendant une dictée (la langue changée ne vaut que pour la suivante, `reglages.choisir-la-langue-de-dictee.pendant-la-dictee`).
- Clavier et accessibilité :
  - Ordre de tabulation : contrôle « Raccourci », « Rétablir le raccourci par défaut », « Langue de dictée », « Micro », case des bips, case « Lancer à l'ouverture de session », « Ouvrir l'accueil ».
  - Contrôle « Raccourci » : nom accessible « Raccourci », valeur = le raccourci affiché (« ⌘ droite »), rôle de bouton ; Espace ou clic le met en attente. Le message sous lui est relié (description d'accessibilité) et annoncé par VoiceOver à son apparition.
  - En attente, toutes les touches sont des gestes (Tab, Échap compris) : au clavier, on n'en sort qu'en choisissant un raccourci accepté ; un clic ailleurs dans les Réglages, un second clic sur le contrôle ou la fermeture des Réglages annule l'attente sans changer le raccourci (`raccourci.annuler-l-attente`).
  - Noms accessibles uniques : « Raccourci », « Rétablir le raccourci par défaut », « Langue de dictée », « Micro », « Bips au début et à la fin de la dictée », « Lancer à l'ouverture de session », « Ouvrir l'accueil ».
  - Cibles : au moins 24 × 24 pt (cases à cocher cliquables sur tout leur libellé).
  - Focus visible standard d'AppKit (anneau d'accent).
- Textes : catalogue de traduction ; « (débranché) » est une phrase complète paramétrée (« %@ (débranché) »), pas une concaténation libre.
- Asynchrone : un double clic sur « Ouvrir l'accueil » n'ouvre qu'un accueil ; l'inscription au lancement à l'ouverture de session qui répond tard après la fermeture des Réglages applique quand même l'état réel de la case au prochain affichage ; un micro débranché pendant que la liste est ouverte apparaît à la prochaine ouverture de la liste **(proposé)**.

## Règles appliquées

- Loi de Jakob et consistance externe : composants AppKit standard, patron des Réglages système de macOS 26 (groupes arrondis, libellé à gauche, contrôle à droite), enregistreur de raccourci comme dans Clavier › Raccourcis.
- Loi de Hick : menu de trois éléments ; Réglages en une page de sept contrôles, sans onglets.
- Proximité et espace blanc : un groupe par sujet ; chaque message sous le contrôle qui l'a causé.
- Hiérarchie typographique : titre 20 pt seulement dans l'accueil ; corps 13 pt ; messages 11 pt.
- Contraste et couleur : couleurs système, texte d'au moins 4,5:1 ; aucune information par la couleur seule (forme de l'icône, pastilles ✓ et !, phrases d'état, présence du voyant).
- Loi de Fitts : cibles d'au moins 24 × 24 pt.
- Architecture de l'interface : taille fixe des Réglages et de l'accueil, calculée sur l'allemand +30 % ; zones de message et de conclusion à hauteur réservée ; pictogrammes à taille explicite ; noms accessibles uniques ; textes au catalogue, sans concaténation.
- Ontologie : `panneau-d-ecoute.sans-focus` (panneau non activant, rien de cliquable).

## Points tranchés (validés le 07/12/2026)

1. Les textes marqués **(proposé)** sont adoptés tels qu'ils figurent dans les maquettes.
2. Le contrôle « Raccourci » en attente d'un geste : un clic ailleurs dans les Réglages, ou un second clic sur le contrôle, annule l'attente sans changer le raccourci de dictée.
3. Panneau d'écoute pendant le démarrage : barres du niveau à plat, sans voyant.
4. Accueil : le bouton d'une autorisation accordée disparaît ; l'accueil reste ouvert quand tout est prêt.
5. Icône : micro au contour au repos, micro plein avec ondes pendant une dictée. Langues de dictée listées par ordre alphabétique de leur nom affiché.

<!-- Ancienne liste des points ouverts, conservée pour mémoire -->
## Points ouverts au moment de la proposition

1. **Textes absents des specs** : titre de la fenêtre et de l'accueil, libellés des trois boutons de l'accueil, libellés « Langue de dictée », « Micro » et de la case des bips, texte du contrôle « Raccourci » en attente, phrase d'aide près de « Ouvrir l'accueil ». Les maquettes montrent des propositions.
2. **Sortir de l'attente du contrôle « Raccourci »** : Échap et Tab sont des gestes refusés, et ⌘W serait accepté comme raccourci au lieu de fermer la fenêtre. Seul le bouton de fermeture permet de sortir sans choisir. Un clic ailleurs dans les Réglages, ou un second clic sur le contrôle, doit-il annuler l'attente ?
3. **Panneau d'écoute pendant le démarrage** (avant le premier événement du moteur, jusqu'à 10 s) : il apparaît (`dictee.demarrer.raccourci`) mais son contenu n'est pas défini. Proposé : barres à plat, sans voyant.
4. **Accueil** : bouton d'une autorisation accordée (masqué, proposé) ; l'accueil se ferme-t-il seul quand tout est prêt, ou reste-t-il ouvert (proposé : reste ouvert, l'utilisateur le ferme) ; formes « Micro : non accordée. … » et « Accessibilité : accordée. … » déduites du modèle de la spec.
5. **Dessin de l'icône de la barre des menus** (micro au contour au repos, micro plein avec ondes pendant une dictée) et **ordre de la liste des langues de dictée** (proposé : alphabétique selon le nom affiché) : à valider.
