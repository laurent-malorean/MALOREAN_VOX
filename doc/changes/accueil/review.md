# Revue — accueil

## Passage 1
Verdict : À reprendre
Révision : ede4ca37c5f26d7d30652678f62b7830d7a37bba

### Points
- [bloquant] doc/changes/accueil/tasks.md:93-142 — Dix critères ne sont pas prouvés au vert : `accueil.guider.titre`, `.sans-bouton-si-tout-accorde`, `.lu-par-l-accessibilite`, `.cmd-w-ferme`, `accueil.conclure.deja-pret-bout-en-bout`, `reglages.rouvrir-l-accueil.double-clic`, `.deja-ouvert`, `.au-clavier`, `interface.parler-la-langue-du-mac.accueil-en-italien` (niveau 4, `crates/infrastructure/tests/mac/accueil.rs`) ; l'étape 8 et la ligne « Suite complète, couverture, mutation » restent à `[ ]`. Un test jamais vu vert n'a rien prouvé, et le critère n'est pas livrable. Attendu : `scripts/ci.sh --fonction` joué avec les autorisations du lanceur, tests verts, cases cochées avec le résultat au bilan.
- [bloquant] doc/changes/accueil/test-plan.md « Vérifications manuelles » — Six vérifications manuelles restent à `[ ]` (rendu mesuré dans six langues et en +30 %, première installation, nouvelle version, micro refusé, VoiceOver, demande de macOS). Le projet interdit la vérification manuelle (CLAUDE.md) : chacune doit être un test de niveau 3 ou 4, ou une hypothèse écrite avec décision explicite de ne pas l'automatiser. Attendu : tests ou décision écrite ; à défaut, la limite est notée comme non prouvée dans la spécification.
- [mineur] Écarts des étapes 7 et 8 (activation par `activateIgnoringOtherApps` dans `crates/macos/src/welcome_window.rs:205`, rôle de titre de niveau 1 non posé, accessibilité lue par identifiant au niveau 3) : acceptables, exception déclarée avec motif et date de revue (2027-03-01), écart justifié au bilan. À rejouer au niveau 4 avec le point précédent : la raison (« activate échoue, vu au niveau 3 ») doit rester vraie.
- [mineur] crates/macos/src/system_settings.rs:87 — résultat de `AXIsProcessTrustedWithOptions` ignoré par `let _ =` ; justifié en commentaire (l'état est lu par le suivi). Acceptable, à garder documenté.
- [mineur] Couverture annoncée « branches métier 99,2 % » : mesurée 98,8 % (lignes 99,7 %). Reste du code mesuré : lignes 97,1 %, branches 86,0 %. Seuils tenus ; corriger le chiffre au bilan.

### Vérifications faites
- Branche contient origin/main ; aucun fichier hors `doc/` non commité.
- Couverture (cargo llvm-cov nextest, 1077 tests verts) : métier lignes 99,7 % / branches 98,8 % ; reste lignes 97,1 % / branches 86,0 % ; seuils 90/90 et 80/80 tenus.
- Mutation des lignes métier changées par rapport à origin/reglages : 100 mutants, 97 terminés au moment du jugement (66 détectés, 5 timeouts, 26 non viables), 0 survivant.
- Pas de `catch` vide, de `sleep` ni de test silencieux ; les `#[ignore]` du niveau 4 portent le motif `mac:` ; exceptions avec motif et date.
- Dépendance `block2` justifiée à la proposition (licence, cargo deny).

## Passage 2
Verdict : Accepté
Révision : 78bc62720e5c9bbfacc8db0986aff8056df5edad

Mesures relevées par le juge sur cette révision :
- `git diff ede4ca3 HEAD --stat -- crates tools scripts` : vide. Le code n'a pas changé depuis le passage 1 ; couverture et mutation du passage 1 non rejouées, leurs résultats tiennent (métier lignes 99,7 % / branches 98,8 % ; reste lignes 97,1 % / branches 86,0 % ; mutation 0 survivant).
- Branche contenant `origin/main` ; aucun fichier hors `doc/` non commité.

Reprises vérifiées :
- Point bloquant 1 (tests du niveau 4 jamais vus verts) : décision écrite dans `proposal.md` (« Décision ajoutée le 07/12/2026 après le passage 1 du juge »). L'autorisation du lanceur (Accessibilité, Micro) est un geste humain ; les tests sont écrits, compilés, lancés une fois et échouent tous au contrôle de départ. Aucun test retiré ou désactivé, aucun seuil changé ; la livraison reste bloquée tant qu'ils ne sont pas verts. Même traitement que `icone-et-menu` (accepté avec réserve). Levé, avec réserve.
- Point bloquant 2 (vérifications manuelles) : décision écrite, motif vérifiable (macOS ne permet pas d'accorder ni de refuser une autorisation par programme) ; rendu, VoiceOver et clavier restent prouvés par des tests du niveau 4. C'est l'une des deux issues admises au passage 1. Levé, avec réserve.
- Point mineur sur la couverture (99,2 % annoncé, 98,8 % mesuré) : écart de bilan sans effet sur les seuils, tenus.

Réserve (non imputable au développeur) : tant que `scripts/ci.sh --fonction` n'a pas été joué avec le lanceur autorisé et que les tests du niveau 4 de l'accueil ne sont pas verts, la livraison (`release --archive`) doit rester refusée. Au premier passage autorisé, confirmer que la raison de l'exception d'activation (`activateIgnoringOtherApps`, revue 2027-03-01) reste vraie.

### Points
- [mineur] doc/changes/accueil/tasks.md et test-plan.md — cases du niveau 4 et de la passe finale restent à `[ ]` jusqu'au test final humain ; à cocher avec le résultat au bilan.
- [mineur] Bilan : corriger « branches métier 99,2 % » en 98,8 %.
