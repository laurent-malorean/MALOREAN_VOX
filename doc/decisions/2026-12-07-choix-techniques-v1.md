# Choix techniques de la V1 (07/12/2026)

Validés par l'utilisateur le 07/12/2026. Spécification fonctionnelle : `doc/specs/dictee.md`.

## Moteur de dictée

- Repris de MALOREAN_NOTES : programme Swift séparé, lancé par l'application, qui utilise le moteur de reconnaissance vocale de macOS (SpeechAnalyzer, macOS 26).
- Dialogue par lignes JSON (texte provisoire, texte fixé, niveau du micro, erreurs). Aucun code non sécurisé côté Rust.
- Règles reprises : texte provisoire fixé à l'arrêt, arrêt après 30 s de silence, préparation de la langue.

## Écriture dans le champ actif

- Frappe simulée portant directement le texte (`CGEvent` avec chaîne Unicode), sans presse-papiers.
- Pas de détection du champ actif : le texte est toujours envoyé, sauf en saisie sécurisée (champ de mot de passe), détectée par macOS.
- Fait dans le programme Swift.

## Raccourci global

- Écoute du clavier de tout le Mac (moniteur global d'événements), reconnaissance du tapotement selon la règle de MALOREAN_NOTES (relâché en 500 ms au plus, sans autre touche entre les deux).
- Supposé couvert par l'autorisation d'accessibilité : à vérifier par l'essai.

## Interface

- Native, pilotée depuis Rust par `objc2` et `objc2-app-kit` : icône de la barre des menus, panneau flottant sans focus, Réglages, accueil.
- Code non sécurisé enfermé dans une seule partie du code, avec exception écrite et motivée.
- Traductions en fichiers Fluent (`.ftl`), comme MALOREAN_NOTES.

## Organisation du code

- Comme MALOREAN_NOTES : domaine (règles pures), application (ports et cas d'usage « dicter »), infrastructure (programme Swift, réglages en JSON), interface macOS, binaire.
- Sens des dépendances contrôlé par script.

## Construction

- `cargo` compile le programme Swift (`swiftc`) ; un script assemble l'application `.app` et la signe localement.
- Lancement à l'ouverture de session par `SMAppService`.

## Socle et contrôles

- Boîte à outils installée par son script : ses fichiers sont copiés et commités dans le projet (version notée dans `doc/toolbox/VERSION.json`). Le clone servant à l'installation est jetable.
- CI adaptée de MALOREAN_NOTES : mise en forme, lints stricts, licences des dépendances, tests, couverture, mutation du domaine en arrière-plan.

## Essai avant de coder

À lever par un programme jetable dans `essais/` :

- le raccourci « ⌘ droite » fonctionne dans toutes les applications avec la seule autorisation d'accessibilité ;
- la frappe simulée fonctionne dans Safari, Chrome, Notes, Mail, VS Code, Terminal, Slack et Word ;
- macOS attribue les autorisations micro et accessibilité à l'application, alors que c'est le programme Swift lancé par elle qui écoute et écrit.

## Résultat de l'essai (07/12/2026)

- **Raccourci** : « ⌘ droite » tapoté reconnu dans toutes les applications testées (VS Code, Slack, Notes, Firefox), tapotements mesurés de 58 à 117 ms. L'autorisation d'accessibilité suffit : aucune autre autorisation demandée.
- **Frappe simulée** : texte écrit dans les applications testées, validé par l'utilisateur.
- **Autorisations** : accessibilité et micro accordées à l'application, alors que c'est le programme Swift lancé par elle qui écoute et écrit.
- **Détection du champ actif abandonnée** : macOS répond « aucune valeur » dans VS Code et Slack, et « fenêtre sans champ modifiable » dans Google Docs sous Firefox, qui est pourtant un champ de texte. Décision validée : le texte est toujours envoyé, sauf en saisie sécurisée.
- Non testé, à la demande de l'utilisateur : champ de mot de passe.
