# Tâches — reglages

## Tâches
- [x] Ontologie mise à jour (session principale, avant le développement)
- [x] Spécification mise à jour (QA, `spec-extract.md`)

### Étape 1 — Domaine : réglages
- [x] reglages.appliquer.valeurs-par-defaut (partie 1, sans le raccourci : voir étape 2) : rouge → vert → nettoyage
- [x] reglages.appliquer.champ-inconnu-garde (partie 1) : rouge → vert → nettoyage
- [x] reglages.lancer-a-l-ouverture-de-session.defaut (partie domaine : `LaunchAtLogin` par défaut et `from_status`) : rouge → vert → nettoyage
- [x] reglages.lire-un-fichier-illisible.abime (partie 1 : décision et nom de mise de côté) : rouge → vert → nettoyage
- [x] reglages.lire-un-fichier-illisible.vide (partie 1) : rouge → vert → nettoyage
- [x] reglages.lire-un-fichier-illisible.tronque (partie 1) : rouge → vert → nettoyage
- [x] reglages.lire-un-fichier-illisible.pas-un-objet (partie 1) : rouge → vert → nettoyage
- [x] reglages.lire-un-fichier-illisible.encodage-invalide (partie 1) : rouge → vert → nettoyage
- [x] reglages.lire-un-fichier-illisible.valeur-absente : rouge → vert → nettoyage
- [x] reglages.lire-un-fichier-illisible.valeur-invalide (partie 1, sans le raccourci : voir étape 2) : rouge → vert → nettoyage
- [x] reglages.lire-un-fichier-illisible.mauvais-type : rouge → vert → nettoyage
- [x] reglages.choisir-la-langue-de-dictee.identifiant-casse-differente : rouge → vert → nettoyage
- [x] Règle de la langue de dictée par défaut (`default_dictation_language`, `effective_dictation_language`) : tests de niveau 1 sans étiquette, les critères étant prouvés au niveau 2 (étape 4)
- [x] Liste des micros (`microphone_options`) : tests de niveau 1 sans étiquette, les critères étant prouvés au niveau 2 (étapes 4 et 7)
- [x] `MicrophoneChoice::Chosen` porte `Microphone { id, name }` ; `microphone_to_open` inchangé sur le fond
- [x] Propriétés : chargement de champs quelconques (fichier gardé, chaque champ mal formé seul à son défaut) ; `stored_fields` puis chargement redonne les mêmes réglages ; langue par défaut transcrite ou `en-US` ; libellés des micros distincts et micro choisi sélectionné

### Étape 2 — Domaine : raccourci
- [x] raccourci.choisir.combinaison (partie 1) : rouge → vert → nettoyage
- [x] raccourci.choisir.touche-de-fonction : rouge → vert → nettoyage
- [x] raccourci.choisir.touche-de-fonction-avec-maj : rouge → vert → nettoyage
- [x] raccourci.choisir.touche-de-fonction-avec-option : rouge → vert → nettoyage
- [x] raccourci.choisir.touche-seule : rouge → vert → nettoyage
- [x] raccourci.choisir.touche-speciale-avec-ctrl : rouge → vert → nettoyage
- [x] raccourci.choisir.touche-de-fonction-avec-maj-et-option : rouge → vert → nettoyage
- [x] raccourci.choisir.touche-de-fonction-avec-cmd : rouge → vert → nettoyage
- [x] raccourci.choisir.ponctuation-avec-cmd : rouge → vert → nettoyage
- [x] raccourci.choisir.autre-touche-avec-ctrl : rouge → vert → nettoyage
- [x] raccourci.choisir.modificateurs-puis-touche : rouge → vert → nettoyage
- [x] raccourci.choisir.modificateur-maintenu (partie 1) : rouge → vert → nettoyage
- [x] raccourci.choisir.verrouillage-des-majuscules : rouge → vert → nettoyage
- [x] raccourci.choisir.deux-modificateurs-maintenus (partie 1) : rouge → vert → nettoyage
- [x] raccourci.choisir.ordre-des-modificateurs (partie 1) : rouge → vert → nettoyage
- [x] raccourci.choisir.cmd-w-pendant-l-attente (partie 1) : rouge → vert → nettoyage
- [x] raccourci.refuser-une-touche-de-texte.lettre : rouge → vert → nettoyage
- [x] raccourci.refuser-une-touche-de-texte.seule : rouge → vert → nettoyage
- [x] raccourci.refuser-une-touche-de-texte.option : rouge → vert → nettoyage
- [x] raccourci.refuser-une-touche-de-texte.maj-et-option : rouge → vert → nettoyage
- [x] raccourci.refuser-une-touche-de-texte.chiffre : rouge → vert → nettoyage
- [x] raccourci.refuser-une-touche-de-texte.lettre-accentuee : rouge → vert → nettoyage
- [x] raccourci.refuser-une-touche-speciale-seule.echap-seule : rouge → vert → nettoyage
- [x] raccourci.refuser-une-touche-speciale-seule.espace-avec-maj : rouge → vert → nettoyage
- [x] raccourci.refuser-une-touche-speciale-seule.retour-seul : rouge → vert → nettoyage
- [x] raccourci.refuser-une-touche-speciale-seule.tab-avec-option : rouge → vert → nettoyage
- [x] raccourci.refuser-une-touche-speciale-seule.fleche-avec-option : rouge → vert → nettoyage
- [x] raccourci.refuser-une-touche-speciale-seule.espace-avec-maj-et-option : rouge → vert → nettoyage
- [x] raccourci.refuser-une-touche-speciale-seule.fleche-seule : rouge → vert → nettoyage
- [x] raccourci.refuser-un-geste-hors-des-formes.deux-modificateurs-tapotes : rouge → vert → nettoyage
- [x] raccourci.refuser-un-geste-hors-des-formes.suppr-seule : rouge → vert → nettoyage
- [x] raccourci.refuser-un-geste-hors-des-formes.f13 (partie 1) : rouge → vert → nettoyage
- [x] raccourci.refuser-un-geste-hors-des-formes.ponctuation-seule : rouge → vert → nettoyage
- [x] raccourci.refuser-un-geste-hors-des-formes.f19-avec-cmd : rouge → vert → nettoyage
- [x] raccourci.retablir.defaut : rouge → vert → nettoyage
- [x] raccourci.retablir.deja-par-defaut (partie 1) : rouge → vert → nettoyage
- [x] reglages.lire-un-fichier-illisible.valeur-invalide (partie raccourci : « Maj+A » refusé au chargement) : rouge → vert → nettoyage
- [x] reglages.appliquer.valeurs-par-defaut (partie raccourci : « ⌘ droite ») : rouge → vert → nettoyage

### Étape 3 — Domaine : dictée
- [x] reglages.choisir-la-langue-de-dictee.pendant-la-dictee : rouge → vert → nettoyage
- [x] « Ouvrir l'accueil » ne change aucun état et est ignoré après « Quitter » : rouge → vert → nettoyage

### Étape 4 — Cas d'usage AdjustSettings
- [x] reglages.appliquer.fichier-verrouille (partie 2) : rouge → vert → nettoyage
- [x] placement des messages (show_save_failed / show_saved par contrôle) : rouge → vert → nettoyage
- [x] reglages.choisir-la-langue-de-dictee.defaut : rouge → vert → nettoyage
- [x] reglages.choisir-la-langue-de-dictee.liste : rouge → vert → nettoyage
- [x] reglages.choisir-la-langue-de-dictee.ordre-alphabetique : rouge → vert → nettoyage
- [x] reglages.choisir-la-langue-de-dictee.variante : rouge → vert → nettoyage
- [x] reglages.choisir-la-langue-de-dictee.choix-garde : rouge → vert → nettoyage
- [x] reglages.choisir-la-langue-de-dictee.premiere-langue-transcrite : rouge → vert → nettoyage
- [x] reglages.choisir-la-langue-de-dictee.anglais-a-defaut : rouge → vert → nettoyage
- [x] reglages.choisir-la-langue-de-dictee.choix-plus-transcrit-garde (partie 2) : rouge → vert → nettoyage
- [x] reglages.choisir-la-langue-de-dictee.catalogue-vide : rouge → vert → nettoyage
- [x] reglages.choisir-le-micro.liste : rouge → vert → nettoyage
- [x] reglages.choisir-le-micro.choisi-debranche (affichage) : rouge → vert → nettoyage
- [x] reglages.choisir-le-micro.aucun-micro-branche : rouge → vert → nettoyage
- [x] reglages.choisir-le-micro.noms-identiques (affichage) : rouge → vert → nettoyage
- [x] reglages.choisir-le-micro.nom-unicode : rouge → vert → nettoyage
- [x] reglages.choisir-le-micro.rebranche (affichage) : rouge → vert → nettoyage
- [x] reglages.choisir-le-micro.liste-relue-a-l-ouverture : rouge → vert → nettoyage
- [x] reglages.choisir-le-micro.retour-au-micro-de-macos (partie 2, affichage) : rouge → vert → nettoyage
- [x] raccourci.refuser-un-raccourci-de-macos.dans-le-fichier : rouge → vert → nettoyage

### Étape 5 — Cas d'usage WatchShortcut : choisir le raccourci
- [x] raccourci.choisir.pas-de-bascule-pendant-l-attente (partie 2) : rouge → vert → nettoyage
- [x] raccourci.choisir.s-applique-tout-de-suite (partie 2) : rouge → vert → nettoyage
- [x] raccourci.choisir.fin-de-l-attente : rouge → vert → nettoyage
- [x] raccourci.choisir.au-clavier (partie 2) : rouge → vert → nettoyage
- [x] raccourci.choisir.modificateur-maintenu (partie 2) : rouge → vert → nettoyage
- [x] raccourci.choisir.cote-de-la-touche-seule : rouge → vert → nettoyage
- [x] raccourci.choisir.meme-raccourci : rouge → vert → nettoyage
- [x] raccourci.choisir.pendant-la-dictee : rouge → vert → nettoyage
- [x] raccourci.refuser-une-touche-de-texte.reste-en-attente : rouge → vert → nettoyage
- [x] raccourci.refuser-un-geste-hors-des-formes.f13 (partie 2) : rouge → vert → nettoyage
- [x] raccourci.refuser-un-geste-hors-des-formes.reste-en-attente : rouge → vert → nettoyage
- [x] raccourci.refuser-un-geste-hors-des-formes.message-remplace : rouge → vert → nettoyage
- [x] raccourci.refuser-un-raccourci-de-macos.spotlight (partie 2) : rouge → vert → nettoyage
- [x] raccourci.refuser-un-raccourci-de-macos.autre-application : rouge → vert → nettoyage
- [x] raccourci.refuser-un-raccourci-de-macos.reste-en-attente : rouge → vert → nettoyage
- [x] raccourci.refuser-un-raccourci-de-macos.desactive-dans-macos : rouge → vert → nettoyage
- [x] raccourci.refuser-un-raccourci-de-macos.modificateurs-differents : rouge → vert → nettoyage
- [x] raccourci.refuser-un-raccourci-de-macos.catalogue-illisible : rouge → vert → nettoyage
- [x] raccourci.annuler-l-attente.clic-ailleurs : rouge → vert → nettoyage
- [x] raccourci.annuler-l-attente.second-clic (partie 2) : rouge → vert → nettoyage
- [x] raccourci.annuler-l-attente.fermeture (partie 2) : rouge → vert → nettoyage
- [x] raccourci.annuler-l-attente.perte-du-premier-plan (partie 2) : rouge → vert → nettoyage
- [x] raccourci.retablir.deja-par-defaut (partie 2) : rouge → vert → nettoyage
- [x] raccourci.retablir.pendant-l-attente : rouge → vert → nettoyage
- [x] raccourci.retablir.efface-le-message : rouge → vert → nettoyage
- [x] raccourci.retablir.s-applique-et-se-garde (partie 2) : rouge → vert → nettoyage
- [x] reglages.ouvrir-une-seule-fenetre.rouverte-a-jour : rouge → vert → nettoyage
- [x] raccourci.choisir.deux-modificateurs-maintenus (partie 2) : rouge → vert → nettoyage
- [x] raccourci.choisir.cmd-w-pendant-l-attente (partie 2 ; la fenêtre qui reste ouverte : étapes 10 et 11) : rouge → vert → nettoyage
- [x] reglages.appliquer.fichier-verrouille-sous-le-controle-change (cas « Raccourci ») : rouge → vert → nettoyage
- [x] Tri des langues sans tenir compte des accents (décision de la session principale) : rouge → vert → nettoyage

### Étape 6 — Cas d'usage SwitchLaunchAtLogin
- [x] reglages.lancer-a-l-ouverture-de-session.defaut (partie 2) : rouge → vert → nettoyage
- [x] reglages.lancer-a-l-ouverture-de-session.activer : rouge → vert → nettoyage
- [x] reglages.lancer-a-l-ouverture-de-session.desactiver : rouge → vert → nettoyage
- [x] reglages.lancer-a-l-ouverture-de-session.echec : rouge → vert → nettoyage
- [x] reglages.lancer-a-l-ouverture-de-session.echec-de-la-desactivation : rouge → vert → nettoyage
- [x] reglages.lancer-a-l-ouverture-de-session.message-efface : rouge → vert → nettoyage
- [x] reglages.lancer-a-l-ouverture-de-session.etat-reel : rouge → vert → nettoyage
- [x] reglages.lancer-a-l-ouverture-de-session.reponse-tardive : rouge → vert → nettoyage
- [x] reglages.lancer-a-l-ouverture-de-session.deux-clics-rapides : rouge → vert → nettoyage
- [x] reglages.lancer-a-l-ouverture-de-session.approbation-requise : rouge → vert → nettoyage
- [x] reglages.lancer-a-l-ouverture-de-session.approbation-demandee-a-l-ouverture : rouge → vert → nettoyage
- [x] reglages.lancer-a-l-ouverture-de-session.fichier-sans-effet (partie 2 ; partie 3 : étape 8) : rouge → vert → nettoyage
- [x] Reportés ici par l'étape 4 : `refresh` dans `AdjustSettings::opened`, `SettingsView::launch_at_login`, `LaunchAtLoginView`, `SettingsDisplay::show_launch_at_login` : rouge → vert → nettoyage

### Étape 7 — Cas d'usage Dictate : réglages en vigueur
- [x] reglages.appliquer.tout-de-suite : rouge → vert → nettoyage
- [x] reglages.appliquer.bips-pendant-la-dictee : rouge → vert → nettoyage
- [x] reglages.appliquer.fichier-verrouille (partie 2, le bip) : rouge → vert → nettoyage
- [x] reglages.choisir-la-langue-de-dictee.transmise-au-moteur : rouge → vert → nettoyage
- [x] reglages.choisir-la-langue-de-dictee.choix-plus-transcrit : rouge → vert → nettoyage
- [x] reglages.choisir-le-micro.choisi-debranche (moteur) : rouge → vert → nettoyage
- [x] reglages.choisir-le-micro.choisi-branche : rouge → vert → nettoyage
- [x] reglages.choisir-le-micro.noms-identiques (moteur) : rouge → vert → nettoyage
- [x] reglages.choisir-le-micro.rebranche (moteur) : rouge → vert → nettoyage
- [x] reglages.choisir-le-micro.debranche-pendant-la-dictee : rouge → vert → nettoyage
- [x] reglages.choisir-le-micro.change-pendant-la-dictee : rouge → vert → nettoyage
- [x] reglages.choisir-le-micro.retour-au-micro-de-macos (moteur) : rouge → vert → nettoyage
- [x] reglages.rouvrir-l-accueil.bouton : rouge → vert → nettoyage
- [x] reglages.rouvrir-l-accueil.pendant-la-dictee : rouge → vert → nettoyage
- [x] reglages.appliquer.fichier-verrouille-sous-le-controle-change (cas « Micro ») : rouge → vert → nettoyage
- [x] Reportés ici par les étapes 3, 4 et 6 : `next_dictation`, lecture des langues au lancement sur un fil à part, `open_welcome`, retrait des adaptations « Provisoire » de `Dictate`, refus de macOS sans message quand l'état relu est déjà celui voulu : rouge → vert → nettoyage

### Étape 8 — Adaptateur : fichier des réglages
- [x] reglages.appliquer.relance : rouge → vert → nettoyage
- [x] reglages.appliquer.valeurs-par-defaut (partie 3) : rouge → vert → nettoyage
- [x] reglages.appliquer.enregistrement-entier : rouge → vert → nettoyage
- [x] reglages.appliquer.premier-enregistrement : rouge → vert → nettoyage
- [x] reglages.appliquer.changements-rapproches : rouge → vert → nettoyage
- [x] reglages.appliquer.fichier-verrouille (partie 3) : rouge → vert → nettoyage
- [x] reglages.appliquer.modification-externe : rouge → vert → nettoyage
- [x] reglages.appliquer.modification-externe-puis-changement : rouge → vert → nettoyage
- [x] reglages.appliquer.champ-inconnu-garde (partie 3) : rouge → vert → nettoyage
- [x] reglages.lire-un-fichier-illisible.abime (partie 3) : rouge → vert → nettoyage
- [x] reglages.lire-un-fichier-illisible.vide (classement et partie 3) : rouge → vert → nettoyage
- [x] reglages.lire-un-fichier-illisible.tronque (classement et partie 3) : rouge → vert → nettoyage
- [x] reglages.lire-un-fichier-illisible.pas-un-objet (classement) : rouge → vert → nettoyage
- [x] reglages.lire-un-fichier-illisible.mis-de-cote-intact : rouge → vert → nettoyage
- [x] reglages.lire-un-fichier-illisible.deux-fois : rouge → vert → nettoyage
- [x] reglages.lire-un-fichier-illisible.valeur-invalide (partie 3) : rouge → vert → nettoyage
- [x] reglages.lire-un-fichier-illisible.encodage-invalide (classement et partie 3) : rouge → vert → nettoyage
- [x] reglages.lire-un-fichier-illisible.trop-gros (partie fichier) : rouge → vert → nettoyage
- [x] reglages.lire-un-fichier-illisible.meme-seconde : rouge → vert → nettoyage
- [x] reglages.lire-un-fichier-illisible.mise-de-cote-impossible : rouge → vert → nettoyage
- [x] reglages.lire-un-fichier-illisible.lecture-refusee : rouge → vert → nettoyage
- [x] reglages.lire-un-fichier-illisible.arret-brutal-pendant-la-mise-de-cote : rouge → vert → nettoyage
- [x] raccourci.choisir.garde-apres-relance : rouge → vert → nettoyage
- [x] raccourci.refuser-une-touche-de-texte.non-garde : rouge → vert → nettoyage
- [x] raccourci.retablir.s-applique-et-se-garde (partie 3) : rouge → vert → nettoyage
- [x] reglages.choisir-la-langue-de-dictee.choix-plus-transcrit-garde (partie 3) : rouge → vert → nettoyage
- [x] reglages.choisir-le-micro.retour-au-micro-de-macos (partie 3) : rouge → vert → nettoyage

### Étape 9 — Adaptateurs Swift
- [x] reglages.choisir-la-langue-de-dictee.catalogue-de-macos : rouge → vert → nettoyage
- [x] reglages.choisir-le-micro.micro-ouvert-par-le-moteur : rouge → vert → nettoyage
- [x] reglages.choisir-le-micro.micro-de-macos-ouvert-par-le-moteur : rouge → vert → nettoyage
- [x] raccourci.refuser-un-raccourci-de-macos.spotlight (partie 3) : rouge → vert → nettoyage
- [x] raccourci.choisir.s-applique-tout-de-suite (partie 3) : rouge → vert → nettoyage
- [x] Marque des frappes simulées (SYNTHETIC_KEY_TAG) : rouge → vert → nettoyage

