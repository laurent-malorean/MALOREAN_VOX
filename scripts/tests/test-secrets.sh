#!/usr/bin/env bash
# Preuves de l'étape « Secrets » de scripts/ci.sh : on joue la vraie fonction (scripts/secrets.sh, sourcée par la
# CI), jamais une copie de sa commande, dans des dépôts jetables. Deux modes : contenu indexé (local, hook) et
# commits d'une plage (GitHub Actions, où rien n'est indexé). Codes : 0 propre, 1 fuite, 2 analyse impossible.
# Les jetons sont fabriqués à l'exécution, pour que ce fichier n'en contienne aucun.
set -euo pipefail
REPO=$(cd "$(dirname "$0")/../.." && pwd)
readonly REPO
# Environnement isolé : sur GitHub Actions, le workflow pose ces variables ; les cas distants posent les leurs.
unset GITHUB_ACTIONS "${!VOX_GH_@}"
mkdir -p "$REPO/tmp"
WORK=$(mktemp -d "$REPO/tmp/test-secrets.XXXXXX")
readonly WORK
trap 'rm -rf -- "$WORK"' EXIT
# shellcheck source=../secrets.sh
. "$REPO/scripts/secrets.sh"
failures=0
counter=0
readonly ZERO=0000000000000000000000000000000000000000
token="gh""p_$(openssl rand -hex 18)"

# fresh_repo : crée un dépôt neuf et le désigne par la variable dir (pas de sous-shell : le compteur doit avancer).
fresh_repo() {
  counter=$((counter + 1))
  dir="$WORK/depot-$counter"
  mkdir -p "$dir"
  git -C "$dir" init -q -b main
}

# not_a_repo : un dossier existant hors de tout dépôt Git (le dossier de travail est sous le dépôt du projet,
# d'où le plafond de recherche de git).
not_a_repo() { GIT_CEILING_DIRECTORIES="$WORK" "$@"; }
mkdir -p "$WORK/hors-depot"

# commit <dossier> <fichier> <contenu> : écrit, indexe, commite ; affiche le SHA.
commit() {
  printf '%s\n' "$3" >"$1/$2"
  git -C "$1" add -- "$2"
  git -C "$1" -c user.name=essai -c user.email=essai@example.invalid -c commit.gpgsign=false commit -q -m "$2"
  git -C "$1" rev-parse HEAD
}

# remove <dossier> <fichier> : supprime le fichier dans un nouveau commit ; affiche le SHA.
remove() {
  git -C "$1" rm -q -- "$2"
  git -C "$1" -c user.name=essai -c user.email=essai@example.invalid -c commit.gpgsign=false commit -q -m "rm $2"
  git -C "$1" rev-parse HEAD
}

# on_actions <dossier> <événement> <avant> <après> <base> <tête> <branche par défaut>
on_actions() {
  (
    export GITHUB_ACTIONS=true VOX_GH_EVENT=$2 VOX_GH_BEFORE=$3 VOX_GH_AFTER=$4
    export VOX_GH_PR_BASE=$5 VOX_GH_PR_HEAD=$6 VOX_GH_DEFAULT_BRANCH=$7
    secrets_scan "$1"
  )
}

# expect <nom> <code attendu> <commande…>
expect() {
  local name=$1 code=$2 status=0
  shift 2
  "$@" >/dev/null 2>&1 || status=$?
  if [ "$status" -ne "$code" ]; then
    printf '✗ %s : code %s (attendu %s)\n' "$name" "$status" "$code" >&2
    failures=$((failures + 1))
  else
    printf '✓ %s\n' "$name"
  fi
}

# --- Contenu indexé (local) ---
fresh_repo
printf 'Texte sans secret.\n' >"$dir/note.md"
git -C "$dir" add note.md
expect "indexé : contenu propre accepté" 0 secrets_scan "$dir"

fresh_repo
printf 'jeton = "%s"\n' "$token" >"$dir/config.toml"
git -C "$dir" add config.toml
expect "indexé : jeton refusé" 1 secrets_scan "$dir"

