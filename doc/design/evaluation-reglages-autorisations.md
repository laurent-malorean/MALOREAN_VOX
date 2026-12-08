# Évaluation des Réglages : section Autorisations et mise en page

Rédigée par le designer le 08/12/2026, à la suite d'un retour de l'humain sur l'application réelle (capture de la fenêtre « Réglages », apparence sombre). Maquettes : `doc/design/maquettes-reglages-autorisations.html`.

## Méthode et limites

- Lecture de la capture décrite par l'humain, du code de la fenêtre (`crates/macos/src/settings_window.rs`), du plan d'interface du changement `reglages`, de la spécification (exigence `reglages.rouvrir-l-accueil`), de l'évaluation de l'Accueil et des catalogues des six langues.
- Les hauteurs et les vides cités sont **calculés** d'après les constantes du code (lignes de 24 pt, lignes de message de 14 pt, positions écrites dans la fenêtre). Ils ne sont pas mesurés sur le dessin réel. Les largeurs de texte reprennent la base du plan d'interface (6,8 pt par caractère en 13 pt, 5,5 pt en 11 pt, textes allongés de 30 %).
- Aucune autre capture, aucun passage VoiceOver.

## 1. Ce qui pose problème

### Dans la section « Accueil »

- **Une fenêtre s'empile sur une fenêtre.** Le bouton « Ouvrir l'accueil » pose l'Accueil devant les Réglages ; la spécification le demande ainsi (les Réglages « restent ouverts »). Pour revenir, il faut fermer l'Accueil. Dans macOS, une fenêtre de réglages ne sert pas de point de départ à une seconde fenêtre à fermer : c'est l'impression de « modale sur modale » que décrit l'humain.
  - Usage d'Apple concerné : Réglages Système montre l'état d'une autorisation à l'endroit où on la règle (Confidentialité et sécurité), avec un interrupteur ou un bouton dans la ligne. Loi de Jakob et consistance externe.
- **La section ne montre aucun état.** Elle renvoie vers une autre fenêtre pour apprendre un fait (« est-ce que tout est accordé ? »). Visibilité de l'état du système : l'information est à un clic et à une fenêtre de distance.
- **L'Accueil est le mauvais outil pour cet usage.** Il est conçu pour le premier lancement et pour une dictée refusée faute d'autorisation. Ouvert depuis les Réglages en cours d'usage, il demande une fermeture et, quand tout est accordé, il ne contient aucun bouton (`accueil.guider.sans-bouton-si-tout-accorde`) : l'utilisateur ouvre une fenêtre pour lire « Tout est prêt ».
- **Le libellé d'aide est mal aligné avec le bouton.** « Autorisations micro et accessibilité » est posé en haut d'une boîte de 28 pt (deux lignes réservées), tandis que le bouton de 24 pt est centré dans la ligne. Avec une seule ligne de texte, son centre est à environ 527 pt du haut du contenu, celui du bouton à 534 pt : **7 pt d'écart**. Loi de continuité (alignement sur un axe commun).
- **L'aide ne dit pas ce que le bouton fait.** « Autorisations micro et accessibilité » nomme un sujet, pas l'état ni l'action. Le bouton lui-même (« Ouvrir l'accueil ») ne dit pas que c'est là qu'on s'occupe des autorisations.

### Dans la mise en page

Chiffres calculés pour l'état par défaut (aucun message), fenêtre de 580 pt de haut.

- **Vides réservés : 136 pt sur 580 (23 %).** Cinq zones de message sont toujours réservées : 30 pt sous « Raccourci », sous « Langue de dictée », sous « Micro » et sous « Lancer à l'ouverture de session », 16 pt sous les bips. Elles ne servent qu'en cas d'échec ; le reste du temps elles se lisent comme des trous.
- **« Rétablir le raccourci par défaut » est à 44 pt du contrôle « Raccourci »** (contrôle de 28 à 52 pt, bouton de 96 à 120 pt). Il paraît détaché du contrôle qu'il rétablit. Loi de proximité.
- **Les lignes de menus sont espacées de 46 pt** entre deux contrôles de 24 pt (Langue de dictée → Micro, Micro → Essai de la dictée). Les deux cases des bips et du lancement sont à 32 pt l'une de l'autre.
- **L'écart dans un groupe dépasse l'écart entre groupes.** À l'intérieur d'un groupe : 46 pt entre deux contrôles. Entre le dernier contrôle d'un groupe et le premier du suivant : 34 pt (14 de marge basse, 12 d'écart, 8 de marge haute). La loi de proximité demande l'inverse : un écart entre groupes au moins double de l'écart dans un groupe. Ici le regroupement ne tient que par le fond des boîtes.
- **Cause commune.** Les messages sont placés sous la colonne des contrôles (296 pt), où le pire cas (allemand allongé de 30 %) demande deux lignes. Toutes les zones ont donc deux lignes, même quand le message le plus courant tient sur une.
- Ce qui est correct et reste : grille (marges de 20 pt, groupes de 520 pt, colonne des libellés de 180 pt, contrôles de 296 pt), jetons de couleur, texte en couleur de texte principal, fenêtre à taille fixe, zones réservées qui ne déplacent rien. Le défaut est la quantité de réservé, pas le principe.

