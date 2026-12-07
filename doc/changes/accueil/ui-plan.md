# Plan d'interface — accueil

Rédigé par le designer le 07/12/2026, droit de trancher les détails donné par l'utilisateur (proposition du changement). Base : plan validé des écrans de la V1 (`doc/design/ecrans.md`, composant « 4. Accueil », points tranchés 1 et 4) et maquettes validées (`doc/design/maquettes.html`), plan d'interface des Réglages (`doc/changes/reglages/ui-plan.md`) pour la continuité : couleurs de texte, groupes arrondis, zones de message, ordre des modificateurs ⌃⌥⇧⌘, libellé « Ouvrir l'accueil ». Ce plan précise la fenêtre « Accueil » ; il ne change ni l'icône, ni le menu, ni le panneau d'écoute, ni la mise en page des Réglages.

## Écrans et composants touchés

- Fenêtre « Accueil » : construite par ce changement (une seule instance, créée à la première ouverture, cachée à la fermeture).
- En-tête : pictogramme de l'application et titre « Bienvenue dans MALOREAN_VOX ».
- Groupe des autorisations : ligne du micro, séparateur, ligne de l'accessibilité. Chaque ligne : pastille d'état, phrase d'état, bouton (un seul, dont le libellé suit l'état).
- Encadré « Nouvelle version », dans la ligne de l'accessibilité.
- Ligne de conclusion, à hauteur réservée.
- Bouton « Ouvrir l'accueil » des Réglages : libellé inchangé, seulement vérifié avec le titre de la fenêtre dans les six langues.

## Patrons et composants réutilisés

