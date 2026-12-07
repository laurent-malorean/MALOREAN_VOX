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

- Écoute du clavier de tout le Mac par une écoute bas niveau (`CGEventTap` en écoute seule), reconnaissance du tapotement selon la règle de MALOREAN_NOTES (relâché en 500 ms au plus, sans autre touche entre les deux).
- Pas le moniteur global d'événements d'AppKit : il ne voit pas les événements simulés, donc le raccourci ne serait pas testable sans humain (essai des coutures du 07/12/2026).
- Couvert par l'autorisation d'accessibilité (vérifié).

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

## Résultat de l'essai des coutures de test (07/12/2026)

- **Voix** : un fichier produit par `say` est transcrit par le moteur de macOS sans micro ; trois passages donnent un texte identique, en 0,16 s une fois le modèle chargé. La transcription n'est pas fidèle mot pour mot à la phrase dite : les tests la comparent à une transcription de référence.
- **Clavier** : un « ⌘ droite » simulé est vu par l'écoute bas niveau, pas par le moniteur global d'AppKit (d'où le choix ci-dessus).
- **Frappe** : l'application cible reçoit exactement un texte court (accents, guillemets, émoji) et un texte de 2 000 caractères (2 067 unités UTF-16), stable en 1,2 s.
- **Autorisation et reconstruction** : une application signée localement perd l'accessibilité à chaque reconstruction (son empreinte change). Parade pour les tests : un **lanceur de tests** stable, autorisé une fois et jamais reconstruit ; les programmes qu'il lance héritent de son autorisation et se reconstruisent librement (vérifié).
- **Autorisation accordée en cours de route** : un programme qui interroge macOS régulièrement voit l'autorisation passer à accordée, sans relance (observé au premier passage). Un refus persistant venait d'une ancienne ligne des Réglages système qui ne désignait plus la version construite.
- Point ouvert pour les utilisateurs : chaque nouvelle version de VOX devra être réautorisée (accessibilité, sans doute micro). L'accueil doit le prendre en charge.