### Étape 10 — Interface AppKit des Réglages
- [x] Libellés du raccourci et des micros, zones des messages, standard_key_action, textes et identifiants (sans fenêtre) : rouge → vert → nettoyage
- [x] Fenêtre des Réglages (niveau 3) : rouge → vert → nettoyage

- [x] Contrôle « Raccourci » (`ShortcutControl`) : rouge → vert → nettoyage
- [x] Lancement à l'ouverture de session (`SystemLaunchAtLogin`, `objc2-service-management`) : rouge → vert → nettoyage
- [x] raccourci.choisir.ordre-des-modificateurs (partie affichage) : rouge → vert → nettoyage
- [x] raccourci.choisir.cmd-w-pendant-l-attente (fenêtre restée ouverte) : rouge → vert → nettoyage

### Étape 11 — Assemblage et bout en bout
- [x] reglages.appliquer.libelles : rouge → vert → nettoyage
- [x] reglages.recevoir-la-dictee.champ-de-texte : rouge → vert → nettoyage
- [x] reglages.recevoir-la-dictee.aucun-reglage-change : rouge → vert → nettoyage
- [x] reglages.recevoir-la-dictee.controle-raccourci-en-attente : rouge → vert → nettoyage
- [x] reglages.ouvrir-une-seule-fenetre.depuis-le-menu : rouge → vert → nettoyage
- [x] reglages.ouvrir-une-seule-fenetre.ramenee-au-premier-plan : rouge → vert → nettoyage
- [x] raccourci.choisir.combinaison (partie 4) : rouge → vert → nettoyage
- [x] raccourci.choisir.pas-de-bascule-pendant-l-attente (partie 4) : rouge → vert → nettoyage
- [x] raccourci.choisir.au-clavier (partie 4) : rouge → vert → nettoyage
- [x] raccourci.annuler-l-attente.second-clic (partie 4) : rouge → vert → nettoyage
- [x] raccourci.annuler-l-attente.fermeture (partie 4) : rouge → vert → nettoyage
- [x] raccourci.annuler-l-attente.perte-du-premier-plan (partie 4) : rouge → vert → nettoyage
- [x] reglages.lire-un-fichier-illisible.trop-gros (icône en 2 s) : rouge → vert → nettoyage
- [ ] reglages.rouvrir-l-accueil.double-clic (attend la fonction Accueil) : rouge → vert → nettoyage
- [x] raccourci.choisir.cmd-w-pendant-l-attente (partie 4) : rouge → vert → nettoyage
- [x] Assemblage (`app::main`) : fenêtre des Réglages reliée, raccourci en vigueur lu au lancement, fil du lancement à l'ouverture de session : rouge → vert → nettoyage

