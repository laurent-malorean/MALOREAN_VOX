#!/usr/bin/env bash
# CI locale de MALOREAN_VOX (seuils : CLAUDE.md, « Seuils » ; niveaux de test : doc/tests/strategie.md).
#   scripts/ci.sh             BARRIÈRE DE COMMIT : fichiers privés, mise en forme, lints, dépendances (licences,
#                             failles), sens des dépendances, preuves des scripts, tests des niveaux 1 et 2 avec
#                             couverture (lignes et branches : code métier ≥ 90 %, reste ≥ 80 %), contrôles communs.
#                             Un changement de documentation seule (doc/, *.md) ne joue que les contrôles communs.
#   scripts/ci.sh --fonction  FIN DE FONCTION : la barrière, puis l'application d'essai (scripts/construire-app.sh
#                             --essais) et les tests des niveaux 3 et 4 (marqués `#[ignore = "mac: …"]`), qui exigent
#                             les autorisations du Mac de développement.
#   scripts/ci.sh --livraison LIVRAISON : la fin de fonction, puis la mutation du code métier (≥ 80 % détectés).
# Rien ne se rejoue sur du code inchangé : l'empreinte du dernier code validé est gardée par mode.
set -euo pipefail
cd "$(dirname "$0")/.."
# Les contrôles communs relancent la CI (commit_commands de toolbox-checks.json) : la CI déjà en cours ne se relance pas.
[ -z "${VOX_CI_EN_COURS:-}" ] || exit 0
export VOX_CI_EN_COURS=1
readonly BUSINESS_MIN=90 REST_MIN=80 MUTATION_MIN=80
readonly BUSINESS_CRATES='crates/(domain|application)/'
readonly PRIVATE_PATHS=(_SECRET CLAUDE.local.md)
# motif : assemblage des adaptateurs et de l'interface, sans règle ; prouvé par les parcours de bout en bout (niveau 4).
readonly COVERAGE_IGNORED='crates/app/src/main\.rs'
GIT_DIR_OF_WORKTREE=$(git rev-parse --path-format=absolute --git-dir)
readonly GIT_DIR_OF_WORKTREE
mode=barriere
case "${1:-}" in
  "") ;;
  --fonction) mode=fonction ;;
  --livraison) mode=livraison ;;
  *) printf 'usage : scripts/ci.sh [--fonction | --livraison]\n' >&2; exit 2 ;;
esac

# shellcheck source=secrets.sh
. scripts/secrets.sh

step() { printf '\n▶ %s\n' "$1"; }
fail() { printf '✗ %s\n' "$1" >&2; exit 1; }

# Fichiers changés par rapport au dernier commit : indexés, modifiés, nouveaux.
changed_files() {
  { git diff --cached --name-only; git diff --name-only; git ls-files --others --exclude-standard; } | sort -u
}

# Empreinte du code (tout fichier suivi ou nouveau, hors documentation) : contenu et noms.
code_fingerprint() {
  git ls-files -co --exclude-standard | grep -vE '^doc/|\.md$' | sort | while read -r f; do
    [ -f "$f" ] && printf '%s  %s\n' "$(git hash-object "$f")" "$f"
  done | shasum | cut -d' ' -f1
}

common_checks() {
  secrets
  step "Contrôles communs (vocabulaire, traçabilité, exceptions, décisions)"
  python3 tools/toolbox-checks/toolbox_checks.py commit
}

# Détecteur de secrets (doc/security.md, scripts/secrets.sh) : contenu indexé en local, commits poussés sur GitHub Actions.
secrets() {
  local status=0
  step "Secrets ($([ -n "${GITHUB_ACTIONS:-}" ] && echo 'commits poussés' || echo 'contenu indexé'))"
  secrets_scan . || status=$?
  case $status in
    0) ;;
    1) fail "secret détecté" ;;
    *) fail "analyse des secrets impossible (code $status)" ;;
  esac
}

private_files() {
  step "Fichiers privés jamais suivis"
  local p
  for p in "${PRIVATE_PATHS[@]}"; do
    [ -z "$(git ls-files -- "$p")" ] || fail "$p est suivi par Git"
  done
}

# Seuils de couverture par groupe : lignes et branches. Un groupe sans rien à mesurer passe.
check_coverage() {
  local report=$1
  jq -r --arg biz "$BUSINESS_CRATES" '
    .data[0].files[] | [(if (.filename | test($biz)) then "metier" else "reste" end),
      .summary.lines.count, .summary.lines.covered, .summary.branches.count, .summary.branches.covered] | @tsv' "$report" \
    | awk -F'\t' -v bmin="$BUSINESS_MIN" -v rmin="$REST_MIN" '
      { lc[$1] += $2; lv[$1] += $3; bc[$1] += $4; bv[$1] += $5 }
      END {
        bad = 0
        n = split("metier reste", groups, " ")
        for (i = 1; i <= n; i++) {
          g = groups[i]; min = (g == "metier") ? bmin : rmin
          if (lc[g] == 0) { printf "  %s : rien à mesurer\n", g; continue }
          lp = 100 * lv[g] / lc[g]; bp = (bc[g] == 0) ? 100 : 100 * bv[g] / bc[g]
          printf "  %s : lignes %.1f %% (%d/%d), branches %.1f %% (%d/%d), seuil %d %%\n", g, lp, lv[g], lc[g], bp, bv[g], bc[g], min
          if (lp < min || bp < min) bad = 1
        }
        exit bad
      }' || fail "couverture sous le seuil"
}

