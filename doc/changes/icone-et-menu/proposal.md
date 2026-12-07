# Changement — icone-et-menu

## Demande
Quatrième fonction de la V1 : le menu de l'icône de la barre des menus (« Démarrer la dictée » ou « Arrêter la dictée », « Réglages… », « Quitter ») et l'interface dans la langue du Mac (allemand, anglais, espagnol, français, italien, portugais du Brésil ; anglais sinon). Spécification : `doc/specs/accueil-et-reglages.md`. Branche `icone-et-menu`, partie de `ecriture` (dictée et écriture, non encore fusionnées).

## Exigences touchées
- `menu.proposer`
- `interface.parler-la-langue-du-mac`

## Confrontation
- Concepts et règles touchés : Icône de la barre des menus, Menu de l'icône, Dictée, Réglages, Langue de l'interface ; règles `dictee.une-seule-a-la-fois`, `dictee.tout-arret-ecrit`.
- Contradictions : aucune.
- Classement : évolution voulue (fonction nouvelle, spécification validée par l'utilisateur).

## Décision
Choix de l'agent (droit donné par l'humain le 07/12/2026 : « je te donne les droits ») :
- « Réglages… » figure dans le menu ; la fenêtre des Réglages et le critère `menu.proposer.reglages-une-seule-fenetre` se prouvent avec la fonction Réglages, qui crée cette fenêtre. Ici, le choix de « Réglages… » est remis à un port d'ouverture des Réglages.
- « Quitter » pendant une dictée termine l'application et le programme du moteur de dictée sans rien écrire. Le risque noté par la dictée (file des demandes qui reste ouverte tant qu'un moteur vit) est traité ici.
- Alternative écartée : attendre la fonction Réglages pour livrer le menu entier ; le menu est utile dès maintenant (« Quitter »).
- Conséquences : un critère du menu change de fonction ; à reprendre dans le plan de test des Réglages.
- Remplace : aucune.

## Impacts
- Ontologie : à compléter par le plan technique (noms de code du menu et de la langue de l'interface).
- Spécification : critère `menu.proposer.reglages-une-seule-fenetre` déplacé vers la fonction Réglages, sous l'identifiant `reglages.ouvrir-une-seule-fenetre.depuis-le-menu` (nouvelle exigence `reglages.ouvrir-une-seule-fenetre`, hors de ce changement).
- Autres endroits qui supposaient l'ancienne règle : textes de l'interface déjà traduits par la dictée (6 langues).
- Dépendances ajoutées : aucune prévue.

## Hors périmètre
- Fenêtre des Réglages, accueil.
