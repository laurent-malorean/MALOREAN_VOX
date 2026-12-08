#!/usr/bin/env bash
# Preuves du verdict de mutation (mutation_verdict de scripts/mutation-verdict.sh, lu par scripts/ci.sh) :
# il lit des résultats fabriqués (tmp/), sans lancer cargo-mutants. Un délai dépassé n'est pas une détection,
# une passe de référence en échec, une issue inconnue, une liste non vide sans résultat testable ou une erreur
# de l'outil refusent ; seul un périmètre vraiment vide passe sans mutant. L'exhaustivité est prouvée aussi : une campagne
# partielle, un doublon, un résultat inconnu ou un rapport illisible refusent avant tout calcul de score.
set -euo pipefail
REPO=$(cd "$(dirname "$0")/../.." && pwd)
readonly REPO
mkdir -p "$REPO/tmp"
# shellcheck source=scripts/mutation-verdict.sh
source "$REPO/scripts/mutation-verdict.sh"
failures=0

# Mutant au format réel de cargo-mutants 27.1.0 (champs communs à mutants.json et outcomes.json : name, package,
# file, function, span, replacement, genre ; mutants.json ajoute « diff », outcomes.json ajoute le résultat).
readonly MUTANT_JQ='def mutant($i): {name: "crates/domain/src/x.rs:\($i):5: replace f -> bool with true",
  package: "domain", file: "crates/domain/src/x.rs",
  function: {function_name: "f", return_type: "-> bool",
    span: {start: {line: $i, column: 1}, end: {line: ($i + 1), column: 2}}},
  span: {start: {line: $i, column: 5}, end: {line: $i, column: 9}}, replacement: "true", genre: "FnValue"};'

# fabriquer <baseline> <nombre:issue>… : dossier mutants.out avec mutants.json et outcomes.json, un résultat par mutant.
fabriquer() {
  local dir baseline=$1 spec issues=()
  shift
  for spec in "$@"; do
    local i
    for ((i = 0; i < ${spec%%:*}; i++)); do issues+=("${spec#*:}"); done
  done
  dir=$(mktemp -d "$REPO/tmp/test-mutation.XXXXXX")
  jq -n "$MUTANT_JQ"' [range($ARGS.positional | length) | mutant(.) + {diff: "--- x"}]' --args "${issues[@]}" >"$dir/mutants.json"
  jq -n "$MUTANT_JQ"' $ARGS.positional as $issues
    | {outcomes: ([{scenario: "Baseline", summary: $baseline}]
      + [range($issues | length) | {scenario: {Mutant: mutant(.)}, summary: $issues[.]}])}' \
    --arg baseline "$baseline" --args "${issues[@]}" >"$dir/outcomes.json"
  printf '%s' "$dir"
}

# modifier <dossier> <fichier> <filtre jq> : transforme un des deux rapports, puis rend le dossier.
modifier() {
  local dir=$1 file=$2
  jq "$MUTANT_JQ $3" "$dir/$file" >"$dir/$file.new" && mv "$dir/$file.new" "$dir/$file"
  printf '%s' "$dir"
}

