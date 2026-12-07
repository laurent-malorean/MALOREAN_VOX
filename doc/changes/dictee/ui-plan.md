# Plan d'interface — dictee

Rédigé par le designer le 07/12/2026. Référence : plan d'interface de la V1 `doc/design/ecrans.md` et maquettes `doc/design/maquettes.html`, validés par l'utilisateur. Ce plan ne fait que préciser ces écrans pour la dictée ; les détails mineurs sont tranchés par l'agent (droit donné par l'utilisateur) et chacun porte sa raison.

## Écrans et composants touchés

- Panneau d'écoute : démarrage, préparation de la langue, écoute (voyant et niveau du micro), messages « Impossible de préparer la langue : vérifiez la connexion. », « La dictée s'est arrêtée. », « Aucun micro disponible. ». Le message de la saisie sécurisée arrive avec la fonction « Écriture dans le champ actif ».
- Icône de la barre des menus : repos, dictée en cours.
- Menu de l'icône, réduit à son premier élément : « Démarrer la dictée » / « Arrêter la dictée ». « Réglages… » et « Quitter » arrivent avec la fonction « Icône et menu ».

## Patrons et composants réutilisés

Aucun nouveau patron, aucune nouvelle palette, aucune navigation, aucun geste, aucun raccourci clavier. Tout vient de `doc/design/ecrans.md` :

- Panneau d'écoute : `NSPanel` non activant, sans bordure, niveau flottant, fond `NSVisualEffectView` matériau HUD, capsule. Indicateur de chargement standard (`NSProgressIndicator`, petit, indéterminé, style rotatif). Texte : `NSTextField` en libellé (non éditable, non sélectionnable).
- Niveau du micro : barres dessinées, exposées comme indicateur de niveau. Écart déjà validé dans `ecrans.md` (un `NSLevelIndicator` est trop large pour une capsule de 40 pt).
- Icône : `NSStatusItem`, image modèle. Menu : `NSMenu` et `NSMenuItem` standard.

Fondations : couleurs système uniquement, jamais de couleur brute.
- Texte et barres : `labelColor`.
- Voyant : `systemRed`.
- Pictogramme d'avertissement : `systemOrange`.
- Indicateur de chargement : couleur standard d'AppKit.
- Police système, corps 13 pt ; espacements en multiples de 4 pt.

Apparence : le panneau suit l'apparence du Mac (clair ou sombre), sans apparence forcée. Les réglages « Réduire la transparence » et « Augmenter le contraste » sont appliqués par le matériau système, sans code propre.

## Pour chaque composant

### 1. Panneau d'écoute

