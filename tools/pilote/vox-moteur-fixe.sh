#!/bin/sh
# Moteur d'essai des tests du niveau 4 qui écrivent un texte long (`dictee.ecrire-vers-la-destination`), placé
# seulement dans le paquet d'essai (`scripts/construire-app.sh --essais`) et choisi par
# `MALOREAN_VOX_MOTEUR=vox-moteur-fixe` : suit le contrat de `vox-moteur listen` (doc/changes/dictee/technical-plan.md,
# « Contrats ») : annonce l'écoute, fixe le texte donné par le test, attend l'ordre d'arrêt, puis finit. Le message
# `fixed` est la ligne JSON de `MALOREAN_VOX_ESSAI_MESSAGE_FIXE`, écrite par le test (aucun micro, aucune voix).
# Sans elle, refus (code 2) : le test échoue, jamais en silence.
[ "$1" = listen ] || exit 2
[ -n "${MALOREAN_VOX_ESSAI_MESSAGE_FIXE:-}" ] || exit 2
printf '%s\n' '{"type":"listening"}' "$MALOREAN_VOX_ESSAI_MESSAGE_FIXE"
read -r order
printf '%s\n' '{"type":"ended"}'
