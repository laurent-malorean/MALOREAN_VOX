#!/usr/bin/env bash
# Preuves du verdict de mutation (mutation_verdict de scripts/mutation-verdict.sh, lu par scripts/ci.sh) :
# il lit des résultats fabriqués (tmp/), sans lancer cargo-mutants. Un délai dépassé n'est pas une détection,
# une passe de référence en échec, une issue inconnue, une liste non vide sans résultat testable ou une erreur
# de l'outil refusent ; seul un périmètre vraiment vide passe sans mutant.
set -euo pipefail
REPO=$(cd "$(dirname "$0")/../.." && pwd)
readonly REPO
mkdir -p "$REPO/tmp"
# shellcheck source=scripts/mutation-verdict.sh
source "$REPO/scripts/mutation-verdict.sh"
failures=0

# fabriquer <baseline> <nombre:issue>… : dossier mutants.out avec mutants.json et outcomes.json.
fabriquer() {
  local dir baseline=$1 spec issues=()
  shift
  for spec in "$@"; do
    local i
    for ((i = 0; i < ${spec%%:*}; i++)); do issues+=("${spec#*:}"); done
  done
  dir=$(mktemp -d "$REPO/tmp/test-mutation.XXXXXX")
  jq -n --argjson n "${#issues[@]}" '[range($n) | {name: "mutant \(.)"}]' >"$dir/mutants.json"
  jq -n --arg baseline "$baseline" '$ARGS.positional as $issues
    | {outcomes: ([{scenario: "Baseline", summary: $baseline}]
      + [$issues[] | {scenario: {Mutant: {name: "m"}}, summary: .}])}' --args "${issues[@]}" >"$dir/outcomes.json"
  printf '%s' "$dir"
}

# attendre <nom> <code attendu : 0 ou 1> <texte attendu dans la sortie> <dossier> <code de cargo-mutants>
attendre() {
  local name=$1 code=$2 text=$3 dir=$4 exit_code=$5 out status=0
  out=$(mutation_verdict "$dir" "$exit_code" 2>&1) || status=$?
  if [ "$status" -ne "$code" ] || ! grep -qF -- "$text" <<<"$out"; then
    printf '✗ %s : code %s (attendu %s, texte « %s »)\n%s\n' "$name" "$status" "$code" "$text" "$out" >&2
    failures=$((failures + 1))
  else
    printf '✓ %s\n' "$name"
  fi
  rm -rf -- "$dir"
}

attendre "des délais dépassés seuls refusent" 1 "délai dépassé : 5" "$(fabriquer Success 5:Timeout)" 3
attendre "4 détectés sur 5 : exactement le seuil, accepté" 0 "détectés : 4" "$(fabriquer Success 4:CaughtMutant 1:MissedMutant)" 2
attendre "7 détectés, 1 survivant, 2 délais : 70 %, refusé" 1 "sous le seuil" "$(fabriquer Success 7:CaughtMutant 1:MissedMutant 2:Timeout)" 2
attendre "les non viables ne comptent ni pour ni contre" 0 "non viables : 3" "$(fabriquer Success 3:CaughtMutant 3:Unviable)" 0
attendre "passe de référence en échec refuse" 1 "passe de référence" "$(fabriquer Failure 3:CaughtMutant)" 0
attendre "liste non vide sans résultat testable refuse" 1 "aucun résultat testable" "$(fabriquer Success 4:Unviable)" 0
attendre "issue inconnue refuse" 1 "autre issue : 1" "$(fabriquer Success 4:CaughtMutant 1:Surprise)" 0

dir=$(mktemp -d "$REPO/tmp/test-mutation.XXXXXX")
printf '[]\n' >"$dir/mutants.json"
attendre "périmètre vide : aucun mutant" 0 "aucun mutant" "$dir" 0

dir=$(mktemp -d "$REPO/tmp/test-mutation.XXXXXX")
printf '[{"name":"m"}]\n' >"$dir/mutants.json"
attendre "liste non vide sans fichier de résultats refuse" 1 "sans résultat" "$dir" 0

attendre "erreur de l'outil (code 1) refuse malgré des résultats" 1 "erreur de l'outil (code 1)" "$(fabriquer Success 5:CaughtMutant)" 1
attendre "référence en échec côté outil (code 4) refuse" 1 "passe de référence" "$(fabriquer Failure 5:CaughtMutant)" 4
attendre "erreur interne (code 70) refuse" 1 "erreur de l'outil (code 70)" "$(fabriquer Success 5:CaughtMutant)" 70

[ "$failures" -eq 0 ] || { printf '%d échec(s)\n' "$failures" >&2; exit 1; }