## 2. Correction des espacements (à faire quelle que soit l'option)

Reste dans le patron et les composants existants. Aucun nouveau composant. Montré dans la section 2 des maquettes.

- **Messages sur une ligne, sur toute la largeur du groupe.** Le message commence au bord gauche du groupe (comme une note sous une ligne dans Réglages Système) au lieu du bord gauche de la colonne des contrôles. Largeur : 488 pt (472 pt de texte après le pictogramme de 12 pt et son écart de 4 pt). Le plus long message de réglage de contrôle, l'allemand « Dieser Kurzbefehl würde Text eingeben: ⌘ oder ⌃ hinzufügen. » (60 caractères, 78 avec +30 %, environ 430 pt), tient sur une ligne. Zone réservée : 16 pt au lieu de 30 pt sous « Raccourci », « Langue de dictée » et « Micro ».
- **Exception : sous « Lancer à l'ouverture de session », deux lignes de 30 pt restent réservées.** Le pire cas français (65 caractères, 85 avec +30 %, environ 467 pt + 16 pt) tient sur une ligne à 4 pt près seulement : marge insuffisante pour une estimation, donc deux lignes.
- **Rythme vertical** (multiples de 4 pt, écarts de plus de 8 pt entre éléments liés) :
  - contrôle de 24 pt, puis 2 pt, zone de 16 pt, puis 4 pt, contrôle suivant : pas de 46 pt entre deux contrôles au lieu de 70 pt, soit 22 pt d'écart entre bords ;
  - « Rétablir le raccourci par défaut » à 22 pt sous le contrôle « Raccourci » (au lieu de 44 pt), toujours aligné à droite ;
  - le champ « Essai de la dictée » (60 pt) garde 8 pt de marge haute après la zone de « Micro ».
- **Écarts entre groupes : 16 pt** (valeur du plan validé `ecrans.md`) au lieu de 12 pt, rendus possibles par les 82 pt récupérés (les trois écarts coûtent 12 pt de plus). Écart visible entre deux groupes : 8 + 16 + 8 = 32 pt, contre 22 pt à l'intérieur d'un groupe : le regroupement par proximité est rétabli.
- **Hauteurs des groupes** : « Raccourci » 86 pt (au lieu de 114), « Langue et micro » 172 pt (au lieu de 216), « Sons et démarrage » 116 pt (au lieu de 126). Gain : 82 pt.
- **Alignement du libellé d'aide** (si le bouton « Ouvrir l'accueil » est conservé) : boîte de texte de 28 pt centrée verticalement sur le centre du bouton (texte centré verticalement dans sa boîte), au lieu d'ancrée en haut. Avec cette seule correction, la fenêtre fait 560 × 508 pt (508 = 20 + 86 + 16 + 172 + 16 + 116 + 16 + 44 + 20, arrondi au multiple de 4).
- Les largeurs, la grille horizontale, les libellés (180 pt) et l'ordre de tabulation ne changent pas.

## 3. Options pour remplacer « Ouvrir l'accueil »

### Option A (recommandée) : l'état des autorisations est affiché dans les Réglages, l'Accueil n'est plus ouvert depuis les Réglages

