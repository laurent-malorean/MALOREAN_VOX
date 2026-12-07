# Plan de test — raccourci-de-dictee

Les critères vivent dans `doc/specs/raccourci.md` (exigences `raccourci.tapoter`, `raccourci.ignorer-la-repetition`, `raccourci.reconnaitre-exactement`). Ce plan ne les recopie pas.

## Jeux de données
- Raccourcis de dictée : « ⌘ droite » (défaut), « ⌥ gauche », chacune des huit touches seules (⌘, ⌥, ⌃, ⇧, gauche et droite), « F5 », « ⇧F5 », « ⌃D », « ⌃⇧D ».
- Suites d'événements du clavier écrites d'avance pour le domaine (niveau 1) : pression, relâchement, répétition, changement de modificateurs, chacun avec son heure. Écarts aux bornes de la règle `tapotement.limite` : 0 ms, 100 ms, 500 ms, 501 ms, 600 ms ; deux tapotements séparés de 200 ms ; maintien de 2 s avec répétitions.
- Ensembles de modificateurs : les seize ensembles de ⌘, ⌥, ⌃, ⇧ (test par propriétés), chaque modificateur côté gauche et côté droit ; indicateurs à ignorer : verrouillage des majuscules, touche Fn.
- Heures de réception décalées de l'heure des événements : reçu 700 ms en retard, reçus groupés au même instant.
- Événements sans pression vue : relâchement seul, répétitions seules (touche enfoncée avant le début de l'écoute du clavier ou avant sa relance).
- Lignes de l'écoute du clavier abîmées, écrites d'avance : ligne vide, JSON tronqué, texte non JSON, type de message inconnu, champ manquant, chaque champ avec un mauvais type (texte, nombre, nombre négatif, code de touche hors limites, `null`).
- Événements simulés (`CGEvent`) envoyés au vrai programme `vox-clavier`, par le lanceur de tests autorisé pour l'accessibilité : liste de `raccourci.reconnaitre-exactement.evenements-transmis`.

## Fonctions transversales
Concept touché : Raccourci de dictée (reconnaissance seulement ; le choix vient avec la fonction Réglages).
- Créer : non applicable, aucun raccourci de dictée n'est créé par ce changement (le défaut « ⌘ droite » et les raccourcis des tests sont donnés au domaine).
- Lire : la reconnaissance du raccourci de dictée est couverte par les critères des trois exigences touchées.
- Modifier : non applicable ici, `raccourci.choisir` et `raccourci.choisir.s-applique-tout-de-suite` partent avec la fonction Réglages.
- Supprimer : non applicable, un raccourci de dictée existe toujours (rétablir le défaut part avec la fonction Réglages).
- Restaurer : non applicable, même raison.
- Rechercher : non applicable, il n'y a qu'un raccourci de dictée.
- Ouvrir depuis une autre vue : non applicable, aucune vue n'est créée.
- Référencer : non applicable, rien ne désigne le raccourci de dictée.
- Exporter : non applicable, rien ne sort de l'application.
- Importer : l'entrée de données de ce changement est le flux de lignes de `vox-clavier` : contrat couvert par `raccourci.reconnaitre-exactement.evenements-transmis`, lignes abîmées par `raccourci.tapoter.message-illisible`.
- Droits : sans l'autorisation accessibilité, l'écoute du clavier ne voit rien ; ce cas relève de `autorisation.requise-pour-dicter` et de l'accueil, hors de ce changement. Les tests de niveau 3 tournent par le lanceur de tests autorisé.
- Modification externe : arrêt du programme `vox-clavier` couvert par `raccourci.tapoter.ecoute-relancee` ; événements tardifs ou groupés par `raccourci.tapoter.reception-tardive` et `raccourci.tapoter.reception-groupee`.

## Vérifications manuelles
Aucune : la stratégie de test exclut toute vérification manuelle. Ce changement ne touche pas l'interface (aucune fenêtre, aucun libellé) ; le parcours réel dans d'autres applications (`raccourci.partout`) part avec la fonction dictée, au niveau 4.

## Passe finale (QA, 07/12)
Vérifications faites sans humain, sans rejouer les tests automatiques :
- [x] Niveau des critères du verrouillage des majuscules et de Fn aligné sur leur preuve : « 1 (traduction de l'adaptateur, fonction pure) » et 3 ; extrait de la spécification régénéré.
- [x] Traçabilité : chaque critère des trois exigences touchées cite son test, contrôlé par `toolbox_checks.py release` (sans `--archive`).
- [ ] Les 9 tests de niveau 3 (événements simulés, vrai programme `vox-clavier`) : en attente de l'autorisation du lanceur de tests pour l'accessibilité ; non lancés.
