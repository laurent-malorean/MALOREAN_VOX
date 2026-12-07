# Stratégie de test — MALOREAN_VOX

État : **brouillon, à valider par l'utilisateur** (07/12/2026).

Développement en TDD : chaque critère d'acceptation est prouvé par un test automatique écrit avant le code. Aucun critère n'est « vérification manuelle ».

## Le principe

Le cœur de VOX est fait d'interactions avec macOS (micro, raccourci global, frappe dans une autre application, fenêtres sans focus). Pour les tester sans humain, chaque interaction passe par une **couture** : un point où un test remplace la vraie source par une source maîtrisée.

- **Voix** : le moteur de dictée accepte un fichier audio à la place du micro. Les fichiers sont produits hors ligne par la synthèse vocale de macOS (`say -o`), donc reproductibles et sans enregistrement humain.
- **Clavier** : le raccourci de dictée est déclenché par des événements clavier simulés (`CGEvent`), comme une vraie pression.
- **Champ actif** : une petite **application cible de test** (un champ de texte) reçoit l'écriture et rend ce qu'elle a reçu.
- **Écrans** : l'icône, le menu, le panneau d'écoute, l'accueil et les Réglages se lisent et se pilotent par l'API d'accessibilité de macOS, sur l'application réellement construite.
- **Temps** : une horloge de test remplace l'horloge réelle (silence de 30 s, tapotement de 500 ms, message de 3 s), sans attente réelle.

## Les quatre niveaux

| Niveau | Ce qu'il prouve | Outil | Où il tourne |
|---|---|---|---|
| 1. Domaine | Règles pures : dictée et ses états, texte reconnu, silence, tapotement, raccourci (analyse, refus), réglages (lecture, valeurs par défaut, fichier illisible), langue de l'interface | Tests Rust, tests par propriétés (`proptest`) | Partout, en quelques secondes |
| 2. Cas d'usage | Enchaînements avec des faux : faux moteur de dictée qui rejoue des événements écrits d'avance, faux écrivain, faux état des autorisations, fausse horloge | Tests Rust | Partout |
| 3. Adaptateurs sur macOS | Chaque couture réelle, seule : moteur de dictée alimenté par un fichier audio ; frappe vers l'application cible ; raccourci par événements simulés ; saisie sécurisée ; presse-papiers intact | Tests d'intégration Rust + programme Swift | Sur le Mac, autorisations accordées |
| 4. Bout en bout | Peu de parcours, sur l'application construite : raccourci simulé → fichier audio → texte dans l'application cible ; menu, panneau d'écoute et accueil lus par l'accessibilité | Pilote de test Swift (accessibilité) | Sur le Mac, autorisations accordées |

- Les niveaux 1 et 2 portent la grande majorité des critères et tournent à chaque commit.
- Les niveaux 3 et 4 exigent les autorisations micro et accessibilité : ils tournent sur le Mac de développement, pas sur les serveurs de GitHub (macOS n'y laisse pas accorder l'accessibilité).
- Couverture visée : celle de la boîte à outils (code métier ≥ 90 % des lignes et des branches, mutants détectés ≥ 80 %).

## Ce qui reste à prouver avant de coder

Un essai jetable doit montrer que les trois coutures tiennent :

1. Le moteur de reconnaissance vocale de macOS transcrit un fichier audio produit par `say`, hors ligne, avec un texte stable d'une fois sur l'autre.
2. Un événement clavier simulé « ⌘ droite » est vu comme un tapotement par l'écoute globale du clavier.
3. L'application cible de test reçoit exactement le texte écrit par la frappe simulée, accents, guillemets et émoji compris, y compris pour un texte de 2 000 caractères.

Si l'une échoue, la stratégie est revue avant toute ligne de code.
