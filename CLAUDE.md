# MALOREAN_VOX

<!-- Manifeste du projet : seul point d'entrée des agents, 150 lignes au plus. -->

## Périmètre de lecture et d'écriture (règle absolue)

- **Interdit de lire ou d'écrire en dehors du dossier du projet MALOREAN_VOX**, pour l'agent principal comme pour tout sous-agent : ni le dossier personnel, ni les autres projets du Mac, ni leurs copies locales, ni le dossier temporaire du système (fichiers temporaires dans `tmp/` du projet).
- **Chemins relatifs uniquement**, à partir de la racine du projet (exemple : `tmp/ref/MALOREAN_NOTES`, jamais un chemin absolu).
- Les projets de référence (MALOREAN_NOTES, MALOREAN_DEVELOPER_TOOLBOX) se lisent uniquement depuis GitHub, clonés dans `tmp/ref/` (ignoré par Git), jamais depuis leur copie locale.

## Mission et profil

- Mission : dictée vocale pour macOS. On tapote un raccourci, on parle, le texte reconnu par le moteur de macOS s'écrit dans le champ actif de l'application au premier plan.
- Profil : application interactive, locale ; le son ne quitte jamais le Mac.
- Hors périmètre : voir les décisions de cadrage `archive/2026-12-07-cadrage-v1` (pas de signature, pas d'annulation, pas de « maintenir pour parler »).

## Boîte à outils

- Révision appliquée : voir `doc/toolbox/VERSION.json`.
- Copie des fiches de la boîte à outils : `doc/toolbox/`. On ne modifie jamais une copie (ni ces fiches, ni `.claude/agents/`, ni `.claude/commands/`, ni `doc/changes/_templates/`, ni `tools/toolbox-checks/`) : un besoin propre au projet s'écrit ici, une correction générale remonte dans la boîte à outils.
- Flux de développement (ordre de travail, TDD, seuils, contrôles) : `doc/toolbox/developer/driven-development/development-workflow.md`.
- Règles de conduite de l'agent : `doc/toolbox/developer/ai-agent/agent-practices.md`.

## Façon de travailler

- Toute évolution, tout bug, toute décision passe par la commande `/change <demande>`, qui mène l'équipe d'agents (QA, architecte, designer, développeur, juge).
- Développement en TDD : chaque critère d'acceptation est prouvé par un test écrit avant le code, au niveau fixé par la stratégie de test. Aucune vérification manuelle.
- Bug : `doc/toolbox/developer/driven-development/bug-fixing.md`. Exception à un contrôle : `doc/toolbox/developer/driven-development/check-exceptions.md`.
- Revue de dérive tous les 20 changements ou chaque mois : `doc/toolbox/developer/driven-development/drift-review.md`.

## Références du projet

- Ontologie : `doc/ontology/ontology.md`
- Spécifications : `doc/specs/` (revue des spécifications : `doc/specs/revue.md`)
- Stratégie de test : `doc/tests/strategie.md`
- Décisions : `doc/changes/archive/`
- Changements : `doc/changes/` (en cours), `doc/changes/archive/` (livrés)
- Architecture, volumes et budgets : `doc/architecture.md`
- Sécurité : `doc/security.md`
- Démarrage : `doc/bootstrap.md`
- Moteur de dictée repris de MALOREAN_NOTES (AGPL-3.0-or-later), lu depuis `tmp/ref/MALOREAN_NOTES`.

## Règles critiques

- `dictee.son-reste-sur-le-mac`
- `dictee.tout-arret-ecrit`
- `ecriture.refusee-en-saisie-securisee`
- `ecriture.jamais-hors-de-la-destination`
- `ecriture.jamais-apres-expiration`
- `ecriture.sans-presse-papiers`
- `panneau-d-ecoute.sans-focus`

## Décisions réservées à l'humain

Un point de cette liste n'est jamais tranché par un agent : il devient « ⚠ À clarifier » et remonte.
- Ambiguïté métier majeure. Les détails mineurs sont tranchés par l'agent, écrits en hypothèse dans la spécification avec leur critère.
- Changement de format de données ou de droits.
- Palette, navigation, nouveau patron d'interface, nouveau geste, raccourci clavier.
- Compromis de performance.
- Nouvelle dépendance structurante.
- Modification d'un seuil, d'un contrôle ou d'une règle.
- Signature de l'application : refusée, sujet clos ; ne jamais la reproposer.

L'agent décide seul : écran classique assemblé avec les composants et patrons existants ; cas d'usage dont les règles sont écrites ; remaniement sans changement de comportement ; documentation de ses choix.

## Commandes

- Barrière de commit : `scripts/ci.sh` (aussi lancée par le hook git ; documentation seule : contrôles communs seulement ; code inchangé : rien ne se rejoue).
- Fin de fonction : `scripts/ci.sh --fonction` (ajoute les tests des niveaux 3 et 4, sur le Mac de développement).
- Livraison : `scripts/ci.sh --livraison` (ajoute la mutation du code métier).
- Sens des dépendances : `scripts/controle-graphe.sh`.
- Hook : `git config core.hooksPath tools/toolbox-checks`.
- Contrôles communs : `python3 tools/toolbox-checks/toolbox_checks.py commit` (lancé par le hook git)
- Livraison d'un changement : `python3 tools/toolbox-checks/toolbox_checks.py release doc/changes/<nom> --archive`

## Seuils

Ceux du flux de développement, ou plus hauts ; jamais plus bas sans décision écrite. Aucun recul accepté.
- Code métier (domaine, cas d'usage) : lignes ≥ 90 %, branches ≥ 90 %, mutants détectés ≥ 80 %.
- Reste du code : lignes ≥ 80 %, branches ≥ 80 %.
- Exigences : 100 % des critères et des règles testables ont un test.

## Interface

- Lois UI : `doc/toolbox/design/ux-ui/law-of-ui.md` ; architecture de l'interface : `doc/toolbox/design/ux-ui/ui-architecture.md`.
- Interface native macOS (AppKit) : composants et usages d'Apple ; maquettes dans `doc/design/`.
- Langues de l'interface : allemand, anglais, espagnol, français, italien, portugais du Brésil.

## Environnements et données de test

- Tests de niveaux 3 et 4 sur le Mac de développement, par le lanceur de tests autorisé une fois (voir la stratégie de test). Voix de test produite par `say`, jamais d'enregistrement d'une personne.

## Droits de l'agent et limites

- Jamais de contournement d'un contrôle (`--no-verify`, test désactivé, seuil baissé).
- Jamais de secret affiché, copié ou commité (`_SECRET/`).
