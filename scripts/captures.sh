#!/usr/bin/env bash
# Outil de documentation : régénère les captures d'écran du README.md dans doc/images/ (exemple `captures` de la crate
# macos). Les vraies fenêtres de l'application sont dessinées par AppKit dans des images mémoire : ni l'écran, ni
# l'autorisation « Enregistrement de l'écran » ne sont utilisés.
#   scripts/captures.sh [<dossier>]    dossier de sortie (par défaut doc/images)
set -euo pipefail
cd "$(dirname "$0")/.."
out=${1:-doc/images}
mkdir -p "$out"
exec cargo run --quiet --release --package macos --example captures -- "$out"
