# Changement — dictee

## Demande
Deuxième fonction de la V1 : la dictée. Un tapotement du raccourci de dictée démarre une dictée dans n'importe quelle application ; le panneau d'écoute montre le démarrage, l'écoute, la préparation de la langue ou son échec ; la dictée s'arrête par le raccourci, le menu, le silence de 30 s, l'arrêt du moteur de dictée ou l'absence de micro ; des bips marquent le début et la fin ; l'icône montre l'état de la dictée. Moteur de dictée repris de MALOREAN_NOTES (`vox-moteur`). Spécification : `doc/specs/dictee.md`. Branche `dictee`, partie de `raccourci-de-dictee` (non encore fusionnée), dont elle reçoit la demande de bascule.

## Exigences touchées
- `dictee.demarrer`
- `dictee.refuser-sans-autorisation`
- `dictee.montrer-l-ecoute`
- `dictee.montrer-le-demarrage`
- `dictee.montrer-la-preparation`
- `dictee.echec-de-preparation`
- `dictee.arreter`
- `dictee.arreter-au-silence`
- `dictee.arret-du-moteur`
- `dictee.aucun-micro`
- `dictee.biper`
- `dictee.montrer-l-etat-dans-l-icone`
- `raccourci.partout`

## Confrontation
- Concepts et règles touchés : Dictée, Démarrage, Écoute, Moteur de dictée, Texte provisoire, Texte fixé, Texte reconnu, Silence, Préparation de la langue, Panneau d'écoute, Voyant, Message, Bip, Icône de la barre des menus ; règles `dictee.une-seule-a-la-fois`, `dictee.tout-arret-ecrit`, `dictee.son-reste-sur-le-mac`, `panneau-d-ecoute.sans-focus`, `raccourci.bascule`.
- Contradictions : aucune.
- Classement : évolution voulue (fonction nouvelle, spécification validée par l'utilisateur).

## Décision
Découpage choisi par l'agent (droit donné par l'utilisateur le 07/12/2026) :
- Ce changement mène la dictée jusqu'à remettre le texte reconnu au port d'écriture (`TextWriter`). « X est écrit » se prouve ici par ce que reçoit un faux écrivain au niveau 2, et par l'application cible de test au niveau 4 dès que l'écriture réelle existe.
- L'écriture réelle dans le champ actif (frappe simulée par `vox-clavier`, saisie sécurisée, texte vide, presse-papiers intact) reste la fonction suivante, « Écriture dans le champ actif » (`dictee.ecrire`, `dictee.rien-si-vide`, `dictee.refuser-en-saisie-securisee`).
- Alternative écartée : un seul changement dictée et écriture, trop grand pour une relecture du juge.
- Conséquences : la règle critique `dictee.tout-arret-ecrit` est prouvée ici jusqu'au port, puis de bout en bout avec la fonction suivante.
- Remplace : aucune.

## Impacts
- Ontologie : à compléter par le plan technique (noms de code du panneau d'écoute, des événements du moteur de dictée).
- Spécification : hypothèses de `doc/specs/dictee.md` validées par l'agent (droit donné par l'utilisateur le 07/12/2026).
- Autres endroits qui supposaient l'ancienne règle : aucun.
- Dépendances ajoutées : à proposer par l'architecte (interface AppKit par `objc2`, sons).

## Hors périmètre
- Écriture réelle dans le champ actif, saisie sécurisée, texte vide : fonction « Écriture dans le champ actif ».
- Menu de l'icône complet et langue de l'interface : fonction « Icône et menu » (seul l'état de la dictée dans l'icône est ici).
- Réglages et accueil.

## Décisions prises après le premier passage du juge (07/12/2026, agent, droit donné par l'utilisateur)
- Règles critiques `panneau-d-ecoute.sans-focus` et `dictee.son-reste-sur-le-mac` : prouvées par les tests des niveaux 3 et 4 (focus gardé, clic sans focus ; relevé `lsof` du moteur), pas par la mutation, qui ne peut atteindre ni AppKit sous le fil principal ni le programme Swift. Le périmètre de la mutation de la CI ne change pas.
- `dictee.biper.saisie-securisee` : prouvé dans la branche `ecriture`. La dictée et l'écriture se livrent ensemble : `ecriture` (qui contient `dictee`) est la branche à fusionner ; `dictee` n'est pas livrée seule.

## Validation humaine des décisions de contrôle
- Validée le : 2026-12-07, par délégation écrite de l'humain (« je te donne les droits », 07/12/2026) : l'agent tranche les décisions réservées par `CLAUDE.md` (contrôles, seuils, hypothèses), sans affaiblir un contrôle ni baisser un seuil.
- La décision ci-dessus n'affaiblit aucun contrôle : le périmètre muté reste celui de la CI ; les deux règles critiques gagnent une preuve (niveaux 3 et 4) sans en perdre aucune.
- Reste humain par nature : autoriser le lanceur de tests (Accessibilité et Micro) pour jouer `scripts/ci.sh --fonction`. La livraison attend cette autorisation.
