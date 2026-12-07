# Changement — ecriture

## Demande
Troisième fonction de la V1 : écrire le texte reconnu dans le champ actif de l'application au premier plan, d'un bloc, par une frappe simulée, sans toucher au presse-papiers ; ne rien écrire si le texte est vide ; refuser d'écrire en saisie sécurisée. Spécification : `doc/specs/dictee.md`. Branche `ecriture`, partie de `dictee` (en cours), dont elle reçoit le port d'écriture `TextWriter` ; menée en parallèle des dernières étapes de la dictée (moteur, interface), qu'elle ne touche pas.

## Exigences touchées
- `dictee.ecrire`
- `dictee.rien-si-vide`
- `dictee.refuser-en-saisie-securisee`

## Confrontation
- Concepts et règles touchés : Écriture, Champ actif, Application au premier plan, Saisie sécurisée, Texte reconnu ; règles `ecriture.sans-presse-papiers`, `ecriture.toujours-envoyee`, `ecriture.vers-le-champ-actif-a-l-arret`, `ecriture.refusee-en-saisie-securisee`, `ecriture.rien-si-texte-vide`, `dictee.tout-arret-ecrit`.
- Contradictions : aucune.
- Classement : évolution voulue (fonction nouvelle, spécification validée par l'utilisateur).

## Décision
Choix de l'agent (droit donné par l'utilisateur le 07/12/2026) :
- L'écriture réelle passe par `vox-clavier`, déjà lancé pour toute la vie de l'application (décision d'architecture : clavier et frappe en Swift). Elle remplace l'écrivain d'attente branché par la dictée.
- Un retour à la ligne dans le texte reconnu est écrit comme une espace : taper Entrée enverrait un message (Slack, Mail) sans que l'utilisateur l'ait voulu. Point relevé par le QA de la dictée.
- Saisie sécurisée : le test de niveau 3 vérifie d'abord ce que voit l'écoute du clavier quand la saisie sécurisée est active (point relevé par le QA de la dictée) ; le critère du bip s'ajuste à ce qui est mesuré.
- Conséquences : `dictee.tout-arret-ecrit` devient prouvé de bout en bout ; les parties « est écrit » des critères de niveau 4 de la dictée se jouent avec cette fonction.
- Remplace : aucune.

## Impacts
- Ontologie : à compléter par le plan technique.
- Spécification : critère du retour à la ligne à ajouter (QA).
- Autres endroits qui supposaient l'ancienne règle : aucun.
- Dépendances ajoutées : aucune prévue.

## Hors périmètre
- Annulation d'une écriture (décision « Cadrage de la V1 »).
- Moteur de dictée, panneau d'écoute, icône : changement `dictee`.

## Décisions prises pendant le développement (07/12/2026, agent, droit donné par l'utilisateur)
- L'écriture dans un champ des Réglages de MALOREAN_VOX se prouve avec la fonction « Réglages », qui crée ces champs ; son critère y est repris.
- Les morceaux tapés repassent par l'écoute du clavier : le test du tapotement pendant l'écriture exige le texte entier une seule fois, pas la reconnaissance du tapotement (ignoré de toute façon pendant l'écriture).

## Décisions prises après le premier passage du juge (07/12/2026, agent, par délégation écrite de l'humain : « je te donne les droits »)
- Règles critiques `ecriture.refusee-en-saisie-securisee` et `ecriture.sans-presse-papiers` : la garde de saisie sécurisée et la frappe sans presse-papiers vivent dans le programme Swift du clavier, que la mutation ne peut pas atteindre ; le lecteur de la saisie sécurisée vit dans l'infrastructure, hors du périmètre muté. Elles sont prouvées par les tests des niveaux 3 et 4 (champ de mot de passe de l'application cible, presse-papiers témoin) et, côté cas d'usage, par la mutation du code métier (refus en saisie sécurisée, aucun texte remis). Le périmètre de la mutation de la CI ne change pas : aucun contrôle n'est affaibli, les deux règles gagnent une preuve sur le vrai système.
- Critère de l'écriture dans un champ des Réglages : déplacé vers la fonction Réglages, qui crée ces champs ; il quitte les critères de ce changement.
- Reste humain par nature : autoriser le lanceur de tests (Accessibilité et Micro) pour jouer `scripts/ci.sh --fonction` et la mesure de la saisie sécurisée. La livraison commune de la dictée et de l'écriture attend cette autorisation.
