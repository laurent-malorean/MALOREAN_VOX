#!/usr/bin/env bash
# Preuves du contrôle du sens des dépendances (scripts/controle-graphe.sh) : il accepte le dépôt conforme
# et refuse chaque violation volontaire, jouée sur une copie jetable du dépôt.
set -euo pipefail
REPO=$(cd "$(dirname "$0")/../.." && pwd)
readonly REPO CHECK="$REPO/scripts/controle-graphe.sh"
mkdir -p "$REPO/tmp"
failures=0

# Copie fraîche des manifestes et du code, sans les fichiers construits.
fresh_copy() {
  local dir
  dir=$(mktemp -d "$REPO/tmp/test-graphe.XXXXXX")
  cp "$REPO/Cargo.toml" "$dir/"
  rsync -a --exclude target "$REPO/crates" "$dir/"
  mkdir -p "$dir/scripts"
  printf '%s' "$dir"
}

# expect <nom> <code attendu> <texte attendu dans la sortie ou ""> <dossier>
expect() {
  local name=$1 code=$2 text=$3 dir=$4 out status=0
  out=$(GRAPHE_RACINE="$dir" "$CHECK" 2>&1) || status=$?
  if [ "$status" -ne "$code" ] || { [ -n "$text" ] && ! grep -qF -- "$text" <<<"$out"; }; then
    printf '✗ %s : code %s (attendu %s)\n%s\n' "$name" "$status" "$code" "$out" >&2
    failures=$((failures + 1))
  else
    printf '✓ %s\n' "$name"
  fi
  rm -rf -- "$dir"
}

dir=$(fresh_copy)
expect "dépôt conforme accepté" 0 "" "$dir"

dir=$(fresh_copy)
sed -i '' 's/^\[dependencies\]$/[dependencies]\napplication = { path = "..\/application" }/' "$dir/crates/domain/Cargo.toml"
expect "domain qui dépend d'application refusé" 1 "liaison interdite : domain dépend de application" "$dir"

dir=$(fresh_copy)
sed -i '' 's/^\[dependencies\]$/[dependencies]\ninfrastructure = { path = "..\/infrastructure" }/' "$dir/crates/macos/Cargo.toml"
expect "interface qui dépend de l'infrastructure refusée" 1 "liaison interdite : macos dépend de infrastructure" "$dir"

dir=$(fresh_copy)
printf 'fn lire() { let _ = std::fs::read("x"); }\n' >>"$dir/crates/domain/src/lib.rs"
expect "effet fichier dans le domaine refusé" 1 "std::fs hors de infrastructure : crates/domain/src/lib.rs" "$dir"

dir=$(fresh_copy)
printf 'use std::{io, process};\n' >>"$dir/crates/application/src/lib.rs"
expect "effet processus groupé dans les cas d'usage refusé" 1 "std::process hors de infrastructure" "$dir"

dir=$(fresh_copy)
printf '// std::fs dans un commentaire\n' >>"$dir/crates/domain/src/lib.rs"
expect "effet cité en commentaire ignoré" 0 "" "$dir"

dir=$(fresh_copy)
printf 'fn lire() { let _ = std::fs::read("x"); }\n' >>"$dir/crates/app/src/main.rs"
printf 'crates/app/src/main.rs | fs | raison écrite\n' >"$dir/scripts/graphe-exceptions.txt"
expect "effet couvert par une exception motivée accepté" 0 "" "$dir"

dir=$(fresh_copy)
printf 'crates/app/src/main.rs | fs\n' >"$dir/scripts/graphe-exceptions.txt"
expect "exception sans raison refusée" 1 "la raison manque" "$dir"

dir=$(fresh_copy)
printf 'crates/app/src/main.rs | fs | raison écrite\n' >"$dir/scripts/graphe-exceptions.txt"
expect "exception périmée refusée" 1 "exception périmée" "$dir"

dir=$(fresh_copy)
mkdir -p "$dir/crates/inconnue/src"
printf '[package]\nname = "inconnue"\nversion = "0.1.0"\nedition = "2024"\n' >"$dir/crates/inconnue/Cargo.toml"
printf '//! x\n' >"$dir/crates/inconnue/src/lib.rs"
expect "crate hors du graphe refusée" 1 "n'est pas dans le graphe permis" "$dir"

dir=$(fresh_copy)
find "$dir/crates" -name '*.rs' -delete
printf '[workspace]\nmembers = []\n' >"$dir/Cargo.toml"
expect "analyse vide refusée" 1 "analyse vide" "$dir"

[ "$failures" -eq 0 ] || exit 1
