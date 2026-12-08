# Changement — frappe-sure

## Demande
Constats d'un audit du code de l'écriture (08/12/2026), vérifiés dans le code avant d'écrire cette proposition.

A. Destination des frappes. Le programme qui frappe le texte (`vox-clavier`) l'écrit par morceaux de 20 unités UTF-16 au plus, 10 ms entre deux morceaux, en simulant des frappes. Avant chaque morceau, il relit la saisie sécurisée, mais jamais l'application au premier plan : si l'utilisateur change d'application pendant l'écriture, la suite du texte part dans la nouvelle application. Attendu : identifier la destination au début de l'écriture, arrêter les frappes restantes dès qu'elle change, refuser quand elle ne peut pas être lue, ne jamais rediriger ni recommencer, signaler l'écriture interrompue ; dire honnêtement ce que macOS garantit.

B. Arrêt réel d'une écriture expirée. Le domaine fixe un délai d'écriture de 30 s ; passé ce délai, l'application abandonne l'attente et montre « Le texte n'a pas pu être écrit. », mais rien ne prévient le programme qui frappe : sa frappe continue, et une commande en file pourrait commencer après coup, pendant la dictée suivante. Attendu : chaque commande identifiée, une commande expirée ne commence jamais, une commande en cours s'arrête au morceau suivant, confirmation de fin ou d'arrêt, aucune nouvelle écriture tant que l'ancienne n'est pas arrêtée (ou programme relancé s'il reste muet), jamais de rejeu.

Vérifié dans le code (08/12/2026) :
- Le programme qui frappe ne lit jamais l'application au premier plan pendant la frappe ; seule la saisie sécurisée est relue avant chaque morceau.
- Les commandes d'écriture portent déjà un numéro, propre au lancement du programme qui frappe ; le programme les exécute une à une, dans l'ordre reçu, sur une file à part.
- Le protocole n'a aucune commande d'arrêt. À 30 s, la dictée revient au repos ; la réponse tardive est ignorée, mais la frappe continue et une commande en file commence quand même.
- La fermeture de l'application ferme l'entrée du programme qui frappe : il quitte aussitôt, frappe comprise.

## Exigences touchées
- `dictee.ecrire`
- `dictee.ecrire-vers-la-destination`
- `dictee.arreter-une-ecriture-expiree`
- `dictee.refuser-en-saisie-securisee`

## Confrontation
- Concepts et règles touchés : Écriture, Champ actif, Application au premier plan, Saisie sécurisée, Écoute du clavier ; `ecriture.toujours-envoyee`, `ecriture.vers-le-champ-actif-a-l-arret`, `ecriture.refusee-en-saisie-securisee`, `dictee.une-seule-a-la-fois`.
- Contradictions : aucune avec une règle écrite. La règle `ecriture.vers-le-champ-actif-a-l-arret` dit où va le texte au début de l'écriture, mais rien ne dit ce qui se passe si l'application au premier plan change pendant la frappe ; le délai de 30 s est écrit comme un échec pour la dictée, sans dire ce que devient la frappe déjà confiée. Deux exigences manquaient.
- Classement : évolution voulue (bug qui révèle deux exigences manquantes). Taille : dossier léger.

