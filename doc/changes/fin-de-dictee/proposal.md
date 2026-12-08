# Changement — fin-de-dictee

## Demande
Constat de l'humain sur l'application réelle (08/12/2026) : à l'arrêt d'une dictée, les derniers mots dits manquent. Dicté « A B C D E F G H I J K L », écrit « A B CDEF,GH ».

## Exigences touchées
- `dictee.finir-la-transcription`
- `dictee.arreter`
- `dictee.arreter-au-silence`
- `dictee.refuser-en-saisie-securisee`

## Confrontation
- Concepts et règles touchés : Dictée, Écoute, Moteur de dictée, Texte reconnu, Écriture ; `dictee.tout-arret-ecrit`, `dictee.une-seule-a-la-fois`.
- Contradictions : aucune. La spécification dit « à l'arrêt, le texte reconnu s'écrit » sans dire quand le texte reconnu est complet. Le code écrit au moment de l'ordre d'arrêt : la parole déjà entendue mais pas encore transcrite par le moteur de dictée est perdue. Le moteur de dictée, lui, termine déjà la transcription après l'ordre d'arrêt (événements puis « fin »), mais l'application ne l'attend pas.
- Classement : bug qui révèle une exigence manquante (dossier léger).

## Décision
Après un arrêt demandé (raccourci, menu de l'icône, silence), la dictée passe par une nouvelle étape, la fin de l'écoute : l'ordre d'arrêt part au moteur de dictée, le panneau d'écoute se cache et le bip de fin sonne tout de suite (le retour à l'utilisateur ne change pas), puis la dictée attend que le moteur de dictée ait fini (événement « fin » ou programme terminé) en continuant de recevoir textes provisoires et fixés. Le texte reconnu s'écrit alors. Délai : 2 s au plus après l'ordre d'arrêt (le délai qui existe déjà avant de terminer de force le programme du moteur de dictée) ; passé ce délai, le texte reconnu à ce moment s'écrit.
Pendant la fin de l'écoute, les demandes sont traitées comme pendant l'écriture : ignorées, sauf « Quitter » (différé jusqu'à la fin de l'écriture) et « Réglages… » (honoré).
Alternatives écartées : attendre sans délai (une panne du moteur de dictée bloquerait l'écriture) ; un délai fixe sans écouter la « fin » (toujours 2 s d'attente inutile).
Décision prise par l'agent (droits donnés par l'humain le 07/12/2026).
- Conséquences : l'écriture arrive jusqu'à 2 s après le tapotement, en pratique dès la « fin » du moteur de dictée. À surveiller au test final : le délai ressenti.
- Remplace : aucune

## Impacts
- Ontologie : nouvel état de la dictée « fin de l'écoute » (`DictationState::Finishing`), délai `FINISHING_TIMEOUT` (2 s), nouvelle règle `dictee.arret-attend-la-transcription` ; transitions de la dictée mises à jour.
- Spécification : nouvelle exigence `dictee.finir-la-transcription` (doc/specs/dictee.md) ; critères de `dictee.arreter` et `dictee.arreter-au-silence` lus avec cette étape (texte écrit après la fin du moteur de dictée).
- Autres endroits qui supposaient l'ancienne règle : `domain::dictation::Dictation::stop`, cas d'usage `Dictate` (délai), tests de niveau 2 de l'arrêt qui attendent l'écriture tout de suite après l'ordre d'arrêt.
- Dépendances ajoutées : aucune

## Hors périmètre
- Le moteur de dictée lui-même (`vox-moteur`) : il finit déjà la transcription après l'ordre d'arrêt.
- La qualité de la reconnaissance (lettres épelées regroupées).