### Critères que le plan technique n'attribue à aucune étape
- [x] reglages.appliquer.fichier-verrouille-sous-le-controle-change : rouge → vert → nettoyage (cas « Raccourci » fait à l'étape 5 ; cas « Micro » fait à l'étape 7)
- [x] reglages.recevoir-la-dictee.essai-jamais-enregistre : rouge → vert → nettoyage (partie 2 faite à l'étape 4 ; partie 3 fichier faite à l'étape 8 ; partie 3 fenêtre faite à l'étape 10)
- [x] reglages.recevoir-la-dictee.raccourcis-d-edition : rouge → vert → nettoyage
- [x] reglages.recevoir-la-dictee.raccourcis-d-edition-champ-vide : rouge → vert → nettoyage
- [x] reglages.lancer-a-l-ouverture-de-session.approbation-demandee-a-l-ouverture : rouge → vert → nettoyage (fait à l'étape 6)
- [x] reglages.lancer-a-l-ouverture-de-session.fichier-sans-effet : rouge → vert → nettoyage (partie 2 faite à l'étape 6 ; partie 3 faite à l'étape 8)
- [x] reglages.lire-un-fichier-illisible.taille-limite : rouge → vert → nettoyage (fait à l'étape 8)
- [x] reglages.ouvrir-une-seule-fenetre.sans-focus-a-l-ouverture : rouge → vert → nettoyage
- [x] reglages.ouvrir-une-seule-fenetre.cmd-w-ferme : rouge → vert → nettoyage

### Fin
- [x] Étape 12 — Ontologie et traçabilité (noms de code listés dans « Données » du plan technique, reportés par la session principale)
- [ ] Suite complète, couverture, mutation au-dessus des seuils

## Bilan

Étape 1 (domaine : réglages), faite par le développeur le 07/12/2026. Tests : `crates/domain/tests/reglages/` (`lecture.rs`, `langue.rs`, `micros.rs`, `lancement.rs`, `mise_de_cote.rs`, `proprietes.rs`). Code : `crates/domain/src/settings.rs`.

Rouge vu : la barrière de commit refuse un test rouge ; test et code sont donc commités ensemble (commit `7a3d92d`, « feat(domain): decide the settings read from the settings file… »). Le rouge a été vu avant le code en deux temps : d'abord la compilation (types absents : `unresolved imports domain::settings::LoadedSettings, SettingsRead, StoredFields…`, `no associated function or constant named FALLBACK`), puis, sur une ébauche aux corps vides, 41 tests sur 45 en échec d'assertion, par exemple :
- `reglages.appliquer.valeurs-par-defaut` : `left: Kept, right: Missing` ;
- `reglages.appliquer.champ-inconnu-garde` : `left: Off, right: On` ;
- `reglages.lire-un-fichier-illisible.abime` : `left: Kept, right: SetAside` (décision) et `left: "", right: "reglages.illisible-20261207-140305"` (nom) ;
- `.vide`, `.pas-un-objet`, `.encodage-invalide`, `.tronque` : `left: Kept, right: SetAside` ;
- `.valeur-absente` : `left: Settings { beeps: Off, … }, right: Settings { beeps: On, … }` ;
- `.valeur-invalide` : `left: Off, right: On` ;
- `.mauvais-type` : `left: None, right: Some(DictationLanguage("en-US"))` ;
- `reglages.choisir-la-langue-de-dictee.identifiant-casse-differente` : `left: Off, right: On` ;
- `reglages.lancer-a-l-ouverture-de-session.defaut` : rouge à la compilation seulement (`unresolved imports LaunchAtLogin, LoginItemStatus`) ; sur l'ébauche, qui rendait déjà « non inscrit », il passait ; le test voisin `only_a_registered_application_launches_at_login` échouait (`left: Off, right: On`).
Un test de langue avait une donnée fausse (`pt-AO` : `pt-PT` est bien la région de la langue) ; corrigé en `es-MX` → `es-CL`, conforme à l'ontologie.

Les graines `proptest` nées de l'ébauche rouge (fichier `crates/domain/tests/proptest-regressions/proprietes.txt`) n'ont pas été gardées : elles ne décrivaient que l'ébauche, et ce nom de fichier est aussi ajouté par la branche `icone-et-menu` (conflit d'ajout à la fusion).

Mutation des lignes changées (`cargo mutants --package domain --in-diff`, diff de `crates/domain/src/settings.rs`) : 39 mutants, 32 détectés, 7 non compilables, aucun survivant.

| Exigence / critère / règle | État | Prouvé par |
|---|---|---|
| reglages.appliquer.valeurs-par-defaut | ✅ fait (partie 1, hors raccourci) | `lecture::without_a_settings_file_the_defaults_apply_and_nothing_is_set_aside` |
| reglages.appliquer.champ-inconnu-garde | ✅ fait (partie 1) | `lecture::a_readable_file_with_an_unknown_field_is_kept_and_its_known_fields_apply` |
| reglages.lancer-a-l-ouverture-de-session.defaut | ✅ fait (partie domaine) | `lancement::launch_at_login_is_off_by_default_and_while_macos_says_not_registered` |
| reglages.lire-un-fichier-illisible.abime | ✅ fait (partie 1) | `lecture::a_damaged_file_is_set_aside_and_the_defaults_apply`, `mise_de_cote::the_set_aside_name_carries_the_launch_time` |
| reglages.lire-un-fichier-illisible.vide | ✅ fait (partie 1) | `lecture::an_empty_file_is_set_aside_and_the_defaults_apply` |
| reglages.lire-un-fichier-illisible.tronque | ✅ fait (partie 1) | `lecture::a_truncated_file_is_set_aside_and_the_beeps_stay_off` |
| reglages.lire-un-fichier-illisible.pas-un-objet | ✅ fait (partie 1) | `lecture::json_that_is_not_an_object_is_set_aside_and_the_defaults_apply` |
| reglages.lire-un-fichier-illisible.encodage-invalide | ✅ fait (partie 1) | `lecture::bytes_that_are_not_utf8_are_set_aside_and_the_defaults_apply` |
| reglages.lire-un-fichier-illisible.valeur-absente | ✅ fait | `lecture::a_file_with_only_the_beeps_turns_them_on_and_leaves_the_rest_to_its_defaults` |
| reglages.lire-un-fichier-illisible.valeur-invalide | ✅ fait (partie 1, hors raccourci) | `lecture::a_refused_shortcut_does_not_spoil_the_other_fields_nor_the_file` |
| reglages.lire-un-fichier-illisible.mauvais-type | ✅ fait | `lecture::beeps_of_the_wrong_type_stay_off_and_the_language_still_applies` |
| reglages.choisir-la-langue-de-dictee.identifiant-casse-differente | ✅ fait | `lecture::a_language_identifier_of_another_case_is_kept_but_the_mac_language_is_used` |
| Étapes 2 à 12 | voir les passes suivantes | |

Étape 2 (domaine : raccourci), faite par le développeur le 07/12/2026. Tests : `crates/domain/tests/raccourci/` (`choisir.rs`, `refuser.rs`, `retablir.rs`, `enregistrer.rs`, `proprietes_du_choix.rs`, appui `common.rs`), `crates/domain/tests/reglages/` (`lecture.rs`, `proprietes.rs`). Code : `crates/domain/src/shortcut.rs` (`ShortcutRefusal`, `DictationShortcut::{from_gesture, to_stored, from_stored}`, `ShortcutCapture`, `CaptureStep`, `SystemShortcut`, `is_taken_by_macos`, `effective_dictation_shortcut`), `crates/domain/src/settings.rs` (`Settings::dictation_shortcut`, décodé par `from_stored`, écrit par `to_stored`), `crates/domain/src/keyboard.rs` (`Modifiers::union`, `KeyCharacter::character`).

Rouge vu : la barrière de commit refuse un test rouge ; test et code sont donc commités ensemble (commit `847fc45`, « feat(domain): choose the dictation shortcut from a gesture and store it in the settings »). Le rouge a été vu avant le code en deux temps : d'abord la compilation (`unresolved imports domain::shortcut::CaptureStep, ShortcutCapture, ShortcutRefusal`, `no method named to_stored found for enum DictationShortcut`, `no variant, associated function, or constant named from_gesture`, `struct Settings has no field named dictation_shortcut`), puis, sur une ébauche aux corps vides (attente toujours `Pending`, `from_stored` → rien, `to_stored` → texte vide, `is_taken_by_macos` → faux), 53 tests du raccourci sur 104 et 4 des réglages sur 46 en échec d'assertion, par exemple :
- `raccourci.choisir.combinaison`, `.touche-de-fonction`, `-avec-maj`, `-avec-option`, `-avec-maj-et-option`, `-avec-cmd`, `.touche-seule`, `.touche-speciale-avec-ctrl`, `.ponctuation-avec-cmd`, `.autre-touche-avec-ctrl`, `.verrouillage-des-majuscules` : `left: 0, right: 1` (aucun geste rendu, un attendu) ;
- `raccourci.choisir.modificateurs-puis-touche` : `left: [], right: [Ok(Combination { key: Character('d'), modifiers: Modifiers(12) })]` ;
- `raccourci.choisir.modificateur-maintenu`, `.deux-modificateurs-maintenus` : `left: [], right: [Ok(FunctionKey(5) …)]` (le geste suivant n'était pas reconnu) ;
- chaque critère de `raccourci.refuser-une-touche-de-texte.*`, `raccourci.refuser-une-touche-speciale-seule.*` et `raccourci.refuser-un-geste-hors-des-formes.*` cité ici : `left: 0, right: 1` (aucun refus rendu) ;
- `raccourci.retablir.defaut`, `.deja-par-defaut` : `left: "", right: "Cmd droite"` et `from_gesture` → `Err(NotAShortcut)` au lieu de `Ok(⌘ droite)` ;
- `reglages.appliquer.valeurs-par-defaut` : `left: "", right: "Cmd droite"` ; propriété d'aller-retour des réglages : raccourci perdu à la relecture.
`reglages.lire-un-fichier-illisible.valeur-invalide` (partie raccourci) passait déjà sur l'ébauche, qui ne lisait aucun raccourci : son rouge réel est le voisin `a_shortcut_read_from_the_file_is_the_choice_of_the_user` (`left: None, right: Some(FunctionKey(5))`), qui empêche de le satisfaire en ignorant le champ.

Graines `proptest` : celles nées de l'ébauche rouge (`proprietes.txt`, `proprietes_du_choix.txt`) ont été supprimées ; aucune n'est née du code final. Les propriétés nouvelles sont dans `raccourci/proprietes_du_choix.rs`, pour que leurs graines éventuelles aient leur propre fichier (pas de conflit avec `icone-et-menu`).

Mutation des lignes changées (`cargo mutants --package domain --in-diff`, diff de `crates/domain/src`) : premier passage 66 mutants, 2 survivants (`Modifiers::union` : `|` → `^` ; `stored_character` : garde remplacée par vrai), tués par deux tests ajoutés (`choisir::modifiers_tapped_with_one_already_held_before_the_wait_are_not_a_shortcut`, `enregistrer::a_character_whose_capital_is_another_key_is_written_as_it_is`) ; second passage : 66 mutants, 56 détectés, 10 non compilables, aucun survivant.

| Exigence / critère / règle | État | Prouvé par |
|---|---|---|
| raccourci.choisir.combinaison | ✅ fait (partie 1) | `choisir::control_shift_d_becomes_the_shortcut` |
| raccourci.choisir.touche-de-fonction | ✅ fait | `choisir::f5_becomes_the_shortcut` |
| raccourci.choisir.touche-de-fonction-avec-maj | ✅ fait | `choisir::shift_f5_becomes_the_shortcut` |
| raccourci.choisir.touche-de-fonction-avec-option | ✅ fait | `choisir::option_f5_becomes_the_shortcut` |
| raccourci.choisir.touche-seule | ✅ fait | `choisir::a_tap_of_left_option_becomes_the_shortcut` |
| raccourci.choisir.touche-speciale-avec-ctrl | ✅ fait | `choisir::control_return_becomes_the_shortcut` |
| raccourci.choisir.touche-de-fonction-avec-maj-et-option | ✅ fait | `choisir::shift_option_f5_becomes_the_shortcut` |
| raccourci.choisir.touche-de-fonction-avec-cmd | ✅ fait | `choisir::command_f5_becomes_the_shortcut` |
| raccourci.choisir.ponctuation-avec-cmd | ✅ fait | `choisir::command_comma_becomes_the_shortcut` |
| raccourci.choisir.autre-touche-avec-ctrl | ✅ fait | `choisir::control_delete_becomes_the_shortcut` |
| raccourci.choisir.modificateurs-puis-touche | ✅ fait | `choisir::modifiers_pressed_first_are_not_a_gesture_of_their_own` |
| raccourci.choisir.modificateur-maintenu | ✅ fait (partie 1) | `choisir::a_modifier_held_800_ms_alone_is_no_gesture_and_the_wait_goes_on` |
| raccourci.choisir.deux-modificateurs-maintenus | ✅ fait (partie 1, domaine ; partie 2 au cas d'usage) | `choisir::two_modifiers_held_800_ms_together_are_no_gesture_and_the_wait_goes_on` |
| raccourci.choisir.verrouillage-des-majuscules | ✅ fait | `choisir::caps_lock_gives_the_same_shortcut` |
| raccourci.choisir.ordre-des-modificateurs | ✅ fait (partie 1 ; le libellé « ⌃⌥⇧⌘F5 » à l'étape 10) | `choisir::the_order_in_which_the_modifiers_are_pressed_does_not_matter` |
| raccourci.choisir.cmd-w-pendant-l-attente | ✅ fait (partie 1 ; la fenêtre qui reste ouverte aux étapes 5, 10 et 11) | `choisir::command_w_is_a_gesture_like_any_combination` |
| raccourci.refuser-une-touche-de-texte.lettre | ✅ fait | `refuser::shift_a_would_type_text` |
| raccourci.refuser-une-touche-de-texte.seule | ✅ fait | `refuser::a_alone_would_type_text` |
| raccourci.refuser-une-touche-de-texte.option | ✅ fait | `refuser::option_e_would_type_text` |
| raccourci.refuser-une-touche-de-texte.maj-et-option | ✅ fait | `refuser::shift_option_a_would_type_text` |
| raccourci.refuser-une-touche-de-texte.chiffre | ✅ fait | `refuser::a_digit_alone_would_type_text_from_the_top_row_or_the_keypad` |
| raccourci.refuser-une-touche-de-texte.lettre-accentuee | ✅ fait | `refuser::an_accented_letter_alone_would_type_text` |
| raccourci.refuser-une-touche-speciale-seule.echap-seule | ✅ fait | `refuser::escape_alone_cannot_serve_alone` |
| raccourci.refuser-une-touche-speciale-seule.espace-avec-maj | ✅ fait | `refuser::shift_space_cannot_serve_alone` |
| raccourci.refuser-une-touche-speciale-seule.retour-seul | ✅ fait | `refuser::return_alone_cannot_serve_alone` |
| raccourci.refuser-une-touche-speciale-seule.tab-avec-option | ✅ fait | `refuser::option_tab_cannot_serve_alone` |
| raccourci.refuser-une-touche-speciale-seule.fleche-avec-option | ✅ fait | `refuser::option_left_arrow_cannot_serve_alone` |
| raccourci.refuser-une-touche-speciale-seule.espace-avec-maj-et-option | ✅ fait | `refuser::shift_option_space_cannot_serve_alone` |
| raccourci.refuser-une-touche-speciale-seule.fleche-seule | ✅ fait | `refuser::up_arrow_alone_cannot_serve_alone` |
| raccourci.refuser-un-geste-hors-des-formes.deux-modificateurs-tapotes | ✅ fait | `refuser::two_modifiers_tapped_together_are_not_a_shortcut` |
| raccourci.refuser-un-geste-hors-des-formes.suppr-seule | ✅ fait | `refuser::delete_alone_is_not_a_shortcut` |
| raccourci.refuser-un-geste-hors-des-formes.f13 | ✅ fait (partie 1, attente qui continue comprise) | `refuser::f13_is_not_a_shortcut_and_the_wait_goes_on` |
| raccourci.refuser-un-geste-hors-des-formes.ponctuation-seule | ✅ fait | `refuser::a_comma_alone_is_not_a_shortcut` |
| raccourci.refuser-un-geste-hors-des-formes.f19-avec-cmd | ✅ fait | `refuser::command_f19_is_not_a_shortcut` |
| raccourci.retablir.defaut | ✅ fait | `retablir::restoring_makes_right_command_tapped_the_shortcut_again` |
| raccourci.retablir.deja-par-defaut | ✅ fait (partie 1) | `retablir::restoring_when_already_by_default_is_accepted_without_refusal_and_still_toggles` |
| reglages.lire-un-fichier-illisible.valeur-invalide | ✅ fait (partie 1, raccourci compris) | `lecture::a_refused_shortcut_does_not_spoil_the_other_fields_nor_the_file` |
| reglages.appliquer.valeurs-par-defaut | ✅ fait (partie 1, raccourci compris) | `lecture::without_a_settings_file_the_defaults_apply_and_nothing_is_set_aside` |
| règle raccourci.pas-celui-de-macos | ✅ fait (domaine) | `enregistrer::a_shortcut_active_in_macos_is_taken`, `…_disabled_in_macos_or_absent_…`, `other_modifiers_or_another_key_are_not_taken`, `the_effective_shortcut_is_the_choice_unless_macos_takes_it` |
| Propriétés | ✅ fait | `proprietes_du_choix` : aller-retour `from_stored(to_stored(s))` pour tout raccourci accepté ; lettre ou chiffre sans ⌘ ni ⌃ refusé ; attente qui ignore tout événement jusqu'à son début. `reglages/proprietes` : aller-retour des réglages avec le raccourci |

Étape 3 (domaine : dictée), faite par le développeur le 07/12/2026, après la fusion du menu de l'icône (« Quitter », « Réglages… »). Tests : `crates/domain/tests/dictee/` (`langue.rs`, `accueil.rs` nouveaux ; `quitter.rs`, `proprietes.rs`, aides `support.rs` : `french`, `english`, `language_of`), appels mis à jour dans `dictee/` et `ecriture/`. Code : `crates/domain/src/dictation.rs` (`Request::OpenWelcome`, `Effect::OpenWelcome`, `Effect::StartEngine(SessionId, DictationLanguage)`, `language` porté par `DictationState::{Starting, Preparing, Listening, Writing}`, `Dictation::request(request, now, next_language)` ; `Dictation::engine` réécrit en un seul `match` sur l'état, comportement inchangé), `crates/application/src/dictate.rs` (adaptation provisoire, voir écarts).

Rouge vu : la barrière de commit refuse un test rouge ; test et code sont donc commités ensemble (commit `df33897`, « feat(domain): fix the dictation language at start and ask for the welcome from the settings »). Le rouge a été vu avant le code en deux temps : d'abord la compilation (`no variant … named OpenWelcome found for enum Request`, `this method takes 2 arguments but 3 arguments were supplied`, `variant DictationState::Starting has no field named language`, `this enum variant takes 1 argument but 2 arguments were supplied`), puis, sur une ébauche qui ignorait « Ouvrir l'accueil » et relisait la langue à chaque demande, 6 tests en échec d'assertion :
- `reglages.choisir-la-langue-de-dictee.pendant-la-dictee` : `left: Some(DictationLanguage("en-US")), right: Some(DictationLanguage("fr-FR"))` ;
- `langue::a_request_that_starts_nothing_does_not_change_the_language_of_the_dictation` : `Starting { … language: "en-US" }` au lieu de `"fr-FR"` ;
- propriété `whatever_the_inputs_one_dictation_at_most_and_one_writing_per_dictation` : `left: Some("de-DE"), right: Some("en-US") : langue changée pendant la dictée` ;
- « Ouvrir l'accueil » au repos, pendant la dictée et deux fois : `left: [], right: [OpenWelcome]`.
La graine `proptest` née de l'ébauche n'a pas été gardée (`proprietes.regressions` inchangé).

Mutation des lignes changées (`cargo mutants --package domain --package application --in-diff`, diff du commit `df33897`) : 26 mutants, 25 détectés, 1 non compilable, aucun survivant.

Écarts signalés :
- `Dictate` (étape 7 à venir) : `Effect::OpenWelcome` est ignoré, faute de demande postée (`DictationRequests::open_welcome` vient avec `AdjustSettings`) ; la langue de `Effect::StartEngine` n'est pas lue, le moteur de dictée reçoit encore la langue des réglages (`None` : macOS choisit). La langue passée au domaine est celle des réglages, ou `en-US` faute de choix, valeur sans effet jusqu'à l'étape 7, qui la remplace par `AdjustSettings::next_dictation`. Commentaires « Provisoire » sur les deux lignes.
- `WritingBeforeQuit` ne porte pas la langue (le plan ne la cite pas ; aucune dictée ne reprend après « Quitter »).

| Exigence / critère / règle | État | Prouvé par |
|---|---|---|
| reglages.choisir-la-langue-de-dictee.pendant-la-dictee | ✅ fait | `langue::a_language_chosen_during_a_dictation_waits_for_the_next_one` |
| règle langue-de-dictee.fixe-pendant-la-dictee | ✅ fait (domaine) | `langue::a_request_that_starts_nothing_does_not_change_the_language_of_the_dictation`, propriété `whatever_the_inputs_one_dictation_at_most_and_one_writing_per_dictation` (langue du lancement = langue de la demande, inchangée pendant la dictée) |
| « Ouvrir l'accueil » (appui de `reglages.rouvrir-l-accueil.bouton` et `.pendant-la-dictee`, prouvés à l'étape 7) | ✅ fait (domaine) | `accueil::open_welcome_at_rest_asks_for_the_welcome_and_changes_nothing_else`, `…_during_a_dictation_or_the_writing_leaves_the_dictation_unchanged`, `open_welcome_twice_asks_twice_and_the_dictation_goes_on`, `quitter::every_request_after_quit_is_ignored`, propriété `after_quit_…` (aucun `OpenWelcome` après « Quitter ») |

Étape 4 (cas d'usage `AdjustSettings`), faite par le développeur le 07/12/2026. Tests : `crates/application/tests/regler/` (`chargement.rs`, `enregistrer.rs`, `langue.rs`, `micros.rs`, `raccourci.rs`, `ouvrir.rs`, faux `fakes.rs` : `FakeSettingsStore`, `FakeClock`, `FakeLanguageCatalog`, `FakeMicrophoneCatalog`, `FakeSystemShortcuts`, `FakeSettingsDisplay`, et `Mac`, dont chaque `launch` est une relance sur le même faux fichier). Code : `crates/application/src/adjust_settings.rs` (`AdjustSettings::{load, current, beeps, effective_shortcut, set_beeps, choose_language, choose_microphone, opened, settings_view, microphone_options}`, `SettingsPorts`, `FileAccess`, `LoadReport`, `SaveOutcome`), `crates/application/src/ports.rs` (`SettingsStore` redéfini, `SettingsFileError`, `Clock::local_now`, `MicrophoneCatalog::connected` avec les noms, `DictationLanguageCatalog`, `SystemShortcutCatalog`, `CatalogUnavailable`, `SettingsDisplay`, `SettingsView`, `SettingsControl`, `ShortcutControlView`, `ShortcutControlState`, `ShortcutNotice`), `crates/domain/src/settings.rs` (`DictationLanguage::FALLBACK_NAME`).

Rouge vu : la barrière de commit refuse un test rouge ; test et code sont donc commités ensemble (commit `0ab6c68`, « feat(application): load, apply and save the settings and show their content »). Le rouge a été vu avant le code sur une ébauche qui compilait (chargement qui rendait toujours « fichier absent, non inscriptible », changements toujours `Unchanged`, contenu des Réglages aux listes vides et à la langue vide) : les 35 tests en échec d'assertion, par exemple :
- `reglages.appliquer.fichier-verrouille` : `left: Unchanged, right: NotSaved` ;
- placement des messages : `left: Unchanged, right: NotSaved` ;
- `reglages.choisir-la-langue-de-dictee.defaut`, `.variante` : `left: DictationLanguage(""), right: DictationLanguage("fr-FR")` ; `.premiere-langue-transcrite` : `right: DictationLanguage("de-DE")` ; `.anglais-a-defaut`, `.catalogue-vide` : `right: DictationLanguage("en-US")` ; `.choix-plus-transcrit-garde` : `right: DictationLanguage("fr-FR")` ;
- `.liste` : `left: [], right: ["de-DE", "en-US", "fr-FR"]` ; `.ordre-alphabetique` : `left: [], right: ["Deutsch (Deutschland)", "English (United States)", "Français (France)"]` ; `.choix-garde` : `left: Unchanged, right: Saved` ;
- `reglages.choisir-le-micro.liste` : `left: [], right: [MacDefault, Named("Micro USB"), Named("Casque Bluetooth")]` ; `.aucun-micro-branche` : `left: [], right: [MacDefault]` ; `.noms-identiques` : `right: [MacDefault, Named("Micro USB"), Numbered("Micro USB", 2)]` ; `.nom-unicode` : `right: [MacDefault, Named("Micro de Léa 🎙")]` ; `.rebranche` : `right: [MacDefault, Named("Micro USB")]` ; `.liste-relue-a-l-ouverture` : `right: [MacDefault, Named("Casque Bluetooth")]` ; `.choisi-debranche`, `.retour-au-micro-de-macos` : `left: Unchanged, right: Saved` ;
- `raccourci.refuser-un-raccourci-de-macos.dans-le-fichier` : `left: Off, right: On` (bips du fichier non lus) ; voisins sans étiquette : `left: Tap(… Command, Right), right: Combination { key: Named(Space), … }` ;
- `reglages.recevoir-la-dictee.essai-jamais-enregistre` : `left: Off, right: On` ;
- règle `reglages.illisibles-mis-de-cote` : `left: [], right: [LocalDateTime { year: 2026, month: 12, day: 7, hour: 14, minute: 3, second: 5 }]` (aucune mise de côté), `left: Missing, right: SetAside`.
Un test sans étiquette avait une donnée fausse (`the_list_is_read_again_at_each_opening` : un catalogue sans langue du Mac donne l'anglais par défaut, ajouté à la liste) ; corrigé en un catalogue `fr-FR`, `de-DE`.

Mutation des lignes changées (`cargo mutants --package domain --package application --in-diff`, diff de `crates/domain/src` et `crates/application/src`) : premier passage 31 mutants, 3 survivants (les deux `Debug` écrits à la main, `&&` → `||` dans `offered_languages`), tués par deux tests ajoutés (`chargement::the_ports_and_the_use_case_can_be_printed_for_a_diagnosis`, `langue::english_by_default_appears_once_when_macos_offers_it`) ; second passage : 31 mutants, 15 détectés, 16 non compilables, aucun survivant.

Couverture mesurée (`cargo llvm-cov nextest --branch`, mêmes options que la barrière) : `adjust_settings.rs` lignes 100 %, branches 9/10 (la branche non prise est la reprise d'un verrou empoisonné) ; tout le dépôt : lignes 98,05 %, branches 94,16 %.

Écarts signalés :
- Ports redéfinis dès cette étape, comme le plan les décrit (`SettingsStore`, `Clock::local_now`, `MicrophoneCatalog::connected` avec les noms) ; leurs autres utilisateurs suivent de façon provisoire, avec un commentaire « Provisoire » : `Dictate` relit le fichier à chaque démarrage par `LoadedSettings::from_read` (jusqu'à l'étape 7) ; `DefaultSettings` dit « aucun fichier » et refuse l'écriture et la mise de côté (jusqu'à l'étape 8) ; `SystemClock::local_now` rend `None` (jusqu'à l'étape 8 ; sans effet, l'application n'a pas encore de fichier). `parse_microphones` rend déjà les noms (prévu à l'étape 9), parce que le port les demande ; tests de l'adaptateur mis à jour.
- Reportés aux étapes qui les prouvent : `next_dictation` et la lecture du catalogue des langues au lancement sur un fil à part (étape 7) ; `shortcut_chosen` et `closed` (étape 5) ; `open_welcome` (étape 7) ; `refresh` du lancement à l'ouverture de session dans `opened`, le champ `SettingsView::launch_at_login`, `LaunchAtLoginView` et `SettingsDisplay::show_launch_at_login` (étape 6). D'ici l'étape 7, le contenu des Réglages avant la première ouverture a des listes vides (langue en vigueur : anglais par défaut).
- Ordre des langues : fait dans le cas d'usage (`offered_languages`, nom en minuscules) et non dans `macos::settings_presentation` comme le plan le dit, parce que `ordre-alphabetique` est un critère de niveau 2 avec un faux d'interface. La fenêtre (étape 10) ne doit pas retrier. Le plan d'interface demande aussi d'ignorer les accents selon la langue de l'interface : non fait ici (sans effet sur les noms du catalogue, qui commencent par leur lettre de base, sauf rares exceptions comme « Ελληνικά ») ; à trancher par l'architecte.
- Nom nouveau, à reporter dans l'ontologie : `DictationLanguage::FALLBACK_NAME` (« English (United States) »), nom de l'anglais par défaut quand macOS ne le propose pas (`catalogue-vide`) : il est ajouté à la liste dans ce seul cas. Aussi à reporter (noms du plan) : `SettingsPorts`, `SettingsFileError`, `CatalogUnavailable`.
- Hypothèses de détail : un changement à valeur égale n'écrit ni ne montre rien (un message d'échec précédent reste) ; le raccourci en vigueur au lancement est jugé contre le catalogue des raccourcis de macOS lu une fois au chargement.

| Exigence / critère / règle | État | Prouvé par |
|---|---|---|
| reglages.appliquer.fichier-verrouille | ✅ fait (partie 2, hors bip : étape 7) | `enregistrer::beeps_turned_on_in_a_locked_file_apply_now_show_a_message_under_the_beeps_and_leave_the_file` |
| placement des messages | ✅ fait | `enregistrer::each_message_goes_under_the_control_whose_change_caused_it_and_only_its_success_removes_it` |
| reglages.choisir-la-langue-de-dictee.defaut | ✅ fait | `langue::without_a_choice_the_mac_language_is_the_dictation_language` |
| reglages.choisir-la-langue-de-dictee.liste | ✅ fait | `langue::the_list_offers_exactly_the_languages_macos_can_transcribe` |
| reglages.choisir-la-langue-de-dictee.ordre-alphabetique | ✅ fait (casse ignorée ; accents : étape 5) | `langue::the_list_is_in_alphabetical_order_of_the_names` |
| reglages.choisir-la-langue-de-dictee.variante | ✅ fait | `langue::a_variant_of_the_mac_language_gives_the_closest_transcribed_language` |
| reglages.choisir-la-langue-de-dictee.choix-garde | ✅ fait | `langue::a_chosen_language_stays_when_the_mac_language_changes` |
| reglages.choisir-la-langue-de-dictee.premiere-langue-transcrite | ✅ fait | `langue::the_first_preferred_language_that_macos_transcribes_is_taken` |
| reglages.choisir-la-langue-de-dictee.anglais-a-defaut | ✅ fait | `langue::without_any_transcribed_preferred_language_english_is_taken` |
| reglages.choisir-la-langue-de-dictee.choix-plus-transcrit-garde | ✅ fait (partie 2) | `langue::a_chosen_language_macos_no_longer_transcribes_is_kept_in_the_file` |
| reglages.choisir-la-langue-de-dictee.catalogue-vide | ✅ fait | `langue::an_empty_catalog_offers_english_alone` |
| reglages.choisir-le-micro.liste | ✅ fait | `micros::the_list_offers_the_mac_microphone_chosen_by_default_then_the_connected_ones` |
| reglages.choisir-le-micro.choisi-debranche | ✅ fait (affichage ; moteur : étape 7) | `micros::a_chosen_microphone_unplugged_is_shown_as_unplugged` |
| reglages.choisir-le-micro.aucun-micro-branche | ✅ fait | `micros::without_any_microphone_the_list_offers_the_mac_microphone_alone_chosen` |
| reglages.choisir-le-micro.noms-identiques | ✅ fait (affichage ; moteur : étape 7) | `micros::two_microphones_of_the_same_name_get_distinct_labels_and_the_second_can_be_chosen` |
| reglages.choisir-le-micro.nom-unicode | ✅ fait | `micros::a_name_with_accents_and_emoji_is_offered_exactly` |
| reglages.choisir-le-micro.rebranche | ✅ fait (affichage ; moteur : étape 7) | `micros::a_chosen_microphone_plugged_again_is_shown_without_the_unplugged_mention` |
| reglages.choisir-le-micro.liste-relue-a-l-ouverture | ✅ fait | `micros::the_list_is_read_again_each_time_it_opens` |
| reglages.choisir-le-micro.retour-au-micro-de-macos | ✅ fait (partie 2, affichage ; moteur : étape 7 ; fichier : étape 8) | `micros::going_back_to_the_mac_microphone_is_kept_after_a_relaunch` |
| raccourci.refuser-un-raccourci-de-macos.dans-le-fichier | ✅ fait | `raccourci::a_shortcut_of_the_file_taken_by_macos_gives_way_to_right_command_and_stays_in_the_file` |
| reglages.recevoir-la-dictee.essai-jamais-enregistre | ✅ fait (partie 2 ; fichier : étape 8 ; fenêtre : étape 10) | `ouvrir::opening_closing_and_reopening_the_settings_never_writes_the_file` |
| règle reglages.illisibles-mis-de-cote | ✅ fait (cas d'usage : `FileAccess`) | `chargement::an_unreadable_file_is_set_aside_under_the_launch_time_and_a_new_file_is_written_later`, `…_that_cannot_be_set_aside_is_never_rewritten_during_this_launch`, `…_is_left_in_place_when_the_local_time_cannot_be_read` |
| règle raccourci.pas-celui-de-macos | ✅ fait (au chargement) | `raccourci::a_shortcut_of_the_file_taken_by_macos_…`, `…_that_macos_does_not_take_is_the_shortcut`, `an_unreadable_catalog_of_macos_takes_no_shortcut` |

Étape 5 (cas d'usage `WatchShortcut` : choisir le raccourci), faite par le développeur le 07/12/2026. Code : `crates/application/src/watch_shortcut.rs` (étendu : file unique, `WatchMode::{Watching, Capturing}`, `ShortcutChoice`, `WatchShortcut::choosing`), `crates/application/src/shortcut_requests.rs` (nouveau : `ShortcutInput`, `ShortcutRequests`), `crates/application/src/adjust_settings.rs` (`shortcut_chosen`). Tests : `crates/application/tests/surveiller/choisir.rs` (nouveau), clavier écrit d'avance `crates/application/tests/surveiller/script.rs` (nouveau, partagé), `crates/application/tests/dicter/raccourci.rs` (nouveau : `pendant-la-dictee`, avec `Dictate` et ses faux).

Rouge vu : la barrière de commit refuse un test rouge ; test et code sont donc commités ensemble (commit `20310aa`, « feat(application): choose the dictation shortcut in the settings and apply it at once »). Le rouge a été vu avant le code sur une ébauche qui compilait : file unique et transmission du clavier en place, mais demandes du contrôle « Raccourci » ignorées et `shortcut_chosen` absent. 30 tests rouges sur 32, chacun pour la bonne raison :
- `pas-de-bascule-pendant-l-attente` : `left: 1, right: 0` (⌘ droite a basculé la dictée pendant l'attente) ;
- `s-applique-tout-de-suite`, `fin-de-l-attente`, `refuser-un-raccourci-de-macos.reste-en-attente`, `modificateur-maintenu` (geste suivant) : `left: Tap(… Command, Right), right: FunctionKey(5)` ; `cote-de-la-touche-seule` : `right: Tap(… Command, Left)` ; `cmd-w-pendant-l-attente` : `right: Combination { key: Character('w'), modifiers: Modifiers(1) }` ; `autre-application`, `catalogue-illisible` : `right: Combination { key: Character('d'), modifiers: Modifiers(12) }` ; `desactive-dans-macos` : `right: Combination { key: Named(Space), modifiers: Modifiers(1) }` ; `modificateurs-differents` : `Modifiers(9)` ;
- `au-clavier` : `left: None, right: Some(… state: Waiting …)` ; `modificateur-maintenu`, `deux-modificateurs-maintenus` : `left: [], right: [… Waiting, notice: None]` ; `refuser-une-touche-de-texte.reste-en-attente`, `refuser-un-geste-hors-des-formes.reste-en-attente`, `.message-remplace`, `retablir.pendant-l-attente`, `.efface-le-message`, `.deja-par-defaut`, `annuler-l-attente.clic-ailleurs` : `left: []` (aucun état du contrôle montré) ;
- `f13`, `spotlight`, `meme-raccourci`, `second-clic`, `perte-du-premier-plan`, `rouverte-a-jour` : « le contrôle « Raccourci » a été montré » (aucun affichage) ;
- `retablir.s-applique-et-se-garde` : `left: FunctionKey(5), right: Tap(… Command, Right)` après la relance ;
- `fichier-verrouille-sous-le-controle-change` (cas « Raccourci ») : `left: 0, right: 1` (F5 ne basculait pas) ;
- `pendant-la-dictee` : « ni le choix de F5 ni ⌘ droite n'arrêtent la dictée » (⌘ droite l'arrêtait).
`annuler-l-attente.fermeture` passait sur l'ébauche (attente jamais commencée, donc ⌘ droite basculait) : son rouge a été vu sur le code fini privé de la seule annulation (`left: 0, right: 1`), comme `perte-du-premier-plan` et `rouverte-a-jour` (`left: … Waiting, notice: Some(Refused(TypesText)) …`). Le test sans étiquette `a_cancel_outside_of_a_wait_shows_nothing_and_changes_nothing` passait aussi (comportement attendu de l'ébauche).

Tri des langues sans les accents (décision de la session principale) : commit à part `6765196` (« fix(application): sort the dictation languages without regard to accents »). Rouge vu avant le code : `left: ["Deutsch (Deutschland)", "English (United States)", "Italiano (Italia)", "Íslenska (Ísland)", "Čeština (Česko)"], right: ["Čeština (Česko)", "Deutsch (Deutschland)", "English (United States)", "Íslenska (Ísland)", "Italiano (Italia)"]`. Clé de tri : minuscules, puis lettre accentuée de l'alphabet latin remplacée par sa lettre de base (table dans `adjust_settings.rs`) ; les autres écritures (grec, cyrillique…) gardent leur ordre de points de code, après le latin. Mutation de ce commit : 4 mutants, 3 détectés, 1 non compilable, aucun survivant.

Mutation des lignes changées (`cargo mutants --package domain --package application --in-diff`, diff de `crates/application/src` du commit `20310aa`) : 29 mutants, 15 détectés, 8 non compilables, 4 en dépassement de temps (comptés détectés : sans transmission de l'arrêt du clavier, la boucle attend sa file pour toujours ; le dépassement de 20 s de `cargo mutants` les arrête), 2 survivants (les deux `Debug` écrits à la main, `ShortcutChoice` et `WatchShortcut`), tués par le test ajouté `the_watch_prints_its_shortcut_and_its_mode_but_not_its_ports` (second passage : 2 détectés).

Couverture mesurée par la barrière (`cargo llvm-cov nextest --branch`) : code métier lignes 98,7 %, branches 95,9 % ; reste lignes 96,8 %, branches 88,3 %.

Écarts signalés :
- Écoute du clavier et file unique : le port `KeyboardEvents` est inchangé (il rend toujours un canal). À chaque démarrage, `WatchShortcut` lance un fil court qui transmet ce canal dans la file du raccourci (`ShortcutRequests::keyboard`), arrêt compris ; un canal fermé sans arrêt y pose un arrêt. Raison : l'adaptateur `SwiftKeyboard`, les tests de niveau 3 et la dictée ne changent pas. Les tests posent leurs signaux par le même chemin (`ScriptedKeyboard`), dans l'ordre exact du script.
- `WatchShortcut::new(shortcut, …)` reste, sans Réglages (application actuelle, tests de la dictée et du Mac) ; `WatchShortcut::choosing(ShortcutChoice, …)` part de `AdjustSettings::effective_shortcut()`. L'assemblage (`app::main`) passe à `choosing` à l'étape 11. Sans Réglages reliés, aucune demande n'arrive (personne d'autre ne tient l'envoyeur) ; si une arrivait, elle serait sans effet.
- `AdjustSettings::closed` n'est pas créé : la fermeture n'a rien à faire dans les réglages ; son seul effet, annuler l'attente, passe par le point d'entrée du plan (`ShortcutRequests::cancel_capture()`, « fermeture » dans « Choisir le raccourci de dictée »). L'étape 10 relie la fermeture de la fenêtre à `cancel_capture`. À reporter dans le plan (liste des méthodes d'`AdjustSettings`, étape 10 « `AdjustSettings::closed` appelé »).
- Le contrôle « Raccourci » au repos après un choix est montré par `AdjustSettings::shortcut_chosen` (comme le plan le dit) ; l'attente, les refus et l'annulation sont montrés par `WatchShortcut`. Les deux appels partent du fil du raccourci, dans l'ordre. Un enregistrement impossible du raccourci passe par `ShortcutControlView.notice = Some(SaveFailed)`, jamais par `show_save_failed(Shortcut)`.
- Hypothèses de détail (doute, à reporter par le QA s'il le juge utile) : une annulation hors de l'attente ne montre rien (un message d'enregistrement impossible reste) ; le même raccourci choisi une seconde fois n'écrit rien et montre le contrôle sans message ; une nouvelle demande d'attente pendant l'attente la recommence (nouvelle heure de début, catalogue de macOS relu) ; le détecteur du raccourci oublie une pression vue au début de l'attente ; après l'abandon de l'écoute du clavier (trois relances en une minute), les demandes des Réglages ne sont plus traitées.
- Emplacement : `pendant-la-dictee` est dans `crates/application/tests/dicter/raccourci.rs` et non `surveiller/choisir.rs`, pour réutiliser le banc d'essai de `Dictate` ; les faux des réglages (`regler/fakes.rs`) et le clavier écrit d'avance (`surveiller/script.rs`) y sont repris par `#[path]`, avec l'exception `dead_code` écrite (revoir : 2027-03-01).
- Noms nouveaux, à reporter dans l'ontologie : `ShortcutChoice` (ce qu'il faut pour choisir le raccourci : réglages, catalogue de macOS, affichage, file), `WatchShortcut::choosing`, `ShortcutRequests::keyboard`, `AdjustSettings::shortcut_chosen` (déjà au plan).
- `raccourci.choisir.cmd-w-pendant-l-attente` et `.deux-modificateurs-maintenus` (parties 2) et `reglages.appliquer.fichier-verrouille-sous-le-controle-change` (cas « Raccourci ») sont dans la liste de l'étape 5 du plan mais n'avaient pas de ligne dans les tâches : lignes ajoutées.

| Exigence / critère / règle | État | Prouvé par |
|---|---|---|
| raccourci.choisir.pas-de-bascule-pendant-l-attente | ✅ fait (partie 2 ; partie 4 : étape 11) | `choisir::tapping_right_command_while_waiting_for_a_gesture_starts_no_dictation` |
| raccourci.choisir.s-applique-tout-de-suite | ✅ fait (partie 2 ; partie 3 : étape 9) | `choisir::f5_chosen_replaces_right_command_at_once` |
| raccourci.choisir.fin-de-l-attente | ✅ fait (le focus : étape 10) | `choisir::the_wait_ends_with_the_first_gesture_accepted` |
| raccourci.choisir.au-clavier | ✅ fait (partie 2 ; partie 4 : étape 11) | `choisir::space_on_the_control_begins_the_wait_without_being_taken_for_a_gesture` |
| raccourci.choisir.modificateur-maintenu | ✅ fait (partie 2) | `choisir::left_option_held_800_ms_alone_leaves_the_wait_open_without_a_message`, `after_a_modifier_held_alone_the_wait_still_takes_the_next_gesture` |
| raccourci.choisir.deux-modificateurs-maintenus | ✅ fait (partie 2) | `choisir::two_modifiers_held_800_ms_together_leave_the_wait_open_and_f5_then_becomes_the_shortcut` |
| raccourci.choisir.cote-de-la-touche-seule | ✅ fait | `choisir::left_command_chosen_leaves_right_command_without_effect` |
| raccourci.choisir.meme-raccourci | ✅ fait | `choisir::choosing_right_command_again_ends_the_wait_without_a_message` |
| raccourci.choisir.pendant-la-dictee | ✅ fait | `dicter::raccourci::f5_chosen_during_a_dictation_does_not_stop_it_and_the_next_f5_writes_the_text` |
| raccourci.choisir.cmd-w-pendant-l-attente | ✅ fait (partie 2 ; fenêtre restée ouverte : étapes 10 et 11) | `choisir::command_w_while_waiting_becomes_the_shortcut_without_a_message` |
| raccourci.refuser-une-touche-de-texte.reste-en-attente | ✅ fait | `choisir::after_shift_a_is_refused_f5_becomes_the_shortcut_and_the_message_goes` |
| raccourci.refuser-un-geste-hors-des-formes.f13 | ✅ fait (partie 2) | `choisir::f13_is_refused_and_the_wait_goes_on_until_f5` |
| raccourci.refuser-un-geste-hors-des-formes.reste-en-attente | ✅ fait | `choisir::after_two_modifiers_tapped_together_are_refused_f5_becomes_the_shortcut` |
| raccourci.refuser-un-geste-hors-des-formes.message-remplace | ✅ fait | `choisir::a_second_refusal_replaces_the_first_message` |
| raccourci.refuser-un-raccourci-de-macos.spotlight | ✅ fait (partie 2 ; partie 3 : étape 9) | `choisir::command_space_active_in_macos_is_refused` |
| raccourci.refuser-un-raccourci-de-macos.autre-application | ✅ fait | `choisir::a_shortcut_of_another_application_absent_from_the_catalog_is_accepted` |
| raccourci.refuser-un-raccourci-de-macos.reste-en-attente | ✅ fait | `choisir::after_command_space_is_refused_f5_becomes_the_shortcut_and_the_message_goes` |
| raccourci.refuser-un-raccourci-de-macos.desactive-dans-macos | ✅ fait | `choisir::command_space_disabled_in_macos_is_accepted` |
| raccourci.refuser-un-raccourci-de-macos.modificateurs-differents | ✅ fait | `choisir::shift_command_space_is_not_spotlight` |
| raccourci.refuser-un-raccourci-de-macos.catalogue-illisible | ✅ fait | `choisir::an_unreadable_catalog_of_macos_refuses_nothing` |
| raccourci.annuler-l-attente.clic-ailleurs | ✅ fait | `choisir::a_click_elsewhere_ends_the_wait_and_right_command_still_starts_a_dictation` |
| raccourci.annuler-l-attente.second-clic | ✅ fait (partie 2 ; partie 4 : étape 11) | `choisir::a_second_click_ends_the_wait_and_right_command_still_starts_a_dictation` |
| raccourci.annuler-l-attente.fermeture | ✅ fait (partie 2 ; partie 4 : étape 11) | `choisir::closing_the_settings_ends_the_wait_and_they_reopen_at_rest` |
| raccourci.annuler-l-attente.perte-du-premier-plan | ✅ fait (partie 2 ; partie 4 : étape 11) | `choisir::another_application_in_front_ends_the_wait` |
| raccourci.retablir.deja-par-defaut | ✅ fait (partie 2) | `choisir::restoring_when_already_by_default_keeps_right_command_without_a_message` |
| raccourci.retablir.pendant-l-attente | ✅ fait | `choisir::restoring_while_waiting_ends_the_wait_with_right_command` |
| raccourci.retablir.efface-le-message | ✅ fait | `choisir::restoring_after_a_refusal_removes_the_message` |
| raccourci.retablir.s-applique-et-se-garde | ✅ fait (partie 2 ; fichier : étape 8) | `choisir::restoring_applies_at_once_and_is_kept_after_a_relaunch` |
| reglages.ouvrir-une-seule-fenetre.rouverte-a-jour | ✅ fait | `choisir::the_settings_reopened_after_a_refusal_show_the_shortcut_at_rest_without_a_message` |
| reglages.appliquer.fichier-verrouille-sous-le-controle-change | ✅ fait (cas « Raccourci » ; cas « Micro » : étape 7) | `choisir::f5_chosen_in_a_locked_file_applies_now_with_a_message_under_the_shortcut_only` |
| reglages.choisir-la-langue-de-dictee.ordre-alphabetique | ✅ fait (accents ignorés) | `langue::the_alphabetical_order_ignores_the_accents` |
| règle raccourci.pas-celui-de-macos | ✅ fait (au choix, en plus du chargement) | `choisir::command_space_active_in_macos_is_refused`, `…_disabled_in_macos_is_accepted`, `shift_command_space_is_not_spotlight` |
| règle raccourci.une-pression-une-bascule, tapotement.limite | inchangées (`ShortcutDetector`, `TapDetector`) ; tests existants verts | `surveiller` (tests existants) |

Étape 6 (cas d'usage `SwitchLaunchAtLogin`), faite par le développeur le 07/12/2026. Code : `crates/application/src/launch_at_login.rs` (nouveau : `SwitchLaunchAtLogin::{new, run}`, `LaunchAtLoginRequests::{channel, set, refresh, last_state}`, `LaunchAtLoginQueue`, `LaunchAtLoginRequest::{Set, Refresh}`), `crates/application/src/ports.rs` (`LaunchAtLoginService`, `LaunchAtLoginRefused`, `LaunchAtLoginView`, `LaunchAtLoginNotice::{EnableFailed, DisableFailed}`, `SettingsView::launch_at_login`, `SettingsDisplay::show_launch_at_login`), `crates/application/src/adjust_settings.rs` (`SettingsPorts::launch_at_login` ; `opened` demande `refresh` après avoir montré le contenu ; le contenu montre le dernier état lu). Tests : `crates/application/tests/lancer/` (nouveau : `basculer.rs`, `etat.rs`, banc d'essai `main.rs`, faux `fakes.rs` : `FakeLaunchAtLogin`, `WindowDisplay`) ; faux partagés `crates/application/tests/regler/fakes.rs` (variante `Shown::LaunchAtLogin`, `Mac::launch_at_login`) ; `regler/ouvrir.rs` nomme le nouveau champ de `SettingsView` dans sa déstructuration (aucun champ pour le texte d'essai, inchangé).

Rouge vu : la barrière de commit refuse un test rouge ; test et code sont donc commités ensemble (commit `ba42325`, « feat(application): switch launch at login from the settings, as macOS says it »). Le rouge a été vu avant le code sur une ébauche qui compilait (types et file en place, `run` qui vidait la file sans rien faire, `opened` sans `refresh`, contenu toujours « non inscrit ») : 13 tests sur 13 rouges, chacun pour la bonne raison :
- `activer`, `desactiver`, `echec`, `echec-de-la-desactivation`, `approbation-requise`, `defaut`, `approbation-demandee-a-l-ouverture`, `fichier-sans-effet` : `left: []` (aucun état de la case montré ; attendus `[LaunchAtLoginView { state: On, notice: None }]`, `[… Off, notice: Some(EnableFailed)]`, `[… On, notice: Some(DisableFailed)]`, `[… Off, notice: None }]`) ;
- `message-efface`, `deux-clics-rapides`, `etat-reel` et le test sans étiquette du contenu : « un état de la case est montré » (attente de 5 s au plus, rien n'arrive) ;
- `reponse-tardive` : « le faux service a répondu » (l'inscription n'était jamais demandée).

Mutation des lignes changées (`cargo mutants --package domain --package application --in-diff`, diff de `crates/application/src`, `TMPDIR` dans `tmp/mutants-copie` du dépôt principal) : premier passage 15 mutants, 9 détectés, 5 non compilables, 1 survivant (le `Debug` écrit à la main de `SwitchLaunchAtLogin`), tué par le test ajouté `the_use_case_prints_its_queue_but_not_its_ports` ; second passage : 15 mutants, 10 détectés, 5 non compilables, aucun survivant.

Couverture mesurée (`cargo llvm-cov nextest --branch`, comme la barrière) : code métier lignes 99,4 %, branches 96,5 % (`launch_at_login.rs` : 100 % et 100 %) ; reste lignes 96,8 %, branches 88,3 %.

Écarts signalés :
- `reponse-tardive` : « répond après 5 s » et « horloge de test » sont simulés par une réponse retenue : le faux service n'inscrit qu'une fois libéré par le test, puis le dit (attente de 5 s au plus, sans `sleep`). Le cas d'usage ne lit aucune heure : la durée n'y change rien, seul l'ordre compte (Réglages fermés avant la réponse, rouverts après). La fenêtre fermée est le faux affichage `WindowDisplay`, sans effet quand elle est fermée, comme le contrat du port.
- Dernier état lu : `LaunchAtLoginRequests` et `LaunchAtLoginQueue` partagent le dernier état dit par macOS ; `AdjustSettings::settings_view` le montre sans message. Il vaut « non inscrit » tant que rien n'a été lu. Pour que la première ouverture montre l'état réel avant la réponse de `refresh`, l'assemblage (étape 11) pose un `refresh()` au lancement, sur le fil du lancement (jamais d'appel à macOS sur le fil principal). Rien n'est lu au démarrage du cas d'usage lui-même.
- `AdjustSettings::opened` pose `refresh` après `show_settings`, sous le verrou : l'état relu est toujours montré après le contenu, jamais recouvert par un contenu plus ancien (prouvé par `defaut` : contenu, puis état de la case).
- Refus : une demande refusée par macOS, ou dont l'état relu est contraire à la demande, donne le message ; un refus alors que macOS dit déjà l'état voulu donne aussi le message (« refus ou état final contraire », lu à la lettre dans le plan). Hypothèse de détail, sans critère.
- `SettingsPorts` reçoit `launch_at_login: LaunchAtLoginRequests` (ce n'est pas un port, mais ce dont `opened` a besoin) ; les tests des réglages, du raccourci et de la dictée y mettent une file que personne ne lit (demandes abandonnées volontairement, comme les autres files fermées).
- `fichier-sans-effet` : partie 2 faite ici (aucune source de l'état dans `Settings` ni dans `StoredFields` : un fichier aux bips activés, une ouverture et deux changements des bips ne demandent rien au service et laissent la case décochée). Le champ `"launch_at_login": true` réécrit tel quel est une propriété de l'adaptateur du fichier (partie 3, étape 8).
- Noms nouveaux, à reporter dans l'ontologie : `LaunchAtLoginRefused`, `LaunchAtLoginQueue`, `LaunchAtLoginRequest::{Set, Refresh}`, `LaunchAtLoginRequests::last_state`, `SettingsPorts::launch_at_login` (les autres noms du lancement sont déjà dans « Données » du plan).

| Exigence / critère / règle | État | Prouvé par |
|---|---|---|
| reglages.lancer-a-l-ouverture-de-session.defaut | ✅ fait (partie 2 ; domaine : étape 1) | `etat::without_a_file_and_not_registered_the_box_opens_unchecked_without_any_request` |
| reglages.lancer-a-l-ouverture-de-session.activer | ✅ fait | `basculer::checking_the_box_registers_the_application_with_macos` |
| reglages.lancer-a-l-ouverture-de-session.desactiver | ✅ fait | `basculer::unchecking_the_box_removes_the_registration` |
| reglages.lancer-a-l-ouverture-de-session.echec | ✅ fait | `basculer::a_registration_refused_by_macos_unchecks_the_box_with_the_enable_message` |
| reglages.lancer-a-l-ouverture-de-session.approbation-requise | ✅ fait | `basculer::a_registration_that_ends_waiting_for_approval_is_a_refusal_and_opens_nothing` |
| reglages.lancer-a-l-ouverture-de-session.approbation-demandee-a-l-ouverture | ✅ fait | `etat::approval_asked_by_macos_shows_the_box_unchecked_without_a_message` |
| reglages.lancer-a-l-ouverture-de-session.echec-de-la-desactivation | ✅ fait | `basculer::a_removal_refused_by_macos_checks_the_box_again_with_the_disable_message` |
| reglages.lancer-a-l-ouverture-de-session.message-efface | ✅ fait | `basculer::checking_again_once_macos_accepts_removes_the_message` |
| reglages.lancer-a-l-ouverture-de-session.etat-reel | ✅ fait | `etat::a_registration_removed_in_the_system_settings_shows_unchecked_at_the_next_opening` |
| reglages.lancer-a-l-ouverture-de-session.fichier-sans-effet | ✅ fait (partie 2 ; fichier : étape 8) | `etat::the_settings_file_never_says_whether_the_application_launches_at_login` |
| reglages.lancer-a-l-ouverture-de-session.reponse-tardive | ✅ fait (réponse retenue, voir les écarts) | `basculer::an_answer_arriving_while_the_settings_are_closed_shows_at_the_next_opening` |
| reglages.lancer-a-l-ouverture-de-session.deux-clics-rapides | ✅ fait | `basculer::checking_then_unchecking_quickly_registers_then_removes_and_shows_only_the_end` |
| Contenu des Réglages : dernier état lu, sans message | ✅ fait (sans étiquette) | `etat::the_content_of_the_settings_shows_the_last_state_said_by_macos` |

Étape 7 (cas d'usage `Dictate` : réglages en vigueur), faite par le développeur le 07/12/2026. Code : `crates/application/src/dictate.rs` (`DictationPorts::settings` devient `Arc<AdjustSettings>`, `DictationPorts::microphones` retiré ; langue et micro lus une fois par `next_dictation` quand une demande démarre une dictée, langue passée au domaine et reprise de `Effect::StartEngine` pour le moteur de dictée, toujours `Some` ; bips lus par `beeps()` au moment de chaque bip ; `Effect::OpenWelcome` → `DictationDisplay::open_welcome` ; les trois adaptations « Provisoire » retirées), `crates/application/src/adjust_settings.rs` (`NextDictation`, `next_dictation`, `open_welcome`, `SettingsPorts::dictation` ; catalogue des langues lu au chargement sur un fil à part, une lecture à la fois sous un verrou propre, pris avant celui des réglages ; une dictée qui démarre avant la fin de cette lecture l'attend sans relire ; les Réglages ouverts relisent toujours), `crates/application/src/launch_at_login.rs` (décision de la session principale, commit à part). Assemblage provisoire : `crates/app/src/main.rs` charge `AdjustSettings` (voir les écarts). Tests : `crates/application/tests/dicter/reglages.rs` (nouveau), `crates/application/tests/regler/prochaine_dictee.rs` (nouveau), `crates/application/tests/lancer/basculer.rs` (deux tests) ; banc d'essai de la dictée repris sur le faux Mac des réglages (`dicter/support.rs` : `Rig::on(Mac)`, champs `settings` et `mac` ; `dicter/fakes.rs` : `FakeSettings` et `FakeCatalog` retirés, remplacés par les faux de `regler/fakes.rs`, qui gagnent un compteur de lectures des micros et des langues, une lecture retenue du catalogue des langues, et `Mac::dictation`) ; tests existants adaptés sans changer leur attendu (`dicter/demarrer.rs`, `bips.rs`, `boucle.rs`, `menu.rs`, `raccourci.rs` ; `infrastructure/tests/moteur`, `infrastructure/tests/mac/assemblee.rs`).

Rouge vu :
- Décision « refus de macOS mais état déjà voulu » (commit du test et du correctif `1ba2e0a`, la barrière refusant un test rouge) : les deux tests nouveaux vus rouges avant le correctif, `left: [LaunchAtLoginView { state: On, notice: Some(EnableFailed) }]`, `right: [… notice: None }]`, et de même `Some(DisableFailed)` pour le retrait.
- Étape 7 (commit `67c0e9e`, test et code ensemble pour la même raison) : rouge vu sur une ébauche qui compilait (ports en place ; `Dictate` lisant les bips une seule fois à sa construction, passant toujours `en-US`, aucun micro, ignorant `OpenWelcome` ; `next_dictation` rendant `en-US` sans micro, aucune lecture au lancement ; `open_welcome` sans effet) : 33 tests rouges dont, pour les critères de l'étape :
  - `tout-de-suite`, `fichier-verrouille` (bip) : `left: [], right: [Start]` ; `bips-pendant-la-dictee` : `left: [], right: [End]` ;
  - `choix-plus-transcrit` : `left: Some(DictationLanguage("en-US")), right: Some(DictationLanguage("fr-FR"))` ;
  - `choisi-branche`, `rebranche`, `change-pendant-la-dictee`, `debranche-pendant-la-dictee`, `fichier-verrouille-sous-le-controle-change` (« Micro ») : `left: None, right: Some(MicrophoneId("micro-usb-1"))` ; `noms-identiques` : `right: Some(MicrophoneId("micro-usb-2"))` ;
  - `rouvrir-l-accueil.bouton`, `.pendant-la-dictee` : `left: 0, right: 1` ;
  - `prochaine_dictee` (lecture au lancement, langues gardées, micros lus seulement si choisis) : `left: DictationLanguage("en-US"), right: DictationLanguage("fr-FR")` et `left: None, right: Some(…)`.
  - Pas de rouge possible contre cette ébauche : `choisi-debranche` (moteur) et `retour-au-micro-de-macos` (moteur) attendent « aucun micro », ce que l'ébauche donnait déjà ; leur partie affichage était déjà prouvée à l'étape 4. `transmise-au-moteur` passait sur l'ébauche, parce que la langue choisie (`en-US`) est aussi la langue de repli ; son assertion « sans choix : la langue du Mac `fr-FR` » a été ajoutée ensuite, sans nouveau passage sur l'ébauche ; le même chemin est vu rouge par `demarrer::the_dictation_language_of_the_settings_is_given_to_the_engine` (`left: en-US, right: de-DE`).

Mutation des lignes changées (diff de `crates/application/src` et `crates/domain/src` depuis `b1f9c3d`, `TMPDIR` dans `tmp/mutants-copie` du dépôt principal, `--test-tool nextest`) : 15 mutants, 11 détectés, 4 non compilables, aucun survivant.

Couverture mesurée (`cargo llvm-cov nextest --branch`, comme la barrière) : code métier lignes 99,4 %, branches 95,6 % ; reste lignes 96,8 %, branches 88,3 %. `adjust_settings.rs` : lignes 99,6 %, branches 87,5 % (non couverts : « Ouvrir l'accueil » quand la file de la dictée est déjà fermée, qui n'a rien d'observable ; lecture au lancement trouvée déjà faite, dont l'ordre dépend des fils).

Écarts signalés :
- `DictationRequests::open_welcome` n'est pas ajouté : `AdjustSettings` pose « Ouvrir l'accueil » par un `Feedback` (`SettingsPorts::dictation`), lien faible vers la file de la dictée. Un `DictationRequests` gardé par `AdjustSettings`, lui-même gardé par `Dictate`, tiendrait la file ouverte pour toujours (le fil de la dictée ne finirait plus quand la file se ferme, `boucle::the_dictation_thread_runs_until_the_queue_closes`). Même chemin que prévu : file de la dictée → `Request::OpenWelcome` → `Effect::OpenWelcome`.
- Une demande qui ne démarre pas de dictée passe au domaine une langue jamais lue (`en-US`) : `Dictation::request` exige une langue à chaque demande, et lire `next_dictation` pour un arrêt ou « Réglages… » lancerait le catalogue des micros pour rien.
- Le micro est lu au démarrage avec la langue et gardé par `Dictate` jusqu'au lancement du moteur de dictée, dans le même pas ; le domaine ne le porte pas (le plan ne le demande pas).
- `next_dictation` ne garde pas la liste des micros qu'il lit : le contenu des Réglages garde celle de la dernière ouverture (la liste est relue à chaque ouverture, `liste-relue-a-l-ouverture`).
- Assemblage provisoire (`crates/app/src/main.rs`, avec commentaires « Provisoire ») jusqu'aux étapes 9 à 11 : catalogue des langues = langues préférées du Mac (comme `vox-moteur` sans langue donnée), catalogue des raccourcis de macOS non lu, affichage des Réglages sans fenêtre, file du lancement à l'ouverture de session que personne ne lit, fichier `DefaultSettings`. Conséquence à surveiller au niveau 4 : une application d'essai lancée avec `-AppleLanguages (it-IT)` dicte désormais en `it-IT`. Le test de niveau 3 `assemblee.rs` fixe le français (voix `say -v Thomas`).
- `SettingsPorts::dictation`, `NextDictation`, `AdjustSettings::{next_dictation, open_welcome}` : noms à reporter dans l'ontologie (`NextDictation` et les deux méthodes sont déjà dans « Données » du plan ; `SettingsPorts::dictation` est nouveau).

| Exigence / critère / règle | État | Prouvé par |
|---|---|---|
| reglages.appliquer.tout-de-suite | ✅ fait | `reglages::beeps_turned_on_in_the_settings_beep_at_the_next_listening_without_a_relaunch` |
| reglages.appliquer.bips-pendant-la-dictee | ✅ fait | `reglages::beeps_turned_on_during_a_dictation_play_the_end_beep` |
| reglages.appliquer.fichier-verrouille | ✅ fait (partie 2 complète, avec le bip ; partie 3 : étape 8) | `reglages::beeps_turned_on_in_a_locked_file_beep_at_once_but_are_off_after_a_relaunch` |
| reglages.appliquer.fichier-verrouille-sous-le-controle-change | ✅ fait (cas « Micro » ; cas « Raccourci » : étape 5) | `reglages::usb_chosen_in_a_locked_file_serves_the_next_dictation_with_a_message_under_the_microphone_only` |
| reglages.choisir-la-langue-de-dictee.transmise-au-moteur | ✅ fait | `reglages::the_dictation_language_chosen_in_the_settings_is_given_to_the_engine` |
| reglages.choisir-la-langue-de-dictee.choix-plus-transcrit | ✅ fait | `reglages::a_saved_language_macos_no_longer_transcribes_gives_the_mac_language_and_keeps_the_file` |
| reglages.choisir-le-micro.choisi-debranche | ✅ fait (moteur ; affichage : étape 4) | `reglages::a_chosen_microphone_unplugged_is_shown_unplugged_and_no_microphone_goes_to_the_engine` |
| reglages.choisir-le-micro.choisi-branche | ✅ fait | `reglages::a_chosen_microphone_plugged_is_given_to_the_engine` |
| reglages.choisir-le-micro.noms-identiques | ✅ fait (moteur ; affichage : étape 4) | `reglages::the_second_of_two_microphones_of_the_same_name_is_given_to_the_engine` |
| reglages.choisir-le-micro.rebranche | ✅ fait (moteur ; affichage : étape 4) | `reglages::a_chosen_microphone_plugged_again_is_shown_and_given_to_the_engine` |
| reglages.choisir-le-micro.debranche-pendant-la-dictee | ✅ fait | `reglages::a_microphone_unplugged_during_a_dictation_writes_the_text_and_the_next_dictation_opens_none` |
| reglages.choisir-le-micro.change-pendant-la-dictee | ✅ fait | `reglages::a_microphone_chosen_during_a_dictation_serves_only_the_next_one` |
| reglages.choisir-le-micro.retour-au-micro-de-macos | ✅ fait (moteur ; affichage : étape 4 ; fichier : étape 8) | `reglages::going_back_to_the_mac_microphone_opens_none_after_a_relaunch_while_usb_is_plugged` |
| reglages.rouvrir-l-accueil.bouton | ✅ fait | `reglages::open_the_welcome_in_the_settings_opens_the_welcome` |
| reglages.rouvrir-l-accueil.pendant-la-dictee | ✅ fait | `reglages::open_the_welcome_during_a_dictation_asks_once_and_the_dictation_keeps_listening` |
| règle langue-de-dictee.fixe-pendant-la-dictee | ✅ appliquée (domaine, étape 3) ; `Dictate` passe au moteur la langue de `Effect::StartEngine` | `dictee/langue.rs` (étape 3), `reglages::the_dictation_language_chosen_in_the_settings_is_given_to_the_engine` |
| Langues lues au lancement sur un fil à part, attendues par une dictée qui démarre avant | ✅ fait (sans étiquette) | `prochaine_dictee::a_dictation_starting_before_the_languages_are_read_waits_for_the_launch_reading`, `…_serve_every_dictation_until_the_settings_open` |
| Micros lus seulement si un micro est choisi | ✅ fait (sans étiquette) | `prochaine_dictee::the_microphones_are_read_only_when_one_is_chosen`, `demarrer::the_mac_default_microphone_does_not_ask_the_catalog` |
| Refus de macOS alors que l'état relu est déjà celui voulu : aucun message (décision de la session principale) | ✅ fait (sans étiquette) | `basculer::a_registration_refused_while_macos_already_says_registered_shows_checked_without_a_message`, `…_removal_refused_while_macos_already_says_not_registered_…` |

Étape 8 (adaptateur : fichier des réglages), faite par le développeur le 07/12/2026. Code : `crates/infrastructure/src/settings_file.rs` (nouveau : `JsonSettingsFile` avec `user`, `under_home`, `in_dir`, `with_steps`, `path` ; `parse_settings` ; `FileSteps`, `SystemFileSteps` ; `SETTINGS_FILE_NAME`), `crates/infrastructure/src/system_clock.rs` (`SystemClock::local_now` par `/bin/date +%Y%m%d%H%M%S`, attente maximale 2 s ; `local_time_from`, `parse_local_date_time`), `default_settings.rs` supprimé avec son test (`tests/assemblage/reglages.rs`), le comportement qu'il protégeait (aucun fichier) n'existant plus ; `crates/app/src/main.rs` prend `JsonSettingsFile::user()` (le commentaire « Provisoire » ne garde que la fenêtre et le fil du lancement) ; `tests/mac/assemblee.rs` prend un fichier absent dans `tmp/tests-assemblee/` du projet. Tests : `crates/infrastructure/tests/reglages/` (`lecture.rs`, `mise_de_cote.rs`, `enregistrer.rs`, `horloge.rs`, aides `support.rs` : dossier neuf par test dans `tmp/tests-reglages/`, droits rendus et dossier retiré à la fin ; `Mac::launch` = `AdjustSettings` réel sur un `JsonSettingsFile` neuf, faux catalogues ; `StopAfter` = opérations réelles arrêtées net après n opérations, l'écriture en cours n'en laissant que la moitié). Ils tournent dans la barrière (aucune autorisation du Mac). Commit `6e70689` (test et code ensemble, la barrière refusant un test rouge), puis le commit de ce bilan (survivants de mutation traités).

Rouge vu (ébauche qui compilait : `read` rendant toujours « aucun fichier », `write` et `set_aside` toujours refusés, `parse_settings` rendant toujours « illisible », `local_now` et ses aides rendant toujours `None`), sortie relevée dans `tmp/rouge-etape8.txt` : 36 tests rouges sur 48, dont :
- `relance`, `changements-rapproches`, `modification-externe` : `left: Off, right: On` ; `modification-externe-puis-changement` : `left: DictationLanguage("fr-FR"), right: DictationLanguage("en-US")` ; `premier-enregistrement` : `assertion failed: dir.join(SETTINGS_FILE_NAME).is_file()` ;
- `enregistrement-entier`, `champ-inconnu-garde`, `fichier-sans-effet` : `arrêt après 0 | left: Missing, right: Kept` ;
- `abime`, `vide`, `tronque`, `encodage-invalide`, `trop-gros` (sur disque), `mise-de-cote-impossible` : `left: Missing, right: SetAside` ; `taille-limite` : sans disque `left: Unreadable, right: Readable(StoredFields { beeps: Some(Bool(true)), … })`, sur disque `left: Missing, right: Kept` ; `valeur-invalide` : `left: Off, right: On` ; `lecture-refusee` : `left: Missing, right: Untouchable` ;
- `mis-de-cote-intact` : `fichier mis de côté: … NotFound` ; `deux-fois` : `left: None, right: Some(SetAsideName("reglages.illisible-20261208-091500"))` ; `meme-seconde` : `left: None, right: Some("reglages.illisible-20261207-140305-2")` ; `arret-brutal-pendant-la-mise-de-cote` : `["settings.json"]` (contenu jamais mis de côté) ;
- `garde-apres-relance`, `retablir.s-applique-et-se-garde` : `left: Tap(… Command, Right …), right: FunctionKey(5)` ; `choix-plus-transcrit-garde` : `left: DictationLanguage("fr-FR"), right: DictationLanguage("it-IT")` ; `retour-au-micro-de-macos` : `left: None, right: Some(MicrophoneId("micro-usb-1"))` (le micro choisi n'était même pas lu) ;
- sans étiquette : forme des champs lus et écrits, emplacement sous le dossier de l'utilisateur, sans dossier de l'utilisateur, dossier à la place du fichier, 99 noms, heure locale lue et texte de `/bin/date` : rouges.
- Pas de rouge possible contre cette ébauche (attendu « rien d'écrit », « illisible » ou « aucune heure », ce qu'elle donnait déjà) : `fichier-verrouille` (partie 3), `refuser-une-touche-de-texte.non-garde`, `essai-jamais-enregistre` (partie 3), `valeurs-par-defaut` (partie 3) ; classement sans disque de `vide`, `tronque`, `abime`, `pas-un-objet`, `encodage-invalide` ; heure locale d'un programme absent, d'une autre réponse, d'un programme muet. Chacun vérifie aussi ce qui reste vrai après le code (fichier inchangé octet pour octet, droits, aucun fichier mis de côté).

Mutation des fichiers modifiés (`settings_file.rs`, `system_clock.rs`, `--test-package infrastructure`, `TMPDIR` dans `tmp/mutants-copie` du dépôt principal, `--test-tool nextest`) : 61 mutants, 46 détectés, 13 non compilables, 2 survivants, traités :
- `Debug` de `JsonSettingsFile` remplacé par `Ok(())` : test ajouté (`enregistrer::the_file_shows_its_folder_for_debugging`) ; repassé : détecté.
- Garde « nom absent » de la mise de côté remplacée par `true` : mutant équivalent (un nom qui ne peut pas être vérifié, dossier sans droit de parcours, ne peut pas non plus recevoir le renommage) ; la garde est retirée, le code tente le renommage dès que le nom n'est pas vu, avec ce motif en commentaire ; repassé : non compilable. Aucun code métier changé : pas de mutation du domaine ni des cas d'usage.

Couverture mesurée (barrière, `cargo llvm-cov nextest --branch`) : code métier lignes 99,4 %, branches 96,1 % ; reste lignes 97,2 %, branches 89,6 % (lignes 96,8 % et branches 88,3 % à l’étape 7).

Écarts et décisions de détail :
- Mise de côté sans écrasement : macOS n'offre pas de renommage exclusif dans la bibliothèque standard ; le nom est vérifié puis le fichier renommé. Seule l'application écrit des noms `reglages.illisible-…`, une fois par lancement, sous le verrou d'`AdjustSettings` : pas de course. Un lien dur puis un retrait aurait laissé le contenu sous deux noms après un arrêt brutal (`arret-brutal-pendant-la-mise-de-cote`).
- Sans dossier de l'utilisateur (`HOME` absent), le fichier se lit comme « lecture refusée » : valeurs par défaut, jamais écrit, message « Impossible d'enregistrer les réglages. » à chaque changement. Un chemin à la place du fichier qui est un dossier, ou une lecture qui échoue après l'ouverture, se classe de même (`Inaccessible`).
- Lecture d'un micro : un objet avec `id` et `name` textes est un micro, même avec d'autres clés (perdues à la réécriture) ; toute autre forme est `Other`.
- Fichier écrit en JSON indenté, clés par ordre alphabétique, fin de ligne finale.
- `essai-jamais-enregistre` (partie 3 fichier) : prouvé ici sans fenêtre ; la partie fenêtre (champ vide à la réouverture) reste à l'étape 10.
- `raccourci.refuser-une-touche-de-texte.non-garde` : le refus de Maj+A est décidé par le domaine avant tout enregistrement ; le test de niveau 3 vérifie le refus, puis la relance (« ⌘ droite ») et le fichier inchangé octet pour octet.
- Noms nouveaux, à reporter dans l'ontologie : `FileSteps`, `SystemFileSteps`, `SETTINGS_FILE_NAME`, `JsonSettingsFile::{user, under_home, in_dir, with_steps, path}`, `local_time_from`, `parse_local_date_time`. `DefaultSettings` disparaît du code.

| Exigence / critère / règle | État | Prouvé par |
|---|---|---|
| reglages.appliquer.relance | ✅ fait | `enregistrer::beeps_turned_on_are_still_on_after_a_relaunch` |
| reglages.appliquer.valeurs-par-defaut | ✅ fait (partie 3) | `lecture::without_a_file_the_defaults_apply_and_nothing_is_written_or_set_aside` |
| reglages.appliquer.enregistrement-entier | ✅ fait | `enregistrer::a_crash_at_any_step_of_a_save_leaves_a_whole_readable_file` |
| reglages.appliquer.premier-enregistrement | ✅ fait | `enregistrer::the_first_save_creates_the_folder_and_the_file` |
| reglages.appliquer.changements-rapproches | ✅ fait | `enregistrer::two_changes_made_together_are_both_kept` |
| reglages.appliquer.fichier-verrouille | ✅ fait (partie 3) | `enregistrer::a_read_only_file_and_folder_keep_their_bytes_and_the_beeps_are_off_after_a_relaunch` |
| reglages.appliquer.modification-externe | ✅ fait | `enregistrer::the_file_written_by_another_program_is_read_only_at_the_next_launch` |
| reglages.appliquer.modification-externe-puis-changement | ✅ fait | `enregistrer::the_last_save_of_the_application_wins_over_the_other_program` |
| reglages.appliquer.champ-inconnu-garde | ✅ fait (partie 3) | `enregistrer::an_unknown_field_is_written_back_as_it_was` |
| reglages.lire-un-fichier-illisible.abime | ✅ fait (classement et partie 3) | `lecture::a_file_that_is_not_json_is_unreadable`, `lecture::a_damaged_file_is_set_aside_under_the_launch_time_with_its_content` |
| reglages.lire-un-fichier-illisible.vide | ✅ fait (classement et partie 3) | `lecture::an_empty_file_is_unreadable`, `lecture::an_empty_file_is_set_aside_and_not_rewritten` |
| reglages.lire-un-fichier-illisible.tronque | ✅ fait (classement et partie 3) | `lecture::a_truncated_file_is_unreadable`, `lecture::a_truncated_file_is_set_aside_and_the_beeps_are_off` |
| reglages.lire-un-fichier-illisible.pas-un-objet | ✅ fait (classement) | `lecture::valid_json_that_is_not_an_object_is_unreadable` |
| reglages.lire-un-fichier-illisible.mis-de-cote-intact | ✅ fait | `mise_de_cote::the_set_aside_file_keeps_its_bytes_when_the_beeps_are_turned_on` |
| reglages.lire-un-fichier-illisible.deux-fois | ✅ fait | `mise_de_cote::two_unreadable_files_found_on_two_days_are_kept_side_by_side` |
| reglages.lire-un-fichier-illisible.valeur-invalide | ✅ fait (partie 3) | `lecture::a_refused_shortcut_in_the_file_gives_the_default_shortcut_and_keeps_the_other_values` |
| reglages.lire-un-fichier-illisible.encodage-invalide | ✅ fait (classement et partie 3) | `lecture::bytes_that_are_not_utf8_are_unreadable`, `lecture::a_file_that_is_not_utf8_is_set_aside_with_its_bytes` |
| reglages.lire-un-fichier-illisible.trop-gros | ✅ fait (partie fichier ; icône en 2 s : étape 11) | `lecture::a_file_of_two_megabytes_is_set_aside_and_not_rewritten` |
| reglages.lire-un-fichier-illisible.taille-limite | ✅ fait | `lecture::a_file_of_exactly_the_limit_is_read_and_one_byte_more_is_unreadable`, `lecture::on_disk_a_file_of_the_limit_is_kept_and_one_byte_more_is_set_aside` |
| reglages.lire-un-fichier-illisible.meme-seconde | ✅ fait | `mise_de_cote::a_set_aside_name_already_taken_in_the_same_second_gets_a_number` |
| reglages.lire-un-fichier-illisible.mise-de-cote-impossible | ✅ fait | `mise_de_cote::an_unreadable_file_in_a_read_only_folder_stays_and_is_never_rewritten` |
| reglages.lire-un-fichier-illisible.lecture-refusee | ✅ fait | `lecture::a_file_the_application_may_not_read_is_never_touched` |
| reglages.lire-un-fichier-illisible.arret-brutal-pendant-la-mise-de-cote | ✅ fait | `mise_de_cote::a_crash_at_any_step_of_the_set_aside_neither_loses_nor_duplicates_the_content` |
| raccourci.choisir.garde-apres-relance | ✅ fait | `enregistrer::the_f5_shortcut_is_still_f5_after_a_relaunch` |
| raccourci.refuser-une-touche-de-texte.non-garde | ✅ fait | `enregistrer::a_refused_shift_a_is_not_kept_after_a_relaunch` |
| raccourci.retablir.s-applique-et-se-garde | ✅ fait (partie 3) | `enregistrer::the_restored_default_shortcut_is_kept_after_a_relaunch` |
| reglages.choisir-la-langue-de-dictee.choix-plus-transcrit-garde | ✅ fait (partie 3) | `enregistrer::a_language_macos_no_longer_transcribes_stays_in_the_file_and_serves_again_later` |
| reglages.choisir-le-micro.retour-au-micro-de-macos | ✅ fait (partie 3) | `enregistrer::going_back_to_the_mac_microphone_is_kept_while_usb_is_plugged` |
| reglages.recevoir-la-dictee.essai-jamais-enregistre | ✅ fait (partie 3 fichier ; fenêtre : étape 10) | `enregistrer::opening_closing_and_reopening_the_settings_leave_the_file_byte_for_byte` |
| reglages.lancer-a-l-ouverture-de-session.fichier-sans-effet | ✅ fait (partie 3 ; partie 2 : étape 6) | `enregistrer::the_launch_at_login_field_of_the_file_is_written_back_as_it_was` |
| règle reglages.illisibles-mis-de-cote | ✅ exécutée par l'adaptateur (renommage sans écrasement, jamais de réécriture) ; décidée par le domaine et le cas d'usage | `lecture.rs`, `mise_de_cote.rs` |
| Heure locale (`SystemClock::local_now`) | ✅ fait (sans étiquette) | `horloge::the_local_time_of_the_mac_is_read`, `…_the_text_of_date_is_read_digit_by_digit`, `…_a_text_that_is_not_a_local_time_gives_none`, `…_a_missing_program_…`, `…_answers_something_else_…`, `…_a_silent_program_is_given_up_after_the_wait` |
| Forme du fichier, emplacement, dossier de l'utilisateur absent, dossier à la place du fichier, 99 noms | ✅ fait (sans étiquette) | `lecture::every_known_field_is_read_by_the_form_of_its_value`, `…_a_value_of_another_form_…`, `…_a_settings_path_that_is_a_folder_is_untouchable`, `enregistrer::every_choice_is_written_under_its_name_and_no_choice_is_absent`, `…_the_user_file_is_in_the_application_support_folder_of_the_home`, `…_without_a_home_the_file_cannot_be_read_nor_written`, `mise_de_cote::the_last_of_the_ninety_nine_names_is_tried_and_none_after_it` |

Étape 9 (adaptateurs Swift : langues, micros, raccourcis de macOS, frappe marquée), faite par le développeur le 07/12/2026. Code : `crates/domain/src/keyboard.rs` (`SYNTHETIC_KEY_TAG`, « VOXC » en ASCII) ; `crates/infrastructure/swift/vox-clavier.swift` (option `--tag <n>` : chaque événement tapé porte `n` dans `eventSourceUserData`, l'écoute tait les événements qui le portent ; commande `system-shortcuts` d'après `CopySymbolicHotKeys` ; argument illisible ou commande inconnue : code 2, rien d'écrit) ; `crates/infrastructure/swift/vox-moteur.swift` (commande `languages`) ; `crates/infrastructure/src/keyboard/swift_keyboard.rs` (`vox_clavier()` passe la marque, `tag_arguments`) ; `crates/infrastructure/src/keyboard/swift_system_shortcuts.rs` (nouveau, `SwiftSystemShortcutCatalog`) ; `crates/infrastructure/src/keyboard/contract.rs` (`SystemShortcutsMessage`, `SystemShortcutFields`, `ShortcutFlag`) et `translate.rs` (`parse_system_shortcuts`) ; `crates/infrastructure/src/engine/swift_languages.rs` (nouveau, `SwiftLanguageCatalog`) et `contract.rs` (`LanguagesReply`, `LanguageEntry`, `parse_languages`) ; `crates/infrastructure/src/programs.rs` (`first_line_of`, réponse d'une ligne d'un programme court, reprise de `SwiftMicrophoneCatalog`, qui l'emploie désormais) ; `crates/app/src/main.rs` (catalogue des langues et catalogue des raccourcis de macOS branchés ; les deux adaptations « Provisoire » de l'étape 7 qui les remplaçaient sont retirées). Appuis de test : `swift/tests/vox-releve-macos.swift` (nouveau, construit par `build.rs`, `VOX_RELEVE_MACOS` : langues de `SpeechTranscriber.supportedLocales` et appareil d'entrée par défaut, lus auprès de macOS par le test) ; `swift/tests/cible.swift` relève la marque de chaque frappe reçue (`marques`). Commits `0e85859` (marque), `402700f` (langues), `1e0fc1d` (raccourcis de macOS, tests de niveau 3), puis ce bilan.

Rouge vu (test et code dans le même commit, la barrière refusant un test rouge) :
- Marque, sans autorisation (`tests/clavier/marque.rs`), sur l'ancien `vox-clavier` et l'ancien `vox_clavier()` remis le temps du passage : `an_illegible_tag_or_an_unknown_command_stops_vox_clavier_before_listening` : `arguments ["--tag", "abc"] | left: Some(0), right: Some(2)` (l'ancien programme ignorait l'argument et installait l'écoute) ; `vox_clavier_reads_the_tag_option_before_its_command` : sortie `""` (l'ancien programme prenait `--tag` pour une écoute) ; `the_keyboard_of_the_application_gives_vox_clavier_the_mark` : `SwiftKeyboard { … args: [] … }`. Puis, sur le nouveau programme sans refus des commandes inconnues : `arguments ["ecouter"] | left: Some(0), right: Some(2)`.
- Langues (`tests/moteur/langues.rs`, ébauche de `SwiftLanguageCatalog` qui ne lisait rien ; sortie relevée dans `tmp/rouge-etape9-langues.txt`) : `catalogue-de-macos` : `left: [], right: ["de-AT", "de-CH", "de-DE", "en-AU", … "zh-TW"]` (30 langues) ; réponse lue : `left: [], right: [… "Français (France)" …, … "English (United States)" …]` ; accents, émoji et 80 caractères : `left: [], right: [… "Português (Brasil) 🇧🇷" …, … "ÑÑÑ…" …]`.
- Raccourcis de macOS (`tests/clavier/raccourcis_de_macos.rs`, ébauche qui rendait toujours `CatalogUnavailable` ; `tmp/rouge-etape9-raccourcis.txt`) : 5 tests rouges, `left: Err(CatalogUnavailable)`, `right: Ok([SystemShortcut { key: Named(Space), modifiers: Modifiers(1), enabled: true }, …])`, et de même pour la liste vide, le raccourci sans touche et le vrai programme. Pas de rouge possible contre cette ébauche : programme absent, muet, réponse illisible, échec dit par le programme (attendu `CatalogUnavailable`, ce qu'elle donnait déjà).
- Niveau 3 (`#[ignore = "mac: …"]`, `tests/mac/`), lancés une fois :
  - `micro::the_engine_opens_the_microphone_given_by_its_identifier_and_says_so` et `micro::without_an_identifier_the_engine_opens_the_microphone_of_macos_and_says_which` : verts, lancés directement (l'autorisation du micro est déjà donnée à ce terminal) ; le lanceur de tests, non autorisé pour l'accessibilité, refuse de les lancer (« autorisation accessibilité non accordée »). Pas de rouge possible : l'événement « micro ouvert » existait déjà (fonction de dictée), le test le prouve contre l'appareil d'entrée lu auprès de macOS.
  - `marque::a_typed_text_carries_the_mark_up_to_appkit_and_is_not_heard_while_an_unmarked_key_is`, `raccourci_choisi::f5_chosen_in_the_settings_toggles_at_once_and_right_command_no_longer_does`, `raccourci_choisi::an_active_shortcut_of_macos_pressed_while_waiting_is_refused_and_nothing_changes` : compilent ; lancés, ils échouent avant toute vérification, faute d'autorisation accessibilité (`vox-simulateur : autorisation accessibilité absente`) ; le lanceur de tests n'est pas autorisé. À jouer au test final de l'application, par `scripts/ci.sh --fonction`. **Le risque « la marque survit jusqu'à l'écoute du clavier et jusqu'à AppKit » n'est donc pas encore levé** : si ce test est rouge au passage autorisé, le repli du plan (code de touche 0 et chaîne Unicode pendant une écriture en cours) est à décider alors.

Mutation des lignes changées (diff des `src` depuis `cb3ad5a`, `-p infrastructure`, `TMPDIR` dans `tmp/mutants-copie` du dépôt principal, `--test-tool nextest`) : 28 mutants, 14 détectés, 14 non compilables, aucun survivant. Code métier : seule la constante `SYNTHETIC_KEY_TAG` est ajoutée (aucun mutant possible).

Couverture mesurée (barrière, `cargo llvm-cov nextest --branch`) : code métier lignes 99,4 %, branches 96,1 % (inchangé) ; reste lignes 97,8 %, branches 89,6 % (97,2 % et 89,6 % à l'étape 8).

Mesures (Mac de développement, 07/12/2026, programme construit, lancé 50 fois de suite) :
- `vox-moteur microphones` : médiane 85 ms, 9 sur 10 sous 100 ms, maximum 525 ms (une fois sur 50 ; un autre passage de 20 : maximum 276 ms). Le seuil de 200 ms du plan (« Risques », liste des micros à l'ouverture du menu local) est tenu en général mais pas toujours : **décision de performance à prendre avant l'étape 10** (lire la liste sur le fil principal comme prévu, ou sur un autre fil dès l'ouverture des Réglages et du menu local). Non tranché ici.
- `vox-moteur languages` : médiane 62 ms, maximum 71 ms (20 lancements). `vox-clavier system-shortcuts` : médiane 43 ms, maximum 196 ms (20 lancements ; 229 raccourcis sur ce Mac, dont ⌘Espace actif).

Écarts et décisions de détail :
- Indicateurs des raccourcis de macOS : `cmd`, `option`, `control`, `shift`, sans côté (le catalogue de macOS n'en a pas), comme l'exemple `["cmd"]` du contrat ; les noms des événements de touche (`cmd-left`…) ne s'y appliquent pas. Un indicateur inconnu rend la réponse illisible. Fn et les autres bits de Carbon sont ignorés (jamais modificateurs du raccourci de dictée).
- Un raccourci de macOS sans touche (code au-delà de 127, 65535 dans le catalogue) est laissé de côté ; un caractère de plusieurs points de code donne `Key::Unknown`, comme pour les événements de touche (même traduction, `key_of`).
- `vox-clavier` refuse désormais un argument illisible et une commande inconnue (code 2, rien d'écrit) : avant, ils étaient ignorés et l'écoute s'installait ; une marque mal transmise aurait laissé l'écoute entendre ses propres frappes.
- Le test de niveau 3 existant `dictee.ecrire.frappe-pendant-l-ecriture` (`tests/mac/ecriture.rs`) attendait que l'écoute de l'application voie la frappe commencer ; elle ne la voit plus (marque). Il prend désormais une écoute sans marque propre au test (`TypingObserver`, `tests/mac/support.rs`) ; son attendu ne change pas.
- `catalogue-de-macos` tourne dans la barrière : la lecture des langues par `vox-moteur languages` et par le programme d'essai ne demande aucune autorisation (0,4 s). Les noms de langue sans casse (chinois, japonais, coréen) sont admis : le test vérifie qu'aucun nom ne commence par une minuscule.
- Assemblage (`crates/app/src/main.rs`) : restent provisoires jusqu'aux étapes 10 et 11 la fenêtre des Réglages, le fil du lancement à l'ouverture de session et `WatchShortcut::new(DEFAULT_SHORTCUT, …)` (le raccourci choisi n'est pas encore lu au lancement).
- Noms nouveaux, à reporter dans l'ontologie : `SwiftSystemShortcutCatalog`, `SYSTEM_SHORTCUTS_TIMEOUT`, `SystemShortcutsMessage`, `SystemShortcutFields`, `ShortcutFlag`, `parse_system_shortcuts`, `LanguagesReply`, `LanguageEntry`, `parse_languages`, `LANGUAGES_TIMEOUT`, `first_line_of`, `tag_arguments`, commande `vox-clavier system-shortcuts`, option `vox-clavier --tag`, commande `vox-moteur languages` (`SwiftLanguageCatalog` et `SYNTHETIC_KEY_TAG` y sont déjà).

| Exigence / critère / règle | État | Prouvé par |
|---|---|---|
| reglages.choisir-la-langue-de-dictee.catalogue-de-macos | ✅ fait (barrière, sans autorisation) | `langues::the_catalog_of_the_application_gives_exactly_the_languages_macos_transcribes` |
| reglages.choisir-le-micro.micro-ouvert-par-le-moteur | ✅ écrit, vert lancé une fois (autorisation du micro) | `micro::the_engine_opens_the_microphone_given_by_its_identifier_and_says_so` |
| reglages.choisir-le-micro.micro-de-macos-ouvert-par-le-moteur | ✅ écrit, vert lancé une fois (autorisation du micro) | `micro::without_an_identifier_the_engine_opens_the_microphone_of_macos_and_says_which` |
| raccourci.refuser-un-raccourci-de-macos.spotlight | ⏳ partie 3 écrite, non exécutée (autorisation accessibilité absente) ; partie 2 : étape 5 | `raccourci_choisi::an_active_shortcut_of_macos_pressed_while_waiting_is_refused_and_nothing_changes` |
| raccourci.choisir.s-applique-tout-de-suite | ⏳ partie 3 écrite, non exécutée (autorisation accessibilité absente) ; partie 2 : étape 5 | `raccourci_choisi::f5_chosen_in_the_settings_toggles_at_once_and_right_command_no_longer_does` |
| Marque des frappes simulées (`SYNTHETIC_KEY_TAG`) | ✅ option et refus prouvés dans la barrière ; ⏳ survie jusqu'à l'écoute et AppKit écrite, non exécutée | `clavier/marque.rs` (3 tests), `mac/marque::a_typed_text_carries_the_mark_up_to_appkit_and_is_not_heard_while_an_unmarked_key_is` |
| Contrat de `vox-moteur languages` (aller-retour JSON, accents, émoji, 80 caractères, illisible, absent, muet) | ✅ fait (sans étiquette) | `langues::the_transcribable_languages_are_read_from_the_reply`, `…_names_with_accents_emoji_and_eighty_characters_are_read_whole`, `…_an_empty_catalog_…`, `…_a_missing_program_…`, `…_an_illegible_reply_…`, `…_never_answers_…`, `…_tolerates_unknown_fields` |
| Contrat de `vox-clavier system-shortcuts` (aller-retour JSON, accents, émoji, sans touche, échec dit, illisible, absent, muet, vrai programme) | ✅ fait (sans étiquette) | `raccourcis_de_macos.rs` (9 tests) |

Étape 10 (interface AppKit des Réglages), faite par le développeur le 07/12/2026. Code : `crates/macos/src/accessibility_ids.rs` (14 identifiants, `ALL` à 22) ; `crates/macos/locales/*/vox.ftl` (29 clés dans les six catalogues) ; `crates/macos/src/texts.rs` (29 `TextKey`, `Phrase`, `TapSide`, `Texts::phrase`) ; `crates/macos/src/settings_presentation.rs` (nouveau : `shortcut_label`, `microphone_label`, `MessageZone`, `message_zone`, `shortcut_notice_text`, `launch_at_login_notice_text`, `KeyFlags`, `StandardKeyAction`, `standard_key_action`) ; `crates/macos/src/shortcut_control.rs` (nouveau, `ShortcutControl`) ; `crates/macos/src/settings_window.rs` (nouveau, `SettingsWindow`, `SettingsInputs`) ; `crates/macos/src/display.rs` (`AppKitSettingsDisplay`, ouverture depuis le menu) ; `crates/macos/src/launch_at_login.rs` (nouveau, `SystemLaunchAtLogin`, `login_item_status`) ; `crates/app/src/main.rs` (`SettingsWindowNotBuilt` retiré, `AppKitSettingsDisplay` passé au menu et à `AdjustSettings`). Tests : `crates/macos/tests/presentation/reglages.rs` (niveau 1), `crates/macos/tests/appkit/raccourci.rs`, `reglages.rs`, `reglages_clavier.rs`, `reglages_faux.rs` (vraies fenêtres, sans autorisation, dans la barrière), `crates/macos/tests/systeme/lancement.rs`. Commits `5d1fb92` (textes, identifiants, présentation), `5d6c9be` (contrôle « Raccourci »), `b8c79c4` (fenêtre), `cfc87c7` (tests de fenêtre ajoutés), `81f5621` (remaniement de la fenêtre), `6d1911a` (lancement à l'ouverture de session), puis ce bilan. Aucun test marqué `mac:` à cette étape : tous tournent dans la barrière.

Rouge vu (test et code dans le même commit, la barrière refusant un test rouge ; le rouge est vu sur une ébauche avant le code) :
- Présentation (ébauche qui rendait des valeurs vides) : erreurs de compilation, puis 8 tests rouges, dont `ordre-des-modificateurs` (`left: "", right: "⌃⌥⇧⌘F5"`), `the_default_shortcut_reads_right_command…` (`left: "", right: "⌘ droite"`), `each_save_failure_goes_under_the_control_that_caused_it` (`left: Shortcut, right: Language`), `the_editing_shortcuts_and_command_w_give_their_action` (`left: None, right: Some(SelectAll)`).
- Contrôle « Raccourci » (ébauche sans effet) : 6 rouges sur 7, par exemple `left: [], right: [BeginCapture { since: KeyTime(12500000000) }]`. Pas de rouge : `the_control_always_takes_the_keyboard_focus` (l'ébauche acceptait déjà le focus).
- Fenêtre : **écart** : le code de la fenêtre a été écrit avant ses tests ; le rouge a été vu ensuite en remettant une ébauche de la fenêtre : 18 tests rouges, dont `essai-jamais-enregistre` (champ non vidé à la réouverture). Pas de rouge : `command_w_while_waiting_leaves_the_window_open` (`cmd-w-pendant-l-attente` : le contrôle en attente avale ⌘W même sans la fenêtre) et `a_marked_key_with_command_is_no_key_equivalent`.
- Lancement à l'ouverture de session : erreur de compilation, puis ébauche de `login_item_status` : `left: NotRegistered, right: Registered`.

Reprise du passage 1 du juge, rouge de la fenêtre (étape 10) :
- Motif de l'écart : le code de la fenêtre (`settings_window.rs`, `display.rs`) a été écrit avant ses tests. La fenêtre se construit d'un seul bloc (disposition, boucle de tabulation, filtres du clavier) et le code a servi à fixer les points d'accès que les tests lisent (`tab_order`, `zone_text`, `shortcut_control`, `try_field`) ; les tests sont venus ensuite, commités avec lui parce que la barrière refuse un test rouge. C'est une entorse au flux (le test d'abord), pas une exception acceptée. Le rouge qui manquait est donc prouvé après coup, sur les 37 tests de fenêtre (34 de `b8c79c4` et 3 de `cfc87c7` : `a_microphone_list_read_after_closing_is_not_shown`, `the_content_read_at_opening_leaves_a_wait_in_progress`, `before_being_attached_the_settings_open_nothing`), par une casse ciblée d'une ligne de `settings_window.rs` ou de `display.rs`, rétablie ensuite. Aucun code livré n'a changé pour ce point. Les 73 casses d'une ligne ont été jouées une à une contre toute la suite (`cargo nextest run -p macos --test appkit`) ; le message est celui du premier échec du test.
- `reglages::a_closed_window_shows_nothing` : « display sans filtre visible » : `reglages.rs:710:5 : assertion `left == right` failed / left: "Impossible d'enregistrer les réglages." / right: ""`.
- `reglages::a_microphone_list_read_after_closing_is_not_shown` : « liste tardive montrée fenêtre fermée » : `reglages.rs:901:5 : liste arrivée après la fermeture, pas montrée`.
- `reglages::a_save_failure_shows_under_its_control_and_stays_after_another_one` : « bips inversés » : `reglages.rs:565:5 : assertion failed: pump_until(|| zone(&window, MessageZone::Beeps) == SAVE_FAILED)`.
- `reglages::a_saved_change_removes_only_its_own_message` : « show_saved ne retire rien » : `reglages.rs:592:5 : assertion `left == right` failed / left: "Impossible d'enregistrer les réglages." / right: ""`.
- `reglages::an_empty_message_zone_is_out_of_the_accessibility_tree` : zones vides montrées au départ et jamais recachées (`new_zone` et `show_zone` sans `setHidden(true)`) : `reglages.rs:767:9 : Shortcut vide et cachée`.
- `reglages::before_being_attached_the_settings_open_nothing` : « display.open suppose la fenêtre » : `crates/macos/src/display.rs:144:16 : fenêtre`.
- `reglages::calls_from_another_thread_reach_the_open_window_in_order` : « display on_window sans post » : `reglages.rs:696:5 : assertion failed: pump_until(|| zone(&window, MessageZone::Microphone) == SAVE_FAILED)`.
- `reglages::closing_cancels_the_wait_empties_the_try_field_and_removes_the_messages` : « reset sans cancel_capture » : `reglages.rs:654:5 : assertion `left == right` failed / left: [] / right: [CancelCapture]`.
- `reglages::each_control_posts_its_choice_as_it_is` : « micro choisi non posté » : `reglages.rs:487:5 : assertion `left == right` failed / left: MacDefault / right: Chosen(Microphone { id: MicrophoneId("micro-usb-1"), name: "Micro USB" })`.
- `reglages::every_settings_text_lengthened_by_30_percent_fits_in_every_language` : « zone trop basse » : `reglages.rs:835:17 : ShortcutTypesText sous Shortcut en de : 28 pt`.
- `reglages::nothing_has_the_focus_at_opening_nor_at_reopening` : « present sans makeFirstResponder » : `reglages.rs:303:5 : aucun focus à l'ouverture`.
- `reglages::opening_the_microphone_menu_reads_the_list_again` : « sans délégué du menu » : `reglages.rs:725:36 : délégué du menu`.
- `reglages::restore_and_open_welcome_post_their_request` : « accueil non posté » : `reglages.rs:542:5 : assertion `left == right` failed / left: [] / right: [Request(OpenWelcome)]`.
- `reglages::the_content_read_at_opening_leaves_a_wait_in_progress` : « show_settings attente écrasée » : `reglages.rs:918:5 : l'attente vient du cas d'usage du raccourci`.
- `reglages::the_content_shows_the_settings_in_memory` : « langue non choisie dans le menu » : `reglages.rs:390:5 : assertion `left == right` failed / left: Some("Deutsch (Deutschland)") / right: Some("Français (France)")`.
- `reglages::the_controls_of_the_column_are_296_points_wide` : « colonne de 295 points » : `reglages.rs:276:9 : assertion `left == right` failed: vox.reglages.raccourci / left: 295.0 / right: 296.0`.
- `reglages::the_first_tab_goes_to_the_shortcut_control` : « present sans makeFirstResponder » : `reglages.rs:325:5 : assertion failed: first_responder_is(&window, window.shortcut_control())`.
- `reglages::the_fourteen_identifiers_are_in_the_window` : « sans identifiant des bips » : `reglages.rs:172:5 : élément vox.reglages.bips absent de la fenêtre`.
- `reglages::the_languages_keep_the_order_given_by_the_use_case` : « langues triées » : `reglages.rs:413:5 : assertion `left == right` failed / left: ["Français (France)", "English (United States)", "Deutsch (Deutschland)"] / right: ["Deutsch (Deutschland)", "English (United States)", "Français (France)"]`.
- `reglages::the_launch_at_login_box_asks_macos_and_shows_its_answer` : « lancement inversé » : `reglages.rs:523:5 : assertion failed: pump_until(|| read(&rig.login_calls) == ["register"])`.
- `reglages::the_menu_settings_opens_the_settings_window` : « display sans present » : `reglages.rs:744:5 : assertion failed: pump_until(|| / rig.display.window(mtm).is_some_and(|window| window.isVisible()))`.
- `reglages::the_microphones_show_macos_a_separator_and_the_numbered_or_disconnected_names` : « micro choisi jamais sélectionné » : `reglages.rs:453:5 : assertion `left == right` failed / left: Some("Micro de macOS") / right: Some("Casque Bluetooth (débranché)")`.
- `reglages::the_shortcut_and_launch_messages_show_under_their_control` : « show_shortcut_control sans contrôle » : `reglages.rs:624:5 : assertion `left == right` failed / left: "⌘ droite" / right: "Pressez un raccourci…"`.
- `reglages::the_try_field_is_empty_at_each_reopening_and_never_saved` : « reset sans vider essai » : `reglages.rs:672:5 : assertion `left == right` failed / left: "Bonjour." / right: ""`.
- `reglages::the_try_field_is_fifth_in_the_tab_loop` : « ordre de tabulation permuté » : `reglages.rs:357:9 : boucle de tabulation : après Some("vox.reglages.langue-de-dictee"), AnyClass { name: "NSTextField", .. }`.
- `reglages::the_window_is_560_by_580_points_and_neither_resizable_nor_minimizable` : « sans identifiant de fenêtre » : `reglages.rs:257:5 : assertion `left == right` failed / left: None / right: Some("vox.reglages")`.
- `reglages::two_openings_give_one_window_brought_to_the_front` : « display fenêtre recréée » : `reglages.rs:237:5 : une seule fenêtre`.
- `reglages_clavier::a_click_elsewhere_while_waiting_cancels_the_wait_once` : « clic ailleurs sans annulation » : `reglages_clavier.rs:363:5 : assertion `left == right` failed: clic ailleurs / left: [] / right: [CancelCapture]`.
- `reglages_clavier::a_marked_key_with_command_is_no_key_equivalent` : « frappe simulée prise pour équivalent » : `reglages_clavier.rs:176:5 : une frappe de la dictée n'est jamais un équivalent clavier`.
- `reglages_clavier::a_marked_keystroke_changes_no_box_and_starts_no_wait` : « frappe simulée jamais jetée » : `reglages_clavier.rs:140:5 : assertion `left == right` failed: case des bips inchangée / left: On / right: Off`.
- `reglages_clavier::a_marked_keystroke_is_written_in_the_try_field_when_it_has_the_focus` : « frappe simulée jetée même dans le champ » : `reglages_clavier.rs:160:5 : assertion `left == right` failed / left: "" / right: "Bonjour à tous."`.
- `reglages_clavier::command_a_selects_all_and_command_z_undoes_then_shift_command_z_redoes` : « action envoyée à la fenêtre seule » : `reglages_clavier.rs:197:5 : assertion failed: window.performKeyEquivalent(&command("a", 0))`.
- `reglages_clavier::command_w_closes_the_window` : « close sans reset » : `reglages_clavier.rs:292:5 : assertion `left == right` failed / left: "Bonjour." / right: ""`.
- `reglages_clavier::command_w_while_waiting_leaves_the_window_open` : « attente n'avale pas les touches » : `reglages_clavier.rs:346:5 : les Réglages restent ouverts`.
- `reglages_clavier::copy_cut_and_paste_reach_the_first_responder` : « action envoyée à la fenêtre seule » : `reglages_clavier.rs:270:9 : ⌘c`.
- `reglages_clavier::losing_the_front_while_waiting_cancels_the_wait` : « perte du premier plan sans annulation » : `reglages_clavier.rs:393:5 : assertion `left == right` failed / left: [] / right: [CancelCapture]`.
- `reglages_clavier::while_waiting_the_window_leaves_every_key_to_the_shortcut_control` : « attente n'avale pas les touches » : `reglages_clavier.rs:314:9 : ⌘v avalé`.
- Ajout de `cfc87c7` dans `a_click_elsewhere_while_waiting_cancels_the_wait_once` (« hors attente, un clic n'annule rien ») : casse « le clic annule même hors attente » (`if !click || !is_waiting()` devenu `if !click`) : `reglages_clavier.rs:356:5 : hors attente, un clic n'annule rien`.
- Deux tests ne pouvaient pas échouer et ont été renforcés (commit « let the main loop run… ») : `a_closed_window_shows_nothing` et `before_being_attached_the_settings_open_nothing` attendaient par `pump_until(|| true)`, qui rend la main sans faire tourner la boucle : le travail posté au fil principal ne s'exécutait jamais. Ils font maintenant tourner la boucle (`pump_turns(20)`). Preuve : sans le filtre « fenêtre visible » de `AppKitSettingsDisplay::on_window`, `a_closed_window_shows_nothing` échoue (`left: "Impossible d'enregistrer les réglages."`, `right: ""`) ; avant le renforcement, cette même casse passait. Le même motif `pump_until(|| true)` reste dans `affichage.rs:72` (test d'un autre changement, hors de ce passage) : à reprendre à part.
- Casses qui survivent (code de fenêtre non protégé, sans test de ce passage qui les vise ; reportées) : message toujours annoncé à VoiceOver (`appears`), zone vidée sans `setHidden(true)` ni nom d'accessibilité retiré (le champ est déjà caché à la construction), clic droit non pris pour un clic ailleurs, clic sur « Rétablir » non exclu de l'annulation, boucle de tabulation recalculée par AppKit, fenêtre libérée à la fermeture, fenêtre non centrée, `present` sans `reset` (la fermeture a déjà remis à zéro), case du lancement et menu des langues non remis à jour par `show_settings`/`show_languages`.

Dépendance ajoutée (vérifiée avant l'ajout) : `objc2-service-management` 0.3.2, crate `macos`, `default-features = false`, fonctions `std`, `SMAppService`, `objc2`, `objc2-foundation`. Compatible avec `objc2` 0.6.5 du projet (même génération qu'`objc2-app-kit` 0.3). Licence « Zlib OR Apache-2.0 OR MIT », acceptée par `deny.toml`. Dépendances : `objc2`, `objc2-core-foundation`, `objc2-foundation`, déjà présentes ; `objc2-security` 0.3.2 entre dans `Cargo.lock`, facultative, non compilée. `cargo deny check` : advisories ok, bans ok, licenses ok, sources ok. Le repli `msg_send!` n'a pas servi. Reporté dans « Dépendances ajoutées » de `proposal.md`.

Couverture mesurée (`cargo llvm-cov nextest --branch`, même commande que la barrière, sur `6d1911a`, 888 tests verts) : code métier lignes 99,4 % (1468/1477), branches 96,1 % (196/204), inchangé ; reste lignes 97,7 % (2560/2619), branches 88,3 % (189/214), contre 97,8 % et 89,6 % à l'étape 9 (recul de 1,3 point en branches, au-dessus du seuil de 80 %). Les branches non couvertes de la fenêtre et de l'affichage sont des `Option` défensives (fenêtre absente, contrôle introuvable). `launch_at_login.rs` : lignes 62,5 %, `register` et `unregister` jamais appelés par un test (ils inscriraient vraiment le programme de test auprès de macOS).

Mutation : aucun code métier changé à cette étape (domaine et cas d'usage intacts) ; pas de passage de mutation.

Écarts et décisions de détail :
- Actions d'édition (⌘A, ⌘C, ⌘V, ⌘X, ⌘Z, ⇧⌘Z) : envoyées au premier répondant de la fenêtre des Réglages (`tryToPerform:with:`) et non par `NSApp.sendAction(to: nil)` du plan, qui ne vise que la fenêtre clé : l'application, sans menu Édition et en arrière-plan, n'a pas toujours sa fenêtre clé. À reporter dans le plan.
- La boucle des tabulations est reposée après chaque présentation : sans premier répondant à l'ouverture (`sans-focus-a-l-ouverture`), AppKit construit sa propre boucle au premier affichage et écrase celle de la fenêtre.
- `show_settings` (contenu lu à l'ouverture) ne touche ni à une attente en cours du contrôle « Raccourci » ni aux messages : le contenu arrive d'un autre fil après l'ouverture et ne doit pas effacer une attente commencée entre-temps. Prouvé par `the_content_read_at_opening_leaves_a_wait_in_progress`.
- La fenêtre ne retrie pas les langues : elle garde l'ordre du cas d'usage (prouvé par `the_languages_keep_the_order_given_by_the_use_case`).
- Avant que le catalogue des langues soit lu, le menu des langues ne montre que la langue en vigueur (comportement de `offered_languages`, conforme au plan « la langue en vigueur seule »).
- La liste des micros est relue hors du fil principal à l'ouverture du menu local ; elle n'est montrée que si la fenêtre est encore visible. Le test `a_microphone_list_read_after_closing_is_not_shown` attend jusqu'à 5 s (attente bornée, sans `sleep`).
- Fermeture : `ShortcutRequests::cancel_capture` (pas d'`AdjustSettings::closed`, décision de l'étape 4), champ d'essai vidé, messages retirés.
- Frappes marquées (`SYNTHETIC_KEY_TAG`) : jetées par la fenêtre quand le champ d'essai n'a pas le focus ; jamais prises pour un raccourci de la fenêtre.
- Non prouvé par un test : le clic sur « Rétablir » pendant l'attente par un vrai événement de souris (le suivi du bouton bloquerait le fil principal du test) ; l'action « Rétablir » et l'annulation par clic ailleurs sont prouvées séparément.
- `crates/app/src/main.rs` : `AppKitSettingsDisplay::attach` n'est pas encore appelé (assemblage à l'étape 11) ; jusque-là « Réglages… » n'ouvre rien (prouvé par `before_being_attached_the_settings_open_nothing`).
- `affichage::opening_the_settings_changes_nothing_yet` supprimé : le comportement qu'il protégeait (« Réglages… » sans effet) est remplacé ; remplacé par `the_menu_settings_opens_the_settings_window`.
- Textes : l'ajustement des traductions (+30 %) est vérifié deux fois : estimé sans fenêtre (`every_settings_text_lengthened_by_30_percent_fits_its_place`) et mesuré par AppKit (`every_settings_text_lengthened_by_30_percent_fits_in_every_language`).
- Noms nouveaux, à reporter dans l'ontologie : `SettingsWindow`, `SettingsInputs`, `ShortcutControl`, `AppKitSettingsDisplay`, `SystemLaunchAtLogin`, `login_item_status`, `MessageZone`, `message_zone`, `KeyFlags`, `StandardKeyAction`, `standard_key_action`, `Phrase`, `TapSide`, `shortcut_label`, `microphone_label`, `shortcut_notice_text`, `launch_at_login_notice_text`.

| Exigence / critère / règle | État | Prouvé par |
|---|---|---|
| raccourci.choisir.ordre-des-modificateurs | ✅ fait (partie affichage ; partie 1 : étape 2) | `presentation::reglages::the_four_modifiers_read_in_the_order_of_apple` |
| raccourci.choisir.cmd-w-pendant-l-attente | ✅ fait (fenêtre restée ouverte ; partie 1 : étape 2 ; partie 2 : étape 5 ; partie 4 : étape 11) | `appkit::reglages_clavier::command_w_while_waiting_leaves_the_window_open` |
| reglages.recevoir-la-dictee.essai-jamais-enregistre | ✅ fait (partie fenêtre ; parties 2 et 3 : étapes 4 et 8) | `appkit::reglages::the_try_field_is_empty_at_each_reopening_and_never_saved` |
| Textes, identifiants, libellés, zones des messages, raccourcis d'édition (sans fenêtre) | ✅ fait (sans étiquette) | `presentation/reglages.rs` (18 tests) |
| Contrôle « Raccourci » (clic, second clic, Espace, touches avalées, focus, accessibilité) | ✅ fait (sans étiquette ; parties 4 des critères : étape 11) | `appkit/raccourci.rs` (7 tests) |
| Fenêtre des Réglages (taille, identifiants, focus, tabulations, contenu, choix, messages, fermeture, fils) | ✅ fait (sans étiquette ; critères de bout en bout : étape 11) | `appkit/reglages.rs`, `appkit/reglages_clavier.rs` |
| Lancement à l'ouverture de session (`SystemLaunchAtLogin`) | ✅ lecture de l'état prouvée ; ⏳ inscription et retrait jamais appelés par un test | `systeme/lancement.rs` (3 tests) |

Étape 11 (assemblage et bout en bout), faite par le développeur le 07/12/2026, commit `16fd177`. Code : `crates/app/src/main.rs` (fonction `settings` : `AdjustSettings::load`, `AppKitSettingsDisplay::attach` avec `SettingsInputs`, `SwitchLaunchAtLogin` sur son fil après `LaunchAtLoginRequests::refresh` au démarrage, `WatchShortcut::choosing` à la place de `WatchShortcut::new(DEFAULT_SHORTCUT, …)` ; dans l'application d'essai seulement, `settings_file` lit `MALOREAN_VOX_DOSSIER_REGLAGES` et `launch_at_login_service` rend `InMemoryLaunchAtLogin`). Les trois provisoires des étapes 7 à 10 sont levés : « Réglages… » ouvre la fenêtre, le raccourci choisi est lu au lancement, le fil du lancement tourne. Tests : `crates/infrastructure/tests/mac/reglages.rs` (18 tests, `#[ignore = "mac: …"]`). Appuis : `tools/pilote/vox-pilote.swift` (commandes `fenetres`, `focus`, `focaliser`, `ecrire-valeur`, `selection`, `liste-ouverte`, `fermer`) ; `crates/infrastructure/swift/tests/vox-simulateur.swift` (ligne `premier-plan-attendu <pid>|cible`) ; `crates/infrastructure/tests/mac/pilote.rs` (`Seams::settings_dir`, `fresh_settings_dir`, `App::settings_dir`, `App::icon_after`, identifiants des Réglages) ; `support.rs` (`Line::expect_front`).

Rouge : **non vu pour la bonne raison**. Les 18 tests exigent l'autorisation accessibilité, absente hors du test final de l'application. Lancés une fois (`cargo nextest run -p infrastructure --test mac --run-ignored only --no-fail-fast -E 'test(/^reglages::/)'`, application d'essai construite par `scripts/construire-app.sh --essais`) : 18 échecs, tous au contrôle des autorisations (`left: {"accessibilite": false, "micro": "accordee"}`, `pilote.rs:255`), aucun autre échec. Compilation de tous les tests du Mac vérifiée (`cargo nextest run --workspace --run-ignored only --no-run`). Test et code dans le même commit (demande de la session principale). L'assemblage passe la barrière (888 tests verts, couverture inchangée : métier lignes 99,4 %, branches 96,1 % ; reste lignes 97,7 %, branches 88,3 % ; `main.rs` hors mesure par motif écrit dans `scripts/ci.sh`). Mutation : aucun code métier changé, pas de passage.

Écarts et décisions de détail :
- Application d'essai : le lancement à l'ouverture de session y est gardé en mémoire (`InMemoryLaunchAtLogin`, non inscrite au lancement), jamais auprès de macOS : un test qui cocherait la case par erreur (par exemple une frappe de la dictée sur la case, `aucun-reglage-change`) ne peut pas inscrire l'application d'essai à l'ouverture de session du Mac. Le binaire livré garde `SystemLaunchAtLogin`. Écart au plan (qui ne prévoit que le dossier des réglages comme couture) : à reporter.
- Chaque application d'essai reçoit un dossier des réglages neuf (`MALOREAN_VOX_DOSSIER_REGLAGES`, sous `target/tmp`), même dans les tests des autres fonctions : plus aucun test de bout en bout ne lit ni n'écrit le fichier de l'utilisateur. `dictee.ecrire.rien-garde` surveille désormais le dossier des réglages de l'application d'essai au lieu de celui de l'utilisateur. `SETTINGS_DIR` de `moteur.rs` confirmé (`Library/Application Support/MALOREAN_VOX`), commentaire mis à jour ; le test du moteur seul n'en lit que la liste et les dates.
- Simulateur : il refusait toute frappe quand l'application cible n'était pas au premier plan ; la ligne `premier-plan-attendu <pid>` reporte cette garde sur l'application d'essai (Réglages au premier plan), sans jamais envoyer une frappe à une autre application.
- Pilote : la fenêtre se ferme par son bouton de fermeture (`fermer`), le focus se donne par l'accessibilité (`focaliser`), le texte du champ d'essai se pose par l'accessibilité (`ecrire-valeur`), comme données de départ.
- `controle-raccourci-en-attente` : l'arrêt par le silence attend jusqu'à 60 s (délai de silence de 30 s, puis l'écriture).
- `raccourcis-d-edition` : le presse-papiers est mis à « Salut » et relu par le simulateur, qui le relève à son lancement et le remet à sa fin ; aucun autre test des Réglages n'y touche.
- `reglages.rouvrir-l-accueil.double-clic` : non fait, attend la fonction Accueil (proposition).
- Non fait : lancement à la main de l'application d'essai pour vérifier l'assemblage hors autorisations (refusé par le contrôle des actions de l'agent) ; la vérification reste aux tests de niveau 4 au test final.

| Exigence / critère / règle | État | Prouvé par |
|---|---|---|
| reglages.appliquer.libelles | ⏳ écrit, non exécuté (autorisation accessibilité absente) | `reglages::the_settings_window_names_its_eight_controls` |
| reglages.recevoir-la-dictee.champ-de-texte | ⏳ écrit, non exécuté | `reglages::a_dictation_writes_in_the_try_field_of_the_settings_in_front` |
| reglages.recevoir-la-dictee.aucun-reglage-change | ⏳ écrit, non exécuté | `reglages::a_dictation_typed_on_a_control_that_is_no_text_field_changes_no_setting` |
| reglages.recevoir-la-dictee.controle-raccourci-en-attente | ⏳ écrit, non exécuté | `reglages::a_dictation_typed_while_the_shortcut_control_waits_is_no_gesture` |
| reglages.recevoir-la-dictee.raccourcis-d-edition | ⏳ écrit, non exécuté | `reglages::the_editing_shortcuts_work_in_the_try_field_as_in_any_field_of_macos` |
| reglages.recevoir-la-dictee.raccourcis-d-edition-champ-vide | ⏳ écrit, non exécuté | `reglages::in_the_empty_try_field_select_all_cut_and_copy_change_nothing_then_paste_writes` |
| reglages.ouvrir-une-seule-fenetre.depuis-le-menu | ⏳ écrit, non exécuté | `reglages::choosing_settings_again_keeps_a_single_settings_window` |
| reglages.ouvrir-une-seule-fenetre.ramenee-au-premier-plan | ⏳ écrit, non exécuté | `reglages::settings_hidden_behind_another_application_come_back_in_front` |
| reglages.ouvrir-une-seule-fenetre.sans-focus-a-l-ouverture | ⏳ écrit, non exécuté | `reglages::no_control_has_the_focus_at_opening_space_does_nothing_and_tab_reaches_the_shortcut` |
| reglages.ouvrir-une-seule-fenetre.cmd-w-ferme | ⏳ écrit, non exécuté | `reglages::command_w_closes_the_settings_which_reopen_alone_with_an_empty_try_field` |
| raccourci.choisir.combinaison | ⏳ partie 4 écrite, non exécutée ; partie 1 : étape 2 | `reglages::control_shift_d_pressed_while_waiting_becomes_the_shortcut_and_starts_a_dictation_at_once` |
| raccourci.choisir.pas-de-bascule-pendant-l-attente | ⏳ partie 4 écrite, non exécutée ; partie 2 : étape 5 | `reglages::right_command_tapped_while_waiting_starts_no_dictation` |
| raccourci.choisir.au-clavier | ⏳ partie 4 écrite, non exécutée ; partie 2 : étape 5 | `reglages::tab_then_space_begin_the_wait_and_control_shift_d_becomes_the_shortcut` |
| raccourci.choisir.cmd-w-pendant-l-attente | ⏳ partie 4 écrite, non exécutée ; parties 1, 2 et fenêtre : étapes 2, 5, 10 | `reglages::command_w_while_waiting_becomes_the_shortcut_and_the_settings_stay_open` |
| raccourci.annuler-l-attente.second-clic | ⏳ partie 4 écrite, non exécutée ; partie 2 : étape 5 | `reglages::a_second_click_ends_the_wait_and_right_command_starts_a_dictation` |
| raccourci.annuler-l-attente.fermeture | ⏳ partie 4 écrite, non exécutée ; partie 2 : étape 5 | `reglages::closing_the_settings_ends_the_wait_and_they_reopen_at_rest` |
| raccourci.annuler-l-attente.perte-du-premier-plan | ⏳ partie 4 écrite, non exécutée ; partie 2 : étape 5 | `reglages::another_application_in_front_ends_the_wait_and_right_command_starts_a_dictation` |
| reglages.lire-un-fichier-illisible.trop-gros | ⏳ icône en 2 s écrite, non exécutée ; partie fichier : étape 8 | `reglages::a_two_megabyte_file_is_set_aside_and_the_icon_appears_within_two_seconds` |
| reglages.rouvrir-l-accueil.double-clic | ❌ attend la fonction Accueil | — |
| dictee.ecrire.rien-garde | ⏳ inchangé dans son critère, surveille le dossier des réglages de l'application d'essai | `bout_en_bout::a_dictation_written_end_to_end_keeps_no_file_and_its_engine_opens_no_connection` |

Reprise du passage 1 du juge (développeur, 07/12/2026) :
- Couverture des branches du code métier : cause supprimée, pas contournée. `WatchShortcut::new` (surveillance sans choix du raccourci, que seuls les tests appelaient) est retiré : le choix du raccourci est un champ obligatoire (`Choosing`), ce qui retire les trois branches `Option` (`begin_capture`, `accept`, `show_waiting`, `cancel_capture`). Tous les tests passent par `WatchShortcut::choosing`, comme l'assemblage (application : `surveiller/main.rs`, `dicter/arreter.rs` ; niveau 3 et 4 : `mac/main.rs`, `mac/assemblee.rs`, `mac/raccourci_choisi.rs`, `default_choice`/`no_choice`). Reste une seule branche nouvelle, non prise : la file d'entrée fermée dans `listen_until_stopped`, impossible par construction (`WatchShortcut` garde un envoyeur de sa propre file). « Ouvrir l'accueil » avec la file fermée : prouvé par `open_the_welcome_after_the_dictation_queue_is_closed_posts_nothing_and_does_not_fail` (`@spec reglages.rouvrir-l-accueil.bouton`). Une branche de `offered_languages` jamais fausse (`missing && in_force == FALLBACK` : une langue en vigueur non proposée est toujours l'anglais par défaut) est simplifiée en `if missing` ; une branche déjà non prise sur `main` (écriture qui finit après la fermeture de la file de la dictée, `dictate.rs`) est prouvée par `a_writing_started_after_the_dictation_queue_is_closed_is_dropped_without_failing`. Mesure (`cargo llvm-cov nextest --workspace --branch`, mêmes options que la barrière, 890 tests verts) : code métier lignes 99,7 % (1457/1461), branches 98,97 % (192/194), contre 98,2 % sur `main` ; deux branches restent non prises : `set_icon` du domaine (déjà sur `main`) et la file d'entrée fermée citée plus haut.
- Mutation des lignes changées du domaine et des cas d'usage (`cargo mutants --package domain --package application --in-diff` sur `main...HEAD`, `TMPDIR` dans `tmp/mutants-copie` du dépôt principal, `--cap-lints true --test-tool nextest`) : 203 mutants, 155 détectés, 4 en délai dépassé (comptés détectés), 44 non compilables, 0 survivant.
- Lignes « exception: … — revoir: 2027-03-01 » ajoutées : `settings_presentation.rs` (`struct_excessive_bools`), `shortcut_control.rs` (`cast_possible_truncation`, `cast_sign_loss`), `settings_window.rs` (`cast_precision_loss`).
- Règle `raccourci.pas-celui-de-macos` au niveau du cas d'usage : `// @rule` ajouté à `surveiller/choisir.rs::command_space_active_in_macos_is_refused` (choix du raccourci) et à `regler/raccourci.rs::a_shortcut_of_the_file_taken_by_macos_gives_way_to_right_command_and_stays_in_the_file` (lecture du fichier). Ces tests existaient et passaient : le rouge de ces deux tests est celui de leur critère, déjà noté aux étapes 5 et 4 ; l'étiquette ne change pas leur comportement.
- Écart « lancement à l'ouverture de session gardé en mémoire dans l'application d'essai » reporté dans le plan technique (« Décision prise pendant le développement », avec son motif).
- Reportés (non triviaux, ou demandant une décision) :
  - Ontologie, règle `reglages.illisibles-mis-de-cote` : la colonne « Appliquée où » dit que `JsonSettingsFile` n'écrit jamais sur un fichier illisible ; en fait `write` écrit sans condition et seul `FileAccess::Blocked` d'`AdjustSettings` protège le fichier. Ni l'ontologie ni l'adaptateur ne sont modifiés ici (l'ontologie ne s'adapte pas au code ; la garde de l'adaptateur demande un test `@rule` et une décision) : à trancher par l'architecte.
  - Mise de côté : la vérification du nom libre puis `fs::rename` laisse une course avec une seconde instance lancée dans la même seconde (le verrou d'`AdjustSettings` ne protège qu'un processus). Correction (`renamex_np` avec `RENAME_EXCL`) non triviale, à planifier.
  - `AdjustSettings::load` lance `vox-clavier system-shortcuts` sur le fil principal au démarrage (attente maximale 2 s) : à lire hors du fil principal comme le catalogue des langues, ou à mesurer au niveau 4 ; à planifier.
  - `crates/app/src/main.rs` : `register` et `unregister` de `SystemLaunchAtLogin` restent sans test automatique (voir la décision du plan technique).

## Rapport de cohérence
- Écarts trouvés :
  - Champ `Settings::dictation_shortcut` reporté à l'étape 2 (évolution voulue, à valider) : le plan le place à l'étape 1, mais son décodage passe par `DictationShortcut::from_stored`, qui repasse par `from_gesture` (étape 2, `domain::shortcut`). L'écrire à l'étape 1 aurait demandé de coder les formes et refus du raccourci sans leurs critères, ou de recopier la règle. À l'étape 1, `StoredFields` a déjà son champ `dictation_shortcut`, lu mais pas encore décodé, et `stored_fields` l'écrit absent. L'étape 2 doit : ajouter `Settings::dictation_shortcut`, le décoder dans `Settings::from_fields`, l'écrire dans `stored_fields`, compléter `valeurs-par-defaut` et `valeur-invalide` (« Maj+A » refusé → aucun choix, « ⌘ droite » en vigueur) et la propriété d'aller-retour. Tant que ce n'est pas fait, réécrire le fichier perdrait le raccourci : aucun chemin d'écriture n'existe encore (étapes 4 et 8).
  - `MicrophoneLabel::Numbered(String, usize)` au lieu de `u8` (dérive mineure, évolution voulue) : un rang en `u8` aurait demandé une valeur de repli au-delà de 255 micros de même nom ; `usize` n'en demande aucune.
  - Hypothèse de détail (doute, à reporter par le QA s'il le juge utile) : une langue de dictée ou un identifiant de micro vides dans le fichier sont des valeurs mal formées (défaut de ce seul champ). Prouvé par `lecture::an_empty_language_or_microphone_identifier_is_malformed`.
  - Fichiers touchés hors de `domain::settings` (changement de contenu de `MicrophoneChoice::Chosen` voulu par le plan) : `crates/domain/tests/dictee/autorisations_et_micro.rs` et `crates/application/tests/dicter/demarrer.rs`, aides de test seulement (le micro choisi porte un nom). Aucun code de `domain::dictation` ni de l'application n'a changé.
  - Critères que le plan technique n'attribue à aucune étape : listés dans « Tâches » ci-dessus (douze critères) ; à attribuer par l'architecte.
- Étape 2 :
  - Fait ici, comme demandé : le champ « raccourci de dictée » des réglages laissé par l'étape 1 (ajout, décodage par `from_stored`, écriture par `to_stored`, parties raccourci de `valeurs-par-defaut` et `valeur-invalide`, propriété d'aller-retour).
  - Nom nouveau, à reporter dans l'ontologie (évolution voulue) : `domain::shortcut::effective_dictation_shortcut(choice, taken)`, « le choix, sauf s'il manque ou si macOS le prend ; alors ⌘ droite ». Il donne à `AdjustSettings::effective_shortcut` (étape 4) une seule implémentation de la règle `raccourci.pas-celui-de-macos` au chargement, sur le modèle d'`effective_dictation_language`.
  - Petits ajouts au clavier du domaine (`Modifiers::union`, `KeyCharacter::character`), nécessaires à l'attente et à l'écriture.
  - `GestureState::Modifiers` porte aussi `first` (le premier modificateur pressé) en plus de `pressed`, `involved`, `first_press` du plan : c'est la touche seule du tapotement.
  - Hypothèses de détail (doute, à reporter par le QA s'il le juge utile) : la pression qui commence l'attente (heure égale à `since`) est ignorée comme les événements antérieurs ; un modificateur enfoncé avant l'attente et encore tenu au tapotement d'un autre rend le geste refusé (« Ce geste ne peut pas servir de raccourci. ») ; les deux ⌘ tapotés ensemble sont refusés comme deux modificateurs ; une touche sans caractère ni nom est refusée même avec ⌘. Prouvé par les tests sans étiquette de `choisir.rs` et `refuser.rs`.
  - Écriture d'un caractère : en capitale quand elle se relit comme la même touche (« Ctrl+Shift+D », comme l'exemple du contrat), sinon tel quel (« Cmd+ı »). Lecture : capitale ou minuscule, même touche.
  - `raccourci.choisir.deux-modificateurs-maintenus`, `.ordre-des-modificateurs`, `.cmd-w-pendant-l-attente` : parties 1 attribuées à l'étape 2 par l'architecte pendant ce passage (commit `878f982`), faites ici. Rouge : `deux-modificateurs-maintenus` et `ordre-des-modificateurs` ont été vus rouges sur l'ébauche (`left: [], right: [Ok(FunctionKey(5) …)]` et `left: 0, right: 1`) avant le code ; l'étiquette et l'assertion `to_stored` de `ordre-des-modificateurs` ont été ajoutées après le code. `cmd-w-pendant-l-attente` a été écrit après le code (attribution arrivée après) : aucun rouge vu ; ⌘W suit la règle générale des combinaisons, déjà prouvée rouge puis verte par `ponctuation-avec-cmd` et `combinaison`.
  - Hors du domaine du raccourci : un champ ajouté dans l'aide de test `crates/domain/tests/dictee/autorisations_et_micro.rs` (`dictation_shortcut: None`), seule conséquence du nouveau champ de `Settings` ; aucun code de `domain::dictation` ni de l'application n'a changé.
- Décisions à valider : report du champ du raccourci à l'étape 2 (fait à l'étape 2) ; nom nouveau `effective_dictation_shortcut`.