## Décision
- Nouveau concept, la destination : l'application au premier plan lue par le programme qui frappe au début de l'écriture, juste après la lecture de la saisie sécurisée. Avant chaque morceau, le programme relit la saisie sécurisée puis l'application au premier plan ; si celle-ci n'est plus la destination ou ne peut pas être lue, il ne poste plus aucune frappe. Le reste du texte est perdu : jamais redirigé, jamais réécrit. Message « Écriture interrompue : l'application a changé. » (nouveau texte, patron existant des messages du panneau d'écoute, 3 s).
- Destination illisible au début de l'écriture : rien n'est frappé, message existant « Le texte n'a pas pu être écrit. ».
- Seule l'application est surveillée, pas le champ : le champ actif n'est pas observable dans toutes les applications (ontologie, essai du 07/12/2026). Exiger de le lire refuserait l'écriture dans ces applications et contredirait `ecriture.toujours-envoyee`.
- Arrêt d'une écriture expirée : à 30 s sans réponse, l'application envoie au programme qui frappe l'ordre d'arrêt de cette commande (son numéro). Pas encore commencée : elle ne commence jamais. En cours : la frappe s'arrête avant le morceau suivant. Le programme confirme l'arrêt, ou rend la fin déjà atteinte. Sans confirmation 2 s après l'ordre d'arrêt, le programme qui frappe est terminé de force puis relancé. Tant que l'écriture expirée n'est ni confirmée ni terminée avec son programme, aucune nouvelle écriture ne part : la suivante attend, dans son propre délai de 30 s. Un numéro déjà reçu n'est jamais exécuté une seconde fois.
- Deux règles critiques ajoutées : `ecriture.jamais-hors-de-la-destination` et `ecriture.jamais-apres-expiration`. Une frappe partie ailleurs livre le texte dicté (parfois privé) à une application que l'utilisateur n'a pas choisie : même gravité que les règles critiques de l'écriture déjà en place.
- Alternatives écartées : rediriger le reste vers la nouvelle application (écrit là où l'utilisateur n'a pas choisi) ; recommencer depuis le début (écrit deux fois) ; surveiller le champ par l'accessibilité (refus dans les applications qui ne l'exposent pas) ; un délai d'expiration porté par la commande et compté par le programme qui frappe (deux horloges à accorder, sans gain : l'ordre d'arrêt suffit et la relance couvre le programme muet) ; tuer le programme qui frappe à chaque expiration (coupe aussi l'écoute du clavier, donc le raccourci de dictée, même quand un arrêt propre suffit).
- Décision prise par l'agent (droits donnés par l'humain le 07/12/2026), y compris l'ajout des deux règles critiques et du nouveau texte. Le protocole entre l'application et son programme qui frappe change : c'est un contrat interne, livré dans la même application, jamais enregistré ; aucune donnée de l'utilisateur ni aucun fichier ne change de format.
- Règles critiques `ecriture.jamais-hors-de-la-destination` et `ecriture.jamais-apres-expiration` : elles vivent pour partie dans le programme Swift du clavier (`vox-clavier` : relecture de la destination avant chaque morceau, registre des commandes arrêtées), que la mutation ne peut pas atteindre, et dans le lien du clavier (`crates/infrastructure/src/keyboard/link.rs` : barrière des écritures, fin forcée), hors du périmètre muté de la CI, qui reste le domaine et les cas d'usage. Preuves désignées : le moment de l'expiration et l'ordre d'arrêt par la mutation du code métier ; le lien par les tests de niveau 2 et par une mutation ciblée de `link.rs`, `reader.rs` et `swift_text_writer.rs`, lancée pour ce changement, sans aucun survivant accepté (mesure du juge au premier passage : 1 survivant et 1 délai dépassé sur 64 mutants ; résultat après reprise au bilan de `tasks.md`) ; le programme Swift par les tests des niveaux 3 et 4 (application cible, destination et saisie sécurisée remplacées par les coutures de test, bout en bout). Le périmètre de la mutation de la CI ne change pas : aucun contrôle n'est affaibli. Décision de la session principale, sous les droits donnés par l'humain le 07/12/2026.
- Conséquences : l'écriture devient sûre vis-à-vis d'un changement d'application, dans les limites de macOS ci-dessous ; une relance du programme qui frappe coupe l'écoute du clavier environ 1 s (chemin de relance existant). À surveiller au test final : la quantité de texte reçue par la nouvelle application lors d'un changement (mesurée au niveau 3, voir les limites).
- Remplace : aucune

## Limites de macOS (ce qui n'est pas garanti)
- Lire l'application au premier plan puis poster un morceau n'est pas atomique : un changement d'application entre la lecture et la livraison du morceau n'est pas vu ; ce morceau (20 unités UTF-16 au plus) peut arriver dans la nouvelle application.
- Une frappe simulée postée entre dans la file d'événements de macOS ; elle est livrée à l'application qui reçoit le clavier au moment de la livraison, pas de l'envoi. Une frappe déjà postée n'est jamais reprise, ni par l'arrêt ni par la fin forcée du programme qui frappe.
- L'application au premier plan vue par le programme qui frappe suit l'activation annoncée par macOS, qui peut arriver un instant après le clic de l'utilisateur. La quantité de texte qui arrive malgré tout dans la nouvelle application n'est pas connue : elle est mesurée par le test de niveau 3 et notée dans le plan de test, sans seuil inventé.
- Un changement de champ, de fenêtre ou d'onglet dans la même application n'est pas vu : la frappe continue dans la même application.
- Le programme qui frappe est aussi celui de l'écoute du clavier : le relancer coupe le raccourci de dictée le temps de la relance, et compte dans la limite existante de 3 relances par minute.

## Impacts
- Ontologie : concepts « Destination », « Écriture interrompue », « Arrêt d'une écriture expirée » ; définition de l'écriture complétée ; règles `ecriture.jamais-hors-de-la-destination` et `ecriture.jamais-apres-expiration` (critiques) ajoutées ; `ecriture.toujours-envoyee` précisée (destination illisible) ; transitions de la dictée complétées ; mots à ne pas confondre et mots refusés ajoutés. `CLAUDE.md` : liste des règles critiques complétée.
- Spécification : exigences `dictee.ecrire-vers-la-destination` et `dictee.arreter-une-ecriture-expiree` ajoutées (`doc/specs/dictee.md`) ; `dictee.ecrire` cite la nouvelle règle ; choix par défaut et limites de macOS ajoutés.
- Autres endroits qui supposaient l'ancienne règle : `vox-clavier` (`typeText`, file de frappe, lecture des commandes), contrat des commandes et réponses du clavier, lien entre l'écoute du clavier et l'écrivain (numéros, attente, ordre d'arrêt, relance), résultat d'une écriture dans le domaine (nouvelle issue « interrompue »), message du panneau d'écoute et ses six traductions, `doc/architecture.md` si le contrat du programme qui frappe y est décrit.
- Dépendances ajoutées : aucune

## Hors périmètre
- Saisie sécurisée apparue pendant la frappe : comportement inchangé (frappe arrêtée, message « Champ de mot de passe : rien n'a été écrit. »), même si un début du texte a pu partir avant.
- Le message à 30 s reste « Le texte n'a pas pu être écrit. », même si un début du texte a été frappé : à ce moment l'application ne le sait pas.
- Toute reprise ou correction du texte déjà frappé ailleurs (impossible : une frappe postée n'est pas reprise).
- La surveillance du champ actif dans l'application de destination.