- Le groupe « Accueil » est remplacé par un groupe **« Autorisations »** de deux lignes : « Accès au micro » et « Accessibilité ».
- Chaque ligne montre l'état écrit (« Accordée » ou « Non accordée »), la pastille de l'Accueil (coche verte ou point d'exclamation orange) et, seulement quand il manque quelque chose, un bouton qui agit :
  - micro jamais demandé : « Autoriser le micro » (demande de macOS, comme dans l'Accueil) ;
  - micro refusé : « Réglages du micro… » (page « Confidentialité et sécurité › Micro » des Réglages système) ;
  - accessibilité non accordée : « Réglages d'accessibilité… » (page « Confidentialité et sécurité › Accessibilité »).
- L'Accueil reste réservé à ce que prévoit la spécification : le premier lancement (autorisation manquante), le message « Nouvelle version », et une dictée refusée faute d'autorisation.
- Avantages :
  - aucune fenêtre ne s'empile : le geste « voir où j'en suis, puis agir » se fait sur place ;
  - patron connu (Réglages Système, Confidentialité et sécurité) : loi de Jakob ;
  - réutilise des composants existants : pastille de l'Accueil, bouton poussoir, zone de message, mêmes termes et mêmes couleurs ;
  - la fenêtre garde sa taille de 580 pt dans tous les états ;
  - un seul geste pour agir quand il manque quelque chose, aucun quand tout est accordé.
- Coûts :
  - les Réglages doivent connaître l'état des autorisations et le tenir à jour pendant qu'ils sont ouverts et qu'une autorisation manque (même suivi que l'Accueil, 2 s au plus) ;
  - les exigences `reglages.rouvrir-l-accueil.*` (huit critères) sont remplacées par des critères sur le groupe « Autorisations » ;
  - les essais de niveau 4 de l'Accueil, qui ouvrent l'Accueil depuis les Réglages quand tout est accordé, perdent leur chemin d'accès (voir « Points ouverts ») ;
  - six textes nouveaux dans les six langues.

### Option B : fermer les Réglages en ouvrant l'Accueil

- Le bouton « Ouvrir l'accueil » est conservé ; au clic, les Réglages se ferment et l'Accueil prend leur place.
- Avantage : une seule fenêtre à la fois, aucun texte nouveau.
- Inconvénients :
  - l'utilisateur perd sa place (raccourci en cours de choix, champ d'essai, position de la fenêtre) pour lire une information ;
  - pour revenir, il faut repasser par le menu de l'icône ;
  - l'état n'est toujours pas visible dans les Réglages ;
  - contredit la spécification (« la fenêtre Réglages reste ouverte ») et deux critères de niveau 4.
- ⚠ À valider par l'humain : change la navigation entre deux fenêtres.

### Option C : l'Accueil en feuille attachée aux Réglages

- L'Accueil descend de la barre de titre des Réglages et bloque les Réglages jusqu'à sa fermeture.
- Avantage : le lien entre les deux fenêtres est visible, rien ne se perd derrière.
- Inconvénients :
  - c'est exactement une modale sur la modale que l'humain refuse, en plus propre ;
  - deux présentations du même contenu (feuille depuis les Réglages, fenêtre libre au lancement) : une modification du patron de l'Accueil, qui devrait en plus fonctionner sans fenêtre parente ;
  - l'Accueil se met à jour tout seul (suivi des autorisations) : une feuille qui change pendant qu'on lit des Réglages bloqués est un mauvais usage.
- ⚠ À valider par l'humain : nouveau patron d'interface (feuille) et nouvelle navigation.

### Option écartée sans maquette : retirer le bouton sans remplacement

- Plus rien dans les Réglages sur les autorisations. Écartée : l'utilisateur qui a refusé le micro n'a alors aucun chemin dans l'application pour le réactiver.

## 4. Recommandation

**Option A**, avec la correction des espacements de la section 2.

- Elle répond au retour de l'humain à la racine : plus de fenêtre au-dessus d'une autre, et l'état est visible sans rien ouvrir.
- Elle ne crée ni patron, ni composant, ni geste : une ligne avec pastille, texte d'état et bouton, assemblée avec des éléments déjà dans l'application.
- Elle garde l'Accueil pour ce pour quoi il est conçu (premier lancement, dictée refusée) et le laisse évoluer (mode d'emploi, évaluation de l'Accueil) sans dépendre des Réglages.
- Elle ne coûte pas de hauteur : le nouveau groupe (117 pt, contre 44 pt pour l'ancien) est payé par les 82 pt récupérés par la correction des espacements (moins 12 pt d'écarts entre groupes) ; total 579 pt, la fenêtre reste à 580 pt.

