#!/usr/bin/env bash
# Preuves de l'empaquetage (scripts/empaqueter.sh), sans compiler : un faux paquet MALOREAN_VOX.app en version 9.8.7.
# L'archive .zip et l'image disque .dmg portent la version, contiennent l'application et le mode d'installation ;
# l'image disque a son raccourci vers Applications ; sans application, rien n'est produit.
set -euo pipefail
REPO=$(cd "$(dirname "$0")/../.." && pwd)
readonly REPO SCRIPT="$REPO/scripts/empaqueter.sh"
mkdir -p "$REPO/tmp"
work=$(mktemp -d "$REPO/tmp/test-empaqueter.XXXXXX")
mount=""
cleanup() { [ -z "$mount" ] || hdiutil detach -quiet "$mount" 2>/dev/null || true; rm -rf -- "$work"; }
trap cleanup EXIT
failures=0
problem() { printf '✗ %s\n' "$1" >&2; failures=$((failures + 1)); }
ok() { printf '✓ %s\n' "$1"; }

app="$work/MALOREAN_VOX.app"
mkdir -p "$app/Contents/MacOS"
printf '#!/bin/sh\necho malorean-vox\n' >"$app/Contents/MacOS/malorean-vox"
chmod +x "$app/Contents/MacOS/malorean-vox"
/usr/libexec/PlistBuddy -c "Add :CFBundleShortVersionString string 9.8.7" "$app/Contents/Info.plist" >/dev/null
out="$work/livre"

# Empaquetage d'un paquet déjà construit.
if VOX_APP="$app" VOX_LIVRAISON_DOSSIER="$out" "$SCRIPT" >/dev/null 2>&1; then
  zip="$out/MALOREAN_VOX-9.8.7.zip" dmg="$out/MALOREAN_VOX-9.8.7.dmg"
  if [ -s "$zip" ]; then
    list=$(unzip -Z1 "$zip")
    grep -qx 'MALOREAN_VOX-9.8.7/LISEZMOI.txt' <<<"$list" || problem "zip : LISEZMOI.txt absent"
    grep -qx 'MALOREAN_VOX-9.8.7/MALOREAN_VOX.app/Contents/MacOS/malorean-vox' <<<"$list" || problem "zip : application absente"
    unzip -p "$zip" 'MALOREAN_VOX-9.8.7/LISEZMOI.txt' | grep -q 'Ouvrir quand même' || problem "zip : LISEZMOI.txt sans la première ouverture"
  else
    problem "zip absent : $zip"
  fi
  if [ -s "$dmg" ]; then
    mount=$(hdiutil attach -nobrowse -readonly -mountrandom "$work" "$dmg" 2>/dev/null | awk -F'\t' '/\/Volumes|\/tmp|test-empaqueter/ {print $NF}' | tail -n 1)
    if [ -n "$mount" ] && [ -d "$mount" ]; then
      [ -x "$mount/MALOREAN_VOX.app/Contents/MacOS/malorean-vox" ] || problem "dmg : application absente"
      [ -f "$mount/LISEZMOI.txt" ] || problem "dmg : LISEZMOI.txt absent"
      [ "$(readlink "$mount/Applications")" = /Applications ] || problem "dmg : raccourci vers Applications absent"
    else
      problem "dmg : montage impossible"
    fi
  else
    problem "dmg absent : $dmg"
  fi
  ok "empaquetage : zip et dmg avec l'application et LISEZMOI.txt"
else
  problem "empaquetage d'un paquet construit en échec"
fi

# Sans application : échec, rien n'est produit.
if VOX_APP="$work/absent.app" VOX_LIVRAISON_DOSSIER="$work/vide" "$SCRIPT" >/dev/null 2>&1; then
  problem "sans application : l'empaquetage réussit"
elif [ -n "$(ls -A "$work/vide" 2>/dev/null)" ]; then
  problem "sans application : des fichiers sont produits"
else
  ok "sans application : échec, rien n'est produit"
fi

[ "$failures" -eq 0 ] || { printf '✗ %d preuve(s) en échec (empaqueter)\n' "$failures" >&2; exit 1; }
