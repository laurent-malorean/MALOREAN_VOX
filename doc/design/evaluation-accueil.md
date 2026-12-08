# Évaluation de l'Accueil (fonction livrée)

Rédigée par le designer le 08/12/2026. Fonction évaluée : la fenêtre « Accueil » telle que décrite par la spécification validée, le plan d'interface du changement `accueil`, les maquettes validées et le code d'interface livré.

## Méthode et limites

- Lecture de la spécification, du plan d'interface, des maquettes, du code de la fenêtre et des textes des six langues. L'application n'a pas été lancée : aucune capture, aucun passage VoiceOver, aucune mesure à l'écran.
- Les hauteurs citées sont **calculées** à partir des constantes de la fenêtre (marges, hauteur de ligne de 16 pt, boutons de 24 pt) et de la largeur estimée à 6,8 pt par caractère en 13 pt. Elles ne sont pas mesurées sur le dessin réel. Les points qui dépendent du comportement réel de macOS sont marqués « à vérifier à l'écran ».
- Critère de réussite de la spécification, pris comme étalon : « Un nouvel utilisateur dicte son premier texte en suivant l'accueil, sans autre aide. »
- Précision sur le périmètre : le menu de l'icône ne contient pas « Ouvrir l'accueil ». Ce choix est dans les Réglages. L'accueil s'ouvre aussi au lancement et quand on demande une dictée alors qu'une autorisation manque (raccourci ou « Démarrer la dictée »).

## 1. Ce qui marche

- Le parcours est court et lisible : deux autorisations, un bouton chacune, un état écrit avec le mot « accordée » ou « non accordée » et une pastille de forme différente. L'état ne passe jamais par la couleur seule.
- Chaque autorisation dit à quoi elle sert, ce qui prépare l'utilisateur à la fenêtre de macOS qui suit.
- Aucun bouton par défaut et aucun focus à l'ouverture : un Retour machinal ne déclenche rien. Choix prudent et cohérent avec le risque d'ouvrir les Réglages système par erreur.
- Mise à jour toute seule en 2 s au plus, sans relancer l'application ; l'accueil ne vole ni le focus ni le premier plan quand il se met à jour.
- Gabarit repris des Réglages (groupe arrondi, grille, pictogramme d'avertissement) : cohérence interne. Composants AppKit standard : cohérence avec macOS.
- Taille fixe calculée sur le pire cas (langue la plus longue, +30 %, nouvelle version visible) : rien de tronqué, rien qui saute quand une ligne change. La conclusion garde sa place.
- Accessibilité soignée : noms uniques, ordre de lecture, annonces VoiceOver à chaque changement d'état, pastilles cachées (la phrase porte l'état), cibles de 24 pt au moins.
- Six langues, termes de macOS, raccourci écrit comme dans les Réglages.

## 2. Problèmes constatés, par gravité

### Bloquants pour l'utilisateur (le critère de réussite n'est pas tenu)

- **B1. La conclusion ne dit pas comment dicter.** Endroit : dernière étape, « Tout est prêt : tapotez ⌘ droite pour dicter. ».
  - Rien n'explique qu'il faut d'abord placer le curseur dans un champ de texte d'une autre application.
  - Rien n'explique que le texte ne s'écrit qu'au **second** tapotement (l'arrêt), ou après 30 s de silence. Un utilisateur qui parle puis attend verra l'écran rester vide et croira à une panne.
  - « Tapotez » peut se lire comme « tapotez plusieurs fois ».
  - Rien n'indique quelle touche est « ⌘ droite » (la touche Commande de droite).
  - Lois : consistance externe et loi de Jakob (un guide de premier lancement montre le premier geste utile), hiérarchie typographique (l'information la plus utile est une ligne de 13 pt à peine distincte des autres), proximité.
- **B2. L'étape Accessibilité n'a ni consigne ni chemin de retour.** Endroit : clic sur « Ouvrir les réglages d'accessibilité », puis page des Réglages système, puis retour.
  - L'accueil ouvre la page mais ne dit pas quoi y faire (« activez MALOREAN_VOX dans la liste »). Seul le cas « Nouvelle version » a une consigne.
  - L'application n'a pas d'icône dans le Dock ni dans ⌘ Tab. Les Réglages système passent devant ; l'accueil, de taille voisine et centré, est vraisemblablement recouvert (à vérifier à l'écran). Quand l'accord arrive, l'accueil se met à jour **derrière**, volontairement sans passer devant : l'utilisateur ne voit aucun signe que ça a marché.
  - Pour retrouver la fenêtre, il faut passer par l'icône de la barre des menus puis « Réglages… » puis « Ouvrir l'accueil », ou « Démarrer la dictée » : rien ne le dit.
  - Lois : visibilité de l'état du système (retour d'information), loi de Jakob, loi de Hick (le chemin de retour demande de deviner).
- **B3. L'application « disparaît » à la fermeture sans le dire.** Endroit : fermeture de la fenêtre après « Tout est prêt ».
  - L'accueil ne mentionne ni la barre des menus, ni l'icône, ni qu'on peut fermer en toute sécurité. Une application sans Dock dont la seule fenêtre se ferme ressemble à une application quittée.

### Gênants

- **G1. Aucune étape n'est mise en avant.** Endroit : ouverture à la première installation. Deux boutons de poids identique, gris. Aucun ne dit « commencez ici ». Loi de contraste (un seul appel à l'action fort par écran) et de Hick. Le retrait du bouton par défaut est justifié, mais il supprime aussi le seul signal visuel d'une action principale.
- **G2. L'état final n'a pas de relief.** Endroit : « Tout est prêt ».
  - La conclusion est en 13 pt demi-gras, alignée à gauche, tout en bas, comme un pied de page. Le titre est centré : rupture d'alignement.
  - Calcul : en français, le groupe finit vers 233 pt du haut du contenu et la conclusion commence à 408 pt : environ 175 pt de vide au milieu. Le moment de réussite est le plus petit élément de la fenêtre et le plus loin du reste. Lois : espace blanc, proximité, hiérarchie typographique.
  - Le même effet existe en première installation : environ 110 pt de vide calculés entre le groupe et la conclusion vide.
