# Plan de test — icone-et-menu

Les critères vivent dans `doc/specs/accueil-et-reglages.md`, exigences `menu.proposer` et `interface.parler-la-langue-du-mac` ; ce plan ne les recopie pas. Les choix tranchés par le QA (ordre du menu, choix périmés, « Quitter » pendant le démarrage, l'écoute ou l'écriture, lecture des langues préférées) sont dans la section « Choix validés » de la même spécification. Le critère de la fenêtre unique des Réglages est déplacé vers la fonction Réglages (`reglages.ouvrir-une-seule-fenetre.depuis-le-menu`) : il n'est pas prouvé ici.

## Jeux de données
- Langues préférées du Mac (niveau 1) :
  - une seule langue : `it-IT`, `ja-JP`, `pt-BR`, `pt-PT`, `pt`, `fr-CA`, `en-GB` ;
  - listes : `ja-JP`, `it-IT`, `de-DE` ; `en-GB`, `fr-FR` ; `zh-Hans-CN`, `es-419` ;
  - liste vide ; identifiants illisibles : `` (vide), `??`, `???`, suivis ou non de `es-ES` ;
  - ancien format et casse : `PT_br` ; espace finale : `it-IT ` ;
  - les six catalogues des textes de l'interface (`de`, `en`, `es`, `fr`, `it`, `pt-BR`).
- Application construite lancée par le lanceur de tests avec une langue imposée : `it-IT`, `ja-JP`, `fr-FR` (niveau 4).
- Faux d'interface (niveau 2) : faux menu qui relève ses trois éléments et leur ordre ; faux d'ouverture des Réglages qui compte les demandes ; fin de l'application demandée, relevée par le faux.
- Faux moteur de dictée (niveau 2) : muet (aucun événement, en démarrage) ; en préparation de la langue ; en écoute avec le texte fixé « Bonjour. » ; qui ignore l'ordre d'arrêt, n'envoie jamais « fin » et garde sa sortie ouverte ; qui envoie « fin » au même moment que le choix de « Quitter ».
- Faux écrivain : normal ; lent (2 000 caractères) ; muet (aucune réponse, horloge de test : 30 s).
- Faux état des autorisations : micro non accordée ; micro et accessibilité non accordées.
- Horloge de test : silence de 30 s (choix « Arrêter la dictée » périmé), tapotement 100 ms après « Quitter », arrêt forcé du moteur de dictée à 2 s.
- Voix (niveau 4) : fichier audio « Bonjour à tous » produit par `say`, jamais d'enregistrement d'une personne ; application cible de test avec un champ d'une ligne.
- Processus (niveau 4) : liste des programmes du moteur de dictée et de l'écoute du clavier lancés par l'application, relevée avant le choix de « Quitter » puis 3 s après.

## Fonctions transversales
Concepts touchés : Menu de l'icône, Icône de la barre des menus, Langue de l'interface (et Dictée par « Quitter »).
- Créer : démarrer une dictée par le menu, `dictee.demarrer.menu` (déjà prouvé), `menu.proposer.premier-plan-garde`, `menu.proposer.demarrage-refuse`.
- Lire : contenu du menu, `menu.proposer.repos`, `menu.proposer.ordre`, `menu.proposer.pendant-la-dictee` ; langue de l'interface, `interface.parler-la-langue-du-mac.*`.
- Modifier : libellé du premier élément selon l'état, `menu.proposer.pendant-la-dictee`, `dictee.montrer-l-etat-dans-l-icone.*` (déjà prouvés) ; choix périmés, `menu.proposer.arreter-perime`, `menu.proposer.demarrer-perime`.
- Supprimer : « Quitter », `menu.proposer.quitter-*` ; arrêt par le menu, `dictee.arreter.menu` (déjà prouvé), `menu.proposer.arreter-pendant-le-demarrage`.
- Restaurer : non applicable, rien n'est gardé après la dictée et « Quitter » ne garde rien (pas d'annulation, décision « Cadrage de la V1 »).
- Rechercher : non applicable, aucune liste.
- Ouvrir depuis une autre vue : « Réglages… », `menu.proposer.reglages`, `menu.proposer.reglages-pendant-la-dictee` ; fenêtre unique des Réglages : fonction Réglages.
- Référencer : non applicable, rien ne désigne le menu.
- Exporter : non applicable, le menu ne produit aucune donnée ; l'écriture déclenchée par le menu est celle de la dictée (`menu.proposer.premier-plan-garde`).
- Importer : langues préférées du Mac, données imparfaites : `interface.parler-la-langue-du-mac.aucune-langue`, `.identifiant-illisible`, `.seulement-illisibles`, `.ancien-format`, `.espace-finale`, `.ecriture-et-region`.
- Droits : le menu reste utilisable sans autorisation, `menu.proposer.reglages-sans-autorisation`, `menu.proposer.quitter-sans-autorisation` ; refus du démarrage sans autorisation, `menu.proposer.demarrage-refuse`, qui vérifie que rien n'a changé.
- Modification externe : moteur de dictée qui finit en même temps que « Quitter », `menu.proposer.quitter-et-fin-du-moteur-simultanes` ; moteur de dictée qui ne s'arrête pas, `menu.proposer.quitter-moteur-qui-ne-s-arrete-pas` ; changement de la langue du Mac pendant que l'application tourne : vaut au lancement suivant, sans critère (voir « Choix validés »).

