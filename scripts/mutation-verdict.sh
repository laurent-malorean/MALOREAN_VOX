#!/usr/bin/env bash
# Verdict de la mutation du code métier : lu par scripts/ci.sh (étape « Mutation ») et prouvé par
# scripts/tests/test-mutation.sh. Se lit avec `source`, ne s'exécute pas seul.
# Seuil : CLAUDE.md, « Seuils » (mutants détectés ≥ 80 %).
readonly MUTATION_MIN=80

# Identité d'un mutant : les champs communs à mutants.json et à outcomes.json (scénario Mutant) dans cargo-mutants 27.1.0.
# Même définition pour les deux rapports, sinon l'ensemble attendu et l'ensemble évalué ne se comparent pas. Les clés
# sont triées à tous les niveaux : mutants.json les écrit par ordre alphabétique, outcomes.json dans l'ordre de l'outil.
readonly MUTANT_KEY_JQ='def key: {name, package, file, function, genre, replacement, span}
  | walk(if type == "object" then to_entries | sort_by(.key) | from_entries else . end) | tojson;'

# mutation_verdict <dossier mutants.out> <code de sortie de cargo-mutants>
# Codes de cargo-mutants : 0 tout détecté, 2 mutants manqués, 3 délais dépassés ; 1 (usage), 4 (passe de référence
# en échec), 70 (erreur interne) et tout autre code sont des erreurs de l'outil. Retourne 0 si le verdict est bon,
# 1 sinon, avec le motif sur la sortie d'erreur. Trois conditions, dans l'ordre :
#   1. exécution valide : code de sortie, rapports lisibles, passe de référence réussie, aucune issue inconnue ;
#   2. exhaustivité : l'ensemble attendu (mutants.json) est exactement l'ensemble évalué (scénarios Mutant d'outcomes.json),
#      sans mutant manquant, sans résultat en double, sans résultat d'un mutant inconnu ;
#   3. seulement alors le score = détectés / (détectés + survivants + délais dépassés) : un délai dépassé n'est pas
#      une détection ; les non viables ne comptent ni pour ni contre.
mutation_verdict() {
  local dir=$1 status=$2 mutants="$1/mutants.json" outcomes="$1/outcomes.json"
  case "$status" in
    0 | 2 | 3) ;;
    4) printf '  ✗ passe de référence en échec (code 4)\n' >&2; return 1 ;;
    *) printf "  ✗ erreur de l'outil (code %s)\n" "$status" >&2; return 1 ;;
  esac
  [ -f "$mutants" ] || { printf '  ✗ liste des mutants absente\n' >&2; return 1; }
  jq -e 'type == "array" and all(.[]; type == "object")' "$mutants" >/dev/null 2>&1 \
    || { printf '  ✗ mutants.json illisible (JSON invalide ou pas une liste de mutants)\n' >&2; return 1; }
  if [ "$(jq length "$mutants")" -eq 0 ]; then printf '  aucun mutant\n'; return 0; fi
  [ -f "$outcomes" ] || { printf '  ✗ mutants listés, mais mutation sans résultat (code %s)\n' "$status" >&2; return 1; }
  jq -e '(.outcomes | type) == "array" and all(.outcomes[]; type == "object")' "$outcomes" >/dev/null 2>&1 \
    || { printf '  ✗ outcomes.json illisible (JSON invalide ou sans liste de résultats)\n' >&2; return 1; }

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

  # 1. Exécution valide.
  if [ "$baseline_all" -eq 0 ] || [ "$baseline_ok" -ne "$baseline_all" ]; then
    printf '  ✗ passe de référence absente ou en échec : les résultats ne prouvent rien\n' >&2; return 1
  fi
  if [ "$other" -ne 0 ]; then printf '  ✗ autre issue inconnue : %d\n' "$other" >&2; return 1; fi

  # 2. Exhaustivité : attendus (mutants.json) contre évalués (scénarios Mutant d'outcomes.json).
  local expected evaluated missing duplicates unknown listed_twice tenths
  read -r expected evaluated missing duplicates unknown listed_twice tenths < <(jq -r -n \
    --slurpfile m "$mutants" --slurpfile o "$outcomes" "$MUTANT_KEY_JQ"'
    ($m[0] | map(key)) as $exp
    | [$o[0].outcomes[] | select(.scenario | type == "object" and has("Mutant")) | .scenario.Mutant | key] as $ev
    | ($exp | unique) as $set
    | ($set - $ev | length) as $missing
    | ([$ev | group_by(.)[] | select(.[0] as $k | $set | index($k)) | length - 1] | add // 0) as $dup
    | ([$ev[] | select(. as $k | $set | index($k) | not)] | length) as $unknown
    | [($exp | length), ($ev | length), $missing, $dup, $unknown, (($exp | length) - ($set | length)),
       ((($set | length) - $missing) * 1000 / ($exp | length) | floor)] | @tsv')
  printf '  attendus : %d, évalués : %d, manquants : %d, doublons : %d, inconnus : %d, complétude : %d.%d %%\n' \
    "$expected" "$evaluated" "$missing" "$duplicates" "$unknown" "$((tenths / 10))" "$((tenths % 10))"
  if [ "$listed_twice" -ne 0 ]; then
    printf '  ✗ mutants.json liste %d mutant(s) en double : attendu ambigu\n' "$listed_twice" >&2; return 1
  fi
  if [ "$missing" -ne 0 ] || [ "$duplicates" -ne 0 ] || [ "$unknown" -ne 0 ]; then
    printf '  ✗ campagne incomplète ou incohérente : le score ne prouve rien\n' >&2; return 1
  fi

  # 3. Score.
  local testable=$((caught + missed + timeout))
  if [ "$testable" -eq 0 ]; then
    printf '  ✗ mutants listés, mais aucun résultat testable (tous non viables)\n' >&2; return 1
  fi
  printf '  score : %d/%d (seuil %d %%, délais dépassés non comptés comme détectés)\n' "$caught" "$testable" "$MUTATION_MIN"
  if [ $((100 * caught)) -lt $((MUTATION_MIN * testable)) ]; then
    printf '  ✗ mutation sous le seuil\n' >&2; return 1
  fi
}
