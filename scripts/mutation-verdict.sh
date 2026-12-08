#!/usr/bin/env bash
# Verdict de la mutation du code métier : lu par scripts/ci.sh (étape « Mutation ») et prouvé par
# scripts/tests/test-mutation.sh. Se lit avec `source`, ne s'exécute pas seul.
# Seuil : CLAUDE.md, « Seuils » (mutants détectés ≥ 80 %).
readonly MUTATION_MIN=80

# mutation_verdict <dossier mutants.out> <code de sortie de cargo-mutants>
# Codes de cargo-mutants : 0 tout détecté, 2 mutants manqués, 3 délais dépassés ; 1 (usage), 4 (passe de référence
# en échec), 70 (erreur interne) et tout autre code sont des erreurs de l'outil. Retourne 0 si le verdict est bon,
# 1 sinon, avec le motif sur la sortie d'erreur.
# Score = détectés / (détectés + survivants + délais dépassés) : un délai dépassé n'est pas une détection.
mutation_verdict() {
  local dir=$1 status=$2 mutants="$1/mutants.json" outcomes="$1/outcomes.json"
  case "$status" in
    0 | 2 | 3) ;;
    4) printf '  ✗ passe de référence en échec (code 4)\n' >&2; return 1 ;;
    *) printf "  ✗ erreur de l'outil (code %s)\n" "$status" >&2; return 1 ;;
  esac
  [ -f "$mutants" ] || { printf '  ✗ liste des mutants absente\n' >&2; return 1; }
  if [ "$(jq length "$mutants")" -eq 0 ]; then printf '  aucun mutant\n'; return 0; fi
  [ -f "$outcomes" ] || { printf '  ✗ mutants listés, mais mutation sans résultat (code %s)\n' "$status" >&2; return 1; }

  local baseline_ok baseline_all caught missed timeout unviable other
  baseline_all=$(jq '[.outcomes[] | select(.scenario == "Baseline")] | length' "$outcomes")
  baseline_ok=$(jq '[.outcomes[] | select(.scenario == "Baseline" and .summary == "Success")] | length' "$outcomes")
  caught=$(jq '[.outcomes[] | select(.summary == "CaughtMutant")] | length' "$outcomes")
  missed=$(jq '[.outcomes[] | select(.summary == "MissedMutant")] | length' "$outcomes")
  timeout=$(jq '[.outcomes[] | select(.summary == "Timeout")] | length' "$outcomes")
  unviable=$(jq '[.outcomes[] | select(.summary == "Unviable")] | length' "$outcomes")
  other=$(jq '[.outcomes[] | select(.scenario != "Baseline"
    and (.summary | IN("CaughtMutant", "MissedMutant", "Timeout", "Unviable") | not))] | length' "$outcomes")
  printf '  détectés : %d, survivants : %d, délai dépassé : %d, non viables : %d, autre issue : %d\n' \
    "$caught" "$missed" "$timeout" "$unviable" "$other"

  if [ "$baseline_all" -eq 0 ] || [ "$baseline_ok" -ne "$baseline_all" ]; then
    printf '  ✗ passe de référence absente ou en échec : les résultats ne prouvent rien\n' >&2; return 1
  fi
  if [ "$other" -ne 0 ]; then printf '  ✗ autre issue inconnue : %d\n' "$other" >&2; return 1; fi
  local testable=$((caught + missed + timeout))
  if [ "$testable" -eq 0 ]; then
    printf '  ✗ mutants listés, mais aucun résultat testable (tous non viables)\n' >&2; return 1
  fi
  printf '  score : %d/%d (seuil %d %%, délais dépassés non comptés comme détectés)\n' "$caught" "$testable" "$MUTATION_MIN"
  if [ $((100 * caught)) -lt $((MUTATION_MIN * testable)) ]; then
    printf '  ✗ mutation sous le seuil\n' >&2; return 1
  fi
}