## 5. Option A en détail

### Groupe « Autorisations »

- Contenu attendu : deux lignes, chacune avec une pastille de 16 pt, un nom (une ligne, de 13 à 20 caractères), un état (une ligne de 11 pt, 8 à 14 caractères), et un bouton au plus (une ligne, de 18 à 28 caractères). Message « Nouvelle version » sous la ligne Accessibilité (une à deux lignes).
- Taille et place : groupe de 520 pt de large, 117 pt de haut, quatrième et dernier groupe.
  - Ligne : 40 pt (le bloc nom + état de 35 pt et le bouton de 24 pt sont centrés dans la ligne).
  - Pastille : bord gauche du contenu du groupe (36 pt), centrée verticalement.
  - Nom : à 20 pt de la pastille, sur 164 pt. État : sous le nom, même bord.
  - Bouton : aligné à droite de la largeur utile (comme « Rétablir le raccourci par défaut »), à la largeur de son libellé.
  - Séparateur d'un pixel entre les deux lignes (patron de l'Accueil).
  - Zone de message : sous la ligne Accessibilité, 488 pt de large, deux lignes (30 pt) réservées, toujours.
  - Hauteur : 40 + 1 + 40 + 2 + 30 + 4 = 117 pt.
- Hauteur de la fenêtre : 20 + 86 + 16 + 172 + 16 + 116 + 16 + 117 + 20 = 579 pt, **fenêtre inchangée à 560 × 580 pt**, 608 pt avec la barre de titre ; elle tient sur le plus petit écran visé (616 pt utiles) comme avant. La zone réservée du message de nouvelle version laisse 30 pt vides dans le cas courant : c'est la seule réservée du groupe, et elle suit la règle « un message ne déplace rien ».
- Largeur, pire cas :
  - nom : colonne de 164 pt. Avec +30 %, le texte doit tenir en une ligne : 164 / 6,8 = 24 caractères, donc 18 caractères au plus avant allongement. Propositions qui respectent la limite : fr « Accès au micro » (14) et « Accessibilité » (13) ; de « Mikrofonzugriff » (15) et « Bedienungshilfen » (16) ; en « Microphone Access » (17) et « Accessibility » (13) ; es « Acceso a micrófono » (18) et « Accesibilidad » (13) ; it « Accesso microfono » (17) et « Accessibilità » (13) ; pt-BR « Acesso microfone » (16) et « Acessibilidade » (14).
  - bouton : zone disponible de 524 − 232 = 292 pt (pastille, nom et 12 pt d'écart à gauche). Texte au plus 28 caractères ; avec +30 %, 36 caractères, soit environ 245 pt + 24 pt de marges = 269 pt : tient avec 23 pt de marge. Propositions : fr « Autoriser le micro » (18, déjà dans l'Accueil), « Réglages du micro… » (19), « Réglages d'accessibilité… » (26) ; en « Allow Microphone », « Microphone Settings… », « Accessibility Settings… » ; de « Mikrofon erlauben », « Mikrofon-Einstellungen… », « Bedienungshilfen öffnen… » ; es « Permitir micrófono », « Ajustes del micrófono… », « Ajustes de accesibilidad… » ; it « Consenti microfono », « Impostazioni microfono… », « Impostazioni accessibilità… » ; pt-BR « Permitir microfone », « Ajustes do microfone… », « Ajustes de acessibilidade… ». Les points de suspension suivent l'usage d'Apple (le bouton ouvre autre chose). Les libellés actuels de l'Accueil (« Ouvrir les réglages d'accessibilité », 35 caractères, 37 en allemand) ne tiennent pas dans 292 pt avec +30 % ; c'est pourquoi les libellés des Réglages sont plus courts. Écart assumé : une même action porte un libellé plus court dans les Réglages que dans l'Accueil (voir « Points ouverts »).
  - messages : « Nouvelle version : désactivez puis réactivez MALOREAN_VOX dans Accessibilité. » (77 caractères, 100 avec +30 %, environ 550 pt) : deux lignes dans 472 pt.
  - état : « Non accordée » et ses traductions (jusqu'à 14 caractères, 18 avec +30 %, environ 100 pt) tiennent dans 164 pt.
- États :
  - Tout accordé : deux pastilles vertes, « Accordée », aucun bouton, zone de message vide.
  - Micro jamais demandé : pastille orange, « Non accordée », « Autoriser le micro ».
  - Micro refusé : pastille orange, « Non accordée », « Réglages du micro… ».
  - Accessibilité non accordée : pastille orange, « Non accordée », « Réglages d'accessibilité… ».
  - Nouvelle version (accessibilité non accordée alors que l'autorisation avait été accordée) : comme ci-dessus, plus le message existant dans la zone de message.
  - Les deux manquantes : les deux boutons.
  - Chargement : l'état est lu à l'ouverture des Réglages (état connu de l'application) ; pas d'indicateur, comme les autres champs des Réglages. Désactivé : aucun contrôle n'est désactivé. Erreur : sans objet (une page des Réglages système qui ne s'ouvre pas ne montre aucun message, comme dans l'Accueil : `accueil.guider.ouverture-des-reglages-systeme-en-echec`).
- Couleurs et lois : pastille verte et orange de l'Accueil (jetons `systemGreen`, `systemOrange`), texte en couleur de texte principal, bouton poussoir standard, séparateur en couleur de séparation. Forme (coche ou point d'exclamation), texte (« Accordée ») et présence d'un bouton portent l'état : jamais la couleur seule. Loi de Jakob, proximité, continuité (bouton à droite, même place que « Rétablir »), Hick (aucun choix de plus quand tout est accordé), Fitts (cibles de 24 pt).

### Clavier et accessibilité

- Ordre de tabulation et de lecture : celui des Réglages, puis, à la place de « Ouvrir l'accueil », le bouton du micro, puis le bouton de l'accessibilité, chacun seulement s'il est visible. Un bouton masqué n'est ni dans la boucle de tabulation ni dans l'arbre d'accessibilité.
- Chaque ligne est un élément texte lu comme la phrase déjà dans le catalogue : « Micro : non accordée. Pour entendre votre voix. » ou « Accessibilité : accordée. Pour écrire le texte et reconnaître le raccourci de dictée dans les autres applications. ». Le nom visible (« Accès au micro ») et l'état visible (« Accordée ») ne sont pas lus en plus. Ces phrases ne sont pas des noms de contrôle : elles ne coïncident pas avec le nom « Micro » du menu local de la même fenêtre.
- Noms accessibles des boutons : leur libellé visible ; uniques dans la fenêtre (« Autoriser le micro », « Réglages du micro… », « Réglages d'accessibilité… »). Identifiants proposés : `vox.reglages.autorisation-micro`, `vox.reglages.autorisation-micro.bouton`, `vox.reglages.autorisation-accessibilite`, `vox.reglages.autorisation-accessibilite.bouton`, `vox.reglages.autorisation-accessibilite.message`.
- Aucun bouton par défaut : Retour ne les actionne pas (même règle que l'Accueil).
- Un changement d'état est annoncé par VoiceOver (« Micro : accordée. Pour entendre votre voix. »), comme dans l'Accueil.
- Focus après une mise à jour : même règle que l'Accueil (`accueil.guider.focus-apres-mise-a-jour`) : le focus ne reste jamais sur un bouton masqué ; il passe au bouton de l'autre ligne s'il est visible, sinon à la fenêtre.
- Aucun raccourci clavier nouveau.

### Actions asynchrones

- Double clic sur un bouton : une seule demande d'accès au micro tant que la première n'a pas de réponse ; une demande de page des Réglages système par clic (règles de l'Accueil reprises).
- Réponse de macOS après la fermeture des Réglages : rien n'est rouvert ni affiché ; l'état est relu à la prochaine ouverture.
- Clic sur un bouton qui vient d'être retiré parce que l'autorisation est accordée : aucune demande.
- Pendant la dictée : le groupe reste actif.

### Textes nouveaux (français ; autres langues proposées plus haut, à faire relire)

- « Accès au micro », « Accessibilité » (noms de ligne).
- « Accordée », « Non accordée » (états ; en allemand « Erlaubt » et « Nicht erlaubt », en anglais « Allowed » et « Not allowed », en espagnol « Permitido » et « No permitido », en italien « Consentito » et « Non consentito », en portugais du Brésil « Permitido » et « Não permitido », comme les phrases de l'Accueil).
- « Réglages du micro… », « Réglages d'accessibilité… » (boutons).
- Réutilisés tels quels : « Autoriser le micro », le message « Nouvelle version : … », les phrases d'état de l'Accueil (noms accessibles des lignes).
- Retirés des Réglages : « Ouvrir l'accueil » et « Autorisations micro et accessibilité ».

## 6. ⚠ À valider par l'humain

- ⚠ **Retirer « Ouvrir l'accueil » des Réglages et y mettre les lignes d'autorisation (option A).** C'est un changement de navigation (l'Accueil n'est plus atteignable depuis les Réglages) et de comportement validé (`reglages.rouvrir-l-accueil.*`). Les lignes elles-mêmes sont assemblées avec des composants existants : le groupe n'est pas un nouveau patron, mais un nouveau contenu des Réglages.
- ⚠ **Libellés de boutons plus courts dans les Réglages que dans l'Accueil** (« Réglages d'accessibilité… » contre « Ouvrir les réglages d'accessibilité »), pour tenir à +30 %. À confirmer, ou à aligner dans l'Accueil aussi.
- ⚠ Options B et C : changent la navigation ou créent un patron ; non recommandées.
- La correction des espacements n'est pas réservée : elle reste dans le patron existant, sans changement de comportement. Elle supprime pourtant deux écarts à la spécification du plan (zones de message sous la colonne des contrôles, écart de 12 pt entre groupes), que le plan d'interface du changement `reglages` devra reporter.

## 7. Points ouverts

- **Accès à l'Accueil après sa fermeture.** Avec l'option A, l'Accueil ne se rouvre plus que par un lancement avec autorisation manquante ou une dictée refusée. L'évaluation de l'Accueil propose d'en faire un mode d'emploi (conclusion en trois pas) : l'utilisateur ne pourrait plus le relire. Décision à prendre : l'accepter, ou ajouter une entrée « Accueil » dans le menu de l'icône (⚠ nouvelle navigation, réservée à l'humain), ou un petit bouton secondaire dans les Réglages (qui rouvre la question de la fenêtre au-dessus d'une autre).
- **Essais de niveau 4 de l'Accueil.** Ils ouvrent l'Accueil depuis les Réglages avec les deux autorisations accordées. Sans le bouton, l'architecte doit trouver un autre chemin (par exemple lancer l'application construite avec une autorisation retirée), sans ajouter de commande propre aux tests dans l'interface.
- **Suivi des autorisations pendant que les Réglages sont ouverts.** Proposition : l'état est lu à chaque ouverture ; tant qu'une autorisation manque et que les Réglages sont ouverts, il est relu toutes les 2 s au plus, comme dans l'Accueil ; rien n'est relu quand tout est accordé (`accueil.suivre.sans-interrogation-si-tout-accorde`). Une autorisation retirée pendant que les Réglages sont ouverts n'est pas vue avant la réouverture. À confirmer par la spécification.
- **Orange pour « à faire ».** La pastille orange sert aussi pour une autorisation simplement pas encore demandée, comme dans l'Accueil (point déjà relevé dans l'évaluation de l'Accueil, finition F2). Je ne le change pas ici.
- **Contraste des pastilles.** Vert et orange sont probablement sous 3:1 sur le fond du groupe en apparence claire ; l'état est porté par le texte et la forme, mais la mesure reste à faire à l'écran.
- **Traductions** des noms de ligne, des états et des boutons : à faire relire par une personne de chaque langue ; limites de longueur à vérifier par le test de place des traductions (noms 18 caractères, boutons 28 caractères avant allongement).
- **Mesure réelle.** Toutes les hauteurs et largeurs de ce document sont calculées ; elles sont à reprendre sur le dessin réel dans les six langues avant de fixer la hauteur de la fenêtre.

## Références

- Retour de l'humain (capture de la fenêtre « Réglages », sombre) ; code : `crates/macos/src/settings_window.rs` ; catalogues : `crates/macos/locales/<langue>/vox.ftl`.
- Plan d'interface : `doc/changes/reglages/ui-plan.md` ; écrans validés : `doc/design/ecrans.md` ; évaluation de l'Accueil : `doc/design/evaluation-accueil.md`.
- Spécification : `doc/specs/accueil-et-reglages.md` (exigences `reglages.rouvrir-l-accueil`, `accueil.guider`, `accueil.suivre`).
- Lois et architecture : `doc/toolbox/design/ux-ui/law-of-ui.md`, `doc/toolbox/design/ux-ui/ui-architecture.md`.
