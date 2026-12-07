# Spécification — Accueil, Réglages et menu de l'icône

État : **brouillon, à valider par l'utilisateur** (07/12/2026).

## Objet
Guider l'utilisateur pour accorder les autorisations, lui laisser régler la dictée, et donner accès à tout par l'icône de la barre des menus.

## Concepts utilisés
Accueil, Autorisation, Réglages, Langue de dictée, Micro, Bip, Lancement à l'ouverture de session, Raccourci de dictée, Icône de la barre des menus, Menu de l'icône, Langue de l'interface.

## Couverture
Stratégie : `doc/tests/strategie.md`. 0 critère testé (aucun code).

## Exigences

### accueil.montrer-au-lancement
Quand l'application se lance alors qu'une autorisation n'est pas accordée, le système doit ouvrir l'accueil.

#### Critères d'acceptation

##### accueil.montrer-au-lancement.autorisation-manquante
- Étant donné l'autorisation accessibilité non accordée
- Quand l'application se lance
- Alors l'accueil s'ouvre
- Niveau : 2 (cas d'usage, faux état des autorisations)
- Test : ❌ aucun

##### accueil.montrer-au-lancement.tout-accorde
- Étant donné les deux autorisations accordées
- Quand l'application se lance
- Alors l'accueil ne s'ouvre pas
- Niveau : 2 (cas d'usage)
- Test : ❌ aucun

### accueil.guider
Le système doit montrer dans l'accueil, pour chaque autorisation, son état, à quoi elle sert, et un bouton qui la demande ou ouvre la page des Réglages système où l'accorder.

#### Critères d'acceptation

##### accueil.guider.accessibilite
- Étant donné l'autorisation accessibilité non accordée
- Quand l'utilisateur clique sur son bouton dans l'accueil
- Alors macOS ouvre la page « Confidentialité et sécurité › Accessibilité » des Réglages système
- Niveau : 2 (cas d'usage, faux ouvreur des Réglages système)
- Test : ❌ aucun

##### accueil.guider.micro
- Étant donné l'autorisation micro jamais demandée
- Quand l'utilisateur clique sur son bouton dans l'accueil
- Alors macOS demande l'accès au micro
- Niveau : 2 (cas d'usage)
- Test : ❌ aucun

### accueil.suivre
Quand une autorisation devient accordée, le système doit mettre à jour l'accueil sans relancer l'application.

#### Critères d'acceptation

##### accueil.suivre.accorde-dans-macos
- Étant donné l'accueil ouvert et l'autorisation accessibilité non accordée
- Quand l'utilisateur l'accorde dans les Réglages système
- Alors l'accueil la montre accordée en quelques secondes, et le raccourci de dictée fonctionne sans relancer
- Niveau : 2 (cas d'usage, faux état des autorisations qui change)
- Test : ❌ aucun

### accueil.conclure
Quand les deux autorisations sont accordées, le système doit le dire dans l'accueil et rappeler le raccourci de dictée.

#### Critères d'acceptation

##### accueil.conclure.pret
- Étant donné l'accueil ouvert
- Quand la seconde autorisation devient accordée
- Alors l'accueil dit « Tout est prêt : tapotez ⌘ droite pour dicter. »
- Niveau : 2 (cas d'usage) et 4 (bout en bout)
- Test : ❌ aucun

### reglages.appliquer
Quand l'utilisateur change un réglage, le système doit l'appliquer et le garder tout de suite, sans bouton « Enregistrer ».

#### Critères d'acceptation

##### reglages.appliquer.relance
- Étant donné les bips activés dans les Réglages
- Quand l'utilisateur relance l'application
- Alors les bips sont toujours activés
- Niveau : 3 (adaptateur : fichier des réglages)
- Test : ❌ aucun

### reglages.choisir-la-langue-de-dictee
Règle appliquée : ontologie › langue-de-dictee.fixe-pendant-la-dictee

Le système doit proposer comme langue de dictée les langues que macOS sait transcrire, la langue du Mac par défaut.

#### Critères d'acceptation

##### reglages.choisir-la-langue-de-dictee.defaut
- Étant donné un Mac en français et aucun choix de l'utilisateur
- Quand l'utilisateur ouvre les Réglages
- Alors la langue de dictée est « Français (France) »
- Niveau : 2 (cas d'usage)
- Test : ❌ aucun

##### reglages.choisir-la-langue-de-dictee.pendant-la-dictee
- Étant donné une dictée en cours en français
- Quand l'utilisateur choisit l'anglais
- Alors la dictée en cours reste en français et la suivante sera en anglais
- Niveau : 1 (domaine)
- Test : ❌ aucun

### reglages.choisir-le-micro
Le système doit proposer les micros branchés, celui de macOS par défaut.

#### Critères d'acceptation

##### reglages.choisir-le-micro.liste
- Étant donné deux micros branchés
- Quand l'utilisateur ouvre les Réglages
- Alors les deux sont proposés, plus « Micro de macOS », choisi par défaut
- Niveau : 2 (cas d'usage, faux catalogue des micros)
- Test : ❌ aucun

### reglages.lancer-a-l-ouverture-de-session
Là où le lancement à l'ouverture de session est activé, le système doit démarrer l'application à l'ouverture de la session macOS.

#### Critères d'acceptation

##### reglages.lancer-a-l-ouverture-de-session.defaut
- Étant donné une première installation
- Quand l'utilisateur ouvre les Réglages
- Alors « Lancer à l'ouverture de session » est décoché
- Niveau : 1 (domaine)
- Test : ❌ aucun

### reglages.lire-un-fichier-illisible
Règle appliquée : ontologie › reglages.illisibles-mis-de-cote

Si le fichier des réglages est illisible au lancement, alors le système doit le mettre de côté et appliquer les valeurs par défaut.

#### Critères d'acceptation

##### reglages.lire-un-fichier-illisible.abime
- Étant donné un fichier des réglages abîmé
- Quand l'application se lance
- Alors le fichier est renommé et gardé, non réécrit
- Et les valeurs par défaut s'appliquent
- Niveau : 1 (domaine) et 3 (adaptateur : fichier mis de côté)
- Test : ❌ aucun

### reglages.rouvrir-l-accueil
Quand l'utilisateur choisit « Ouvrir l'accueil » dans les Réglages, le système doit ouvrir l'accueil.

#### Critères d'acceptation

##### reglages.rouvrir-l-accueil.bouton
- Étant donné les Réglages ouverts
- Quand l'utilisateur choisit « Ouvrir l'accueil »
- Alors l'accueil s'ouvre
- Niveau : 2 (cas d'usage)
- Test : ❌ aucun

### menu.proposer
Le système doit proposer dans le menu de l'icône « Démarrer la dictée » (ou « Arrêter la dictée » pendant une dictée), « Réglages… » et « Quitter ».

#### Critères d'acceptation

##### menu.proposer.repos
- Étant donné aucune dictée en cours
- Quand l'utilisateur ouvre le menu de l'icône
- Alors il voit « Démarrer la dictée », « Réglages… » et « Quitter »
- Niveau : 2 (cas d'usage) et 4 (bout en bout)
- Test : ❌ aucun

### interface.parler-la-langue-du-mac
Le système doit afficher l'interface dans la langue du Mac si c'est l'allemand, l'anglais, l'espagnol, le français, l'italien ou le portugais du Brésil, et en anglais sinon.

#### Critères d'acceptation

##### interface.parler-la-langue-du-mac.italien
- Étant donné un Mac en italien
- Quand l'application se lance
- Alors le menu de l'icône est en italien
- Niveau : 1 (domaine)
- Test : ❌ aucun

##### interface.parler-la-langue-du-mac.japonais
- Étant donné un Mac en japonais
- Quand l'application se lance
- Alors le menu de l'icône est en anglais
- Niveau : 1 (domaine)
- Test : ❌ aucun

## Critères de succès
- Un nouvel utilisateur dicte son premier texte en suivant l'accueil, sans autre aide.

## Hypothèses
- Aucune.

## Hors périmètre
- Choix de la langue de l'interface dans les Réglages (elle suit le Mac).
- Signature Apple et notarisation.
