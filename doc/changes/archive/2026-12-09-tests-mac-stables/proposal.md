# Changement — tests-mac-stables

## Demande
Bug vu pendant la livraison de la version 0.1.1 (`scripts/ci.sh --livraison`, tests des niveaux 3 et 4) : quatre essais de suite ont échoué, un test différent à chaque fois.
- `bout_en_bout::a_dictation_written_end_to_end_keeps_no_file_and_its_engine_opens_no_connection` : « le texte est écrit », avec un mot en plus avant ou après « Bonjour » (« you », « détective », « Oui »).
- `ecriture_arretee::a_confirmed_stop_keeps_the_program_and_its_listening` : le champ ne finit pas par « Merci. » (2 fois sur 6 environ).
- `bout_en_bout::another_application_in_front_during_the_writing_stops_it_with_the_interrupted_writing_message` : « message montré » (1 fois).

## Exigences touchées
- Aucune : ni critère ni règle du produit ne change, seul l'environnement des tests du Mac est corrigé (refus de simuler, test de détection). Les tests qui échouaient au hasard (écriture de bout en bout, arrêt confirmé, message d'écriture interrompue) restent inchangés, assertions comprises, et servent de non-régression.

## Confrontation
- Concepts et règles touchés : aucun concept ni aucune règle du produit ; seulement l'environnement des tests du Mac (stratégie de test : « Clavier », événements simulés communs à tout le Mac).
- Contradictions : aucune.
- Classement : test défectueux (défaut d'isolement de l'environnement des tests), pas un défaut du produit.

## Cause (prouvée, voir `tasks.md`)
L'application MALOREAN_VOX installée dans `/Applications`, ouverte sur le Mac de développement, entend elle aussi le raccourci de dictée simulé : les événements simulés sont postés au niveau du système et toutes les écoutes du clavier les voient. Chaque tapotement simulé démarre ou arrête une dictée de l'application installée, sur le **vrai micro**. À l'arrêt, elle écrit ce qu'elle a reconnu dans l'application au premier plan, c'est-à-dire l'application cible du test. Ses mots s'ajoutent à ceux de l'application d'essai, ou arrivent après « Merci. », ou dans un test qui ne doit rien écrire.

Ce n'est pas le fichier audio : le programme du moteur seul, sur le même fichier produit par `say`, a écrit exactement « Bonjour » 42 fois sur 42, avec 3 à 15 s de silence après la voix.

## Décision
- Les tests du Mac refusent de simuler un événement tant qu'une autre instance de MALOREAN_VOX tourne (application installée, ou application d'essai d'un autre dossier de travail) : l'échec est alors immédiat, toujours le même, et nomme l'instance à quitter, au lieu d'un texte faux une fois sur quelques passages. Un test dédié dit la même chose dans le rapport, et un second test prouve la détection : une copie de l'application d'essai lancée depuis un autre chemin est vue, puis ne l'est plus une fois arrêtée.
- Aucune assertion n'est desserrée : « Bonjour » reste attendu exactement. Une assertion « contient Bonjour » aurait laissé passer l'écriture d'une autre application dans le champ, et les autres tests touchés (« Merci. » en dernier, rien écrit en quittant) auraient continué d'échouer.
- Les tests ne quittent jamais d'eux-mêmes l'application installée : c'est l'application de l'utilisateur. La quitter avant `scripts/ci.sh --fonction` ou `--livraison` est un geste de l'humain ou de l'agent qui lance la CI.
- Le message d'échec du test de l'arrêt confirmé montre maintenant le texte relevé.
- Alternatives écartées : retirer le silence du fichier audio (pas la cause) ; desserrer les assertions (masque l'écriture étrangère) ; un raccourci propre aux tests (ne prouverait plus le raccourci par défaut) ; quitter l'application installée depuis les tests ou la CI (agit sur une application de l'utilisateur).
- Décision prise par l'agent (droits donnés par l'humain le 07/12/2026).
- Conséquences : la livraison exige que l'application installée soit quittée pendant les tests du Mac. À surveiller : pendant ces échecs, l'application installée écoutait le vrai micro de la pièce sans que personne ne l'ait demandé ; le refus l'empêche pour une instance ouverte au lancement d'un test. Limites connues : le refus est vérifié au démarrage du simulateur, pas pendant un scénario ; une instance ouverte en cours de test, ou une copie oubliée de l'application d'essai du même dossier de travail (même chemin que celle des tests), n'est pas détectée.
- Remplace : aucune

## Le mot inventé chez l'utilisateur
- Les mots en trop venaient du vrai micro de l'application installée, restée en écoute dans une pièce calme, parfois pendant plusieurs minutes (un nombre impair de tapotements simulés la laisse en écoute d'un test au suivant). Le moteur de macOS y a reconnu des mots isolés (« you », « Oui », « détective ») dans le bruit de fond, et aussi des paroles réellement dites dans la pièce.
- Un utilisateur peut donc recevoir un mot inventé s'il laisse une dictée ouverte longtemps sans parler : c'est le comportement du moteur de macOS sur un vrai micro, pas une erreur de VOX, qui écrit ce que le moteur a reconnu. Sur le silence numérique du fichier audio des tests, aucun mot inventé n'a été vu.
- Aucun défaut du produit n'est corrigé ici. Filtrer des mots reconnus serait une décision métier nouvelle, hors de ce changement.

## Impacts
- Ontologie : aucun.
- Spécification : aucune exigence modifiée.
- Autres endroits qui supposaient l'ancienne règle : tous les tests qui simulent des événements passent par le même simulateur, donc par le même refus.
- Dépendances ajoutées : aucune.

## Hors périmètre
- Empêcher deux instances de l'application de tourner en même temps.
- Filtrer les mots inventés par le moteur de macOS dans le silence.
- Quitter puis rouvrir automatiquement l'application installée autour des tests du Mac.