rust_barrier() {
  step "Mise en forme"
  cargo fmt --all --check
  step "Lints"
  cargo clippy --locked --workspace --all-targets --quiet -- -D warnings
  step "Dépendances (licences, failles, sources)"
  cargo deny --log-level error check
  step "Sens des dépendances et effets système"
  scripts/controle-graphe.sh
  step "Preuves des scripts"
  local t
  for t in scripts/tests/*.sh; do "$t"; done
  step "Tests des niveaux 1 et 2, avec couverture"
  report=""
  mkdir -p tmp && report=$(mktemp "tmp/couverture.XXXXXX")
  trap 'rm -f -- "$report"' EXIT
  # La couverture des branches est encore une option instable du compilateur : RUSTC_BOOTSTRAP l'ouvre sur la
  # chaîne stable, pour la mesure seulement (le binaire livré n'est pas construit ainsi).
  RUSTC_BOOTSTRAP=1 cargo llvm-cov nextest --locked --workspace --branch --no-tests=warn \
    --ignore-filename-regex "$COVERAGE_IGNORED" --json --summary-only --output-path "$report"
  check_coverage "$report"
}

mac_tests() {
  step "Tests des niveaux 3 et 4 (Mac de développement, par le lanceur de tests autorisé)"
  # Construits hors du lanceur ; le lanceur ne fait que les jouer, avec son autorisation accessibilité.
  # L'application d'essai (niveau 4) est construite d'abord : les tests de bout en bout la lancent.
  scripts/construire-app.sh --essais
  cargo nextest run --locked --workspace --run-ignored only --no-run
  scripts/lanceur-de-tests.sh cargo nextest run --locked --workspace --run-ignored only --no-tests=warn
}

mutation() {
  step "Mutation du code métier"
  local out=tmp/mutants status=0
  rm -rf "$out" && mkdir -p "$out"
  # Copie de travail de cargo-mutants dans tmp/ du dépôt principal, jamais dans le dossier temporaire du système
  # (CLAUDE.md) ni dans l'arbre copié (un worktree se recopierait sans fin).
  local copy
  copy="$(dirname "$(git rev-parse --path-format=absolute --git-common-dir)")/tmp/mutants-copie"
  mkdir -p "$copy"
  # --cap-lints true : un mutant qui ne déclenche qu'un avertissement (-D warnings) est jugé par les tests au lieu
  # d'être écarté comme non viable ; plus de mutants réellement testés, contrôle plus strict (droit donné par l'humain, 07/12).
  # --test-tool nextest : l'outil par défaut échoue déjà sur le code non modifié (tests de documentation de macos).
  TMPDIR="$copy" cargo mutants --package domain --package application --output "$out" --no-shuffle \
    --cap-lints true --test-tool nextest || status=$?
  local caught missed
  if [ ! -f "$out/mutants.out/outcomes.json" ]; then
    [ "$(jq length "$out/mutants.out/mutants.json")" -eq 0 ] || fail "mutation sans résultat (code $status)"
    printf '  aucun mutant\n'; return
  fi
  caught=$(jq '[.outcomes[] | select(.summary == "CaughtMutant" or .summary == "Timeout")] | length' "$out/mutants.out/outcomes.json")
  missed=$(jq '[.outcomes[] | select(.summary == "MissedMutant")] | length' "$out/mutants.out/outcomes.json")
  if [ $((caught + missed)) -eq 0 ]; then printf '  aucun mutant\n'; return; fi
  printf '  mutants détectés : %d/%d (seuil %d %%)\n' "$caught" $((caught + missed)) "$MUTATION_MIN"
  [ $((100 * caught)) -ge $((MUTATION_MIN * (caught + missed))) ] || fail "mutation sous le seuil (code $status)"
}

if ! changed_files | grep -qvE '^doc/|\.md$' && [ "$mode" = barriere ] && [ -n "$(changed_files)" ]; then
  common_checks
  printf '\n✓ documentation seule : contrôles communs verts\n'
  exit 0
fi

stamp="$GIT_DIR_OF_WORKTREE/ci-$mode"
fingerprint=$(code_fingerprint)
if [ -f "$stamp" ] && [ "$(cat "$stamp")" = "$fingerprint" ]; then
  common_checks
  printf '\n✓ code inchangé depuis la dernière CI « %s » verte\n' "$mode"
  exit 0
fi

private_files
rust_barrier
common_checks
[ "$mode" = barriere ] || mac_tests
[ "$mode" != livraison ] || mutation
printf '%s\n' "$fingerprint" >"$stamp"
printf '\n✓ CI « %s » verte\n' "$mode"
