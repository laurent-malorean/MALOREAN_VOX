# Plan de test — fin-de-dictee

## Jeux de données
- Phrase épelée de la panne observée : « A B C D E F G H I J K L » (attendu : les douze lettres, la dernière comprise).
- Phrase produite par `say` pour les niveaux 3 et 4 : « un deux trois quatre cinq six sept huit neuf dix onze douze » (dernier mot attendu : « douze »).
- Textes de test du domaine : « Bonjour. », « À tous. », « à tous », « Merci. », « café 😀 » (« e » + U+0301).
- Instants du délai (horloge de test) : arrêt à 10 s ; texte à 11 s, 11,9 s, 12,5 s ; délai à 12 s.
- Tests existants à adapter par le développeur (ils attendent l'écriture tout de suite après l'ordre d'arrêt) : `crates/application/tests/dicter/arreter.rs`, `crates/infrastructure/tests/mac/bout_en_bout.rs` ; les critères concernés sont repassés à « ❌ aucun » dans la spécification, à rétablir en ✅ une fois les tests réécrits. Les tests du domaine de `dictee.arreter` (texte reconnu) se lisent avec la « Lecture » ajoutée en tête de l'exigence.

## Fonctions transversales
- Créer, lire, modifier, supprimer, restaurer, rechercher, ouvrir depuis une autre vue, référencer, exporter, importer : non applicable, l'application ne range aucun objet de l'utilisateur (ontologie, « Sans objet »).
- Droits : autorisations micro et accessibilité inchangées (`dictee.refuser-sans-autorisation`) ; refus en saisie sécurisée à l'écriture différée : `dictee.refuser-en-saisie-securisee.activee-pendant-la-fin-de-l-ecoute`.
- Modification externe : le champ actif ou l'application au premier plan peut changer pendant les 2 s de la fin de l'écoute ; la saisie sécurisée est relue juste avant la frappe (même critère) ; l'écriture va au champ actif à ce moment (choix écrit, vérification manuelle ci-dessous).
- Panne en cours d'opération : moteur de dictée muet (`delai`, `apres-le-delai-ignore`), qui échoue (`echec-du-moteur`), dont le programme se ferme (`provisoire-puis-programme-termine`) ; action rejouée ou simultanée (`raccourci-et-menu-ignores`, `fin-et-delai-simultanes`, `dictee.arreter.arret-simultane`) ; réponse tardive (`apres-le-delai-ignore`, `nouvelle-dictee-apres-la-fin`).
- Règle critique `dictee.tout-arret-ecrit` : un critère par chemin d'arrêt : raccourci (`dictee.arreter.raccourci`), menu (`dictee.arreter.menu`), silence (`dictee.finir-la-transcription.silence`), arrêt du moteur de dictée (`dictee.arret-du-moteur.*`, inchangé, sans fin de l'écoute).
- Règle critique `ecriture.refusee-en-saisie-securisee` : chemin de l'écriture différée couvert ; les autres chemins sont inchangés.
- Règles critiques `ecriture.sans-presse-papiers` et `dictee.son-reste-sur-le-mac` : le changement n'ajoute aucun chemin d'écriture ni de son ; critères existants inchangés.
- Règle critique `panneau-d-ecoute.sans-focus` : le panneau se cache dès l'arrêt (`dictee.finir-la-transcription.attend-la-fin`) ; un message de saisie sécurisée peut le faire réapparaître après la fin de l'écoute, sans changement du critère de focus existant.
- Interface : aucune nouvelle vue ni nouveau contrôle ; seul le moment de la disparition du panneau et de l'écriture change.

## Vérifications manuelles
Aucune ne peut être jouée avant le test final de l'humain.
- [ ] Reportée au test final : dicter « A B C D E F G H I J K L » avec la voix, puis tapoter le raccourci juste après le dernier mot : les douze lettres sont écrites, la dernière comprise.
- [ ] Reportée au test final : délai ressenti entre le tapotement et l'écriture, mesuré avec un chronomètre sur dix dictées de 5 à 20 s (cible : moins de 2 s, en général bien moins) ; noter le plus long.
- [ ] Reportée au test final : après le tapotement, le panneau d'écoute disparaît et le bip de fin sonne tout de suite, avant l'écriture ; un seul bip.
- [ ] Reportée au test final : parole après le tapotement (dire « bidule » juste après avoir tapoté) : « bidule » n'est pas écrit.
- [ ] Reportée au test final : changer d'application ou de champ pendant la fraction de seconde après le tapotement : noter où le texte arrive (choix écrit : champ actif au moment de l'écriture). Constat, pas un échec.
- [ ] Reportée au test final : dicter dans un champ ordinaire, tapoter le raccourci, puis cliquer aussitôt dans un champ de mot de passe : rien n'est écrit et le message « Champ de mot de passe : rien n'a été écrit. » apparaît.
- [ ] Reportée au test final : tapoter le raccourci deux fois très vite à l'arrêt : le texte n'est écrit qu'une fois et aucune nouvelle dictée ne démarre.
- [ ] Reportée au test final : « Quitter » juste après le tapotement d'arrêt : le texte est écrit, puis l'application se termine.
