#!/usr/bin/env bash
# Preuves du lanceur de tests (scripts/lanceur-de-tests.sh), sans l'application réelle : une fausse commande
# d'ouverture joue le rôle de `open` et de l'application (elle lance la tâche, ou non).
set -euo pipefail
REPO=$(cd "$(dirname "$0")/../.." && pwd)
readonly REPO SCRIPT="$REPO/scripts/lanceur-de-tests.sh"
mkdir -p "$REPO/tmp"
work=$(mktemp -d "$REPO/tmp/test-lanceur.XXXXXX")
trap 'rm -rf -- "$work"' EXIT
failures=0

# Fausse ouverture : « --stdout <journal> … --args <programme> <arguments…> » ; lance le programme, journal compris.
cat >"$work/ouvrir" <<'FAKE'
#!/usr/bin/env bash
log=/dev/null
while [ $# -gt 0 ]; do
  case "$1" in
    --stdout) log=$2; shift 2 ;;
    --args) shift; break ;;
    *) shift ;;
  esac
done
"$@" >>"$log" 2>&1
FAKE
# Fausse ouverture d'une application non autorisée : elle ne lance rien.
printf '#!/usr/bin/env bash\nexit 0\n' >"$work/ouvrir-refus"
chmod +x "$work/ouvrir" "$work/ouvrir-refus"
mkdir -p "$work/Lanceur.app"

# expect <nom> <code attendu> <texte attendu dans la sortie ou ""> <commande…> (variables déjà posées)
expect() {
  local name=$1 code=$2 text=$3 out status=0
  shift 3
  out=$("$@" 2>&1) || status=$?
  if [ "$status" -ne "$code" ] || { [ -n "$text" ] && ! grep -qF -- "$text" <<<"$out"; }; then
    printf '✗ %s : code %s (attendu %s)\n%s\n' "$name" "$status" "$code" "$out" >&2
    failures=$((failures + 1))
  else
    printf '✓ %s\n' "$name"
  fi
}

export VOX_LANCEUR_DOSSIER="$work/dossier" VOX_LANCEUR_APP="$work/Lanceur.app" VOX_LANCEUR_OUVRIR="$work/ouvrir"
export VOX_LANCEUR_ATTENTE_MAX=5

expect "code de la commande rendu" 3 "" "$SCRIPT" sh -c 'exit 3'
expect "journal de la commande recopié, dossier de travail courant" 0 "$REPO" "$SCRIPT" pwd
expect "arguments transmis tels quels" 0 "a b 'c'" "$SCRIPT" printf '%s\n' "a b 'c'"
VOX_LANCEUR_OUVRIR="$work/ouvrir-refus" expect "statut absent = échec" 1 "statut absent" "$SCRIPT" true
VOX_LANCEUR_APP="$work/absente.app" expect "lanceur absent = échec" 1 "--installer" "$SCRIPT" true

# Verrou périmé (processus disparu) : repris aussitôt.
mkdir -p "$work/dossier/verrou" && printf '999999\n' >"$work/dossier/verrou/pid"
expect "verrou périmé repris" 0 "" "$SCRIPT" true
[ ! -e "$work/dossier/verrou" ] || { printf '✗ verrou laissé après la commande\n' >&2; failures=$((failures + 1)); }

# Verrou périmé, mais reprise déjà en cours par un autre lancement : il n'est pas supprimé par ce lancement.
mkdir -p "$work/dossier/verrou" "$work/dossier/reprise" && printf '999999\n' >"$work/dossier/verrou/pid"
VOX_LANCEUR_ATTENTE_MAX=1 expect "reprise en cours ailleurs : verrou laissé, échec borné" 1 "verrou tenu" "$SCRIPT" true
[ "$(cat "$work/dossier/verrou/pid" 2>/dev/null)" = 999999 ] || { printf '✗ verrou supprimé pendant la reprise d’un autre\n' >&2; failures=$((failures + 1)); }
rm -rf -- "$work/dossier/verrou" "$work/dossier/reprise"

# Verrou tenu par un processus vivant : attente annoncée, commande non lancée, puis passage dès que le processus finit.
sleep 30 &
holder=$!
mkdir -p "$work/dossier/verrou" && printf '%s\n' "$holder" >"$work/dossier/verrou/pid"
mkfifo "$work/sortie"
"$SCRIPT" sh -c "touch '$work/passe'" >"$work/sortie" 2>&1 &
runner=$!
exec 3<"$work/sortie"
line=""
IFS= read -r -t 10 line <&3 || true
if [ "${line#*attente}" = "$line" ] || [ -e "$work/passe" ]; then
  printf '✗ verrou tenu : attente non annoncée ou commande lancée (%s)\n' "$line" >&2
  failures=$((failures + 1))
fi
kill "$holder" && wait "$holder" 2>/dev/null || true
status=0
wait "$runner" || status=$?
cat <&3 >/dev/null
exec 3<&-
if [ "$status" -eq 0 ] && [ -e "$work/passe" ]; then
  printf '✓ verrou tenu : attente puis passage\n'
else
  printf '✗ verrou tenu : code %s, commande lancée : %s\n' "$status" "$([ -e "$work/passe" ] && echo oui || echo non)" >&2
  failures=$((failures + 1))
fi

# Verrou jamais rendu : échec au bout de l'attente maximale.
sleep 30 &
holder=$!
mkdir -p "$work/dossier/verrou" && printf '%s\n' "$holder" >"$work/dossier/verrou/pid"
VOX_LANCEUR_ATTENTE_MAX=1 expect "verrou jamais rendu = échec borné" 1 "verrou tenu" "$SCRIPT" true
kill "$holder" && wait "$holder" 2>/dev/null || true
rm -rf -- "$work/dossier/verrou"

# Installation : une application présente n'est jamais reconstruite sans --reconstruire.
printf 'garde\n' >"$work/Lanceur.app/marque"
expect "reconstruction refusée sans --reconstruire" 1 "--reconstruire" "$SCRIPT" --installer
[ -f "$work/Lanceur.app/marque" ] || { printf '✗ application présente modifiée\n' >&2; failures=$((failures + 1)); }

[ "$failures" -eq 0 ] || exit 1
