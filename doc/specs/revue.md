# Revue des spécifications

Specs jugées : `doc/specs/dictee.md` (72 critères), `doc/specs/raccourci.md` (31 critères), `doc/specs/accueil-et-reglages.md` (45 critères). Références : `doc/ontology/ontology.md`, `doc/decisions/*.md`, `doc/tests/strategie.md`.

## Tour 1 — 07/12/2026

Verdict : À reprendre

### Points bloquants

1. **`accueil.suivre.accorde-dans-macos`** : contredit une décision. L'essai des coutures du 07/12/2026 a montré qu'un programme déjà lancé continue de se voir refuser l'accessibilité après l'accord, et qu'il faut le relancer. Le critère exige pourtant que « le raccourci de dictée fonctionne sans relancer », et le niveau 2 avec un faux ne peut pas prouver ce comportement de macOS. Correction attendue : dire comment l'application l'obtient (par exemple en relançant elle-même ce qui écoute le clavier), puis le prouver au niveau 3 ou 4 ; sinon, retirer « sans relancer ».
2. **Décision « chaque nouvelle version de VOX devra être réautorisée ; l'accueil doit le prendre en charge »** : aucun critère ne couvre ce cas. Correction attendue : ajouter une exigence et ses critères pour une nouvelle version dont l'autorisation accessibilité ne vaut plus : ce que l'accueil détecte, ce qu'il montre et ce qu'il demande de faire.
3. **`raccourci.choisir.touche-speciale-avec-ctrl` et l'hypothèse sur Espace, Échap, Retour, Tab et les flèches** : ils contredisent l'ontologie. Pour l'ontologie, une combinaison, c'est des modificateurs dont Ctrl ou Cmd, plus une lettre, un chiffre ou une touche F1 à F12. « ⌃Retour » n'y entre pas. Correction attendue : aligner la spec et l'ontologie sur une seule liste des touches admises dans une combinaison.
4. **Messages des Réglages** (`raccourci.refuser-une-touche-de-texte.*`, `raccourci.refuser-un-raccourci-de-macos.spotlight`, `reglages.lancer-a-l-ouverture-de-session.echec`) : pour l'ontologie, un message est un texte montré dans le panneau d'écoute. Or ces messages s'affichent dans les Réglages, ou à un endroit non précisé. Le « Alors … le message apparaît » se lit donc de deux façons. Correction attendue : dire où le message s'affiche (par exemple sous le contrôle « Raccourci ») et combien de temps, avec un concept défini dans l'ontologie pour les messages des Réglages.
5. **États de la dictée** (`dictee.arret-du-moteur.muet-au-demarrage`, `dictee.aucun-micro.debranche`, `dictee.demarrer.deux-tapotements-rapides`) : ces critères s'appuient sur une dictée « en cours » avant toute préparation de la langue et avant l'écoute, puis sur un retour au repos depuis cette phase. L'ontologie n'a ni cet état ni ces transitions. Elle a seulement repos, préparation de la langue, écoute et écriture. De plus, un arrêt du programme du moteur de dictée pendant la préparation de la langue n'est couvert par aucun critère. Correction attendue : faire coïncider la liste des états et des transitions avec les critères, et ajouter le critère « le moteur de dictée s'arrête pendant la préparation de la langue ».
6. **`dictee.ecrire.caracteres` et `dictee.ecrire.long`** : ils contredisent `dictee.ecrire.espace-finale`. Selon ce dernier, tout texte écrit est suivi d'une espace. Les deux autres demandent « exactement ce texte » et « exactement ces 2 000 caractères ». Correction attendue : dire si l'espace finale est comprise dans ce qui est attendu, et donner la valeur exacte que l'application cible doit recevoir.
7. **`dictee.ecrire.sans-champ-detecte`** : il exige une fonction qui n'existe pas. L'ontologie et la décision disent que l'application ne détecte pas le champ actif. Au niveau 2, il n'y a donc rien à simuler pour « macOS ne signalant aucun champ actif ». Correction attendue : reformuler par un cas observable, par exemple « application cible au premier plan sans champ de texte qui a le focus, alors la frappe du texte reconnu est quand même envoyée », au niveau 3 ou 4.
8. **`dictee.montrer-l-ecoute.niveau`** : l'« Alors » ne dit pas quoi observer. « Le panneau d'écoute montre ce niveau » ne donne aucune valeur ni aucune lecture possible au niveau 4. De plus, le voyant exigé par l'exigence n'est testé par aucun critère. Correction attendue : donner une valeur de niveau et sa lecture, par exemple la valeur exposée par l'accessibilité, et ajouter un critère sur le voyant.
9. **`dictee.montrer-l-etat-dans-l-icone.en-cours` (niveau 4) et ses deux voisins** : l'aspect « dictée en cours » de l'icône n'est défini nulle part. Une image ne se lit pas par l'accessibilité. Correction attendue : définir ce qui est observé, par exemple la description d'accessibilité de l'icône, avec le texte exact.
10. **`raccourci.partout.autre-application`** : « Étant donné Firefox au premier plan » ne va pas avec le niveau 4 annoncé, qui met l'application cible de test au premier plan. Et « la dictée bascule » ne dit pas quoi observer dans ce parcours. Correction attendue : prendre l'application cible au premier plan et observer qu'une dictée démarre, avec le panneau d'écoute visible.
11. **`accueil.guider.micro`** : le niveau 2 sans faux ne peut pas prouver que « macOS demande l'accès au micro ». De plus, les états « jamais demandée » et « refusée », employés aussi par `accueil.guider.micro-refuse`, ne sont pas dans l'ontologie, où l'autorisation est seulement accordée ou non accordée. Correction attendue : nommer le faux et l'observation (par exemple « la demande d'accès au micro est faite une fois »), et ajouter ces états à l'ontologie.
12. **`accueil.guider.etats`** : « chacune avec ce à quoi elle sert » n'est pas une valeur concrète. Correction attendue : donner le texte exact attendu pour chaque autorisation, au moins pour un Mac en français.
13. **`interface.parler-la-langue-du-mac.*` (six critères, niveau 1)** : le niveau 1 ne peut pas prouver qu'un menu « est en italien ». Et « en italien » ne donne aucun texte à comparer. Correction attendue : au niveau 1, comparer la langue de l'interface retenue (`it`, `en`, `pt-BR`, etc.). Ajouter au moins un critère de niveau 4 qui lit le texte exact d'un élément du menu, par exemple « Avvia dettatura ».
14. **Exigence `reglages.choisir-le-micro`** : aucun critère ne montre qu'un micro choisi et branché est celui que la dictée écoute. Les critères couvrent seulement la liste et le micro débranché. Correction attendue : ajouter « Micro USB choisi et branché, quand une dictée démarre, alors la dictée écoute Micro USB ».
15. **Exigence `reglages.choisir-la-langue-de-dictee`** : aucun critère ne vérifie que la liste proposée contient les langues que macOS sait transcrire. Aucun critère ne vérifie non plus qu'une langue choisie est passée au moteur de dictée de la dictée suivante, au niveau 2. Correction attendue : ajouter un critère sur la liste (faux catalogue de trois langues, les trois proposées) et un autre sur la langue reçue par le faux moteur.
16. **`raccourci.refuser-un-raccourci-de-macos.autre-application`** : « un raccourci pris par une autre application » n'est pas une valeur concrète. Au niveau 2, rien ne représente une « autre application », puisque macOS ne la fait pas connaître. Correction attendue : donner un raccourci précis absent du faux catalogue de macOS (par exemple « ⌃⇧D ») et l'attendu exact.

### Points non bloquants

- `dictee.arreter.plusieurs-textes-fixes` : remplacer « contient …, dans cet ordre » par la valeur exacte « Bonjour. Comment ça va ? à tous », comme dans les critères de jonction.
- Espace finale : rien ne dit ce qui se passe quand le texte reconnu finit déjà par une espace ou commence par une espace. Préciser si une espace est encore ajoutée.
- Silence : rien ne dit si un texte provisoire fait seulement d'espaces compte comme parole. Pour l'écriture, ce texte est vide.
- Bips : le bip de fin n'est pas précisé pour un arrêt du moteur de dictée, ni quand aucun micro n'est disponible, ni pour un arrêt avec un texte reconnu vide.
- `dictee.ecrire.rien-garde` : préciser « dossier de l'application ». L'ontologie classe la règle `dictee.son-reste-sur-le-mac` comme non testable, alors que la spec la teste au niveau 3 : aligner l'ontologie.
- `ecriture.sans-presse-papiers` : l'interdiction de lire le presse-papiers n'est mise à l'épreuve par aucun critère. Seule l'absence de modification l'est.
- `dictee.ecrire.frappe-pendant-l-ecriture` contre `dictee.ecrire.long` : la frappe « x » peut s'intercaler dans les 2 000 caractères. Dire où « x » est attendu.
- `dictee.ecrire.long` : préciser si « 2 000 caractères » se compte en caractères ou en unités UTF-16. L'essai a mesuré 2 067 unités.
- `dictee.montrer-l-ecoute.position` : « visible au-dessus » ne se lit pas directement par l'accessibilité. Préciser ce qui est mesuré, par exemple le niveau de la fenêtre.
- `reglages.choisir-la-langue-de-dictee.defaut` et `reglages.appliquer.valeurs-par-defaut` : « un Mac en français » se lit de plusieurs façons (fr-FR, fr-CA…). Donner la langue préférée exacte.
- `reglages.lire-un-fichier-illisible.abime` : donner le contenu du fichier abîmé et le nom sous lequel il est mis de côté.
- `accueil.conclure.*` : préciser la langue de l'interface (Mac en français) pour les textes attendus.
- Raccourci : le cas de Maj+F5 ou Option+F5 n'est pas tranché, accepté ou refusé. Le message « taperait du texte » pour Échap seule ne correspond pas à ce que fait la touche.
- `dictee.md`, « Hors périmètre » : « Quitter » pendant une dictée y figure, alors que ce comportement est décidé et testé dans `menu.proposer.quitter-pendant-la-dictee`. Le déplacer dans les hypothèses ou les décisions.
- Critères de succès (applications de l'essai, latence < 500 ms) : dire comment ils sont mesurés, puisque la stratégie exclut toute vérification manuelle.
- Autorisation : la transition « accordée vers non accordée » de l'ontologie est hors périmètre pendant que l'application tourne. Le noter dans l'ontologie.

## Tour 2 — 07/12/2026

Specs jugées : `doc/specs/dictee.md` (84 critères), `doc/specs/raccourci.md` (35 critères), `doc/specs/accueil-et-reglages.md` (55 critères).

### Statut des points bloquants du tour 1

1. `accueil.suivre.accorde-dans-macos` : corrigé. La décision dit désormais que l'accord est vu sans relance ; le critère nomme ce que l'application fait (mise en route de l'écoute du clavier) et le prouve au niveau 2.
2. Nouvelle version : corrigé (exigence `accueil.nouvelle-version`, cinq critères, concept « Nouvelle version » dans l'ontologie).
3. Touches admises dans une combinaison : corrigé (ontologie et spec alignées).
4. Messages des Réglages : corrigé (concept « Message » à deux endroits, sous le contrôle concerné, durée donnée).
5. États de la dictée : corrigé (état « démarrage » et ses transitions dans l'ontologie, critère `dictee.arret-du-moteur.pendant-la-preparation`).
6. Espace finale : corrigé.
7. `dictee.ecrire.sans-champ-detecte` : corrigé (remplacé par `dictee.ecrire.sans-champ-qui-a-le-focus`, niveau 3).
8. Niveau du micro et voyant : corrigé.
9. Aspect de l'icône : corrigé (description d'accessibilité exacte).
10. `raccourci.partout.autre-application` : corrigé.
11. `accueil.guider.micro` : corrigé (faux service des autorisations, trois états dans l'ontologie).
12. `accueil.guider.etats` : corrigé.
13. Langue de l'interface : corrigé.
14. Micro choisi et branché : corrigé sur le fond, mais le critère ajouté n'est pas exécutable (voir nouveau point 7).
15. Langues de dictée : non corrigé en partie. La langue transmise au moteur est couverte ; la liste ne l'est pas correctement (voir nouveau point 1).
16. `raccourci.refuser-un-raccourci-de-macos.autre-application` : corrigé.

Verdict : À reprendre

### Points bloquants

1. **`reglages.choisir-la-langue-de-dictee.liste`** : mauvais niveau. Le « Quand » est un geste dans les Réglages (« ouvre la liste »), que le niveau 3 (adaptateur seul) ne peut pas faire. Rien ne prouve donc que les Réglages proposent ce que donne le catalogue. Correction attendue : garder un critère de niveau 3 sur le seul catalogue lu auprès de macOS, et ajouter un critère de niveau 2 : faux catalogue de trois langues (`fr-FR`, `de-DE`, `en-US`), les Réglages proposent exactement ces trois-là.
2. **Échec de la préparation contre arrêt du moteur pendant la préparation** (`dictee.echec-de-preparation.*`, `dictee.arret-du-moteur.pendant-la-preparation`, `dictee.biper.*`) : double lecture. Un « échec » envoyé par le moteur pendant la préparation de la langue peut se lire comme un échec de la préparation (message « Impossible de préparer la langue : vérifiez la connexion. », aucun bip) ou comme un arrêt du moteur de dictée (message « La dictée s'est arrêtée. », bip de fin). Le faux moteur ne sait pas quoi envoyer. Le bip après un arrêt du moteur pendant la préparation n'est pas dit non plus. Correction attendue : nommer l'événement du moteur qui signifie « échec de la préparation » (distinct de l'échec général), dire ce que donne un échec général pendant la préparation, et ajouter le critère du bip pour `dictee.arret-du-moteur.pendant-la-preparation`.
3. **Maj et Option ensemble** (`raccourci.refuser-une-touche-de-texte`, `raccourci.refuser-une-touche-speciale-seule`, ontologie « Raccourci de dictée », forme « touche de fonction ») : « avec seulement Maj ou Option » se lit de deux façons pour Maj+Option ensemble. ⇧⌥A, ⇧⌥Espace et ⇧⌥F5 : refusés (avec quel message) ou acceptés ? Correction attendue : trancher dans l'ontologie et ajouter un critère pour ⇧⌥F5 et un pour ⇧⌥A.
4. **Geste hors des trois formes** dans le contrôle « Raccourci » : aucun comportement défini pour une touche hors des listes de l'ontologie, avec ⌘ ou ⌃ (par exemple ⌘, ⌃Suppr, F13) ou pour deux modificateurs tapotés ensemble (⌘⇧). L'utilisateur peut presser n'importe quelle touche : le test n'a pas d'attendu. Correction attendue : une exigence de refus (avec le texte exact du message des Réglages) ou d'acceptation, et au moins deux critères (⌘, et ⌘⇧ tapotés).
5. **`accueil.conclure.raccourci-choisi` et `accueil.conclure.deja-pret`** : texte attendu non concret. L'hypothèse ne donne le texte que pour une touche seule (« tapotez ») et une combinaison (« pressez ») ; « F5 » est une touche de fonction, troisième forme, sans verbe défini. `deja-pret` dit seulement « dit d'emblée que tout est prêt ». Correction attendue : le texte exact pour une touche de fonction (par exemple « Tout est prêt : pressez F5 pour dicter. ») et le texte exact attendu dans `deja-pret` avec le raccourci par défaut.
6. **« Déjà autorisé »** (concept « Réglages » et « Nouvelle version », `accueil.nouvelle-version.retenir`) : le seul critère enregistre « déjà autorisé » quand l'accord est vu pendant que l'application tourne. Un utilisateur qui accorde l'accessibilité application fermée, puis la lance, n'aurait jamais « déjà autorisé » : à la version suivante, l'accueil ne montrerait pas le message « Nouvelle version », alors que l'interrupteur resté activé le bloque. Correction attendue : dire quand « déjà autorisé » s'enregistre et ajouter le critère « fichier des réglages sans « déjà autorisé », autorisation accessibilité accordée au lancement, alors le fichier garde « déjà autorisé » ».
7. **`reglages.choisir-le-micro.choisi-branche`** : non testable automatiquement. Il exige un appareil d'entrée « Micro USB » branché sur le Mac de test ; la stratégie n'a aucune couture pour un second micro (la voix passe par un fichier audio, qui court-circuite le micro). Correction attendue : soit ajouter à la stratégie un micro virtuel créé par le test et l'employer dans le critère, soit prouver au niveau 2 que le faux moteur reçoit l'identifiant de « Micro USB », plus un critère de niveau 3 qui vérifie que le programme Swift ouvre l'appareil dont il reçoit l'identifiant (avec l'appareil d'entrée par défaut du Mac de test).

### Points non bloquants

- `accueil.guider.accessibilite` et `accueil.guider.micro-refuse` : « macOS ouvre la page » et « la page … s'ouvre » au niveau 2 ; écrire « est demandée au faux ouvreur des Réglages système », comme `accueil.nouvelle-version.bouton`.
- `accueil.suivre.accorde-dans-macos` : la mise en route réelle de l'écoute du clavier après l'accord, dans le même programme, n'est prouvée qu'au niveau 2 (l'accord ne s'automatise pas). Le noter en hypothèse à vérifier à la première installation.
- Accueil : textes exacts non donnés pour le micro refusé ou jamais demandé, ni pour les libellés des boutons.
- `dictee.montrer-l-ecoute.niveau-reel` : une valeur lue à un instant (1 s) peut tomber entre deux mots ; préférer « au moins une valeur supérieure à 0 relevée pendant les 3 s ».
- « Déjà autorisé » : un fichier des réglages illisible mis de côté le perd, et un retrait volontaire de l'accessibilité donne aussi le message « Nouvelle version ». Dire si c'est voulu.
- Écoute du clavier en écoute seule (décision) : une combinaison comme ⌃Retour ou F5 arrive aussi à l'application au premier plan. Le dire dans les hypothèses du raccourci.
- Échap seule étant refusée, rien ne permet de sortir du contrôle « Raccourci » en attente sans choisir de raccourci, hors fermeture des Réglages. Le dire.
- Bip de fin après un arrêt en démarrage (`dictee.demarrer.deux-tapotements-rapides`) : couvert par la règle générale, sans critère.
- `dictee.arret-du-moteur.preparation-annoncee` : une préparation de la langue n'a aucun délai maximal ; dire si c'est voulu.
- Autorisation micro accordée dans les Réglages système pendant que l'application tourne : aucun critère (seule l'accessibilité en a un).
- `reglages.choisir-la-langue-de-dictee.pendant-la-dictee` : écrire les identifiants (`fr-FR`, `en-US`) plutôt que « français » et « anglais ».
- `dictee.ecrire.rien-garde` : nommer le dossier des réglages.
- `ecriture.sans-presse-papiers` : la non-lecture du presse-papiers n'est toujours mise à l'épreuve par aucun critère (reconduit).
- Critères de succès de `raccourci.md` et de `accueil-et-reglages.md` : aucune mesure indiquée ; celui de `dictee.md` sur les applications renvoie à un constat manuel passé.
