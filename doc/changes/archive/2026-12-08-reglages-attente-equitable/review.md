# Revue — reglages-attente-equitable

<!-- Le juge ajoute un passage à la fin à chaque évaluation. Le dernier verdict compte.
     La ligne « Verdict » contient exactement « Accepté » ou « À reprendre ».
     La ligne « Révision » cite le commit jugé (git rev-parse HEAD) : aucun fichier hors
     de doc/ ne doit changer après lui, sinon un nouveau passage est requis. -->

## Passage 1
Verdict : Accepté
Révision : 9696163829f76f3f293522e36a3d7ba0911e2053

### Mesures du juge
- Dossier de travail propre (`git status` vide) ; branche partie de `main` `ce91384`, à jour.
- Rouge rejoué par le juge : les deux tests de `attente.rs` posés sur le code de `ce91384` échouent (« le second a renoncé après 1.211s, avant 2s » ; opérations 0, 2 et 5 en `Err(SettingsFileError)`). Le test et le code dans le même commit sont justifiés au bilan et le rouge est réel.
- Stabilité : 10 passages de `cargo nextest run -p infrastructure --test reglages`, 88 tests, 10 réussis, 2,87 à 3,03 s.
- Barrière : `cargo fmt --check` et `clippy -D warnings` passent ; suite instrumentée 1 274 tests, tous réussis.
- Couverture (branche) : métier lignes 99,58 %, branches 98,80 % ; reste lignes 96,63 %, branches 85,48 %. Sur `main` : métier identique, reste 96,61 % et 85,47 %. Aucun recul ; `settings_file.rs` : lignes 97,8 %, branches 86,7 %.
- Mutation ciblée (`--re 'Turn|all_turns|lock_settings_dir'`, tests de `infrastructure`) : 9 tués, 0 survivant, 10 non viables, 2 délais dépassés. Les deux délais dépassés (`!=` en `==` ligne 478, `+=` en `*=` ligne 492) sont de vraies détections. Leur journal montre `a_turn_kept_without_end_makes_the_waiting_save_fail_after_a_bounded_wait_and_change_nothing` en échec après 10 s (« l'attente du second est bornée: Timeout ») ; seul le reste de la suite (variantes sans attente de `concurrence.rs`) attend sans fin.
- Code de la file :
  - pas de famine : file servie dans l'ordre d'arrivée, et aucune opération ne repasse devant (le tour est pris seulement si personne ne le tient et si l'on est en tête) ;
  - pas de fuite de tour : le tour est rendu par `Drop` sur erreur d'E/S, sur échec du `flock` et pendant une panique (`panic = "unwind"` par défaut) ; celui qui renonce quitte la file ;
  - pas d'interblocage avec le `flock` : le verrou des tours n'est jamais tenu pendant une E/S, et le `flock` est rendu avant le tour (ordre des champs) ;
  - aucun appel imbriqué dans le code de production (trois appels de `lock_settings_dir`, aucun sous un autre).
- Borne de 2 s cohérente avec le délai de 1 s : celui qui tient le tour peut attendre le `flock` 1 s, et la borne s'applique par tour gardé, pas à l'attente cumulée.
- Trois critères existants (écriture pendant la mise de côté, écriture pendant la reprise, mises de côté simultanées) : leur texte ne fixe aucune durée, l'issue écrite (échec sans rien modifier) est inchangée ; le passage de 1 s à 2 s est écrit dans la proposition et au bilan.

### Points
- [mineur] `doc/changes/reglages-attente-equitable/tasks.md`, bilan — La cause est un défaut réel, prouvé par un test déterministe. Rien ne prouve pourtant que ce défaut a produit l'échec observé. Dans la rafale, le verrou ne couvre que le renommage (le temporaire s'écrit avant). Perdre 200 essais en 1 s suppose donc des renommages très lents (E/S saturées pendant la couverture), et l'ancien code n'a pas été remesuré dans la condition d'origine. Une seule tenue du verrou de plus de 2 s ferait encore échouer la rafale. — Attendu : le noter au bilan comme cause probable ; si l'échec revient, mesurer la durée des tenues du verrou.
- [mineur] `crates/infrastructure/src/settings_file.rs`, `TURN_CHANGED` — Une seule variable de réveil sert tous les dossiers. Un réveil venu d'un autre dossier ne compte pas comme une tranche, et la tranche en cours est perdue : des changements de tour sur un autre dossier, plus fréquents que 10 ms, prolongeraient sans fin l'attente bornée. C'est sans effet dans l'application, qui n'a qu'un dossier. — Attendu : une variable de réveil par dossier, ou cette limite écrite dans le commentaire.
- [mineur] `crates/infrastructure/tests/reglages/concurrence.rs`, `fichier_temporaire.rs` — Les critères qui parlent de « deux instances » ou de « huit instances » les simulent par des fils d'un même processus : ils ne passent plus que par la file, plus par le verrou entre processus. Ce verrou reste prouvé par `verrou-non-obtenu` et `verrou-libere-apres-arret`. Le « doute » du rapport de cohérence reste ouvert, sans décision. — Attendu : un essai entre deux vrais processus (le processus enfant de `verrou-libere-apres-arret` existe déjà), ou une reformulation de ces critères.
- [mineur] `doc/specs/accueil-et-reglages.md`, `reglages.appliquer.verrou-non-obtenu` et hypothèse de `reglages.appliquer.attente-dans-l-application` — Le cas reste à écrire où une autre instance tient le verrou pendant que plusieurs opérations de la même instance attendent leur tour. La k-ième échoue alors après environ k s, au-delà du « au plus 1 s ». — Attendu : écrire ce cas dans l'hypothèse (ou le borner).
- [mineur] `crates/infrastructure/tests/reglages/concurrence.rs`, variantes sans attente — Quand l'attente bornée est cassée, ces tests attendent sans fin. La mutation classe alors le mutant en « délai dépassé » au lieu de « tué », alors que la preuve dédiée échoue. — Attendu : borner ces tests eux-mêmes (fil séparé et `recv_timeout`, ou délai de nextest qui arrête le test) pour qu'un tel mutant soit compté tué.
