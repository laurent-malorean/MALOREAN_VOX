# Changement — accueil

## Demande
Sixième fonction de la V1 : l'accueil. L'ouvrir au lancement quand une autorisation manque, ou avec le message de nouvelle version quand l'autorisation accessibilité est perdue après une mise à jour ; montrer l'état de chaque autorisation (accessibilité, micro), à quoi elle sert et un bouton pour l'accorder ; suivre l'accord fait dans macOS sans relancer l'application ; conclure par « Tout est prêt » avec le raccourci de dictée en vigueur ; l'ouvrir aussi depuis le bouton « Ouvrir l'accueil » des Réglages. Spécification : `doc/specs/accueil-et-reglages.md`. Maquette : `doc/design/ecrans.md`.

## Exigences touchées
- `accueil.montrer-au-lancement`
- `accueil.nouvelle-version`
- `accueil.guider`
- `accueil.suivre`
- `accueil.conclure`
- `reglages.rouvrir-l-accueil`
- `interface.parler-la-langue-du-mac`

## Confrontation
- Concepts et règles touchés : Accueil, Autorisation (accessibilité, micro), Fichier des réglages (champ « déjà autorisé »), Raccourci de dictée (texte de conclusion), Écoute du clavier (mise en route après l'accord).
- Contradictions : aucune.
- Classement : évolution voulue (fonction nouvelle, spécification validée par l'utilisateur, décision de cadrage `archive/2026-12-07-cadrage-v1`, « Nouvelle version et autorisation accessibilité »).

## Décision
Choix de l'agent (droit donné par l'humain le 07/12/2026 : « je te donne les droits ») :
- L'accueil part de la branche `reglages` : il lit et écrit le fichier des réglages (champ « déjà autorisé ») et partage la spécification des Réglages. La préparation (QA, architecte, designer) avance en parallèle du code des Réglages ; le code de l'accueil commence quand les Réglages sont fusionnés dans `main`.
- Le critère `reglages.rouvrir-l-accueil.bouton`, laissé ouvert par les Réglages, se termine ici.
- Alternative écartée : partir de `main` ; la spécification commune, très modifiée par les Réglages, donnerait des conflits à chaque fusion.
- Conséquences : l'accueil se fusionne après les Réglages.
- Remplace : aucune.

## Impacts
- Ontologie : à compléter par le plan technique (fenêtre de l'accueil, suivi des autorisations).
- Spécification : à compléter par le QA.
- Autres endroits qui supposaient l'ancienne règle : écoute du clavier mise en route seulement au lancement ; demande d'autorisation faite par la dictée.
- Dépendances ajoutées : `block2` 0.6 en dépendance directe de `crates/macos` (bloc Objective-C de la réponse à la demande d'accès au micro), ajoutée à l'étape 6 le 07/12/2026. Déjà présente en dépendance indirecte (`objc2-av-foundation`, `objc2-app-kit`), version 0.6.2 résolue, même auteur et même série qu'`objc2` 0.6.5 ; licence MIT (acceptée par `deny.toml`) ; seule dépendance : `objc2` ; `Cargo.lock` ne change que par la ligne `block2` de `macos` ; `cargo deny check` : advisories, bans, licenses, sources ok. `NSWorkspace` et la fonction `block2` d'`objc2-av-foundation` sont déjà dans les fonctions par défaut : aucune fonction à activer, aucune crate nouvelle.

## Hors périmètre
- Retrait d'une autorisation pendant que l'application tourne (hors périmètre de la spécification).
- Signature et notarisation.
