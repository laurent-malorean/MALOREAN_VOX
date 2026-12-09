# Stratégie de test — MALOREAN_VOX

État : **validé par l'utilisateur** (07/12/2026).

Développement en TDD : chaque critère d'acceptation est prouvé par un test automatique écrit avant le code. Aucun critère n'est « vérification manuelle ».

## Le principe

Le cœur de VOX est fait d'interactions avec macOS (micro, raccourci global, frappe dans une autre application, fenêtres sans focus). Pour les tester sans humain, chaque interaction passe par une **couture** : un point où un test remplace la vraie source par une source maîtrisée.

- **Voix** : le moteur de dictée accepte un fichier audio à la place du micro. Les fichiers sont produits hors ligne par la synthèse vocale de macOS (`say -o`), donc reproductibles et sans enregistrement humain.
- **Clavier** : le raccourci de dictée est déclenché par des événements clavier simulés (`CGEvent`), comme une vraie pression. Ces événements sont communs à tout le Mac : toute autre instance de MALOREAN_VOX (l'application installée, l'application d'essai d'un autre dossier de travail) les entendrait et écrirait dans l'application cible. Les tests du Mac refusent donc de simuler un événement tant qu'une autre instance tourne ; la quitter avant `scripts/ci.sh --fonction` ou `--livraison` (`archive/2026-12-09-tests-mac-stables`).
- **Champ actif** : une petite **application cible de test** (un champ de texte) reçoit l'écriture et rend ce qu'elle a reçu.
- **Écrans** : l'icône, le menu, le panneau d'écoute, l'accueil et les Réglages se lisent et se pilotent par l'API d'accessibilité de macOS, sur l'application réellement construite.
- **Micro choisi** : aucun second micro n'est requis. Au niveau 2, un faux catalogue des micros et le faux moteur de dictée prouvent que l'identifiant du micro choisi est transmis au moteur. Pour le micro de macOS, le faux moteur ne reçoit aucun identifiant de micro. Au niveau 3, le programme du moteur de dictée reçoit l'identifiant de l'appareil d'entrée par défaut du Mac de test, choisi explicitement, ouvre ce micro et rapporte l'identifiant du micro ouvert (événement « micro ouvert ») ; lancé sans identifiant, il ouvre le micro par défaut de macOS et rapporte le même identifiant. La voix, elle, passe par un fichier audio : ce critère ne prouve que l'ouverture du bon micro.
- **Temps** : une horloge de test remplace l'horloge réelle (silence de 30 s, tapotement de 500 ms, message de 3 s), sans attente réelle.

## Les quatre niveaux

| Niveau | Ce qu'il prouve | Outil | Où il tourne |
|---|---|---|---|
| 1. Domaine | Règles pures : dictée et ses états, texte reconnu, silence, tapotement, raccourci (analyse, refus), réglages (lecture, valeurs par défaut, fichier illisible), langue de l'interface | Tests Rust, tests par propriétés (`proptest`) | Partout, en quelques secondes |
| 2. Cas d'usage | Enchaînements avec des faux : faux moteur de dictée qui rejoue des événements écrits d'avance, faux écrivain, faux état des autorisations, fausse horloge | Tests Rust | Partout |
| 3. Adaptateurs sur macOS | Chaque couture réelle, seule : moteur de dictée alimenté par un fichier audio ; micro ouvert d'après l'identifiant reçu ; frappe vers l'application cible ; raccourci par événements simulés ; saisie sécurisée ; presse-papiers intact | Tests d'intégration Rust + programme Swift | Sur le Mac, autorisations accordées |
| 4. Bout en bout | Peu de parcours, sur l'application construite : raccourci simulé → fichier audio → texte dans l'application cible ; menu, panneau d'écoute et accueil lus par l'accessibilité | Pilote de test Swift (accessibilité) | Sur le Mac, autorisations accordées |

- Les niveaux 1 et 2 portent la grande majorité des critères et tournent à chaque commit.
- Les niveaux 3 et 4 exigent les autorisations micro et accessibilité : ils tournent sur le Mac de développement, pas sur les serveurs de GitHub (macOS n'y laisse pas accorder l'accessibilité).
- Couverture visée : celle de la boîte à outils (code métier ≥ 90 % des lignes et des branches, mutants détectés ≥ 80 %).
- Calcul de la mutation (`scripts/mutation-verdict.sh`, prouvé par `scripts/tests/test-mutation.sh`) : détectés / (détectés + survivants + délais dépassés) ≥ 80 % ; un délai dépassé n'est pas une détection, les non viables ne comptent pas. Le verdict refuse aussi une passe de référence en échec, une issue inconnue, une liste de mutants sans aucun résultat testable et toute erreur de l'outil (code de sortie autre que 0, 2 ou 3).

## Coutures prouvées (essai du 07/12/2026)

Les trois coutures tiennent (détail : `archive/2026-12-07-choix-techniques-v1`) :

1. Voix : un fichier produit par `say` est transcrit hors micro, à l'identique d'un passage à l'autre. Les tests comparent à une transcription de référence enregistrée, pas à la phrase dite.
2. Clavier : un « ⌘ droite » simulé est vu par l'écoute bas niveau du clavier (`CGEventTap`), que VOX utilise donc.
3. Frappe : l'application cible reçoit exactement 2 000 caractères avec accents, guillemets et émoji.

État au 07/12/2026 (revue de dérive) : les niveaux 1 et 2 tournent à chaque commit ; les tests des niveaux 3 et 4 sont écrits et compilent, mais n'ont pas encore tourné dans leur ensemble : ils attendent les autorisations du lanceur, données au test final de l'application. Tant qu'ils n'ont pas passé, la livraison d'une fonction est refusée.

Les niveaux 3 et 4 passent par un **lanceur de tests** : une petite application autorisée une fois pour l'accessibilité et jamais reconstruite. Les tests et l'application construite, lancés par elle, héritent de son autorisation.
