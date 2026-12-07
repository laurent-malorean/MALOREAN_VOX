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