Fenêtre d'accessibilité « Panneau d'écoute ». Jamais de focus (`panneau-d-ecoute.sans-focus`) : rien n'y est cliquable, ni atteignable à la touche Tab. Pas de survol, pas de changement de pointeur, pas de bulle d'aide. Le panneau ne se déplace pas à la souris (raison : il n'a aucun rôle d'interaction, et un glisser pourrait activer l'application).

#### Contenu attendu

Une seule chose à la fois, sur une ligne (deux pour un message long) :

- **Démarrage** (avant le premier événement du moteur de dictée, jusqu'à 10 s) : 12 barres à plat (hauteur 4 pt), sans voyant (point tranché 3 de `ecrans.md`).
- **Préparation de la langue** : indicateur de chargement (16 × 16 pt) + « Préparation de la langue… ». Sans voyant. Barres absentes.
- **Écoute** : voyant (pastille de 10 pt) + 12 barres. Jamais de texte reconnu, ni provisoire ni fixé (`dictee.montrer-l-ecoute.niveau-reel`).
- **Message** : pictogramme d'avertissement (16 × 16 pt) + une phrase, l'une des trois du catalogue. Visible 3 s, puis le panneau disparaît (`dictee.arret-du-moteur.message-trois-secondes`).
- **Écriture et repos** : panneau absent.

#### Taille et place

- Hauteur : 40 pt pour une ligne, 58 pt pour deux (2 lignes de 18 pt + 2 × 11 pt). Rayon des coins = moitié de la hauteur.
- Largeur :
  - Démarrage et écoute : 168 pt, fixe.
  - Préparation et message : largeur mesurée du texte (arrondie au point supérieur) + 56 pt (marges de 16 pt, pictogramme de 16 pt, écart de 8 pt).
  - Bornes : au moins 168 pt, au plus 520 pt. Raison du minimum : une traduction courte ne donne pas une capsule plus petite que celle de l'écoute ; le contenu est alors centré.
  - Au-delà de 520 pt, le texte passe sur deux lignes, coupées aux espaces, sans césure, aligné au début de ligne. Zone de texte : 520 − 56 = 464 pt par ligne.
- Disposition de l'écoute : marge 16, voyant 10, écart 12, barres 69 pt (12 × 3 pt + 11 écarts de 3 pt), le tout centré dans 168 pt.
- **Démarrage → écoute, barres immobiles** : en démarrage, la place du voyant (10 pt + 12 pt d'écart) est réservée, vide. Raison : à l'apparition du voyant, les barres ne sautent pas de 11 pt (loi de continuité). Écart minime avec la maquette du démarrage, qui centre les barres seules ; aspect inchangé par ailleurs.
- Barres : largeur 3 pt, coins arrondis de 1,5 pt, centrées verticalement dans 20 pt. Hauteur de la barre i = 4 + 16 × min(1, niveau × k[i] × 1,6), arrondie au demi-point, avec le profil fixe des maquettes k = 0,45 ; 0,7 ; 0,95 ; 0,65 ; 1 ; 0,8 ; 0,55 ; 0,9 ; 0,75 ; 1 ; 0,6 ; 0,4. Niveau 0 : toutes à 4 pt. Raison : un profil fixe donne une forme de « voix » sans inventer de mesure par bande ; la seule donnée réelle est le niveau.
- Mise à jour : dix fois par seconde (rythme du moteur), sans lissage ni animation décorative. Voyant fixe, sans pulsation.
- Changements de taille et apparition : instantanés, sans animation ni fondu. Raison : le cadre lu par les tests est stable tout de suite, et rien ne bouge pour qui a réduit les animations.
- Place : centré horizontalement sur l'écran de l'application au premier plan, bas du panneau à 56 pt au-dessus du bas de la zone visible (au-dessus du Dock), recentré à chaque changement de largeur. Au-dessus d'une application en plein écran, présent sur tous les bureaux.
- **Écran gardé pendant une dictée** : l'écran est choisi quand le panneau apparaît. Il reste le même jusqu'à la disparition du panneau, message compris, même si l'utilisateur passe à une application sur un autre écran. Raison : le panneau ne saute pas d'un écran à l'autre pendant qu'on parle. Si cet écran est débranché, le panneau passe sur l'écran principal.
- Pire cas, chiffré :
  - Français, message le plus long (57 caractères) : environ 390 pt de texte, panneau de 446 pt, une ligne.
  - Allongé de 30 % (74 caractères, environ 505 pt) : deux lignes dans 520 pt (`dictee.echec-de-preparation.message-allonge`).
  - Capacité de deux lignes : 2 × 464 pt, soit environ 136 caractères à 6,8 pt par caractère. Toute traduction d'un message doit tenir en deux lignes allongée de 30 %, soit au plus 104 caractères. Jamais de troncature, jamais de troisième ligne.
  - Hauteur : le bas est à 56 pt et le panneau fait au plus 58 pt ; il est dans la moitié basse de tout écran dont la zone visible fait plus de 228 pt de haut.
  - Largeur : le cadre reste entièrement dans la zone visible de l'écran (`dictee.echec-de-preparation.message-entier`). Hypothèse : toute zone visible fait plus de 520 pt de large ; aucune règle de repli n'est prévue en dessous.

#### États

- Vide : sans objet (le panneau n'existe qu'avec un contenu).
- Chargement : démarrage (barres à plat) et préparation de la langue (indicateur de chargement). Hauteur identique à l'écoute : rien ne bouge en hauteur quand l'écoute commence.
- Rempli : écoute, niveau de 0 à 1 (hors bornes ramené à la borne par le domaine).
- Erreur : les trois messages.
- Désactivé : sans objet.
- Une nouvelle dictée remplace aussitôt un message visible (`dictee.demarrer.efface-le-message`).
- « Préparation de la langue » annoncée deux fois : rien ne change à l'écran (l'affichage ne reçoit que les changements de vue).

#### Clavier et accessibilité

- Aucun élément focalisable, aucun ordre de tabulation, aucun raccourci. Échap n'a aucun effet (`dictee.arreter.echap-n-annule-pas`).
- Éléments exposés, noms uniques dans le panneau :
  - fenêtre « Panneau d'écoute » ;
  - « Voyant d'écoute » : présent pendant l'écoute seulement (retiré de la hiérarchie sinon) ;
  - « Niveau du micro » : rôle indicateur de niveau, valeur de 0 à 1, minimum 0, maximum 1 ; présent en démarrage et en écoute ;
  - « Message » : texte statique, valeur = la phrase complète ; présent pour les messages. Le texte « Préparation de la langue… » est exposé comme texte statique, sans nom propre.
- Masqués de l'accessibilité, car décoratifs (le texte voisin porte l'information) : indicateur de chargement, pictogramme d'avertissement, barres une à une.
- Annonce VoiceOver : à l'apparition d'un message seulement, la phrase est annoncée (annonce d'accessibilité de priorité haute), car le panneau ne prend jamais le focus. Aucune annonce en démarrage, préparation ou écoute. Raison : la voix de VoiceOver serait captée par le micro et dictée.
- Information jamais portée par la couleur seule : le voyant se reconnaît à sa présence (absent hors écoute) et les barres bougent ; un message a un pictogramme de forme triangulaire et une phrase.
- Contraste : `labelColor` sur matériau HUD système, au moins 4,5:1 en clair et en sombre (paire de couleurs système).

#### Textes

- Catalogue Fluent, six langues, phrases complètes, aucune concaténation : « Préparation de la langue… », « Impossible de préparer la langue : vérifiez la connexion. », « La dictée s'est arrêtée. », « Aucun micro disponible. ».
- Noms d'accessibilité au catalogue aussi : « Panneau d'écoute », « Voyant d'écoute », « Niveau du micro », « Message ».
- Points de suspension : le caractère unique « … », dans chaque langue.

#### Asynchrone

- Niveau du micro reçu alors que le panneau n'est plus en écoute : ignoré par l'affichage. Raison : la file principale garde l'ordre, mais un niveau ne doit jamais rouvrir ni redessiner un panneau caché.
- Échéance des 3 s d'un message : si une dictée a démarré entre-temps, le panneau de la nouvelle dictée reste (décidé par le cas d'usage).
- Événements tardifs d'une ancienne dictée : écartés par le domaine ; l'affichage ne fait aucune déduction.
- Clic sur le panneau : sans effet ; l'application au premier plan le reste (`dictee.montrer-l-ecoute.clic-sans-focus`).

### 2. Icône de la barre des menus

#### Contenu attendu

Un pictogramme, aucun texte, aucune bulle d'aide.

#### Taille et place

- Symboles système en attendant le dessin validé (micro au contour, micro plein avec ondes) :
  - repos : `mic` ;
  - dictée en cours : `mic.and.signal.meter.fill`.
- Raison du choix : contour contre plein, et forme différente en plus (jauge ajoutée) ; la différence passe par la forme, pas par la couleur. C'est aussi le remplaçant prévu par le plan technique.
- Les deux en image modèle, recolorées par macOS.
- Configuration du symbole : 15 pt, graisse normale, échelle moyenne, dessiné centré dans une image de 18 × 18 pt (taille explicite, réduit pour tenir si le symbole est plus large).
- Zone de l'icône de largeur fixe (carrée, `NSStatusItem.squareLength`). Raison : le symbole de la dictée en cours est plus large ; sans largeur fixe, les icônes voisines de la barre des menus bougeraient à chaque dictée.
- Place choisie par macOS.

#### États

- Repos : `mic`, description « MALOREAN_VOX ».
- Dictée en cours : `mic.and.signal.meter.fill`, description « MALOREAN_VOX — dictée en cours ». Même aspect du démarrage à la fin de l'écriture, préparation comprise.
- Pendant un message après l'arrêt : repos (la dictée est finie).
- Vide, chargement, erreur, désactivé : sans objet.

#### Clavier et accessibilité

- Atteignable comme toute icône de la barre des menus (VoiceOver, navigation clavier de macOS). Un clic ou Retour ouvre le menu.
- Nom accessible = la description, changée à chaque changement d'état.

#### Textes

- Deux phrases complètes au catalogue, dans chaque langue : « MALOREAN_VOX » et « MALOREAN_VOX — dictée en cours ». Le nom MALOREAN_VOX ne se traduit pas ; la phrase n'est pas construite par concaténation.

### 3. Menu de l'icône : « Démarrer la dictée » / « Arrêter la dictée »

#### Contenu attendu

- Un seul élément dans ce changement, une ligne : « Démarrer la dictée » au repos, « Arrêter la dictée » pendant une dictée, à la même place.
- « Pendant une dictée » suit l'icône : démarrage, préparation, écoute et écriture.

#### Taille et place

- Largeur automatique d'AppKit.
- Pire cas : environ 20 caractères en allemand allongé de 30 %, sans difficulté.

#### États

- Repos.
- Pendant une dictée.
- Jamais désactivé : sans autorisation, « Démarrer la dictée » ouvre l'accueil.
- Libellé mis à jour même menu ouvert. Raison : il montre toujours l'état réel, par exemple après un arrêt par le silence pendant que le menu est ouvert.

#### Clavier et accessibilité

- Flèches, Retour, Échap : comportement standard de `NSMenu`.
- Nom accessible = le libellé, unique dans le menu.
- Aucun équivalent clavier affiché : le raccourci de dictée (« ⌘ droite » tapoté) ne s'écrit pas en équivalent de menu.

#### Textes

- Catalogue, six langues. En italien : « Avvia dettatura ».

#### Asynchrone

- Le menu envoie « démarrer » ou « arrêter » d'après le libellé affiché au moment du choix, jamais « basculer ».
- Un « Démarrer » qui arrive pendant une dictée est sans effet, et un « Arrêter » au repos aussi : c'est le domaine qui décide. Cas couverts :
  - menu rouvert avant que le libellé ait changé ;
  - arrêt par le silence juste avant le clic ;
  - clic pendant l'écriture.
- Double clic : le menu se ferme au premier clic ; un second choix exige de rouvrir le menu, et suit la règle ci-dessus.
- Le libellé et l'icône changent d'après les effets renvoyés par le domaine, jamais par déduction du menu.

## Règles appliquées

- Loi de Jakob et consistance externe : composants AppKit standard ; icône et menu comme les autres icônes de la barre des menus ; capsule HUD comme les indicateurs de macOS.
- Continuité (Gestalt) : barres immobiles du démarrage à l'écoute ; écran gardé pendant toute la dictée.
- Espace blanc et proximité : marges de 16 pt, écarts de 8 et 12 pt, multiples de 4.
- Contraste et théorie des couleurs : couleurs système seulement ; aucune information par la couleur seule (forme de l'icône, présence du voyant, pictogramme et phrase des messages).
- Loi de Hick : un seul élément de menu, une seule information à la fois dans le panneau.
- Architecture de l'interface :
  - pire cas chiffré (520 pt, deux lignes, 104 caractères au plus allongés) ;
  - hauteur constante entre chargement et écoute ;
  - pictogrammes à taille explicite ;
  - noms accessibles uniques ;
  - textes au catalogue, sans concaténation ;
  - l'interface ne porte aucune règle : vue, niveau et état de l'icône viennent du domaine.
- Ontologie : `panneau-d-ecoute.sans-focus`, `dictee.pas-d-annulation` (Échap sans effet).

## Points à reprendre par le développeur ou l'architecte

- **Noms d'accessibilité traduits et tests du niveau 4** : les critères cherchent « Panneau d'écoute », « Voyant d'écoute », « Niveau du micro », « Message ». Le pilote de test ne doit pas dépendre de la langue du Mac de développement. Deux moyens, au choix de l'architecte :
  - lancer l'application d'essai en français ;
  - donner aussi à chaque élément un identifiant d'accessibilité fixe, non traduit, et chercher par cet identifiant.
- **Traductions des messages** : un test vérifie que chaque message, dans chaque langue, allongé de 30 %, tient en deux lignes de 464 pt. Il passe par le panneau d'essai, sur le dessin réel.
- **Symboles de l'icône** : `mic.and.signal.meter.fill` montre une jauge à droite, pas les ondes des deux côtés du dessin validé. C'est un remplaçant provisoire jusqu'au dessin en image modèle. L'existence des deux noms de symbole sous macOS 26 est vérifiée par un test du niveau 3.