- Patron suivi : fenêtre de macOS 26 en groupes arrondis, telle que validée dans `ecrans.md` (loi de Jakob), même patron que les Réglages. Aucun nouveau patron, aucune nouvelle palette, navigation ou geste, aucun raccourci nouveau.
- Composants AppKit standard : `NSWindow` (titre, bouton de fermeture ; réduction et agrandissement désactivés ; taille fixe), `NSImageView` (pictogramme de l'application, symboles SF), `NSTextField` en libellé (retour à la ligne par mots), `NSButton` poussoir, `NSBox` personnalisé pour le groupe (coins de 10 pt, comme les Réglages) et pour l'encadré (coins de 8 pt).
- Repris des Réglages, sans changement : groupe arrondi (`quaternarySystemFill`, bord `separatorColor`) ; pictogramme d'avertissement `exclamationmark.triangle.fill` de 12 × 12 pt en `systemOrange` suivi d'un texte en `labelColor` (zones de message) ; mise en forme du raccourci de dictée (`shortcut_label`, ordre ⌃⌥⇧⌘, « ⌘ droite », « Right ⌘ ») ; aucun bouton par défaut ; aucun focus à l'ouverture ; ⌘W ferme.
- Écarts à la maquette validée, tous de dimension ou de contraste, sans nouveau patron :
  - Grille horizontale alignée sur celle des Réglages (marge interne du groupe 16 pt au lieu de 12 pt) : colonne de texte de 460 pt au lieu de 448 pt (la maquette comptait 448 pt par une erreur d'addition : 560 − 40 − 16 − 12 − 24 = 468). Raison : loi de consistance entre les deux fenêtres.
  - Hauteur des boutons : 24 pt (taille standard des boutons de macOS 26, comme dans les Réglages) au lieu de 28 pt ; hauteur de ligne du texte de 13 pt : 16 pt au lieu de 18 pt. Le gain sert à réserver deux lignes à la conclusion (voir « Taille et place »).
  - Conclusion sur deux lignes réservées au lieu d'une : « ⌃⌥⇧⌘F5 » et la phrase portugaise la plus longue, allongées de 30 %, dépassent une ligne de 520 pt.
  - Encadré « Nouvelle version » : texte en `labelColor` précédé du pictogramme d'avertissement en `systemOrange`, comme les messages des Réglages. Raison : un texte orange sur fond clair est sous 4,5:1.
- Fondations (tokens sémantiques, jamais de couleur brute) : `windowBackgroundColor` (fond), `quaternarySystemFill` et `separatorColor` (groupe et séparateur), `controlBackgroundColor` (fond de l'encadré), `labelColor` (tout texte), `systemGreen` (pastille « accordée »), `systemOrange` (pastille « non accordée » et pictogramme de l'encadré), `keyboardFocusIndicatorColor` (anneau de focus standard). Police système : 20 pt gras (titre), 13 pt (phrases, boutons, encadré), 13 pt demi-gras (conclusion). Espacements : multiples de 4 pt. Clair, sombre, contraste augmenté et transparence réduite suivent le système.

## Fenêtre « Accueil »

### Contenu attendu

De haut en bas :

1. En-tête centré : pictogramme de l'application (64 × 64 pt), titre « Bienvenue dans MALOREAN_VOX » (une ligne).
2. Groupe des autorisations, deux lignes séparées par un trait :
   - Ligne du micro : pastille, phrase d'état (« Micro : non accordée. Pour entendre votre voix. », une à deux lignes), bouton « Autoriser le micro » (jamais demandée) ou « Ouvrir les réglages du micro » (refusée), aucun bouton si accordée.
   - Ligne de l'accessibilité : pastille, phrase d'état (« Accessibilité : non accordée. Pour écrire le texte et reconnaître le raccourci de dictée dans les autres applications. », deux à trois lignes), encadré « Nouvelle version : désactivez puis réactivez MALOREAN_VOX dans Accessibilité. » s'il y a lieu (deux lignes), bouton « Ouvrir les réglages d'accessibilité », aucun bouton ni encadré si accordée.
3. Ligne de conclusion : « Tout est prêt : tapotez ⌘ droite pour dicter. » ou « Tout est prêt : pressez F5 pour dicter. » (une à deux lignes), vide tant qu'une autorisation manque.

### Taille et place

- **Taille fixe 560 × 460 pt** (contenu), plus la barre de titre (28 pt) : 488 pt au total. Ni redimensionnable, ni réduite, ni agrandie. C'est la seule largeur supportée (taille fixe) : largeur minimale = largeur maximale.
- Plus petit écran visé (celui des Réglages) : 1024 × 640 pt, zone utile de 616 pt sous la barre des menus : 488 pt tiennent. Plus grand écran : la fenêtre garde sa taille.
- Place : centrée sur l'écran qui a le focus clavier à la première ouverture ; ensuite la fenêtre garde la place où l'utilisateur l'a laissée (même instance, cachée à la fermeture). Niveau de fenêtre normal (pas flottante).
- Grille horizontale (comme les Réglages) : marge de 20 pt, groupe de 520 pt, marge interne de 16 pt, largeur utile 488 pt ; pastille de 16 pt, écart de 12 pt ; **colonne de texte de 460 pt**, qui porte la phrase, l'encadré et le bouton (bouton aligné à gauche sur la phrase, largeur au libellé). Encadré : 460 pt de large, marge interne 8 pt, pictogramme 12 pt, écart 4 pt : texte sur 428 pt. En-tête et conclusion : 520 pt, alignés sur les bords du groupe ; titre centré, conclusion alignée à gauche.
- Hauteurs, pire cas (micro jamais demandé avec bouton, accessibilité non accordée avec encadré et bouton, langue la plus longue +30 %) :
  - marge haute 20
  - en-tête 100 : pictogramme 64, écart 12, titre 24
  - écart 16
  - groupe 249 :
    - ligne du micro 88 : 12 + phrase de 2 lignes (32) + 8 + bouton 24 + 12
    - séparateur 1
    - ligne de l'accessibilité 160 : 12 + phrase de 3 lignes (48) + 8 + encadré 48 (8 + 2 lignes de 16 + 8) + 8 + bouton 24 + 12
  - écart 16
  - conclusion 32 (deux lignes de 16, réservées)
  - marge basse 20
  - total 453 pt, arrondi à 460 pt (7 pt de jeu, à vérifier sur le dessin réel).
- Ancrage : l'en-tête et le groupe sont ancrés en haut, la conclusion en bas de la fenêtre. Quand une autorisation devient accordée, seule sa ligne raccourcit (bouton et encadré retirés, phrase plus courte) ; le groupe raccourcit vers le haut, la conclusion ne bouge pas ; l'espace libéré reste entre le groupe et la conclusion. Le bouton de l'accessibilité peut remonter de 32 pt quand le micro devient accordé : sous l'ancienne place il n'y a plus que du vide ou du texte statique, un clic tardif n'y déclenche rien.
- Longueurs mesurées sur les textes (« Textes »), allongées de 30 %, à 6,8 pt par caractère en 13 pt (base des maquettes, à remesurer sur le dessin réel par le test de place des traductions) :
  - Titre : le plus long est le français (28 caractères, +30 % = 37, environ 425 pt en 20 pt gras) : une ligne dans 520 pt. Le titre ne passe jamais sur deux lignes ni n'est tronqué : une traduction qui dépasserait est raccourcie (comme le texte italien des bips dans les Réglages).
  - Phrase du micro : les plus longues sont l'allemand « Mikrofon: nicht erlaubt. Um deine Stimme zu hören. » et l'italien « Microfono: non consentito. Per sentire la tua voce. » (52, +30 % = 68, environ 462 pt) : deux lignes dans 460 pt, réservées dans le calcul.
  - Phrase de l'accessibilité : la plus longue est le français « Accessibilité : non accordée. … » (119, +30 % = 155, environ 1 054 pt) : trois lignes dans 460 pt (1 380 pt).
  - Encadré : le plus long est l'allemand (82, +30 % = 107, environ 728 pt) : deux lignes dans 428 pt (856 pt).
  - Boutons : le plus long est l'allemand « Bedienungshilfen-Einstellungen öffnen » (37, +30 % = 48, environ 326 pt + 24 pt de marges = 350 pt) : une ligne dans 460 pt.
  - Conclusion avec « ⌃⌥⇧⌘F5 » : allemand « Alles bereit: ⌃⌥⇧⌘F5 drücken, um zu diktieren. » (47, +30 % = 61, environ 440 pt en demi-gras) : une ligne. Conclusion la plus longue, touche seule : portugais « Tudo pronto: pressione rapidamente ⌘ direita para ditar. » (56, +30 % = 73, environ 520 pt en demi-gras) : deux lignes réservées dans 520 pt. Le raccourci est une notation sans espace interne (« ⌃⌥⇧⌘F5 ») ou à une espace (« ⌘ direita ») ; on ne coupe jamais à l'intérieur : la phrase coupe avant ou après lui.
- Aucun texte de l'accueil n'est jamais tronqué : retour à la ligne par mots partout ; aucun élément hors de la fenêtre.

### États de la fenêtre

Les états sont ceux de la vue renvoyée par le cas d'usage ; la fenêtre ne déduit rien (architecture de l'interface, règle 7).

- Première installation : micro « non accordée » + « Autoriser le micro » ; accessibilité « non accordée » + « Ouvrir les réglages d'accessibilité » ; pas d'encadré ; conclusion vide.
- Micro refusé : micro « non accordée » + « Ouvrir les réglages du micro ».
- Une accordée : ligne accordée sans bouton (pastille ✓), l'autre avec son bouton ; conclusion vide.
- Nouvelle version : encadré visible dans la ligne de l'accessibilité, au-dessus du bouton ; retiré dès l'accord.
- Tout est prêt : deux lignes accordées, sans bouton ; conclusion visible. Aussi dès l'ouverture si tout est déjà accordé. L'accueil reste ouvert (point tranché 4).
- Vide : sans objet (il y a toujours deux lignes) ; la conclusion vide garde sa place, rien n'y est dessiné.
- Erreur : aucun message d'erreur. Une page des Réglages système qui ne s'ouvre pas laisse l'accueil inchangé (`accueil.guider.ouverture-des-reglages-systeme-en-echec`) ; une écriture de « déjà autorisé » refusée ne montre rien (`retenir-fichier-verrouille`).
- Chargement : aucun indicateur. La vue est calculée avant l'ouverture (une lecture de l'état de macOS, de l'ordre de la microseconde) ; la fenêtre s'ouvre déjà remplie. Une demande d'accès au micro en attente de réponse ne change rien à l'écran (`demande-micro-sans-reponse`).
- Désactivé : aucun bouton n'est jamais désactivé, même pendant une demande d'accès au micro en attente : un clic de trop est ignoré par le cas d'usage, pas par la fenêtre.
- Mise à jour (en 2 s au plus, sans action de l'utilisateur) : seule la ligne concernée et la conclusion changent ; la fenêtre ne se déplace pas, ne passe pas au premier plan d'elle-même et ne prend pas le focus. Fenêtre fermée : rien n'est montré ni rouvert ; la réouverture montre l'état du moment.

### Ouverture et premier plan

- Toute ouverture (au lancement, après une demande de dictée refusée, depuis « Ouvrir l'accueil » des Réglages) fait passer MALOREAN_VOX au premier plan et met la fenêtre « Accueil » devant, devant les Réglages s'ils sont ouverts. Raison : application accessoire sans icône dans le Dock ; une fenêtre ouverte derrière l'application active serait introuvable, et macOS ne montre sa demande d'accès au micro qu'à une application active (plan technique, « Risques »).
- Déjà ouverte : la même fenêtre est ramenée devant, à sa place, avec la vue du moment ; aucune seconde fenêtre.
- Focus à l'ouverture et à chaque réouverture : aucun (premier répondant : la fenêtre). Aucun bouton par défaut. Un Retour ou un Espace machinal ne déclenche rien (`accueil.guider.sans-bouton-par-defaut`).
- Pendant une dictée : l'ouverture ne l'arrête pas ; une frappe tapée par l'application n'actionne aucun bouton (plan technique), rien de visible.

### Fermeture

- Bouton de fermeture ou ⌘W. Aucun bouton « Fermer » ou « Terminé » dans le contenu (patron des fenêtres de réglages, comme les Réglages ; loi de Hick). Pas d'Échap pour fermer (même règle que les Réglages).
- La fermeture n'arrête pas le suivi des autorisations (plan technique) ; rien n'est montré pour cela.

## Pour chaque composant

### En-tête : pictogramme et titre

- Contenu attendu : le pictogramme de l'application ; le titre, une ligne courte (24 à 28 caractères), avec MALOREAN_VOX non traduit.
- Taille et place : pictogramme 64 × 64 pt (taille explicite), centré ; titre centré sur 520 pt, 20 pt gras, `labelColor`, une ligne de 24 pt.
- États : fixe.
- Clavier et accessibilité : pictogramme caché à l'accessibilité (décoratif). Titre : texte statique, rôle titre (`accessibilityRole` titre de niveau 1), valeur « Bienvenue dans MALOREAN_VOX » ; premier élément lu. Identifiant `vox.accueil.titre`. Hors de la boucle de tabulation.
- Textes : `accueil-titre`.

### Groupe des autorisations

- Contenu attendu : deux lignes, toujours micro puis accessibilité.
- Taille et place : 520 pt de large, hauteur de ses lignes (de 2 × (12 + 16 + 12) + 1 = 81 pt quand tout est accordé, à 249 pt au pire cas) ; séparateur de 1 pt en `separatorColor`, de la marge interne gauche à la marge interne droite.
- États : fixe ; seule la hauteur suit ses lignes.
- Clavier et accessibilité : le cadre du groupe et le séparateur sont cachés à l'accessibilité (un groupe sans nom ferait un élément au nom vide, `accueil.guider.lu-par-l-accessibilite`) ; leurs enfants sont lus dans l'ordre.

### Pastille d'état (une par ligne)

- Contenu attendu : symbole SF `checkmark.circle.fill` en `systemGreen` (accordée) ou `exclamationmark.circle.fill` en `systemOrange` (non accordée).
- Taille et place : 16 × 16 pt (taille explicite), dans la marge gauche de la colonne de texte, alignée sur le milieu de la première ligne de la phrase.
- États : accordée, non accordée.
- Clavier et accessibilité : cachée à l'accessibilité (la phrase porte l'état). L'état n'est jamais porté par la couleur seule : forme (coche ou point d'exclamation) et mot (« accordée » / « non accordée »).

### Phrase d'état (une par ligne)

- Contenu attendu : une phrase complète du catalogue, choisie parmi quatre ; micro 39 à 52 caractères, accessibilité 93 à 119 caractères.
- Taille et place : colonne de texte de 460 pt, 13 pt, `labelColor`, retour à la ligne par mots, jamais tronquée ; une à deux lignes (micro), deux à trois lignes (accessibilité).
- États : accordée, non accordée. Pas de vide, d'erreur, de chargement ni de désactivé.
- Clavier et accessibilité : texte statique, valeur = la phrase. Identifiants `vox.accueil.micro`, `vox.accueil.accessibilite`. Hors de la boucle de tabulation.
- Annonce VoiceOver : quand la phrase change pendant que la fenêtre est visible, notification d'accessibilité « valeur changée » sur la phrase, et annonce de la nouvelle phrase (`announcementRequested`, priorité moyenne : mise en file, n'interrompt pas). Aucune annonce à l'ouverture (VoiceOver lit déjà la fenêtre), ni fenêtre fermée.

### Bouton de ligne (un par ligne, libellé variable)

- Contenu attendu : libellé d'une ligne, 16 à 37 caractères.
  - Ligne du micro : « Autoriser le micro » (jamais demandée) ou « Ouvrir les réglages du micro » (refusée) ; absent si accordée.
  - Ligne de l'accessibilité : « Ouvrir les réglages d'accessibilité » ; absent si accordée.
- Taille et place : bouton poussoir standard, 24 pt de haut (au moins 24 × 24 pt mesurés sur le dessin réel, sinon `controlSize` grand), largeur au libellé, sous la phrase (et sous l'encadré dans la ligne de l'accessibilité), aligné à gauche sur la colonne de texte.
- **Un seul bouton par ligne** : la ligne du micro a un seul `NSButton`, dont le titre change de « Autoriser le micro » à « Ouvrir les réglages du micro » sans changer d'identifiant (`vox.accueil.micro.bouton`). Raison : une seule place, un seul élément pour l'accessibilité et les tests ; deux boutons superposés dont l'un serait caché risqueraient d'être lus tous les deux. Le clic poste le `WelcomeButton` de la dernière vue montrée. Ligne de l'accessibilité : `vox.accueil.accessibilite.bouton`.
- États :
  - Visible et actif (autorisation non accordée).
  - Libellé changé (micro jamais demandé puis refusé, `accueil.guider.micro-refuse-a-la-demande`) : même place, même largeur au libellé ; le focus éventuel reste sur le bouton ; notification d'accessibilité « titre changé ».
  - Masqué (autorisation accordée) : `isHidden`, hors de la boucle de tabulation et de l'arbre d'accessibilité ; la ligne raccourcit. Si le bouton masqué avait le focus, le focus passe au bouton de l'autre ligne s'il est visible, sinon à la fenêtre (aucun focus) : jamais sur un élément invisible.
  - Désactivé, chargement : jamais (voir « Actions asynchrones »).
- Clavier et accessibilité : Tab selon le réglage « Navigation au clavier » de macOS (usage d'Apple, comme les boutons des Réglages) ; Espace active le bouton qui a le focus. Ordre de tabulation : bouton du micro, puis bouton de l'accessibilité. Jamais bouton par défaut (`keyEquivalent` vide) : Retour n'active rien. Nom accessible = le libellé ; les trois libellés sont différents dans chaque langue et deux au plus sont visibles à la fois. Anneau de focus standard.
- Clic sur « Ouvrir les réglages d'accessibilité » : les Réglages système passent au premier plan sur la page « Confidentialité et sécurité › Accessibilité » ; macOS peut montrer en plus sa propre demande (« MALOREAN_VOX souhaite contrôler cet ordinateur à l'aide des fonctionnalités d'accessibilité »), au-dessus de la page (plan technique : inscription de l'application dans la liste). L'accueil n'en montre rien et n'en dépend pas : quel que soit le bouton choisi dans cette demande, l'état de la ligne suit l'autorisation réelle, vue par le suivi en 2 s au plus. Aucun texte d'aide n'annonce cette demande (aucun critère ne la demande ; texte nouveau non nécessaire : la demande de macOS s'explique seule).
- Clic sur « Autoriser le micro » : macOS montre sa demande d'accès au micro devant l'accueil ; la réponse met la ligne à jour en 2 s au plus.

### Encadré « Nouvelle version »

- Contenu attendu : une phrase, 66 à 82 caractères selon la langue, MALOREAN_VOX non traduit.
- Taille et place : dans la ligne de l'accessibilité, entre la phrase et le bouton, 460 × 48 pt (deux lignes réservées quand il est visible) ; fond `controlBackgroundColor`, bord `separatorColor`, coins 8 pt ; pictogramme `exclamationmark.triangle.fill` 12 × 12 pt en `systemOrange`, écart 4 pt ; texte 13 pt `labelColor`, retour à la ligne par mots, jamais tronqué.
- États : absent (première installation, accessibilité accordée, valeur mal formée) : retiré de la mise en page et de l'arbre d'accessibilité ; visible. Aucun autre état.
- Clavier et accessibilité : texte statique, valeur = le message ; lu entre la phrase de l'accessibilité et son bouton. Pictogramme et cadre cachés à l'accessibilité. Identifiant `vox.accueil.nouvelle-version`. Son retrait à l'accord est couvert par l'annonce de la phrase de l'accessibilité (une seule annonce).

### Ligne de conclusion

- Contenu attendu : une phrase complète, 37 à 56 caractères selon la langue et le raccourci, avec le raccourci de dictée en vigueur mis en forme comme dans le contrôle « Raccourci » des Réglages ; ou rien.
- Taille et place : 520 × 32 pt, toujours réservée, ancrée en bas (marge basse 20 pt) ; 13 pt demi-gras, `labelColor`, alignée à gauche sur le bord du groupe, retour à la ligne par mots, jamais tronquée.
- États :
  - Vide (une autorisation manque) : zone réservée, rien de dessiné, absente de l'arbre d'accessibilité (pas d'élément au nom vide).
  - Remplie : « Tout est prêt : tapotez ⌘ droite pour dicter. » (touche seule) ou « Tout est prêt : pressez F5 pour dicter. » (touche de fonction, combinaison).
  - Raccourci changé dans les Réglages, accueil ouvert : la phrase change sur place, en 2 s au plus.
  - Pas d'erreur, de chargement ni de désactivé.
- Clavier et accessibilité : texte statique, valeur = la phrase, dernier élément lu. Identifiant `vox.accueil.conclusion`. Quand elle apparaît ou change pendant que la fenêtre est visible : annonce de la phrase (priorité moyenne, après celle de la ligne qui a changé). VoiceOver lit les symboles (⌘ « Commande », ⌃ « Contrôle »…).
- Mise en forme du raccourci : celle des Réglages, une seule fonction (`shortcut_label`) : « ⌘ droite » (fr), « Right ⌘ » (en), « ⌘ rechts » (de), « ⌘ derecha » (es), « ⌘ destro » (it), « ⌘ direita » (pt-BR) ; modificateurs dans l'ordre ⌃⌥⇧⌘ (« ⌃⌥⇧⌘F5 »).

## Clavier et accessibilité de la fenêtre

- Fenêtre : titre et nom accessible « Accueil » ; identifiant `vox.accueil`.
- Ordre de lecture : titre, phrase du micro, bouton du micro, phrase de l'accessibilité, encadré « Nouvelle version », bouton de l'accessibilité, conclusion. Les textes seuls se lisent dans l'ordre exigé par `accueil.guider.lu-par-l-accessibilite` (titre, micro, accessibilité, conclusion).
- Ordre de tabulation : bouton du micro, puis bouton de l'accessibilité (boutons visibles seulement). Aucun focus à l'ouverture ; le premier Tab va au premier bouton visible.
- Noms accessibles uniques : « Accueil » (fenêtre), « Bienvenue dans MALOREAN_VOX », les deux phrases (différentes par leur début), le message, la conclusion, et deux boutons au plus, de libellés différents. Aucun élément au nom vide : cadre du groupe, séparateur, pastilles, pictogrammes, cadre de l'encadré et conclusion vide sont cachés à l'accessibilité.
- Identifiants d'accessibilité, **liste finale (8)**, fixes, jamais traduits, ajoutés à la liste des identifiants distincts :
  - `vox.accueil` (fenêtre)
  - `vox.accueil.titre`
  - `vox.accueil.micro` (phrase)
  - `vox.accueil.micro.bouton` (« Autoriser le micro » ou « Ouvrir les réglages du micro »)
  - `vox.accueil.accessibilite` (phrase)
  - `vox.accueil.accessibilite.bouton`
  - `vox.accueil.nouvelle-version`
  - `vox.accueil.conclusion`
- Raccourcis : aucun nouveau. ⌘W ferme (usage standard, déjà validé). Retour, Espace sans focus, Échap : sans effet.
- Focus : jamais remis à zéro par une mise à jour ; remis à « aucun » seulement à l'ouverture et à la réouverture. Un bouton masqué qui avait le focus le passe au bouton visible suivant, sinon à la fenêtre.
- Focus visible : anneau standard d'AppKit (`keyboardFocusIndicatorColor`).
- Cibles : boutons d'au moins 24 pt de haut, séparés d'au moins 24 pt (lignes distinctes, au moins 12 + 12 pt de marge entre eux).
- Contraste : tout texte en `labelColor` sur `windowBackgroundColor`, `quaternarySystemFill` ou `controlBackgroundColor` (au moins 4,5:1 en clair et en sombre). Aucune information par la couleur seule : état par le mot et la forme de la pastille ; encadré par son texte et la forme du pictogramme.

## Textes

Catalogue Fluent de chaque langue (`crates/macos/locales/<langue>/vox.ftl`). **Liste finale : 12 clés.** Aucun texte écrit en dur, aucune phrase construite par concaténation ; chaque texte non vide, sans espace au début ni à la fin ; MALOREAN_VOX tel quel. Termes de macOS dans chaque langue (« Bedienungshilfen », « Accesibilidad », « Accessibilità », « Acessibilidade »). Espaces ordinaires avant le deux-points en français, comme dans la spécification (les critères comparent les phrases exactes ; le deux-points ne peut pas commencer une ligne, il suit toujours le premier mot).

- `accueil-titre-fenetre` — de « Willkommen » ; en « Welcome » ; es « Bienvenida » ; fr « Accueil » ; it « Benvenuto » ; pt-BR « Boas-vindas »
- `accueil-titre` — de « Willkommen bei MALOREAN_VOX » ; en « Welcome to MALOREAN_VOX » ; es « Bienvenido a MALOREAN_VOX » ; fr « Bienvenue dans MALOREAN_VOX » ; it « Benvenuto in MALOREAN_VOX » ; pt-BR « Boas-vindas ao MALOREAN_VOX »
- `accueil-micro-accordee` — de « Mikrofon: erlaubt. Um deine Stimme zu hören. » ; en « Microphone: allowed. To hear your voice. » ; es « Micrófono: permitido. Para oír tu voz. » ; fr « Micro : accordée. Pour entendre votre voix. » ; it « Microfono: consentito. Per sentire la tua voce. » ; pt-BR « Microfone: permitido. Para ouvir sua voz. »
- `accueil-micro-non-accordee` — de « Mikrofon: nicht erlaubt. Um deine Stimme zu hören. » ; en « Microphone: not allowed. To hear your voice. » ; es « Micrófono: no permitido. Para oír tu voz. » ; fr « Micro : non accordée. Pour entendre votre voix. » ; it « Microfono: non consentito. Per sentire la tua voce. » ; pt-BR « Microfone: não permitido. Para ouvir sua voz. »
- `accueil-accessibilite-accordee` — de « Bedienungshilfen: erlaubt. Um den Text zu schreiben und den Diktierkurzbefehl in anderen Apps zu erkennen. » ; en « Accessibility: allowed. To type the text and recognize the dictation shortcut in other apps. » ; es « Accesibilidad: permitida. Para escribir el texto y reconocer el atajo de dictado en otras apps. » ; fr « Accessibilité : accordée. Pour écrire le texte et reconnaître le raccourci de dictée dans les autres applications. » ; it « Accessibilità: consentita. Per scrivere il testo e riconoscere l'abbreviazione di dettatura nelle altre app. » ; pt-BR « Acessibilidade: permitida. Para escrever o texto e reconhecer o atalho de ditado em outros apps. »
- `accueil-accessibilite-non-accordee` — de « Bedienungshilfen: nicht erlaubt. Um den Text zu schreiben und den Diktierkurzbefehl in anderen Apps zu erkennen. » ; en « Accessibility: not allowed. To type the text and recognize the dictation shortcut in other apps. » ; es « Accesibilidad: no permitida. Para escribir el texto y reconocer el atajo de dictado en otras apps. » ; fr « Accessibilité : non accordée. Pour écrire le texte et reconnaître le raccourci de dictée dans les autres applications. » ; it « Accessibilità: non consentita. Per scrivere il testo e riconoscere l'abbreviazione di dettatura nelle altre app. » ; pt-BR « Acessibilidade: não permitida. Para escrever o texto e reconhecer o atalho de ditado em outros apps. »
- `accueil-autoriser-le-micro` — de « Mikrofon erlauben » ; en « Allow Microphone » ; es « Permitir micrófono » ; fr « Autoriser le micro » ; it « Consenti microfono » ; pt-BR « Permitir microfone »
- `accueil-ouvrir-reglages-micro` — de « Mikrofoneinstellungen öffnen » ; en « Open Microphone Settings » ; es « Abrir ajustes del micrófono » ; fr « Ouvrir les réglages du micro » ; it « Apri impostazioni microfono » ; pt-BR « Abrir ajustes do microfone »
- `accueil-ouvrir-reglages-accessibilite` — de « Bedienungshilfen-Einstellungen öffnen » ; en « Open Accessibility Settings » ; es « Abrir ajustes de accesibilidad » ; fr « Ouvrir les réglages d'accessibilité » ; it « Apri impostazioni di accessibilità » ; pt-BR « Abrir ajustes de acessibilidade »
- `accueil-nouvelle-version` — de « Neue Version: MALOREAN_VOX in Bedienungshilfen deaktivieren und wieder aktivieren. » ; en « New version: turn MALOREAN_VOX off and then on again in Accessibility. » ; es « Nueva versión: desactiva y vuelve a activar MALOREAN_VOX en Accesibilidad. » ; fr « Nouvelle version : désactivez puis réactivez MALOREAN_VOX dans Accessibilité. » ; it « Nuova versione: disattiva e riattiva MALOREAN_VOX in Accessibilità. » ; pt-BR « Nova versão: desative e reative o MALOREAN_VOX em Acessibilidade. »
- `accueil-conclusion-tapotez` (paramètre `$raccourci`, rempli par `shortcut_label`) — de « Alles bereit: { $raccourci } kurz drücken, um zu diktieren. » ; en « All set: tap { $raccourci } to dictate. » ; es « Todo listo: pulsa brevemente { $raccourci } para dictar. » ; fr « Tout est prêt : tapotez { $raccourci } pour dicter. » ; it « Tutto pronto: premi brevemente { $raccourci } per dettare. » ; pt-BR « Tudo pronto: pressione rapidamente { $raccourci } para ditar. »
- `accueil-conclusion-pressez` (paramètre `$raccourci`) — de « Alles bereit: { $raccourci } drücken, um zu diktieren. » ; en « All set: press { $raccourci } to dictate. » ; es « Todo listo: pulsa { $raccourci } para dictar. » ; fr « Tout est prêt : pressez { $raccourci } pour dicter. » ; it « Tutto pronto: premi { $raccourci } per dettare. » ; pt-BR « Tudo pronto: pressione { $raccourci } para ditar. »

Alignement avec le bouton « Ouvrir l'accueil » des Réglages (`reglages-ouvrir-l-accueil`, inchangé) : fr « Ouvrir l'accueil » / « Accueil » ; en « Open Welcome » / « Welcome » ; es « Abrir bienvenida » / « Bienvenida » ; it « Apri benvenuto » / « Benvenuto » ; pt-BR « Abrir boas-vindas » / « Boas-vindas » ; de « Willkommensfenster öffnen » / « Willkommen ». Choix pour l'allemand : le titre « Willkommen » est le mot d'Apple pour ce genre de fenêtre, et « Willkommensfenster » (« fenêtre Willkommen ») la désigne sans ambiguïté dans un bouton ; « Willkommen öffnen » ne se dit pas. Le bouton allemand reste donc tel quel.

Choix pour l'espagnol du titre : « Bienvenido a MALOREAN_VOX » plutôt que « Te damos la bienvenida a MALOREAN_VOX » (38 caractères, +30 % ≈ 540 pt en 20 pt gras : ne tiendrait pas sur une ligne de 520 pt).

Tient avec un texte 30 % plus long : calculs de « Taille et place » ; couvert par le test de place des traductions (vérification manuelle du plan de test, cadres mesurés par l'accessibilité).

## Actions asynchrones

- Double clic sur un bouton (100 ms) : une seule demande (garde d'1 s du cas d'usage, `accueil.guider.double-clic`) ; le bouton n'est pas désactivé entre les deux clics, rien ne clignote. Second clic 5 s plus tard : nouvelle demande, la page est ramenée devant (`second-clic-plus-tard`).
- « Autoriser le micro » sans réponse de macOS : la ligne et le bouton restent tels quels ; les clics suivants sont ignorés par le cas d'usage ; aucun indicateur de chargement (la demande de macOS est elle-même visible). Un accord fait dans les Réglages système est quand même montré.
- Réponse tardive après la fermeture de l'accueil : rien n'est montré ni rouvert ; la réouverture montre l'état du moment (`ferme-pendant-le-suivi`, `rouvert-a-jour`).
- Clic sur un bouton que la vue vient de retirer (accord arrivé entre l'affichage et le clic) : ignoré par le cas d'usage ; aucun message.
- Changement de sélection : sans objet (aucune sélection dans l'accueil).
- Pas de fenêtre à onglets. Zone à hauteur réservée : la conclusion (32 pt). L'encadré et les boutons ne sont pas réservés : leur retrait raccourcit leur ligne vers le haut, sans déplacer la conclusion (comportement validé, point tranché 4).

## Règles appliquées

- Loi de Jakob et consistance externe : fenêtre standard de macOS 26, groupes arrondis, boutons poussoirs ; termes de macOS dans chaque langue ; ordre des modificateurs d'Apple ; ⌘W pour fermer ; aucun bouton par défaut là où un Retour machinal ouvrirait les Réglages système.
- Consistance interne : grille, couleurs, pictogramme d'avertissement et mise en forme du raccourci repris des Réglages.
- Loi de Hick : au plus deux boutons visibles, un par autorisation manquante.
- Proximité : chaque bouton sous la phrase de son autorisation ; l'encadré dans la ligne qu'il concerne, au-dessus du bouton qui le résout.
- Hiérarchie typographique : titre 20 pt gras, phrases 13 pt, conclusion 13 pt demi-gras.
- Contraste et théorie des couleurs : couleurs système uniquement ; texte en `labelColor` partout ; vert et orange réservés aux pastilles et au pictogramme ; aucune information par la couleur seule.
- Loi de Fitts : boutons d'au moins 24 pt de haut, à gauche de la colonne de texte, sous la phrase qu'on vient de lire.
- Espace blanc : la place libérée par une ligne accordée reste au-dessus de la conclusion.
- Architecture de l'interface : taille fixe calculée sur la langue la plus longue +30 % et le pire état ; zone de conclusion réservée ; pictogrammes à taille explicite ; noms accessibles uniques et identifiants stables ; textes au catalogue sans concaténation ; l'interface ne porte pas de règle (elle montre la vue renvoyée, poste les clics, ne désactive rien d'elle-même) ; aucun raccourci nouveau.
- Règle critique `panneau-d-ecoute.sans-focus` : non touchée (l'accueil est une fenêtre ordinaire, pas le panneau d'écoute).

## Changements demandés à la spécification et au plan technique

- Spécification (QA) :
  - Hypothèses à écrire : l'accueil s'ouvre au premier plan, devant toute autre fenêtre de MALOREAN_VOX, à chacune de ses ouvertures ; une mise à jour de l'accueil ne le fait jamais passer au premier plan.
  - Hypothèse à écrire : un changement d'état d'une autorisation, et l'apparition ou le changement de la conclusion, sont annoncés par VoiceOver quand l'accueil est visible. Pas de critère automatique (vérification manuelle « VoiceOver et clavier » du plan de test).
  - Hypothèse à écrire : quand le bouton qui a le focus disparaît (autorisation accordée), le focus passe au bouton de l'autre ligne s'il est visible, sinon à aucun élément. Critère facultatif de niveau 3.
  - Titre de la fenêtre dans les autres langues : « Willkommen », « Welcome », « Bienvenida », « Benvenuto », « Boas-vindas » (catalogue, vérifié par `accueil-dans-les-six-langues`).
- Plan technique (architecte) :
  - Grille : colonne de texte de 460 pt (marge interne du groupe 16 pt, comme les Réglages) ; boutons de 24 pt ; conclusion sur deux lignes réservées (520 × 32 pt), ancrée en bas ; titre sur une ligne. Taille 560 × 460 pt inchangée.
  - `makeFirstResponder(nil)` à l'ouverture et à la réouverture seulement, jamais à une mise à jour (`show`) : une mise à jour garde le focus d'un utilisateur au clavier, sauf sur un bouton qu'elle masque (règle ci-dessus).
  - Un seul `NSButton` par ligne ; titre changé sur place, identifiant inchangé ; notification « titre changé » ; bouton masqué par `isHidden`.
  - Annonces VoiceOver : notification « valeur changée » et annonce de priorité moyenne sur la phrase qui change et sur la conclusion, seulement fenêtre visible, aucune à l'ouverture.
  - Éléments cachés à l'accessibilité : cadre du groupe, séparateur, pastilles, pictogramme de l'application, pictogramme et cadre de l'encadré, conclusion vide.
  - Douze clés et huit identifiants : listes ci-dessus, finales.
  - Activation à l'ouverture : `open` active l'application et met la fenêtre devant (au lancement, après une demande de dictée refusée, depuis les Réglages) ; `show` ne l'active jamais.

## Points signalés

- Demande de macOS au clic sur « Ouvrir les réglages d'accessibilité » : elle peut apparaître en même temps que la page ouverte, soit deux invitations pour un clic. L'accueil reste juste dans tous les cas (il suit l'état réel). À observer à la vérification « Première installation réelle » ; si la double invitation gêne, le repli est celui du plan technique (« Risques »).
- Remontée du bouton de l'accessibilité de 32 pt quand le micro devient accordé : comportement validé (« la ligne raccourcit ») ; sans risque de mauvais clic (rien d'actionnable à l'ancienne place). Signalé pour mémoire.
- Pastilles vertes et orange : contraste des graphismes non mesuré ; sans conséquence pour l'accessibilité, puisque le mot et la forme portent l'état.
- Traductions proposées ici, à relire par une personne de chaque langue si possible (en particulier les conclusions « kurz drücken », « pulsa brevemente », « premi brevemente », « pressione rapidamente » pour « tapotez »).
- Aucun nouveau patron, aucune nouvelle palette, navigation ou geste, aucun raccourci nouveau.
