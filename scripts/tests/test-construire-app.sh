#!/usr/bin/env bash
# Preuves de la construction de l'application (scripts/construire-app.sh), sans compiler : un faux `cargo` rend les
# messages JSON d'une construction et crée de faux programmes. Le paquet, son Info.plist, ses textes, sa signature
# locale, son icône (AppIcon.icns) et la place du moteur d'essai (seulement avec --essais) sont vérifiés.
set -euo pipefail
REPO=$(cd "$(dirname "$0")/../.." && pwd)
readonly REPO SCRIPT="$REPO/scripts/construire-app.sh"
mkdir -p "$REPO/tmp"
work=$(mktemp -d "$REPO/tmp/test-construire-app.XXXXXX")
trap 'rm -rf -- "$work"' EXIT
failures=0

# Faux cargo : garde ses arguments, crée les programmes dans un faux dossier de construction et écrit les messages
# JSON de cargo. FAUX_CARGO_ECHEC : échoue ; FAUX_CARGO_SANS_MOTEUR : ne crée pas vox-moteur.
cat >"$work/cargo" <<FAKE
#!/usr/bin/env bash
printf '%s\n' "\$*" >"$work/arguments"
[ -z "\${FAUX_CARGO_ECHEC:-}" ] || exit 101
mkdir -p "$work/cible/release" "$work/cible/out"
printf '#!/bin/sh\necho malorean-vox\n' >"$work/cible/release/malorean-vox"
printf '#!/bin/sh\necho vox-clavier\n' >"$work/cible/out/vox-clavier"
rm -f "$work/cible/out/vox-moteur"
[ -n "\${FAUX_CARGO_SANS_MOTEUR:-}" ] || printf '#!/bin/sh\necho vox-moteur\n' >"$work/cible/out/vox-moteur"
chmod +x "$work/cible/release/malorean-vox" "$work/cible/out/"*
printf '%s\n' '{"reason":"build-script-executed","package_id":"path+file:///projet/crates/infrastructure#0.1.0","out_dir":"$work/cible/out"}'
printf '%s\n' '{"reason":"compiler-artifact","package_id":"path+file:///projet/crates/app#0.1.0","target":{"name":"malorean-vox","kind":["bin"]},"executable":"$work/cible/release/malorean-vox","fresh":false}'
printf '%s\n' '{"reason":"build-finished","success":true}'
FAKE
chmod +x "$work/cargo"
export VOX_CARGO="$work/cargo"

problem() { printf '✗ %s\n' "$1" >&2; failures=$((failures + 1)); }
ok() { printf '✓ %s\n' "$1"; }
plist() { /usr/libexec/PlistBuddy -c "Print :$2" "$1/Contents/Info.plist" 2>/dev/null || printf ''; }

# check_bundle <nom> <paquet> <identifiant attendu>
check_bundle() {
  local name=$1 app=$2 id=$3 p lang
  for p in malorean-vox vox-moteur vox-clavier; do
    [ -x "$app/Contents/MacOS/$p" ] || problem "$name : $p absent du paquet"
  done
  [ "$("$app/Contents/MacOS/vox-moteur")" = vox-moteur ] || problem "$name : vox-moteur n'est pas celui construit"
  [ "$(plist "$app" CFBundleIdentifier)" = "$id" ] || problem "$name : identifiant $(plist "$app" CFBundleIdentifier)"
  [ "$(plist "$app" CFBundleExecutable)" = malorean-vox ] || problem "$name : exécutable du paquet"
  [ "$(plist "$app" LSUIElement)" = true ] || problem "$name : LSUIElement absent (icône dans le Dock)"
  [ "$(plist "$app" LSMinimumSystemVersion)" = 26.0 ] || problem "$name : version minimale de macOS"
  [ -n "$(plist "$app" NSMicrophoneUsageDescription)" ] || problem "$name : texte de la demande d'accès au micro"
  [ -n "$(plist "$app" NSSpeechRecognitionUsageDescription)" ] || problem "$name : texte de la reconnaissance vocale"
  for lang in de en es fr it pt-BR; do
    grep -q NSMicrophoneUsageDescription "$app/Contents/Resources/$lang.lproj/InfoPlist.strings" 2>/dev/null \
      || problem "$name : texte de la demande d'accès au micro en $lang"
  done
  [ "$(plist "$app" CFBundleIconFile)" = AppIcon ] || problem "$name : CFBundleIconFile absent ou autre que AppIcon"
  [ -s "$app/Contents/Resources/AppIcon.icns" ] || problem "$name : Contents/Resources/AppIcon.icns absent"
  [ "$(head -c 4 "$app/Contents/Resources/AppIcon.icns" 2>/dev/null)" = icns ] || problem "$name : AppIcon.icns n'est pas une icône icns"
  codesign --verify --strict "$app" 2>/dev/null || problem "$name : signature locale invalide"
}