fresh_repo
printf 'jeton = "%s"\n' "$token" >"$dir/notes.md"
git -C "$dir" add notes.md
expect "indexé : jeton dans la documentation refusé" 1 secrets_scan "$dir"

fresh_repo
expect "indexé : dossier hors dépôt Git, analyse impossible" 2 not_a_repo secrets_scan "$WORK/hors-depot"

# --- Commits d'une plage (GitHub Actions) ---
fresh_repo
a=$(commit "$dir" a.txt "propre")
b=$(commit "$dir" b.txt "jeton = \"$token\"")
c=$(commit "$dir" c.txt "propre aussi")
expect "push : jeton dans un commit déjà fait refusé" 1 on_actions "$dir" push "$a" "$c" "" "" main
expect "push : plage sans jeton acceptée" 0 on_actions "$dir" push "$b" "$c" "" "" main
d=$(remove "$dir" b.txt)
expect "push : jeton ajouté puis supprimé dans la plage refusé" 1 on_actions "$dir" push "$a" "$d" "" "" main
expect "push : plage vide, rien à analyser, acceptée" 0 on_actions "$dir" push "$d" "$d" "" "" main
printf 'jeton = "%s"\n' "$token" >"$dir/indexe.txt"
git -C "$dir" add indexe.txt
expect "push : sur GitHub, l'index n'est pas lu" 0 on_actions "$dir" push "$d" "$d" "" "" main
expect "pull request : jeton dans la plage base..tête refusé" 1 on_actions "$dir" pull_request "" "" "$a" "$c" main
expect "pull request : plage propre acceptée" 0 on_actions "$dir" pull_request "" "" "$b" "$c" main

# nouvelle branche : avant nul
fresh_repo
base=$(commit "$dir" base.txt "jeton = \"$token\"")
git -C "$dir" update-ref refs/remotes/origin/main "$base"
git -C "$dir" checkout -q -b fonction
f1=$(commit "$dir" f1.txt "propre")
expect "nouvelle branche : commits déjà dans la branche par défaut ignorés" 0 on_actions "$dir" push "$ZERO" "$f1" "" "" main
f2=$(commit "$dir" f2.txt "jeton = \"$token\"")
expect "nouvelle branche : jeton dans un commit nouveau refusé" 1 on_actions "$dir" push "$ZERO" "$f2" "" "" main

fresh_repo
first=$(commit "$dir" first.txt "jeton = \"$token\"")
expect "nouvelle branche sans branche par défaut connue : historique complet" 1 on_actions "$dir" push "$ZERO" "$first" "" "" main
git -C "$dir" update-ref refs/remotes/origin/main "$first"
expect "premier envoi de la branche par défaut : historique complet" 1 on_actions "$dir" push "$ZERO" "$first" "" "" main
expect "envoi forcé dont l'ancien état est absent : traité comme nouvelle branche" 1 on_actions "$dir" push "1111111111111111111111111111111111111111" "$first" "" "" main

# --- Analyse impossible ---
fresh_repo
a=$(commit "$dir" a.txt "propre")
expect "plage invalide : analyse impossible" 2 on_actions "$dir" push "deadbeefdeadbeefdeadbeefdeadbeefdeadbeef" "cafebabecafebabecafebabecafebabecafebabe" "" "" main
expect "pull request : plage invalide, analyse impossible" 2 on_actions "$dir" pull_request "" "" "deadbeef" "cafebabe" main
expect "pull request sans base : analyse impossible" 2 on_actions "$dir" pull_request "" "" "" "$a" main
expect "push sans état final : analyse impossible" 2 on_actions "$dir" push "$a" "" "" "" main
expect "événement inconnu : analyse impossible" 2 on_actions "$dir" workflow_dispatch "$a" "$a" "" "" main
expect "dépôt invalide : analyse impossible" 2 not_a_repo on_actions "$WORK/hors-depot" push "$a" "$a" "" "" main
expect "dossier absent : analyse impossible" 2 on_actions "$WORK/absent" push "$a" "$a" "" "" main

