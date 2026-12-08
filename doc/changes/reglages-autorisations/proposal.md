# Changement — reglages-autorisations

## Demande
Retour de l'humain sur l'application réelle (08/12/2026) : dans les Réglages, « Ouvrir l'accueil » ouvre une fenêtre par-dessus la fenêtre des Réglages, ce qui gêne ; la fenêtre des Réglages a de grands vides. Évaluation et maquettes du designer : doc/design/evaluation-reglages-autorisations.md et doc/design/maquettes-reglages-autorisations.html. **Design validé par l'humain le 08/12/2026 (« design validé : code »)** : option A recommandée.

## Exigences touchées
- `reglages.rouvrir-l-accueil`
- `menu.proposer`
- `reglages.appliquer`

(La nouvelle exigence de la section « Autorisations » des Réglages est ajoutée par le QA en préparation ; son identifiant est ajouté ici.)

## Confrontation
- Concepts et règles touchés : Réglages, Accueil, Autorisation, Menu de l'icône, Message (zones de message des Réglages).
- Contradictions : `reglages.rouvrir-l-accueil` (8 critères) fait ouvrir l'Accueil depuis les Réglages : remplacé.
- Classement : évolution voulue.

## Décision
- La section « Ouvrir l'accueil » des Réglages devient une section « Autorisations » : une ligne « Accès au micro » et une ligne « Accessibilité », chacune avec la pastille et l'état écrit de l'Accueil (accordée / à autoriser) ; un bouton n'apparaît sur une ligne que si l'autorisation manque, et ouvre la bonne page des Réglages système (comme l'Accueil). L'état suit les changements sans relancer l'application, comme dans l'Accueil. Aucune fenêtre ne s'empile.
- Les Réglages n'ouvrent plus l'Accueil. Pour que l'Accueil reste atteignable après sa première fermeture, le menu de l'icône gagne une entrée « Accueil » (ouvre l'Accueil, une seule fenêtre). Décision de navigation prise avec l'humain (design validé).
- Espacements des Réglages corrigés (maquette) : les zones de message ne réservent plus de hauteur quand elles sont vides, ou tiennent sur une ligne pleine largeur sous leur réglage ; écart dans un groupe plus petit qu'entre groupes (loi de proximité). La fenêtre garde sa largeur.
- Libellés des boutons de la section plus courts que ceux de l'Accueil, pour tenir à +30 % dans les six langues (voir la maquette).
- Alternatives écartées : fermer les Réglages en ouvrant l'Accueil ; l'Accueil en feuille attachée (même empilement).
- Conséquences : les essais de niveau 4 de l'Accueil qui l'ouvraient depuis les Réglages passent par le menu de l'icône.
- Remplace : aucune décision archivée ; remplace le comportement `reglages.rouvrir-l-accueil`.

## Impacts
- Ontologie : Réglages (section Autorisations), Menu de l'icône (entrée « Accueil », `MenuAction`), Accueil (ouvert par le menu de l'icône, plus par les Réglages).
- Spécification : doc/specs/accueil-et-reglages.md (`reglages.rouvrir-l-accueil` remplacé, nouvelle exigence de la section Autorisations, espacements) ; `menu.proposer` (nouvelle entrée).
- Autres endroits qui supposaient l'ancienne règle : maquettes doc/design/maquettes.html et ecrans.md, essais de niveau 4 de l'Accueil, outil `vox-pilote`.
- Dépendances ajoutées : aucune

## Hors périmètre
- Le mode d'emploi de l'Accueil (doc/design/evaluation-accueil.md) : changement à part.