out="$work/livre"
status=0
VOX_APP_DOSSIER="$out" "$SCRIPT" >"$work/sortie" 2>&1 || status=$?
if [ "$status" -ne 0 ]; then
  problem "construction livrée en échec ($status) : $(cat "$work/sortie")"
else
  check_bundle "livrée" "$out/MALOREAN_VOX.app" com.malorean.vox
  for engine in vox-moteur-echec vox-moteur-fixe; do
    [ ! -e "$out/MALOREAN_VOX.app/Contents/MacOS/$engine" ] || problem "livrée : moteur d'essai $engine dans le paquet livré"
  done
  grep -q -- '--release' "$work/arguments" || problem "livrée : construite sans --release"
  ! grep -q couture-audio "$work/arguments" || problem "livrée : couture des tests dans le binaire livré"
  ok "paquet livré : programmes, Info.plist, six langues, signature, sans moteur d'essai ni couture"
fi

out="$work/essais"
status=0
VOX_APP_DOSSIER="$out" "$SCRIPT" --essais >"$work/sortie" 2>&1 || status=$?
if [ "$status" -ne 0 ]; then
  problem "construction d'essai en échec ($status) : $(cat "$work/sortie")"
else
  check_bundle "essai" "$out/MALOREAN_VOX.app" com.malorean.vox.essais
  for engine in vox-moteur-echec vox-moteur-fixe; do
    [ -x "$out/MALOREAN_VOX.app/Contents/MacOS/$engine" ] || problem "essai : moteur d'essai $engine absent"
  done
  grep -q -- '--features couture-audio' "$work/arguments" || problem "essai : construite sans la couture des tests"
  ok "paquet d'essai : couture des tests, moteur d'essai, identifiant à part"
fi

# Une reconstruction remplace l'ancien paquet : rien d'une construction d'essai ne reste dans le paquet livré.
status=0
VOX_APP_DOSSIER="$out" "$SCRIPT" >"$work/sortie" 2>&1 || status=$?
if [ "$status" -ne 0 ] || [ -e "$out/MALOREAN_VOX.app/Contents/MacOS/vox-moteur-echec" ] \
  || [ -e "$out/MALOREAN_VOX.app/Contents/MacOS/vox-moteur-fixe" ]; then
  problem "reconstruction : ancien moteur d'essai resté ($status)"
else
  ok "reconstruction : ancien paquet remplacé"
fi

# expect_failure <nom> <code attendu> <texte attendu> <arguments…> (variables déjà posées)
expect_failure() {
  local name=$1 code=$2 text=$3 status=0 dir="$work/echec-$RANDOM"
  shift 3
  VOX_APP_DOSSIER="$dir" "$SCRIPT" "$@" >"$work/sortie" 2>&1 || status=$?
  if [ "$status" -ne "$code" ] || ! grep -qF -- "$text" "$work/sortie" || [ -e "$dir/MALOREAN_VOX.app" ]; then
    problem "$name : code $status (attendu $code), paquet $( [ -e "$dir/MALOREAN_VOX.app" ] && echo présent || echo absent) : $(cat "$work/sortie")"
  else
    ok "$name"
  fi
}

FAUX_CARGO_ECHEC=1 expect_failure "cargo en échec : aucun paquet" 1 "construction"
FAUX_CARGO_SANS_MOTEUR=1 expect_failure "vox-moteur absent : aucun paquet" 1 "vox-moteur"
printf 'pas une image' >"$work/icone-invalide.png"
VOX_ICONE="$work/icone-invalide.png" expect_failure "icône illisible : aucun paquet" 1 "icône"
expect_failure "argument inconnu refusé" 2 "usage" --inconnu

[ "$failures" -eq 0 ] || { printf '✗ %d preuve(s) de construire-app.sh en échec\n' "$failures" >&2; exit 1; }
printf '✓ construire-app.sh prouvé\n'
