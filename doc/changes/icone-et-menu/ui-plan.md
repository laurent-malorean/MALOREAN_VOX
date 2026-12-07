# Plan d'interface — icone-et-menu

Rédigé par le designer le 07/12/2026, droit de trancher les détails donné par l'utilisateur. Base : plan d'interface validé de la V1 (`doc/design/ecrans.md`, composant « Menu de l'icône ») et maquettes validées (`doc/design/maquettes.html`, « Menu — repos », « Menu — pendant une dictée », « Menu — Mac en italien »). Ce plan précise ce composant ; il ne change ni l'icône, ni le panneau d'écoute, ni l'accueil, ni les Réglages.

## Écrans et composants touchés

- Menu de l'icône de la barre des menus : deux éléments ajoutés (« Réglages… », « Quitter ») et deux séparateurs, au repos et pendant une dictée.
- Langue de l'interface : tous les textes existants (icône, menu, panneau d'écoute) suivent la langue retenue au lancement ; aucun changement de dessin.
- Icône de la barre des menus : inchangée (dessin, descriptions d'accessibilité). Elle disparaît de la barre des menus quand l'application se termine (`menu.proposer.quitter-au-repos`).

## Patrons et composants réutilisés

- Patron suivi : menu d'une icône de la barre des menus d'une application « accessoire » de macOS (loi de Jakob), tel que validé dans les maquettes.
- Composants : `NSStatusItem` existant, `NSMenu` standard, `NSMenuItem` standard pour chaque élément, `NSMenuItem.separator()` pour chaque séparateur. Aucun dessin personnalisé, aucune vue dans un élément, aucune image, aucune coche, aucun sous-menu.
- Couleurs, police, hauteur des lignes, surlignage, marges, coins, matériau : ceux du système, gérés par `NSMenu` (clair, sombre, contraste augmenté, transparence réduite). Aucune couleur fixée par l'application.
- Aucun nouveau composant, aucun écart au patron, aucune nouvelle navigation ni nouveau geste.

## Menu de l'icône

### Contenu attendu

Cinq lignes, toujours dans cet ordre (`menu.proposer.ordre`) :

1. Élément de dictée, une ligne : « Démarrer la dictée » au repos, « Arrêter la dictée » pendant une dictée (démarrage, préparation de la langue, écoute, écriture). Seul le libellé et l'action de cet élément changent, à la même place (`menu.proposer.pendant-la-dictee`).
2. Séparateur.
3. « Réglages… », une ligne. Les points de suspension sont un seul caractère `…` (U+2026), usage d'Apple pour un élément qui ouvre une fenêtre (`interface.parler-la-langue-du-mac.menu-dans-les-six-langues`).
4. Séparateur.
5. « Quitter », une ligne.

Les séparateurs isolent « Quitter » (action qui termine l'application) des autres éléments, et la dictée, action principale, en tête (loi de proximité, consistance avec les menus d'Apple).

Textes, un identifiant par texte dans le catalogue Fluent de chaque langue (`crates/macos/locales/<langue>/vox.ftl`). Les deux premiers existent déjà ; les deux derniers sont ajoutés par ce changement :

- `menu-demarrer-la-dictee`
  - de : « Diktat starten »
  - en : « Start Dictation »
  - es : « Iniciar dictado »
  - fr : « Démarrer la dictée »
  - it : « Avvia dettatura »
  - pt-BR : « Iniciar ditado »
- `menu-arreter-la-dictee`
  - de : « Diktat beenden »
  - en : « Stop Dictation »
  - es : « Detener dictado »
  - fr : « Arrêter la dictée »
  - it : « Interrompi dettatura »
  - pt-BR : « Parar ditado »
- `menu-reglages` (nouveau)
  - de : « Einstellungen… »
  - en : « Settings… »
  - es : « Ajustes… »
  - fr : « Réglages… »
  - it : « Impostazioni… »
  - pt-BR : « Ajustes… »
- `menu-quitter` (nouveau)
  - de : « Beenden »
  - en : « Quit »
  - es : « Salir »
  - fr : « Quitter »
  - it : « Esci »
  - pt-BR : « Sair »

Choix des textes : termes de macOS dans chaque langue (« Settings… » depuis macOS 13 en anglais, « Réglages… » en français, « Einstellungen… » en allemand, « Ajustes… » en espagnol et en portugais du Brésil, « Impostazioni… » en italien ; « Quit », « Quitter », « Beenden », « Salir », « Esci », « Sair »). « Quitter » reste sans le nom de l'application, comme l'exige la spécification. En allemand, « Diktat beenden » (arrêter la dictée) et « Beenden » (quitter) partagent un verbe mais restent distincts : le premier nomme toujours la dictée, et le séparateur les éloigne ; c'est l'usage de macOS en allemand.

### Taille et place

- Largeur : calculée par `NSMenu` sur le plus long libellé, aucune largeur fixée par l'application. Place : sous l'icône, choisie par macOS.
- Pire cas : « Interrompi dettatura » (italien, 20 caractères) ; allongé de 30 %, 26 caractères, environ 177 pt en 13 pt (6,8 pt par caractère, base des maquettes), plus les marges d'AppKit : environ 210 pt. Tient sur tout écran supporté par macOS 26 ; aucun texte tronqué, aucun retour à la ligne. Les libellés de réserve sont courts dans toutes les langues (« Einstellungen… », 14 caractères au plus).
- Hauteur : trois lignes standard et deux séparateurs, fixée par AppKit ; elle ne change pas entre le repos et la dictée (même nombre d'éléments).
- Largeur entre le repos et la dictée : peut varier de quelques points selon la langue (par exemple « Avvia dettatura » puis « Interrompi dettatura ») ; accepté, c'est le comportement standard d'un menu, et le menu est refermé entre deux états dans l'usage courant.

### États

- Repos : « Démarrer la dictée », séparateur, « Réglages… », séparateur, « Quitter » (`menu.proposer.repos`).
- Pendant une dictée (démarrage, préparation de la langue, écoute, écriture) : « Arrêter la dictée » à la place du premier élément, le reste identique.
- Vide : sans objet (les trois éléments sont toujours présents).
- Erreur : aucun message dans le menu. Un démarrage refusé faute d'autorisation ouvre l'accueil et laisse le menu tel quel (`menu.proposer.demarrage-refuse`).
- Chargement : sans objet (aucun élément n'attend de réponse ; le choix poste une demande et le menu se referme).
- Désactivé : aucun élément n'est jamais désactivé, ni sans autorisation (« Démarrer la dictée » ouvre alors l'accueil ; « Réglages… » et « Quitter » restent utiles), ni pendant la fin de l'application. L'interface ne porte pas de règle : le domaine ignore ce qui n'a plus de sens (`menu.proposer.quitter-puis-raccourci`, demandes ignorées après « Quitter »).
- Fin de l'application : aucune confirmation avant « Quitter », même pendant une dictée. La spécification fixe ce comportement (« Quitter » arrête sans écrire, l'application se termine) et le cadrage exclut l'annulation ; une confirmation serait un comportement absent de la spécification.

### Clavier et accessibilité

- Ouverture : clic sur l'icône, ou navigation clavier de macOS dans la barre des menus (⌃F8 pour atteindre les menus d'état, réglage « Accès clavier complet ») et VoiceOver. Rien à ajouter par l'application.
- Dans le menu ouvert : flèches haut et bas (les séparateurs sont sautés), Retour ou Espace pour choisir, Échap pour fermer, saisie des premières lettres pour aller à un élément. Comportement standard de `NSMenu`, non modifié.
- Équivalents clavier : aucun (`keyEquivalent` vide pour les trois éléments, `menu.proposer.ordre`). Aucun nouveau raccourci clavier n'est proposé : le raccourci de dictée existe déjà et ne peut pas s'écrire comme équivalent de menu ; ⌘Q et ⌘, ne seraient actifs que si l'application était au premier plan, ce qu'elle n'est jamais (application accessoire, `menu.proposer.premier-plan-garde`).
- Noms accessibles : le titre de chaque élément, lu tel quel par VoiceOver. Uniques sur le menu dans les six langues (vérifié sur les textes ci-dessus). Rôle « élément de menu » pour les trois, « séparateur » pour les deux autres.
- Identifiants d'accessibilité, stables quelle que soit la langue et l'état, utilisés par les tests : `vox.menu.dicter` (premier élément, même identifiant au repos et pendant une dictée), `vox.menu.reglages`, `vox.menu.quitter`.
- Focus : l'ouverture du menu n'active pas l'application et ne prend pas le focus clavier de l'application au premier plan ; après un choix, le focus revient à cette application (`menu.proposer.premier-plan-garde`). Aucun appel d'activation.
- Focus visible : surlignage système de l'élément sous le pointeur ou atteint au clavier (couleur d'accent de macOS, texte inversé), contraste assuré par le système.
- Cibles : lignes de menu standard d'AppKit sur toute la largeur du menu (environ 210 pt de large dans le pire cas) ; hauteur non modifiée par l'application.
- Couleur : aucune information portée par la couleur ; l'état de la dictée se lit dans le libellé du premier élément et dans la forme de l'icône.

