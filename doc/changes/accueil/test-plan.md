# Plan de test — accueil

## Jeux de données
- Faux état des autorisations (micro × accessibilité) : jamais demandée / refusée / accordée pour le micro, non accordée / accordée pour l'accessibilité, soit les six combinaisons ; version « qui change » (accord à un instant donné de l'horloge de test, juste après une interrogation) ; version qui compte les interrogations.
- Faux service des autorisations (demande d'accès au micro) : qui répond « accordée » ; qui répond « refusée » ; qui ne répond jamais ; qui répond quand le test le décide (après la fermeture de l'accueil).
- Faux ouvreur des Réglages système : qui accepte et note les pages demandées (« Confidentialité et sécurité › Accessibilité », « Confidentialité et sécurité › Micro ») ; qui échoue.
- Fausse écoute du clavier : qui démarre ; dont la première mise en route échoue puis réussit ; dont les deux premières échouent ; qui compte les mises en route.
- Fichiers des réglages (dossier temporaire propre à chaque test, jamais le vrai dossier de l'utilisateur) :
  - absent (première installation) ;
  - avec « déjà autorisé » ; sans « déjà autorisé » ;
  - sans « déjà autorisé », avec bips activés, raccourci « F5 », langue `en-US` et champ inconnu `"theme": "sombre"` ;
  - « déjà autorisé » de valeur mal formée (`"oui"`) avec bips activés ;
  - « déjà autorisé » à `false` avec bips activés ;
  - champ de casse différente `"Accessibility_Granted_Before": true` ;
  - illisible `{pas du json` ;
  - en lecture seule, sans « déjà autorisé » ;
  - raccourci « ⌘Espace » (pris par macOS dans le faux catalogue des raccourcis).
- Raccourcis de dictée pour la conclusion : « ⌘ droite » (défaut, touche seule), « ⌥ gauche » (touche seule), « F5 » (touche de fonction), « ⌃⇧D » (combinaison), « ⌃⌥⇧⌘F5 » (le plus long).
- Horloge de test : interrogations régulières, limite des 2 s, 60 s sans action, clics à 100 ms et à 5 s d'intervalle.
- Langues de l'interface : les six catalogues, `it-IT` au niveau 4, pseudo-traduction +30 % pour le rendu.
- Fenêtre AppKit de niveau 3 : frappes marquées comme celles de l'écriture (Espace, Retour, « a ») ; application d'essai pour passer une autre application au premier plan.
- Arrêt brutal simulé pendant l'écriture de « déjà autorisé » (niveau 3).

## Fonctions transversales
Concepts touchés : Accueil, Autorisation, Nouvelle version, Fichier des réglages (champ « déjà autorisé »), Raccourci de dictée (conclusion), Écoute du clavier.
- Créer : écriture de « déjà autorisé », y compris dans un fichier recréé après mise de côté (`accueil.nouvelle-version.retenir`, `.retenir-au-lancement`, `.retenir-apres-mise-de-cote`) ; ouverture de l'accueil (`accueil.montrer-au-lancement.*`).
- Lire : état des autorisations au lancement et à chaque ouverture (`accueil.guider.etats`, `.etats-inverses`, `accueil.montrer-au-lancement.les-deux-manquantes`, `accueil.suivre.rouvert-a-jour`) ; « déjà autorisé » lu, absent, faux, mal formé, de casse différente, fichier illisible (`accueil.nouvelle-version.message`, `.premiere-installation`, `.valeur-fausse`, `.valeur-mal-formee`, `.champ-casse-differente`, `accueil.montrer-au-lancement.fichier-illisible`).
- Modifier : suivi des autorisations (`accueil.suivre.*`), conclusion qui suit le raccourci (`accueil.conclure.raccourci-change-accueil-ouvert`), écriture de « déjà autorisé » avec un changement simultané, une seule fois, fichier verrouillé, arrêt brutal, valeur mal formée remplacée, jamais écrit à faux (`accueil.nouvelle-version.retenir-*`, `.valeur-mal-formee-remplacee`, `.jamais-ecrit-a-faux`) ; mise à jour sans passer au premier plan ni déplacer le focus (`accueil.suivre.mise-a-jour-sans-premier-plan`, `accueil.guider.focus-apres-mise-a-jour`).
- Supprimer : « déjà autorisé » n'est jamais effacé (`accueil.nouvelle-version.message-a-chaque-lancement`) ; fermeture de l'accueil (`accueil.guider.cmd-w-ferme`, `accueil.conclure.ferme-par-l-utilisateur`, `accueil.suivre.ferme-pendant-le-suivi`).
- Restaurer : réautorisation après nouvelle version (`accueil.nouvelle-version.reautorisee`) ; accueil rouvert à jour (`accueil.suivre.rouvert-a-jour`, `reglages.rouvrir-l-accueil.nouvelle-version-rouverte`).
- Rechercher : non applicable (une fenêtre de deux lignes, aucune recherche).
- Ouvrir depuis une autre vue : toujours au premier plan, devant les Réglages (`accueil.guider.premier-plan-a-l-ouverture`) ; depuis les Réglages, à la souris, au clavier, en double clic, déjà ouvert, pendant une dictée, pendant l'attente d'un geste (`reglages.rouvrir-l-accueil.*`) ; depuis une demande de dictée refusée (`dictee.refuser-sans-autorisation.*`, `accueil.montrer-au-lancement.demande-de-dictee-accueil-ouvert`) ; au lancement (`accueil.montrer-au-lancement.*`).
- Référencer : la conclusion montre le raccourci de dictée en vigueur (`accueil.conclure.*`) ; l'accord de l'accessibilité met en route l'écoute du clavier (`accueil.suivre.accorde-dans-macos`, `.ecoute-du-clavier-une-seule-fois`, `.ecoute-du-clavier-reessayee`).
- Exporter : non applicable (aucun export dans la V1).
- Importer : non applicable au-delà du fichier des réglages lu au lancement, couvert ci-dessus (« Lire »).
- Droits : autorisations de macOS refusées, sans réponse ou répondues accueil fermé (`accueil.guider.micro-refuse-a-la-demande`, `.demande-micro-sans-reponse`, `.micro-refuse`, `.reponse-micro-accueil-ferme`) ; inscription dans la liste Accessibilité seulement par le bouton (`accueil.guider.accessibilite-sans-autre-demande`) ; ouverture des Réglages système refusée (`accueil.guider.ouverture-des-reglages-systeme-en-echec`) ; fichier des réglages en lecture seule (`accueil.nouvelle-version.retenir-fichier-verrouille`). Pas de droits d'utilisateur dans l'application.
- Modification externe : autorisation accordée dans les Réglages système, accueil ouvert ou fermé (`accueil.suivre.*`) ; nouvelle version installée (`accueil.nouvelle-version.*`). Retrait d'une autorisation pendant que l'application tourne : hors périmètre.

## Vérifications manuelles
- [ ] Interface touchée : rendu mesuré de la fenêtre « Accueil » (taille fixe 560 × 460 pt, seule largeur supportée), sur l'application construite, dans les six langues de l'interface et en pseudo-traduction +30 %, dans l'état le plus chargé : micro jamais demandé (bouton « Autoriser le micro »), accessibilité non accordée avec l'encadré « Nouvelle version : désactivez puis réactivez MALOREAN_VOX dans Accessibilité. » ; puis dans l'état « Tout est prêt » avec le raccourci de dictée « ⌃⌥⇧⌘F5 ». Mesurer par l'accessibilité (cadres des éléments) : aucun élément hors de la fenêtre, aucun bouton ni phrase tronqué ou recouvert, aucun libellé réduit à moins de 3 caractères, la ligne de conclusion ne bouge pas quand un accord arrive. Mêmes mesures en apparence claire et sombre. Reportée au test final (autorisations du lanceur).
- [ ] Première installation réelle, sur un compte macOS sans autorisation pour MALOREAN_VOX : l'accueil s'ouvre au premier plan ; « Autoriser le micro » montre la demande de macOS ; « Ouvrir les réglages d'accessibilité » ouvre la bonne page et MALOREAN_VOX figure dans la liste ; après l'accord, sans relancer, l'accueil passe à « Tout est prêt » et le raccourci de dictée démarre une dictée. (L'accord réel ne s'automatise pas ; hypothèse « mise en route réelle de l'écoute du clavier » de la spécification.) Reportée au test final (autorisations du lanceur).
- [ ] Nouvelle version réelle : installer une nouvelle construction par-dessus une version autorisée ; l'accueil montre le message de nouvelle version ; désactiver puis réactiver MALOREAN_VOX dans Accessibilité suffit, sans relancer, pour voir « Tout est prêt » et dicter. (Hypothèse de la décision de cadrage, non prouvée.) Reportée au test final (autorisations du lanceur).
- [ ] Micro refusé réel : refuser la demande de macOS, l'accueil propose « Ouvrir les réglages du micro », la page s'ouvre, l'accord y est vu en 2 s au plus. Reportée au test final (autorisations du lanceur).
- [ ] VoiceOver et clavier dans l'accueil : ordre de lecture (titre, ligne micro, ligne accessibilité, conclusion) ; ordre de tabulation (bouton du micro, puis bouton de l'accessibilité) ; accueil visible, le changement d'état d'une autorisation est annoncé, puis l'apparition de la conclusion « Tout est prêt » et son changement quand le raccourci de dictée change dans les Réglages ; rien n'est annoncé à l'ouverture ; Retour et Espace à l'ouverture ne déclenchent aucun bouton ; anneau de focus visible. Reportée au test final (autorisations du lanceur).
- [ ] Demande de macOS au clic sur « Ouvrir les réglages d'accessibilité » (première installation réelle) : noter si elle apparaît en plus de la page ; quel que soit le bouton choisi dans cette demande, l'accueil montre l'état réel en 2 s au plus. Si la double invitation gêne, le repli du plan technique s'applique. Reportée au test final (autorisations du lanceur).