- **G3. La promesse de vie privée est absente de l'accueil.** Endroit : ligne du micro. La règle la plus importante du produit (le son ne quitte jamais le Mac) figure dans le texte de la fenêtre de macOS mais pas dans l'accueil, qui est justement l'endroit où l'on décide d'accorder le micro. « Pour entendre votre voix » ne dit pas où va la voix.
- **G4. Micro « refusé » et micro « jamais demandé » ont la même phrase.** Endroit : après un refus dans la fenêtre de macOS. La phrase reste « non accordée » et seul le bouton change (« Ouvrir les réglages du micro »). L'utilisateur ne sait pas pourquoi le bouton a changé, ni ce qu'il doit faire dans la page.
- **G5. Le message « Nouvelle version » donne une consigne, pas une raison, et repose sur une hypothèse non prouvée.** Endroit : encadré dans la ligne Accessibilité.
  - L'utilisateur a déjà accordé l'autorisation et la voit « non accordée » : il se croit trompé. Une demi-phrase de raison (macOS ne reconnaît plus l'ancienne version) évite le doute.
  - Le test plan note que « désactiver puis réactiver suffit » est une hypothèse non prouvée. Si elle est fausse, la consigne affichée ne mène nulle part et aucun texte de secours n'existe. À trancher au test final.
- **G6. Double invitation possible au clic sur « Ouvrir les réglages d'accessibilité ».** Endroit : même clic. macOS peut montrer sa propre demande en plus de la page ouverte. Déjà signalé dans le plan d'interface, jamais vérifié. Sans un mot d'explication, deux invitations pour un clic perdent l'utilisateur.

### Finitions

- **F1. Pictogramme de l'application probablement générique.** Le paquet de l'application ne contient aucun fichier d'icône : la fenêtre affiche l'image d'application de macOS (à vérifier à l'écran). La maquette validée montre un micro blanc sur fond arrondi. Le premier écran porte alors une icône vide au lieu de la marque.
- **F2. Orange pour une étape simplement « à faire ».** Au premier lancement, tout est orange avec un point d'exclamation : le ton est celui d'un problème alors que rien n'est cassé. Le même orange sert au vrai cas d'alerte (nouvelle version). Loi de la théorie des couleurs : réserver l'avertissement à l'avertissement. Corriger demanderait de distinguer « à faire » de « refusé » dans l'état, donc un changement de spécification.
- **F3. Phrases mêlant état et raison.** « Micro : non accordée. Pour entendre votre voix. » met l'état et le but dans une même ligne de même graisse. Un nom de ligne en gras (« Micro », « Accessibilité ») suivi de l'état puis du but en texte courant se lit plus vite. La phrase complète reste la valeur lue par l'accessibilité.
- **F4. Contraste des pastilles.** Le vert et l'orange système sur le fond du groupe sont sous 3:1 en apparence claire (calcul d'après les valeurs courantes de macOS, non mesuré). Sans conséquence grave puisque le mot et la forme portent l'état, mais à mesurer.
- **F5. Fenêtre dimensionnée pour le pire cas.** Voir G2 : dans les états courants, un tiers de la hauteur est vide. Choix assumé par la règle de taille fixe ; il devient un défaut seulement parce que le vide n'est pas utilisé.
- **F6. Traductions de « tapotez » à relire** (« kurz drücken », « pulsa brevemente », « premi brevemente », « pressione rapidamente ») : déjà signalé, toujours ouvert.
- **F7. Bouton « Ouvrir l'accueil » des Réglages avec une aide « Autorisations micro et accessibilité » :** après la révision ci-dessous, l'accueil sert aussi de mode d'emploi. L'aide pourrait le dire (« Autorisations et mode d'emploi »). Finition, sans urgence.

## 3. Améliorations proposées, par priorité

Rappel du cadre : les textes exacts de la spécification sont testés mot pour mot. Toute amélioration de texte passe donc par `/change` (réécriture de critères), pas par une retouche isolée.

### Amélioration 1 (la plus utile) : écrire le mode d'emploi là où l'utilisateur en a besoin

Reste dans les patrons existants : mêmes composants (libellés, groupe, conclusion), mêmes couleurs. Ajoute des textes et agrandit la zone de conclusion ; aucun composant nouveau, aucune navigation nouvelle.

Corrige B1, B2 (consigne), B3, G3, G4, G6.

Croquis de la fenêtre révisée, première installation (560 × 460 pt, taille inchangée) :

```
┌─ Accueil ────────────────────────────────────────────────┐
│                       [ icône 64 ]                         │
│              Bienvenue dans MALOREAN_VOX                   │
│ ┌────────────────────────────────────────────────────────┐ │
│ │ ● Micro : non accordée. Pour entendre votre voix.      │ │
│ │   Le son ne quitte jamais ce Mac.                      │ │
│ │   [ Autoriser le micro ]                               │ │
│ │ ────────────────────────────────────────────────────── │ │
│ │ ● Accessibilité : non accordée. Pour écrire le texte   │ │
│ │   et reconnaître le raccourci de dictée dans les       │ │
│ │   autres applications.                                 │ │
│ │   Dans la page qui s'ouvre, activez MALOREAN_VOX.      │ │
│ │   [ Ouvrir les réglages d'accessibilité ]              │ │
│ └────────────────────────────────────────────────────────┘ │
│                                                            │
│                  (zone réservée, vide)                     │
└────────────────────────────────────────────────────────────┘
```

Croquis, tout est prêt (raccourci par défaut) :

```
┌─ Accueil ────────────────────────────────────────────────┐
│                       [ icône 64 ]                         │
│              Bienvenue dans MALOREAN_VOX                   │
│ ┌────────────────────────────────────────────────────────┐ │
│ │ ✓ Micro : accordée. Pour entendre votre voix.          │ │
│ │   Le son ne quitte jamais ce Mac.                      │ │
│ │ ────────────────────────────────────────────────────── │ │
│ │ ✓ Accessibilité : accordée. Pour écrire le texte et    │ │
│ │   reconnaître le raccourci de dictée dans les autres   │ │
│ │   applications.                                        │ │
│ └────────────────────────────────────────────────────────┘ │
│  Tout est prêt.                                            │
│  1. Placez le curseur dans un champ de texte, dans         │
│     n'importe quelle application.                          │
│  2. Tapotez une fois ⌘ droite, puis parlez.                │
│  3. Tapotez de nouveau ⌘ droite : le texte s'écrit         │
│     à l'endroit du curseur.                                │
│  MALOREAN_VOX reste dans la barre des menus : vous         │
│  pouvez fermer cette fenêtre.                              │
└────────────────────────────────────────────────────────────┘
```

Textes proposés (français ; à faire traduire dans les cinq autres langues avec relecture) :

- Phrase du micro, accordée ou non : après la phrase actuelle, une seconde phrase « Le son ne quitte jamais ce Mac. » (même police, même couleur de texte).
- Consigne de la ligne Accessibilité (nouvelle phrase, sous la phrase d'état, au-dessus du bouton, absente quand l'autorisation est accordée) : « Dans la page qui s'ouvre, activez MALOREAN_VOX. »
- Consigne de la ligne Micro quand la demande a été refusée (sous la phrase, au-dessus du bouton « Ouvrir les réglages du micro ») : « Vous avez refusé l'accès. Dans la page qui s'ouvre, activez MALOREAN_VOX. »
- Conclusion, touche seule :
  - « Tout est prêt. »
  - « 1. Placez le curseur dans un champ de texte, dans n'importe quelle application. »
  - « 2. Tapotez une fois ⌘ droite, puis parlez. »
  - « 3. Tapotez de nouveau ⌘ droite : le texte s'écrit à l'endroit du curseur. »
  - « MALOREAN_VOX reste dans la barre des menus : vous pouvez fermer cette fenêtre. »
- Conclusion, touche de fonction ou combinaison : mêmes phrases avec « Pressez F5, puis parlez. » et « Pressez de nouveau F5 : le texte s'écrit à l'endroit du curseur. »
- Anglais, pour illustrer la forme : « All set. », « 1. Put the cursor in a text field, in any app. », « 2. Tap Right ⌘ once, then speak. », « 3. Tap Right ⌘ again: the text is written at the cursor. », « MALOREAN_VOX stays in the menu bar: you can close this window. »

Contraintes de mise en page à chiffrer dans le plan d'interface du changement (non faites ici) :

- Les états sont exclusifs : la conclusion n'existe que quand le groupe est à sa hauteur minimale. Le calcul indicatif en français donne environ 175 pt libres en bas de fenêtre dans l'état « Tout est prêt » ; le bloc de conclusion proposé demande, au pire cas (chaque pas sur deux lignes, +30 %), environ 165 pt. Cela tient de justesse, sans agrandir la fenêtre. À mesurer sur le dessin réel, dans les six langues ; si cela ne tient pas, raccourcir le pied de liste avant d'agrandir la fenêtre.
- La zone réservée de la conclusion occupe alors une partie de l'espace que le groupe prend dans l'état le plus chargé. Le plan devra prouver qu'aucun état n'affiche les deux (la vue fournie par le domaine garantit déjà une conclusion vide tant qu'une autorisation manque) et fixer l'ordre de lecture.
- Aucun texte tronqué ; retour à la ligne par mots ; aucune concaténation : chaque pas est une phrase complète du catalogue, le raccourci est un paramètre (comme aujourd'hui).
- VoiceOver : les phrases de consigne sont des textes statiques lus dans l'ordre visuel (phrase, consigne, bouton) ; la liste en trois pas est lue dans l'ordre ; annonce de la conclusion à son apparition (comportement actuel conservé).
- Noms accessibles : chaque pas a un nom distinct (aucun nom vide, aucun doublon).
- Effet sur les critères : les textes exacts de l'état, de la conclusion et la liste lue par l'accessibilité sont à réécrire. Aucun comportement ne change.

### Amélioration 2 : donner un relief à l'étape en cours et à la réussite

Reste dans les patrons existants (jetons de couleur déjà listés : couleur d'accent du système, vert du système, texte principal). À confirmer par l'humain par prudence : la variante « bouton accentué sans être le bouton par défaut » est un état de composant que l'application n'a pas encore.

Corrige G1, G2 (partiellement), F5.

- Un seul bouton accentué à la fois : celui de la première autorisation manquante dans l'ordre micro puis accessibilité (en « Nouvelle version », celui de l'accessibilité). L'accent est visuel seulement ; le bouton **n'est pas** le bouton par défaut : Retour et Espace sans focus ne font toujours rien, la règle actuelle est conservée.
- Conclusion : le titre « Tout est prêt. » passe en 15 pt demi-gras précédé d'une coche verte de 16 pt (même pictogramme que la pastille « accordée »), aligné à gauche comme les lignes du groupe. Les pas restent en 13 pt.
- Le titre de la fenêtre reste centré ; c'est l'alignement à gauche de tout le contenu sous l'en-tête qui assure la continuité.

Croquis (zone de conclusion, tout est prêt) :

```
│  ✓ Tout est prêt.                    ← 15 pt demi-gras, coche verte
│    1. Placez le curseur dans un champ de texte…
│    2. Tapotez une fois ⌘ droite, puis parlez.
│    3. Tapotez de nouveau ⌘ droite : le texte s'écrit…
│    MALOREAN_VOX reste dans la barre des menus…
```

Vérifications demandées au plan d'interface : contraste de l'accent sous le texte du bouton en clair, sombre, contraste augmenté ; le bouton accentué reste distinguable sans la couleur (forme, libellé, anneau de focus).

### Amélioration 3 : ⚠ À valider par l'humain : ramener l'accueil devant quand l'accessibilité vient d'être accordée

Change un comportement validé : la décision « une mise à jour ne fait jamais passer l'accueil au premier plan » (choix du QA, `accueil.suivre.mise-a-jour-sans-premier-plan`). C'est un nouveau geste de navigation d'une fenêtre, donc réservé à l'humain.

Corrige B2 (retour d'information).

- Comportement proposé : au moment précis où la seconde autorisation devient accordée **et** que l'accueil est ouvert mais recouvert, l'accueil repasse devant une seule fois, sans prendre le focus clavier d'un champ de texte.
- Alternative moins intrusive, à comparer : ne rien ramener, mais afficher dans la ligne Accessibilité la consigne de retour : « Cette fenêtre se met à jour toute seule. Pour la retrouver : icône de la barre des menus, Réglages…, Ouvrir l'accueil. » (long, trois étapes, peu élégant).
- Risque à peser : voler le premier plan à l'application où l'utilisateur voulait dicter. À l'instant du retour des Réglages système, l'utilisateur n'est pas dans un champ de texte d'une autre application, donc le risque est faible ; à confirmer.
- Choix à faire : ramener devant, afficher la consigne, ou ne rien changer.

### Amélioration 4 : ⚠ À valider par l'humain : un champ d'essai dans l'accueil

Nouvelle étape de parcours, et un composant des Réglages (le champ « Essai de la dictée ») réutilisé dans un nouvel endroit. Change aussi un invariant testé : l'accueil n'a aucun champ de texte et jette les frappes de l'écriture.

- Proposition : dans l'état « Tout est prêt », un champ d'une ligne « Essayez ici » sous les pas, qui reçoit le premier texte dicté.
- Gain : l'utilisateur voit son premier texte s'écrire sans quitter la fenêtre ; le pas 1 (« placez le curseur… ») devient « Cliquez dans le champ ci-dessous ». C'est la meilleure façon de tenir le critère de réussite.
- Coûts : hauteur supplémentaire d'environ 32 pt (tient seulement si les pas sont raccourcis), critères à réécrire, comportement du champ (vider à la fermeture, ne jamais enregistrer) à reprendre des Réglages.
- À décider seulement après l'amélioration 1 : si les pas écrits suffisent à un premier usage réussi au test final, ce champ est inutile.

### Améliorations de finition (dans les patrons existants, à regrouper dans un même changement)

- Icône d'application : fournir le fichier d'icône (F1). Dépend de la marque ; le dessin est une décision de l'humain.
- Message « Nouvelle version » : ajouter la raison en une demi-phrase, par exemple « Nouvelle version : macOS ne reconnaît plus l'autorisation. Désactivez puis réactivez MALOREAN_VOX dans Accessibilité. ». Prévoir une phrase de secours si l'hypothèse « désactiver puis réactiver suffit » est fausse au test final (par exemple « Sinon, retirez MALOREAN_VOX de la liste avec le bouton moins, puis ajoutez-le de nouveau. »). Cette phrase de secours n'est pas validée : elle ne doit être écrite qu'après l'essai réel.
- Si macOS montre sa demande en plus de la page (G6), l'écrire : « macOS peut vous demander une confirmation : choisissez « Ouvrir les Réglages Système ». » Seulement après l'essai de première installation réelle.
- Nom de ligne en gras (F3) : « Micro », « Accessibilité » suivi de l'état. Même texte lu par l'accessibilité ; mise en forme seule.
- Ton de la pastille « à faire » (F2) : demande de distinguer « à faire » de « refusé » dans l'état de la vue. Proposition : cercle vide en texte secondaire pour « à faire », orange réservé à « refusé » et « Nouvelle version ». Changement de spécification ; à regrouper avec l'amélioration 1.
- Aide du bouton « Ouvrir l'accueil » des Réglages : « Autorisations et mode d'emploi ».

## Récapitulatif des décisions

- Dans les patrons existants (l'agent peut décider, via `/change`) : amélioration 1, amélioration 2 (à confirmer pour la variante de bouton), finitions.
- ⚠ À valider par l'humain : amélioration 3 (accueil ramené devant), amélioration 4 (champ d'essai), tout nouveau patron ou nouveau geste qui en découlerait, dessin de l'icône d'application.
- Aucun raccourci clavier nouveau n'est proposé.

## Références

- Spécification : `doc/specs/accueil-et-reglages.md` (exigences `accueil.*`, `reglages.rouvrir-l-accueil.*`, `interface.parler-la-langue-du-mac.*`, critère de succès de l'accueil).
- Plan d'interface livré : `doc/changes/accueil/ui-plan.md` ; écrans validés : `doc/design/ecrans.md` ; maquettes : `doc/design/maquettes.html`.
- Lois et architecture : `doc/toolbox/design/ux-ui/law-of-ui.md`, `doc/toolbox/design/ux-ui/ui-architecture.md`.
