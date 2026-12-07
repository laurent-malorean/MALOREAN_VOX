# Architecture — MALOREAN_VOX

État : posée le 07/12/2026 avec le squelette. Règles de la boîte à outils : `doc/toolbox/developer/archi/architecture.md`. Les règles métier vivent dans l'ontologie, pas ici.

## Responsabilités

Un espace de travail Cargo, cinq crates, et deux programmes Swift lancés par l'application.

- `domain` : règles pures (dictée et ses états, texte reconnu, silence, tapotement, raccourci, réglages, langue de l'interface). Ne dépend de rien, ni du système ni d'une bibliothèque hors tests.
- `application` : cas d'usage (dicter, choisir le raccourci, régler, guider à l'accueil) et **ports** vers le système : moteur de dictée, écoute du clavier, écrivain, autorisations, catalogue des micros, horloge, réglages, interface.
- `infrastructure` : adaptateurs des ports. Seule crate qui lance des processus et lit ou écrit des fichiers (réglages en JSON). Elle construit et pilote les programmes Swift.
- `macos` : interface native (AppKit par `objc2`) : icône et menu, panneau d'écoute sans focus, Réglages, accueil. Seule crate où le code non sécurisé est permis, module par module : chaque module qui en a besoin le déclare en tête (`#![expect(unsafe_code, reason = …)]`), précédé de sa ligne `exception: unsafe_code — <motif>` ; l'interdiction reste celle de tout l'espace de travail.
- `app` : le binaire `malorean-vox`. Assemble adaptateurs, interface et cas d'usage ; aucune règle.
- Programme Swift `vox-moteur` (repris de MALOREAN_NOTES) : une dictée = un processus. Ouvre le micro reçu (ou celui de macOS), transcrit par SpeechAnalyzer, ou transcrit un fichier audio (couture des tests).
- Programme Swift `vox-clavier` : un processus pour toute la vie de l'application. Écoute le clavier de tout le Mac (`CGEventTap` en écoute seule), écrit le texte par frappe simulée et refuse d'écrire en saisie sécurisée. Il hérite des autorisations de l'application.

Outils de test, hors de l'application livrée : `tools/lanceur-de-tests` (application autorisée une fois pour l'accessibilité, qui lance les tests des niveaux 3 et 4) et `tools/pilote` (pilote Swift de l'accessibilité pour le niveau 4, et programme de moteur en échec pour les essais).

Choix de l'agent : clavier et frappe vivent en Swift, comme la voix, pour qu'aucun appel système non sécurisé ne soit écrit en Rust hors de l'interface.

## Sens des dépendances

- `domain` ← `application` ← `infrastructure`, `macos` ← `app`.
- `infrastructure` et `macos` ne se connaissent pas : ils n'implémentent que les ports de `application`.
- Contrôle : `scripts/controle-graphe.sh`, à chaque commit. Il refuse une liaison hors de ce graphe, une crate inconnue, un effet système (`std::fs`, `std::process`, `std::net`) hors de `infrastructure`, une exception sans raison ou périmée, et une analyse vide. Chaque refus est prouvé sur une violation volontaire par `scripts/tests/test-controle-graphe.sh`.
- Heure : jamais lue directement (`SystemTime::now`, `Instant::now` refusés par les lints) ; toujours par le port de l'horloge.

## Contrats

- Rust ↔ programmes Swift : une ligne JSON par message, dans les deux sens. Source unique : les types de l'adaptateur Rust de chaque programme. Chaque message doit être prouvé au niveau 3 par un aller-retour avec le vrai programme, caractères spéciaux et tailles limites compris (texte de 2 000 caractères avec accents et émoji) : ces tests sont écrits mais n'ont pas encore tourné dans leur ensemble (autorisations du Mac). Les faux du niveau 2 rejouent ces mêmes messages.
- Réglages : un fichier JSON lu et écrit par l'infrastructure. Un fichier illisible est mis de côté, jamais réécrit (`reglages.illisibles-mis-de-cote`).
- Textes de l'interface : fichiers Fluent (`.ftl`), une source par langue.

## Volumes et budgets

- Une dictée à la fois. Texte écrit : 2 000 caractères mesurés en 1,2 s par la frappe simulée (essai du 07/12/2026).
- Début d'écoute moins de 500 ms après le tapotement (critère de succès de la dictée, à mesurer au niveau 4 : pas encore mesuré).

## Commandes de contrôle

- `scripts/ci.sh` : barrière de commit (aussi lancée par le hook git). `--fonction` : fin de fonction, ajoute les tests du Mac (niveaux 3 et 4). `--livraison` : ajoute la mutation du code métier.
- Couverture des branches : mesurée avec la chaîne stable ouverte aux options instables (`RUSTC_BOOTSTRAP=1`), pour la mesure seulement.