## Vérifications manuelles
Aucune par l'humain : la stratégie de test exclut toute vérification manuelle. Les points ci-dessous sont des mesures de la passe finale, faites par l'agent sur l'application construite.
- [ ] Passe finale, rendu mesuré (macOS, pas de navigateur : l'interface est native) : le menu de l'icône est ouvert dans les six langues de l'interface et avec des libellés allongés de 30 % (`lengthened_by_30_percent`), sur l'écran le plus petit et le plus grand du Mac de test ; le cadre de chaque élément, lu par l'accessibilité, est entièrement dans l'écran, aucun libellé n'est tronqué (texte lu égal au texte du catalogue) ni recouvert.
  - Passe finale du 07/12/2026 : mesure par l'accessibilité non jouée, au test de l'application finie (autorisation Accessibilité absente). Vérifié sans autorisation : l'application d'essai se construit (`scripts/construire-app.sh --essais`, six dossiers de langue dans le paquet) ; les quatre libellés du menu existent dans les six catalogues (de : « Diktat starten », « Diktat beenden », « Einstellungen… », « Beenden » ; en : « Start Dictation », « Stop Dictation », « Settings… », « Quit » ; es : « Iniciar dictado », « Detener dictado », « Ajustes… », « Salir » ; fr : « Démarrer la dictée », « Arrêter la dictée », « Réglages… », « Quitter » ; it : « Avvia dettatura », « Interrompi dettatura », « Impostazioni… », « Esci » ; pt-BR : « Iniciar ditado », « Parar ditado », « Ajustes… », « Sair »). Largeur du texte mesurée avec la police des menus de macOS : la plus grande est « Démarrer la dictée » allongée de 30 %, 155,6 points (sans allongement : « Interrompi dettatura », 121,7 points) ; écran le plus petit du Mac de test : 1 512 × 982 points (le plus grand : 3 440 × 1 440 points). Cadre réel des éléments et troncature non mesurés.
- [ ] Passe finale : l'icône de la barre des menus reste visible et cliquable quand la barre des menus est chargée (icônes de macOS et d'autres applications) ; noter ce qui est observé si macOS la masque faute de place (comportement de macOS, hors de l'application).
  - Passe finale du 07/12/2026 : non jouée, au test de l'application finie (lire l'icône et la cliquer demande l'autorisation Accessibilité ; lancer l'application d'essai sans autorisations déclencherait les demandes d'autorisation).
- [ ] Passe finale : les tests des niveaux 3 et 4 de ce changement ont tourné par le lanceur de tests autorisé (`scripts/ci.sh --fonction`), leur résultat est relevé ici.
  - Passe finale du 07/12/2026 : non jouée, au test de l'application finie (le lanceur de tests n'a pas encore les autorisations Accessibilité et Micro). Dernier passage hors du lanceur, relevé dans `tasks.md` : les neuf tests de niveau 4 du menu s'arrêtent tous à la vérification de départ des autorisations, aucun autre échec.
- [ ] Passe finale : après les tests de niveau 4 avec « Quitter », aucun programme du moteur de dictée ni de l'écoute du clavier ne reste sur le Mac de test (relevé des processus).
  - Passe finale du 07/12/2026 : non jouée, au test de l'application finie (les tests de niveau 4 avec « Quitter » n'ont pas tourné, faute d'autorisations). Relevé sans autorisation : aucun programme `malorean-vox`, `vox-moteur` ni `vox-clavier` de l'application d'essai en cours sur le Mac de test au moment de la passe.
