#!/usr/bin/env bash
# Preuves du détecteur de secrets (étape « Secrets » de scripts/ci.sh) : il laisse passer un contenu indexé
# propre et refuse un jeton volontaire, joué dans un dépôt jetable. Le jeton est fabriqué à l'exécution,
# pour que ce fichier n'en contienne aucun.
set -euo pipefail
REPO=$(cd "$(dirname "$0")/../.." && pwd)
readonly REPO
mkdir -p "$REPO/tmp"
failures=0

scan() { gitleaks git --pre-commit --staged --redact --no-banner --log-level warn "$1" >/dev/null 2>&1; }

fresh_repo() {
  local dir
  dir=$(mktemp -d "$REPO/tmp/test-secrets.XXXXXX")
  git -C "$dir" init -q
  printf '%s' "$dir"
}

# expect <nom> <code attendu : 0 ou 1> <dossier>
expect() {
  local name=$1 code=$2 dir=$3 status=0
  scan "$dir" || status=$?
  if { [ "$code" -eq 0 ] && [ "$status" -ne 0 ]; } || { [ "$code" -ne 0 ] && [ "$status" -eq 0 ]; }; then
    printf '✗ %s : code %s (attendu %s)\n' "$name" "$status" "$code" >&2
    failures=$((failures + 1))
  else
    printf '✓ %s\n' "$name"
  fi
  rm -rf -- "$dir"
}

dir=$(fresh_repo)
printf 'Texte sans secret.\n' >"$dir/note.md"
git -C "$dir" add note.md
expect "contenu propre accepté" 0 "$dir"

dir=$(fresh_repo)
token="gh""p_$(openssl rand -hex 18)"
printf 'jeton = "%s"\n' "$token" >"$dir/config.toml"
git -C "$dir" add config.toml
expect "jeton GitHub indexé refusé" 1 "$dir"

dir=$(fresh_repo)
printf 'jeton = "%s"\n' "$token" >"$dir/notes.md"
git -C "$dir" add notes.md
expect "jeton dans la documentation refusé" 1 "$dir"

[ "$failures" -eq 0 ] || { printf '✗ %d preuve(s) du détecteur de secrets en échec\n' "$failures" >&2; exit 1; }