# ecrire <dossier> <fichier> <contenu> : remplace un des deux rapports, puis rend le dossier.
ecrire() {
  printf '%s' "$3" >"$1/$2"
  printf '%s' "$1"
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

# Exhaustivité : l'ensemble attendu (mutants.json) doit être l'ensemble évalué (scénarios Mutant d'outcomes.json).
attendre "campagne complète : 100 % de complétude, score calculé" 0 "complétude : 100.0 %" "$(fabriquer Success 5:CaughtMutant)" 0
attendre "campagne complète : attendus et évalués affichés" 0 "attendus : 5, évalués : 5, manquants : 0, doublons : 0, inconnus : 0" "$(fabriquer Success 5:CaughtMutant)" 0
attendre "campagne complète sous le seuil refusée" 1 "sous le seuil" "$(fabriquer Success 3:CaughtMutant 2:MissedMutant)" 2
attendre "campagne complète avec un non viable et un survivant" 0 "non viables : 1" "$(fabriquer Success 8:CaughtMutant 1:Unviable 1:MissedMutant)" 2

attendre "campagne partielle (2 résultats sur 20, tous détectés) refusée malgré un score de 100 %" 1 "manquants : 18" \
  "$(modifier "$(fabriquer Success 20:CaughtMutant)" outcomes.json '.outcomes |= .[:3]')" 0
attendre "campagne partielle : taux de complétude affiché" 1 "complétude : 10.0 %" \
  "$(modifier "$(fabriquer Success 20:CaughtMutant)" outcomes.json '.outcomes |= .[:3]')" 0
attendre "un mutant sans résultat refuse" 1 "manquants : 1" \
  "$(modifier "$(fabriquer Success 9:CaughtMutant 1:MissedMutant)" outcomes.json 'del(.outcomes[-1])')" 2
attendre "un résultat en double refuse" 1 "doublons : 1" \
  "$(modifier "$(fabriquer Success 5:CaughtMutant)" outcomes.json '.outcomes += [.outcomes[1]]')" 0
attendre "un doublon ne masque pas un mutant manquant (même nombre de résultats)" 1 "manquants : 1" \
  "$(modifier "$(fabriquer Success 5:CaughtMutant)" outcomes.json '.outcomes[5] = .outcomes[1]')" 0
attendre "un résultat d'un mutant inconnu refuse" 1 "inconnus : 1" \
  "$(modifier "$(fabriquer Success 5:CaughtMutant)" outcomes.json '.outcomes[5].scenario.Mutant.span.start.line = 999')" 0
attendre "plus de résultats que de mutants refuse" 1 "évalués : 6" \
  "$(modifier "$(fabriquer Success 5:CaughtMutant)" outcomes.json '.outcomes += [{scenario: {Mutant: mutant(77)}, summary: "CaughtMutant"}]')" 0
attendre "un mutant listé deux fois dans mutants.json : attendu ambigu, refusé" 1 "en double" \
  "$(modifier "$(fabriquer Success 3:CaughtMutant)" mutants.json '. += [.[0]]')" 0
attendre "même nom mais genre différent : mutant inconnu" 1 "inconnus : 1" \
  "$(modifier "$(fabriquer Success 3:CaughtMutant)" outcomes.json '.outcomes[3].scenario.Mutant.genre = "BinaryOperator"')" 0

attendre "mutants.json illisible refuse" 1 "mutants.json illisible" "$(ecrire "$(fabriquer Success 3:CaughtMutant)" mutants.json '{pas du json')" 0
attendre "outcomes.json illisible refuse" 1 "outcomes.json illisible" "$(ecrire "$(fabriquer Success 3:CaughtMutant)" outcomes.json '{pas du json')" 0
attendre "mutants.json qui n'est pas une liste refuse" 1 "mutants.json illisible" "$(ecrire "$(fabriquer Success 3:CaughtMutant)" mutants.json '{}')" 0
attendre "outcomes.json sans liste de résultats refuse" 1 "outcomes.json illisible" "$(ecrire "$(fabriquer Success 3:CaughtMutant)" outcomes.json '{}')" 0
attendre "passe de référence absente refuse" 1 "passe de référence" \
  "$(modifier "$(fabriquer Success 3:CaughtMutant)" outcomes.json '.outcomes |= map(select(.scenario != "Baseline"))')" 0

# Rapport réel de cargo-mutants 27.1.0 (4 mutants ; seul le chemin personnel de la chaîne d'outils a été remplacé).
copie=$(mktemp -d "$REPO/tmp/test-mutation.XXXXXX")
cp "$REPO/scripts/tests/fixtures/mutation-rapport-reel/"*.json "$copie/"
attendre "rapport réel de cargo-mutants : complet" 0 "complétude : 100.0 %" "$copie" 0

[ "$failures" -eq 0 ] || { printf '%d échec(s)\n' "$failures" >&2; exit 1; }
