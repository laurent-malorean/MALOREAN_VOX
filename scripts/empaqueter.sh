#!/usr/bin/env bash
# Empaquette l'application construite pour la publier : une archive .zip et une image disque .dmg, nommées
# MALOREAN_VOX-<version>, qui contiennent chacune MALOREAN_VOX.app et le mode d'installation (crates/app/LISEZMOI.txt).
# L'image disque montre aussi un raccourci vers Applications, pour y glisser l'application. Aucune signature de
# développeur (décision de cadrage).
#   scripts/empaqueter.sh     construit d'abord l'application (scripts/construire-app.sh), puis empaquette dans
#                             target/livraison.
# Variables, pour les preuves (scripts/tests/test-empaqueter.sh) : VOX_APP (paquet déjà construit : pas de
# construction), VOX_LIVRAISON_DOSSIER (dossier de sortie).
set -euo pipefail
ROOT=$(cd "$(dirname "$0")/.." && pwd)
readonly ROOT NAME=MALOREAN_VOX
readonly OUT=${VOX_LIVRAISON_DOSSIER:-$ROOT/target/livraison} README_TXT=$ROOT/crates/app/LISEZMOI.txt

fail() { printf '✗ %s\n' "$1" >&2; exit 1; }

[ $# -eq 0 ] || { printf 'usage : scripts/empaqueter.sh\n' >&2; exit 2; }
app=${VOX_APP:-}
if [ -z "$app" ]; then
  "$ROOT/scripts/construire-app.sh" >/dev/null || fail "construction de l'application en échec"
  app=$ROOT/target/app/$NAME.app
fi
[ -d "$app" ] || fail "application introuvable : $app"
[ -f "$README_TXT" ] || fail "mode d'installation introuvable : $README_TXT"
version=$(/usr/libexec/PlistBuddy -c "Print :CFBundleShortVersionString" "$app/Contents/Info.plist" 2>/dev/null) \
  || fail "version de l'application illisible (Info.plist)"
readonly BASE=$NAME-$version

mkdir -p "$ROOT/tmp" && work=$(mktemp -d "$ROOT/tmp/empaqueter.XXXXXX")
trap 'rm -rf -- "$work"' EXIT

# Le contenu commun : l'application et le mode d'installation, dans un dossier au nom de la version.
stage="$work/$BASE"
mkdir -p "$stage"
ditto "$app" "$stage/$NAME.app"
cp "$README_TXT" "$stage/LISEZMOI.txt"

# Archive .zip (ditto garde attributs et liens du paquet), puis image disque avec le raccourci vers Applications.
ditto -c -k --keepParent "$stage" "$work/$BASE.zip" || fail "archive .zip en échec"
ln -s /Applications "$stage/Applications"
hdiutil create -quiet -volname "$BASE" -srcfolder "$stage" -fs HFS+ -format UDZO -ov "$work/$BASE.dmg" \
  || fail "image disque .dmg en échec"

mkdir -p "$OUT"
rm -f -- "$OUT/$BASE.zip" "$OUT/$BASE.dmg"
mv "$work/$BASE.zip" "$work/$BASE.dmg" "$OUT/"
printf '✓ %s\n✓ %s\n' "$OUT/$BASE.zip" "$OUT/$BASE.dmg"
