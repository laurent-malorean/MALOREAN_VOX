# Plan de test — dictee

Les critères vivent dans `doc/specs/dictee.md` (exigences de la rubrique « Exigences touchées » de `proposal.md`) et dans `doc/specs/raccourci.md` (`raccourci.partout`). Ce plan ne les recopie pas. Découpage : ce changement va jusqu'au port d'écriture ; « X est écrit » se prouve ici par ce que reçoit le faux écrivain (niveau 2), puis par l'application cible avec la fonction « Écriture dans le champ actif ».

## Jeux de données
- Suites d'événements du moteur de dictée écrites d'avance (faux moteur, niveau 2), chacune avec son heure sur l'horloge de test :
  - nominale : début de l'écoute, niveaux du micro, textes provisoires, textes fixés, fin ;
  - préparation : « préparation de la langue » (une ou deux fois), puis début de l'écoute, « échec de la préparation », « échec », « aucun micro » ou sortie fermée ;
  - « échec de la préparation » seul, envoyé dès le démarrage sans « préparation de la langue » avant ;
  - arrêts du moteur : « échec », « fin » sans arrêt demandé, sortie fermée, programme impossible à lancer, moteur muet 10 s puis événement tardif à 11 s ;
  - hors de leur état : « échec de la préparation » et « aucun micro » pendant l'écoute ; événements envoyés après l'arrêt ; événements du moteur d'une dictée précédente.
- Lignes du moteur de dictée abîmées : JSON tronqué `{"type": `, ligne vide, type inconnu, champ manquant, chaque champ avec un mauvais type (texte au lieu de nombre, nombre au lieu de texte, `null`).
- Textes : vide, trois espaces, espaces au début, deux espaces à la jonction, texte provisoire corrigé (« bon jour » puis « bonjour »), texte provisoire remplacé par un texte fixé, texte provisoire effacé par un texte vide ; Unicode : « Déjà là : « œuvre » — ok 😀 », accent combinant (U+0065 U+0301) ; texte reconnu de 2 000 caractères pour l'écriture lente.
- Niveaux du micro : 0, 0,4, 1, et hors bornes 1,7 et -0,2.
- Instants aux bornes : silence à 29,9 s, 30 s ; délai relancé par un texte à 20 s (49 s, 50 s) ; démarrage muet à 9,9 s, 10 s ; message à 2,9 s, 3 s ; deux tapotements à 300 ms ; arrêts simultanés à 10 ms et au même instant.
- Autorisations (faux état) : micro seule non accordée, accessibilité seule non accordée, les deux, puis accordée sans relance.
- Bips activés et désactivés ; faux lecteur de sons qui échoue.
- Écrans (calcul du cadre du panneau d'écoute) : écran principal 1 920 × 1 080 points seul ; deux écrans, second de 2 560 × 1 440 points à droite ; application cible en plein écran.
- Messages du panneau d'écoute : les quatre messages français, et un message de test de 74 caractères (plus long message allongé de 30 %).
- Voix : fichier audio produit par `say` (3 s de parole) pour les niveaux 3 et 4 ; jamais d'enregistrement d'une personne.
- Relevé du programme du moteur de dictée (niveau 3, `dictee.arreter.moteur-sans-reseau-ni-fichier`) : liste de ses fichiers ouverts et de ses connexions prise pendant l'écoute et juste avant l'ordre d'arrêt ; liste des fichiers du dossier temporaire de l'utilisateur et du dossier des réglages, avec leur date de modification, prise avant le lancement et après la fin du programme. Langue de dictée déjà prête, pour qu'aucun téléchargement de modèle (qui passe par macOS, pas par le programme) ne brouille le relevé.
- Niveaux 3 et 4 : application cible de test A et B, lancées par le lanceur de tests autorisé.

## Fonctions transversales
Concept touché : Dictée (et son affichage : panneau d'écoute, icône de la barre des menus, bips).
- Créer : démarrer une dictée, `dictee.demarrer.*`, refus `dictee.refuser-sans-autorisation.*`.
- Lire : l'état de la dictée se lit dans le panneau d'écoute (`dictee.montrer-l-ecoute.*`, `dictee.montrer-le-demarrage.*`, `dictee.montrer-la-preparation.*`) et dans l'icône (`dictee.montrer-l-etat-dans-l-icone.*`).
- Modifier : textes reçus du moteur de dictée, `dictee.arreter.provisoire-*`, `dictee.arreter.jonction-*`, `dictee.arreter.unicode-intact`.
- Supprimer : arrêt de la dictée, `dictee.arreter.*`, `dictee.arreter-au-silence.*`, `dictee.arret-du-moteur.*`, `dictee.aucun-micro.*` ; aucune annulation (`dictee.arreter.echap-n-annule-pas`).
- Restaurer : non applicable, rien n'est gardé après une dictée (`dictee.son-reste-sur-le-mac`, prouvée par `dictee.ecrire.rien-garde` et `dictee.arreter.moteur-sans-reseau-ni-fichier`).
- Rechercher : non applicable, il y a au plus une dictée.
- Ouvrir depuis une autre vue : démarrer et arrêter depuis le menu de l'icône (`dictee.demarrer.menu`, `dictee.arreter.menu`) et depuis n'importe quelle application (`raccourci.partout.*`).
- Référencer : non applicable, rien ne désigne une dictée.
- Exporter : remise du texte reconnu au port d'écriture, ici par le faux écrivain ; l'écriture réelle est la fonction suivante.
- Importer : flux de lignes du moteur de dictée, `dictee.arret-du-moteur.ligne-illisible`, `dictee.arret-du-moteur.lignes-inattendues`, `dictee.arreter.evenement-tardif`, `dictee.demarrer.evenements-de-l-ancienne-dictee`.
- Droits : `dictee.refuser-sans-autorisation.*` (refus, rien ne change, accord ensuite).
- Modification externe : moteur de dictée arrêté de lui-même ou muet (`dictee.arret-du-moteur.*`), micro débranché (`dictee.arret-du-moteur.micro-debranche`, `dictee.aucun-micro.*`), changement d'application au premier plan (`raccourci.partout.arret-depuis-une-autre-application`).

## Vérifications manuelles
Aucune par l'humain : la stratégie de test exclut toute vérification manuelle. Le rendu du panneau d'écoute est mesuré automatiquement (`dictee.echec-de-preparation.message-entier`, `dictee.echec-de-preparation.message-allonge`, `dictee.montrer-l-ecoute.position`, `dictee.montrer-l-ecoute.autre-ecran`).
- [ ] Interface touchée (panneau d'écoute, application native, pas de navigateur) : à la passe finale, le QA mesure par l'accessibilité, sur l'application construite, chacun des quatre messages et le panneau pendant le démarrage, la préparation de la langue et l'écoute, sur l'écran le plus petit du Mac de test : cadre du panneau entièrement dans l'écran, aucun élément tronqué ni recouvert, aucun libellé réduit à moins de 3 caractères.
  - Passe finale du 07/12/2026 : non jouée, au test de l'application finie (la mesure par l'accessibilité et le déclenchement du panneau d'écoute exigent l'autorisation Accessibilité).
- [ ] Passe finale : les tests des niveaux 3 et 4 de ce changement ont tourné par le lanceur de tests autorisé (`scripts/ci.sh --fonction`), et leur résultat est relevé ici.
  - Passe finale du 07/12/2026 : non jouée, au test de l'application finie (le lanceur de tests n'a pas encore les autorisations Accessibilité et Micro).