# --- Outil absent ---
fresh_repo
a=$(commit "$dir" a.txt "propre")
git -C "$dir" -c user.name=essai -c user.email=essai@example.invalid commit -q --allow-empty -m vide
no_tool() { ( PATH="$WORK/vide"; "$@" ); }
mkdir -p "$WORK/vide"
expect "outil absent (indexé) : échec" 2 no_tool secrets_scan "$dir"
expect "outil absent (plage) : échec" 2 no_tool on_actions "$dir" push "$a" "$a" "" "" main

# --- Dépôt superficiel (GitHub Actions sans historique complet) ---
fresh_repo
a=$(commit "$dir" a.txt "propre")
b=$(commit "$dir" b.txt "jeton = \"$token\"")
git clone -q --depth 1 "file://$dir" "$WORK/superficiel"
expect "dépôt superficiel : analyse impossible sur GitHub" 2 on_actions "$WORK/superficiel" push "$a" "$b" "" "" main
expect "dépôt complet : même plage analysée" 1 on_actions "$dir" push "$a" "$b" "" "" main

# --- Valeurs qui ne sont pas des SHA de 40 caractères hexadécimaux ---
for bad in HEAD main deadbeef "${a}0" "${a%?}g" "$a --not $b" "--all" ""; do
  expect "push : avant « $bad » refusé" 2 on_actions "$dir" push "$bad" "$b" "" "" main
  expect "push : après « $bad » refusé" 2 on_actions "$dir" push "$a" "$bad" "" "" main
  expect "pull request : base « $bad » refusée" 2 on_actions "$dir" pull_request "" "" "$bad" "$b" main
  expect "pull request : tête « $bad » refusée" 2 on_actions "$dir" pull_request "" "" "$a" "$bad" main
done
upper=$(printf '%s' "$a" | tr 'a-f' 'A-F')
expect "push : SHA en majuscules accepté" 0 on_actions "$dir" push "$upper" "$upper" "" "" main

# --- --redact : la sortie ne contient jamais le jeton ---
output=$(on_actions "$dir" push "$a" "$b" "" "" main 2>&1) || true
case $output in *"$token"*) printf '✗ plage : le jeton apparaît dans la sortie\n' >&2; failures=$((failures + 1)) ;; *REDACTED*) printf '✓ plage : jeton masqué dans la sortie\n' ;; *) printf '✗ plage : aucun résultat masqué dans la sortie\n' >&2; failures=$((failures + 1)) ;; esac
fresh_repo
printf 'jeton = "%s"\n' "$token" >"$dir/config.toml"
git -C "$dir" add config.toml
output=$(secrets_scan "$dir" 2>&1) || true
case $output in *"$token"*) printf '✗ indexé : le jeton apparaît dans la sortie\n' >&2; failures=$((failures + 1)) ;; *REDACTED*) printf '✓ indexé : jeton masqué dans la sortie\n' ;; *) printf '✗ indexé : aucun résultat masqué dans la sortie\n' >&2; failures=$((failures + 1)) ;; esac

# --- Isolement : le test passe même lancé depuis GitHub Actions, dont l'environnement pose ces variables ---
if [ -z "${VOX_TEST_SECRETS_IMBRIQUE:-}" ]; then
  nested=$(git -C "$REPO" rev-parse HEAD)
  expect "lancé avec GITHUB_ACTIONS et VOX_GH_* posés : mêmes preuves" 0 \
    env VOX_TEST_SECRETS_IMBRIQUE=1 GITHUB_ACTIONS=true VOX_GH_EVENT=push VOX_GH_BEFORE="$nested" VOX_GH_AFTER="$nested" \
    VOX_GH_PR_BASE="$nested" VOX_GH_PR_HEAD="$nested" VOX_GH_DEFAULT_BRANCH=main "$0"
fi

[ "$failures" -eq 0 ] || { printf '✗ %d preuve(s) du détecteur de secrets en échec\n' "$failures" >&2; exit 1; }
