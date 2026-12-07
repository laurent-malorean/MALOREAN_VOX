#!/usr/bin/env bash
# Sens des dépendances entre les parties du code et lieu des effets système (doc/architecture.md).
# Deux contrôles, sans rien compiler :
#   1. Liaisons : `cargo metadata` donne les dépendances de chaque crate (normales, de test, de construction) ;
#      seules celles du graphe ci-dessous sont permises. `domain` ne tire rien de l'extérieur hors tests.
#   2. Effets : `std::fs`, `std::process` et `std::net` (y compris `std::os::<système>::…` et les `use std::{…}`
#      groupés) n'apparaissent que dans `infrastructure`. Exceptions écrites une à une, avec leur raison, dans
#      scripts/graphe-exceptions.txt (« fichier | effet | raison ») ; une exception périmée est refusée.
# Refuse aussi une analyse vide : aucune crate ou aucun fichier Rust lu = échec.
#
# GRAPHE_RACINE : racine à lire (celle du dépôt par défaut ; preuves : scripts/tests/test-controle-graphe.sh).
# Sortie : 0 conforme ; 1 sinon, avec chaque écart lisible.
set -euo pipefail
ROOT=${GRAPHE_RACINE:-$(cd "$(dirname "$0")/.." && pwd)}
readonly ROOT EXCEPTIONS="$ROOT/scripts/graphe-exceptions.txt"
# Chaque crate et ce qu'elle peut tirer des autres : le sens va vers le stable.
readonly ALLOWED_LINKS='domain:
application:domain
infrastructure:application domain
macos:application domain
app:application domain infrastructure macos'
readonly EFFECT_CRATE=infrastructure

mkdir -p "$ROOT/tmp" && work=$(mktemp -d "$ROOT/tmp/graphe.XXXXXX")
trap 'rm -rf -- "$work"' EXIT
errors=0
problem() { printf '✗ %s\n' "$1" >&2; errors=$((errors + 1)); }
allowed_for() { printf '%s\n' "$ALLOWED_LINKS" | sed -n "s/^$1://p"; }

check_links() {
  local metadata="$work/metadata.json" project crate name kind
  command -v jq >/dev/null || { printf '✗ outil manquant : jq\n' >&2; exit 1; }
  cargo metadata --no-deps --offline --format-version 1 --manifest-path "$ROOT/Cargo.toml" >"$metadata" \
    || { printf '✗ cargo metadata a échoué\n' >&2; exit 1; }
  project=$(jq -r '.packages[].name' "$metadata" | sort)
  [ -n "$project" ] || { problem "aucune crate lue : analyse vide"; return; }
  for crate in $project; do
    printf '%s\n' "$ALLOWED_LINKS" | grep -q "^${crate}:" \
      || problem "la crate « $crate » n'est pas dans le graphe permis (scripts/controle-graphe.sh)"
  done
  jq -r '.packages[] | .name as $c | .dependencies[] | [$c, .name, (.kind // "normal")] | @tsv' "$metadata" \
    | while IFS=$'\t' read -r crate name kind; do
      if [ "$name" = "$crate" ] && [ "$kind" = dev ]; then
        continue
      elif printf '%s\n' "$project" | grep -qx "$name"; then
        case " $(allowed_for "$crate") " in *" $name "*) ;; *) printf '%s\t%s\t%s\n' "$crate" "$name" "$kind" ;; esac
      elif [ "$crate" = domain ] && [ "$kind" != dev ]; then
        printf '%s\t%s\t%s\n' "$crate" "$name" "$kind"
      fi
    done >"$work/forbidden"
  while IFS=$'\t' read -r crate name kind; do
    problem "liaison interdite : $crate dépend de $name ($kind) ; permis pour $crate : « $(allowed_for "$crate") »"
  done <"$work/forbidden"
}

# Une ligne « fichier<TAB>ligne<TAB>effet » par effet cité hors de la crate des effets ; commentaires ignorés.
find_effects() {
  find "$ROOT/crates" -name '*.rs' -not -path '*/target/*' -not -path "$ROOT/crates/$EFFECT_CRATE/*" | sort \
    | while read -r file; do
      awk -v root="$ROOT/" -v file="$file" '
        function note(kind) { f = file; sub("^" root, "", f); print f "\t" NR "\t" kind }
        {
          line = $0; sub(/\/\/.*/, "", line)
          if (match(line, /std::(os::[a-z]+::)?(fs|process|net)([^A-Za-z0-9_]|$)/)) {
            t = substr(line, RSTART, RLENGTH); sub(/^std::(os::[a-z]+::)?/, "", t); sub(/[^a-z]+$/, "", t); note(t)
          }
          if (grouped != "" || line ~ /use[ \t]+std::\{/) {
            grouped = grouped " " line
            if (line ~ /;/) {
              t = grouped; grouped = ""
              if (t ~ /(^|[^A-Za-z0-9_:])fs([^A-Za-z0-9_]|$)/) note("fs")
              if (t ~ /(^|[^A-Za-z0-9_:])process([^A-Za-z0-9_]|$)/) note("process")
              if (t ~ /(^|[^A-Za-z0-9_:])net([^A-Za-z0-9_]|$)/) note("net")
            }
          }
        }' "$file"
    done
}

check_effects() {
  local file line effect reason count
  count=$(find "$ROOT/crates" -name '*.rs' -not -path '*/target/*' | wc -l | tr -d ' ')
  [ "$count" -gt 0 ] || { problem "aucun fichier Rust lu : analyse vide"; return; }
  find_effects >"$work/effects"
  : >"$work/exceptions"
  [ -f "$EXCEPTIONS" ] && { grep -vE '^[[:space:]]*(#|$)' "$EXCEPTIONS" >"$work/exceptions" || true; }
  while IFS='|' read -r file effect reason; do
    file=$(printf '%s' "$file" | xargs); effect=$(printf '%s' "$effect" | xargs); reason=$(printf '%s' "${reason:-}" | xargs)
    case "$effect" in fs | process | net) ;; *) problem "exception « $file | $effect » : effet fs, process ou net attendu"; continue ;; esac
    [ -n "$reason" ] || { problem "exception « $file | $effect » : la raison manque"; continue; }
    awk -F'\t' -v f="$file" -v e="$effect" '$1 == f && $3 == e { ok = 1 } END { exit !ok }' "$work/effects" \
      || problem "exception périmée : $file ne cite plus std::$effect"
  done <"$work/exceptions"
  while IFS=$'\t' read -r file line effect; do
    awk -F'|' -v f="$file" -v e="$effect" '{ a = $1; b = $2; gsub(/^ +| +$/, "", a); gsub(/^ +| +$/, "", b); if (a == f && b == e) ok = 1 } END { exit !ok }' "$work/exceptions" \
      || problem "std::$effect hors de $EFFECT_CRATE : $file:$line"
  done <"$work/effects"
}

check_links
check_effects
[ "$errors" -eq 0 ] || exit 1
printf '✓ sens des dépendances et effets système conformes\n'
