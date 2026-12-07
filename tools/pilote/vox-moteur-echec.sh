#!/bin/sh
# Moteur d'essai des tests du niveau 4 (`dictee.echec-de-preparation.message-entier`), placé seulement dans le paquet
# d'essai (`scripts/construire-app.sh --essais`) et choisi par `MALOREAN_VOX_MOTEUR=vox-moteur-echec` : suit le
# contrat de `vox-moteur listen` (doc/changes/dictee/technical-plan.md, « Contrats ») et annonce que la préparation
# de la langue échoue.
[ "$1" = listen ] || exit 2
printf '%s\n' '{"type":"preparing"}' '{"type":"preparation-failed"}' '{"type":"ended"}'
