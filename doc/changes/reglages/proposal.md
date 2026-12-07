# Changement — reglages

## Demande
Cinquième fonction de la V1 : la fenêtre des Réglages. Appliquer les réglages, choisir le raccourci de dictée (refus d'une touche de texte, d'une touche spéciale seule, d'un geste hors des formes, d'un raccourci de macOS ; annulation de l'attente ; rétablir), choisir la langue de dictée, choisir le micro, lancer à l'ouverture de session, mettre de côté un fichier des réglages illisible, recevoir la dictée dans un champ des Réglages, une seule fenêtre ouverte depuis le menu, bouton « Ouvrir l'accueil ». Spécifications : `doc/specs/accueil-et-reglages.md`, `doc/specs/raccourci.md`. Branche `reglages`, partie de `icone-et-menu` (« Réglages… » du menu).

## Exigences touchées
- `reglages.appliquer`
- `reglages.recevoir-la-dictee`
- `reglages.choisir-la-langue-de-dictee`
- `reglages.choisir-le-micro`
- `reglages.lancer-a-l-ouverture-de-session`
- `reglages.lire-un-fichier-illisible`
- `reglages.rouvrir-l-accueil`
- `reglages.ouvrir-une-seule-fenetre`
- `raccourci.choisir`
- `raccourci.refuser-une-touche-de-texte`
- `raccourci.refuser-une-touche-speciale-seule`
- `raccourci.refuser-un-geste-hors-des-formes`
- `raccourci.refuser-un-raccourci-de-macos`
- `raccourci.annuler-l-attente`
- `raccourci.retablir`

## Confrontation
- Concepts et règles touchés : Réglages, Fichier des réglages, Raccourci de dictée, Langue de dictée, Micro, Lancement à l'ouverture de session ; règles `raccourci.pas-celui-de-macos`, `langue-de-dictee.fixe-pendant-la-dictee`, `reglages.illisibles-mis-de-cote`.
- Contradictions : aucune.
- Classement : évolution voulue (fonction nouvelle, spécification validée par l'utilisateur).

## Décision
Choix de l'agent (droit donné par l'humain le 07/12/2026 : « je te donne les droits ») :
- La préparation (QA, architecte, designer) avance en parallèle du code du menu ; le code des Réglages commence quand le menu est fusionné dans `main`.
- « Ouvrir l'accueil » : le bouton est dans les Réglages et remet la demande au port d'affichage ; l'ouverture réelle de l'accueil se prouve avec la fonction Accueil.
- Alternative écartée : attendre la fin du menu pour préparer ; perte de temps sans gain.
- Conséquences : un critère se termine avec l'Accueil.
- Remplace : aucune.

## Impacts
- Ontologie : à compléter par le plan technique (fichier des réglages, fenêtre, capture du raccourci).
- Spécification : à compléter par le QA.
- Autres endroits qui supposaient l'ancienne règle : raccourci par défaut codé en dur (fonction 1), langue et micro par défaut (dictée).
- Dépendances ajoutées : à proposer par l'architecte (format du fichier des réglages, lancement à l'ouverture de session).

## Hors périmètre
- Accueil (fonction 6).
