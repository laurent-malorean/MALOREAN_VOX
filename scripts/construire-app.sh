#!/usr/bin/env bash
# Construit l'application MALOREAN_VOX.app, signée localement (aucune signature de développeur : décision de cadrage).
#   scripts/construire-app.sh            target/app/MALOREAN_VOX.app : le binaire livré.
#   scripts/construire-app.sh --essais   target/app-essais/MALOREAN_VOX.app : l'application d'essai des tests du
#                                        niveau 4 : couture des tests (fonction `couture-audio`), moteurs d'essai
#                                        `vox-moteur-echec` et `vox-moteur-fixe`, identifiant à part
#                                        (com.malorean.vox.essais).
# Le paquet : `malorean-vox`, `vox-moteur` et `vox-clavier` dans Contents/MacOS, Info.plist (crates/app/Info.plist)
# ses textes dans les six langues (crates/app/lproj) et son icône Contents/Resources/AppIcon.icns, générée à chaque
# construction à partir de crates/app/icone.png (sips, puis iconutil). Un paquet déjà là est remplacé ; en cas d'échec, aucun paquet.
# Variables, pour les preuves (scripts/tests/test-construire-app.sh) : VOX_CARGO (commande cargo), VOX_APP_DOSSIER
# (dossier du paquet), VOX_ICONE (image source de l'icône).
set -euo pipefail
ROOT=$(cd "$(dirname "$0")/.." && pwd)
readonly ROOT CARGO=${VOX_CARGO:-cargo} NAME=MALOREAN_VOX.app
readonly ICON=${VOX_ICONE:-$ROOT/crates/app/icone.png}

fail() { printf '✗ %s\n' "$1" >&2; exit 1; }

essais=false
case "${1:-}" in
  "") ;;
  --essais) essais=true ;;
  *) printf 'usage : scripts/construire-app.sh [--essais]\n' >&2; exit 2 ;;
esac
features=()
default_dir="$ROOT/target/app"
if $essais; then
  features=(--features couture-audio)
  default_dir="$ROOT/target/app-essais"
fi
readonly DIR=${VOX_APP_DOSSIER:-$default_dir}
command -v jq >/dev/null || fail "outil manquant : jq"

mkdir -p "$ROOT/tmp" && work=$(mktemp -d "$ROOT/tmp/construire-app.XXXXXX")
trap 'rm -rf -- "$work"' EXIT

# Construction, puis les chemins lus dans les messages de cargo : l'exécutable de l'application, et le dossier où le
# script de construction d'infrastructure range les programmes Swift.
(cd "$ROOT" && "$CARGO" build --locked --release -p app ${features[@]+"${features[@]}"} --message-format=json-render-diagnostics) \
  >"$work/messages" || fail "construction par cargo en échec"
executable=$(jq -r 'select(.reason == "compiler-artifact" and .target.name == "malorean-vox") | .executable // empty' \
  "$work/messages" | tail -n 1)
programs=$(jq -r 'select(.reason == "build-script-executed" and (.package_id | test("/infrastructure#"))) | .out_dir' \
  "$work/messages" | tail -n 1)
[ -n "$executable" ] && [ -x "$executable" ] || fail "malorean-vox introuvable après la construction"
for program in vox-moteur vox-clavier; do
  [ -n "$programs" ] && [ -x "$programs/$program" ] || fail "$program introuvable après la construction"
done

# Le paquet est assemblé à côté, puis mis en place d'un coup.
bundle="$work/$NAME"
mkdir -p "$bundle/Contents/MacOS" "$bundle/Contents/Resources"
cp "$executable" "$bundle/Contents/MacOS/malorean-vox"
cp "$programs/vox-moteur" "$programs/vox-clavier" "$bundle/Contents/MacOS/"
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' "$ROOT/Cargo.toml" | head -n 1)
[ -n "$version" ] || fail "version de l'espace de travail illisible (Cargo.toml)"
sed "s/@VERSION@/$version/g" "$ROOT/crates/app/Info.plist" >"$bundle/Contents/Info.plist"
cp -R "$ROOT/crates/app/lproj/"*.lproj "$bundle/Contents/Resources/"

# Icône : l'image source mise à toutes les tailles d'un .iconset, puis assemblée en .icns.
[ -f "$ICON" ] || fail "icône introuvable : $ICON"
iconset="$work/AppIcon.iconset"
mkdir -p "$iconset"
for size in 16 32 128 256 512; do
  sips -z "$size" "$size" "$ICON" --out "$iconset/icon_${size}x${size}.png" >/dev/null 2>&1 \
    || fail "icône : redimensionnement à ${size} px en échec"
  sips -z "$((size * 2))" "$((size * 2))" "$ICON" --out "$iconset/icon_${size}x${size}@2x.png" >/dev/null 2>&1 \
    || fail "icône : redimensionnement à $((size * 2)) px en échec"
done
iconutil -c icns "$iconset" -o "$bundle/Contents/Resources/AppIcon.icns" >/dev/null 2>&1 || fail "icône : génération du .icns en échec"
if $essais; then
  for engine in vox-moteur-echec vox-moteur-fixe; do
    cp "$ROOT/tools/pilote/$engine.sh" "$bundle/Contents/MacOS/$engine"
    chmod +x "$bundle/Contents/MacOS/$engine"
  done
  /usr/libexec/PlistBuddy -c "Set :CFBundleIdentifier com.malorean.vox.essais" "$bundle/Contents/Info.plist"
fi
plutil -lint -s "$bundle/Contents/Info.plist" || fail "Info.plist invalide"

# Signature locale : chaque programme rangé, puis le paquet.
for program in "$bundle/Contents/MacOS/"*; do
  [ "$(basename "$program")" = malorean-vox ] || codesign --force --sign - "$program" 2>/dev/null \
    || fail "signature de $(basename "$program") en échec"
done
codesign --force --sign - "$bundle" 2>/dev/null || fail "signature du paquet en échec"
codesign --verify --strict "$bundle" || fail "signature du paquet invalide"

mkdir -p "$DIR"
rm -rf -- "${DIR:?}/$NAME"
mv "$bundle" "$DIR/$NAME"
printf '✓ %s\n' "$DIR/$NAME"
