#!/usr/bin/env bash
# Contrôle de l'épinglage des outils (doc/bootstrap.md, « Chaîne d'outils épinglée ») :
#   - chaque `uses:` de .github/workflows/ désigne un commit complet (40 caractères hexadécimaux), jamais une étiquette ;
#   - rust-toolchain.toml existe et épingle une version précise de Rust ;
#   - Cargo.lock est suivi par Git.
# Preuves : le contrôle est d'abord joué sur des arbres fabriqués dans tmp/ (un correct, puis chaque violation), puis sur le dépôt.
set -euo pipefail
REPO=$(cd "$(dirname "$0")/../.." && pwd)
readonly REPO
mkdir -p "$REPO/tmp"
failures=0

# check_tree <racine> : affiche chaque violation, échoue s'il y en a.
check_tree() {
  local root=$1 bad=0 f ref
  while IFS= read -r line; do
    f=${line%%:*}
    ref=$(sed -E 's/^[^:]*:[0-9]+:[[:space:]]*(-[[:space:]]*)?uses:[[:space:]]*//; s/[[:space:]]*(#.*)?$//' <<<"$line")
    case $ref in ./*) continue ;; esac
    if ! grep -Eq '^[^@[:space:]]+@[0-9a-f]{40}$' <<<"$ref"; then
      printf '  %s : « %s » n'"'"'est pas une empreinte de commit complète\n' "$f" "$ref" >&2
      bad=1
    fi
  done < <(grep -rnE '^[[:space:]]*(-[[:space:]]*)?uses:' "$root/.github/workflows" 2>/dev/null || true)
  if [ ! -f "$root/rust-toolchain.toml" ]; then
    printf '  rust-toolchain.toml manque\n' >&2; bad=1
  elif ! grep -Eq '^channel[[:space:]]*=[[:space:]]*"[0-9]+\.[0-9]+\.[0-9]+"' "$root/rust-toolchain.toml"; then
    printf '  rust-toolchain.toml : version précise de Rust absente (channel = "X.Y.Z")\n' >&2; bad=1
  fi
  return "$bad"
}

# expect <nom> <0 : accepté | 1 : refusé> <racine>
expect() {
  local name=$1 want=$2 root=$3 status=0
  check_tree "$root" 2>/dev/null || status=1
  if [ "$status" -eq "$want" ]; then
    printf '✓ %s\n' "$name"
  else
    printf '✗ %s : contrôle %s (attendu %s)\n' "$name" "$status" "$want" >&2
    failures=$((failures + 1))
  fi
}

work=$(mktemp -d "$REPO/tmp/test-epinglage.XXXXXX")
trap 'rm -rf -- "$work"' EXIT
sha=0123456789abcdef0123456789abcdef01234567

tree() { # tree <nom> <référence de l'action>
  mkdir -p "$work/$1/.github/workflows"
  printf 'jobs:\n  a:\n    steps:\n      - uses: %s\n' "$2" >"$work/$1/.github/workflows/ci.yml"
  printf '[toolchain]\nchannel = "1.100.0"\n' >"$work/$1/rust-toolchain.toml"
}

tree ok "owner/repo@$sha # v1.2.3"
tree etiquette "owner/repo@v1.2.3"
tree branche "owner/repo@main"
tree courte "owner/repo@0123456"
tree longue "owner/repo@${sha}0"
tree majuscules "owner/repo@0123456789ABCDEF0123456789ABCDEF01234567"
tree sans-version "owner/repo"
tree sans-rust "owner/repo@$sha"
rm "$work/sans-rust/rust-toolchain.toml"
tree rust-flottant "owner/repo@$sha"
printf '[toolchain]\nchannel = "stable"\n' >"$work/rust-flottant/rust-toolchain.toml"
tree locale "./.github/actions/x"

expect "empreinte complète avec commentaire acceptée" 0 "$work/ok"
expect "action locale acceptée" 0 "$work/locale"
expect "étiquette refusée" 1 "$work/etiquette"
expect "branche refusée" 1 "$work/branche"
expect "empreinte abrégée refusée" 1 "$work/courte"
expect "empreinte trop longue refusée" 1 "$work/longue"
expect "empreinte en majuscules refusée" 1 "$work/majuscules"
expect "action sans version refusée" 1 "$work/sans-version"
expect "rust-toolchain.toml absent refusé" 1 "$work/sans-rust"
expect "Rust non épinglé (stable) refusé" 1 "$work/rust-flottant"
mkdir -p "$work/vide"
expect "arbre sans rust-toolchain.toml refusé" 1 "$work/vide"

if check_tree "$REPO"; then
  printf '✓ dépôt : actions et Rust épinglés\n'
else
  printf '✗ dépôt : épinglage incomplet\n' >&2; failures=$((failures + 1))
fi
if [ -n "$(git -C "$REPO" ls-files Cargo.lock)" ]; then
  printf '✓ dépôt : Cargo.lock suivi par Git\n'
else
  printf '✗ dépôt : Cargo.lock non suivi par Git\n' >&2; failures=$((failures + 1))
fi

[ "$failures" -eq 0 ] || { printf '%d preuve(s) en échec\n' "$failures" >&2; exit 1; }
