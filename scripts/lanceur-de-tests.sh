#!/usr/bin/env bash
# Lanceur de tests (doc/tests/strategie.md) : fait lancer une commande par l'application LanceurDeTests.app,
# autorisée une fois pour l'accessibilité ; la commande et tout ce qu'elle lance héritent de son autorisation.
#   scripts/lanceur-de-tests.sh --installer [--reconstruire]
#       Construit et signe localement l'application si elle manque, puis la lance une fois pour la demande
#       d'autorisation accessibilité (geste unique de l'humain). Refuse de reconstruire une application présente
#       sans --reconstruire : une reconstruction fait perdre l'autorisation.
#   scripts/lanceur-de-tests.sh <commande…>
#       Lance la commande depuis ce dossier de travail par l'application, recopie son journal et rend son code.
#       Statut absent (application non autorisée, non lancée) = échec. Un verrou fait passer l'un après l'autre
#       deux lancements venus de deux dossiers de travail (les événements simulés sont communs à tout le Mac).
# L'application vit hors de tout dossier de travail : tmp/lanceur-de-tests/ du dépôt principal (ignoré par Git).
# Variables, pour les preuves (scripts/tests/test-lanceur-de-tests.sh) et pour un autre lanceur déjà autorisé :
#   VOX_LANCEUR_DOSSIER (dossier du verrou et de l'application), VOX_LANCEUR_APP (application),
#   VOX_LANCEUR_OUVRIR (commande d'ouverture, `open` par défaut), VOX_LANCEUR_ATTENTE_MAX (secondes, 1800).
set -euo pipefail
ROOT=$(cd "$(dirname "$0")/.." && pwd)
MAIN=$(dirname "$(git -C "$ROOT" rev-parse --path-format=absolute --git-common-dir)")
DIR=${VOX_LANCEUR_DOSSIER:-$MAIN/tmp/lanceur-de-tests}
APP=${VOX_LANCEUR_APP:-$DIR/LanceurDeTests.app}
OPEN=${VOX_LANCEUR_OUVRIR:-open}
MAX_WAIT=${VOX_LANCEUR_ATTENTE_MAX:-1800}
readonly ROOT MAIN DIR APP OPEN MAX_WAIT LOCK="$DIR/verrou" RECOVERY="$DIR/reprise"

fail() { printf '✗ %s\n' "$1" >&2; exit 1; }

install() {
  if [ -e "$APP" ]; then
    [ "${1:-}" = --reconstruire ] || fail "$APP existe déjà : la reconstruire fait perdre l'autorisation (ajouter --reconstruire)"
    rm -rf -- "$APP"
  fi
  mkdir -p "$APP/Contents/MacOS"
  cp "$ROOT/tools/lanceur-de-tests/Info.plist" "$APP/Contents/Info.plist"
  swiftc -O -swift-version 5 "$ROOT/tools/lanceur-de-tests/lanceur.swift" -o "$APP/Contents/MacOS/lanceur-de-tests"
  codesign --force --sign - "$APP"
  printf 'Autoriser « LanceurDeTests » dans Réglages Système › Confidentialité et sécurité › Accessibilité.\n'
  "$OPEN" -n -W "$APP" --args --demander
}

# Verrou entre dossiers de travail : un dossier créé atomiquement, avec le numéro du processus qui le tient.
# Verrou d'un processus disparu : repris sous un second verrou (RECOVERY), qui rend atomiques la vérification et la
# suppression : deux lancements qui voient le même verrou périmé n'en suppriment qu'un, jamais celui qui vient d'être
# pris. Attente bornée par MAX_WAIT, annoncée une fois.
take_lock() {
  local waited=0 holder
  mkdir -p "$DIR"
  until mkdir "$LOCK" 2>/dev/null; do
    holder=$(cat "$LOCK/pid" 2>/dev/null || printf '')
    if [ -n "$holder" ] && ! kill -0 "$holder" 2>/dev/null && mkdir "$RECOVERY" 2>/dev/null; then
      if [ "$(cat "$LOCK/pid" 2>/dev/null || printf '')" = "$holder" ]; then
        rm -rf -- "$LOCK"
      fi
      rmdir -- "$RECOVERY"
      continue
    fi
    [ "$waited" -lt "$MAX_WAIT" ] || fail "verrou tenu par le processus ${holder:-?} depuis plus de $MAX_WAIT s ($LOCK ; reprise en cours si $RECOVERY existe)"
    [ "$waited" -gt 0 ] || printf 'verrou tenu par le processus %s : attente (au plus %s s)\n' "${holder:-?}" "$MAX_WAIT" >&2
    sleep 1
    waited=$((waited + 1))
  done
  printf '%s\n' "$$" >"$LOCK/pid"
  trap 'rm -rf -- "$LOCK"' EXIT
}

run() {
  [ -d "$APP" ] || fail "lanceur absent ($APP) : l'installer une fois avec scripts/lanceur-de-tests.sh --installer"
  take_lock
  local work task log status_file arg
  mkdir -p "$ROOT/tmp" && work=$(mktemp -d "$ROOT/tmp/lanceur.XXXXXX")
  task="$work/tache.sh" log="$work/journal.txt" status_file="$work/statut"
  # `open` lance par les services de macOS, sans l'environnement du terminal : la tâche le rétablit.
  {
    printf 'cd %q || exit 1\n' "$ROOT"
    printf 'export PATH=%q HOME=%q\n' "$PATH" "$HOME"
    [ -z "${CARGO_HOME:-}" ] || printf 'export CARGO_HOME=%q\n' "$CARGO_HOME"
    [ -z "${RUSTUP_HOME:-}" ] || printf 'export RUSTUP_HOME=%q\n' "$RUSTUP_HOME"
    for arg in "$@"; do printf '%q ' "$arg"; done
    printf '\nprintf "%%s\\n" "$?" >%q\n' "$status_file"
  } >"$task"
  : >"$log"
  # Un échec de l’ouverture se voit au statut absent, juste après.
  "$OPEN" -n -W --stdout "$log" --stderr "$log" "$APP" --args /bin/sh "$task" || printf "ouverture du lanceur en échec\n" >>"$log"
  cat "$log"
  [ -s "$status_file" ] || fail "statut absent : la commande n'a pas été lancée par le lanceur de tests (journal ci-dessus)"
  local status
  status=$(cat "$status_file")
  rm -rf -- "$work"
  return "$status"
}

case "${1:-}" in
  "") printf 'usage : scripts/lanceur-de-tests.sh --installer [--reconstruire] | <commande…>\n' >&2; exit 2 ;;
  --installer) install "${2:-}" ;;
  *) run "$@" ;;
esac