### Textes

- Tous dans le catalogue de traduction, aucun texte écrit en dur ; aucune phrase construite par concaténation (chaque libellé est un texte entier).
- Chaque texte est non vide, sans espace au début ni à la fin ; celui des Réglages finit par `…` (un caractère), jamais `...` (`interface.parler-la-langue-du-mac.menu-dans-les-six-langues`).
- Langue : celle retenue au lancement selon les langues préférées du Mac (six langues, anglais sinon). Un changement de langue du Mac pendant que l'application tourne vaut au prochain lancement, comme pour les applications de macOS.
- Tient avec un texte 30 % plus long : largeur automatique du menu (voir le pire cas ci-dessus) ; couvert par les tests existants de place des traductions.

### Actions asynchrones

- Double choix : un choix referme le menu, donc un seul choix par ouverture. Deux ouvertures rapides postent deux demandes ; le domaine les juge à l'arrivée (« Réglages… » demande une ouverture à chaque fois, l'unicité de la fenêtre revient à la fonction Réglages ; un second « Quitter » ne fait rien de plus).
- Menu ouvert pendant un changement d'état de la dictée (fin par le silence, démarrage par le raccourci) : le libellé et l'action du premier élément changent ensemble ; un choix qui ne correspond plus à l'état est ignoré par le domaine (`menu.proposer.arreter-perime`, `menu.proposer.demarrer-perime`). Le menu ne lit jamais l'état lui-même.
- « Quitter » puis réouverture du menu avant la fin de l'application : le menu est montré tel quel, tout choix est ignoré ; l'icône disparaît dans les 3 s.
- Chargement : aucun ; aucune zone à réserver.

## Règles appliquées

- Loi de Jakob et consistance externe : menu d'état standard de macOS, libellés et points de suspension d'Apple, « Quitter » en dernier, séparé.
- Loi de Hick : trois éléments.
- Proximité (Gestalt) : séparateurs entre l'action de dictée, la fenêtre des Réglages et la fin de l'application.
- Contraste et théorie des couleurs : couleurs système uniquement, aucune information par la couleur seule.
- Loi de Fitts : lignes standard sur toute la largeur du menu.
- Architecture de l'interface : contenu attendu dimensionné (pire cas italien +30 %), noms accessibles uniques, identifiants d'accessibilité stables, textes au catalogue sans concaténation, l'interface ne porte pas de règle métier (le menu poste ce que montre son libellé, le domaine juge), une action par élément sans raccourci nouveau.
- Règle critique `panneau-d-ecoute.sans-focus` : non touchée ; le menu n'active pas l'application.
