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
- [ ] raccourci.choisir.combinaison (partie 1) : rouge → vert → nettoyage
- [ ] raccourci.choisir.touche-de-fonction : rouge → vert → nettoyage
- [ ] raccourci.choisir.touche-de-fonction-avec-maj : rouge → vert → nettoyage
- [ ] raccourci.choisir.touche-de-fonction-avec-option : rouge → vert → nettoyage
- [ ] raccourci.choisir.touche-seule : rouge → vert → nettoyage
- [ ] raccourci.choisir.touche-speciale-avec-ctrl : rouge → vert → nettoyage
- [ ] raccourci.choisir.touche-de-fonction-avec-maj-et-option : rouge → vert → nettoyage
- [ ] raccourci.choisir.touche-de-fonction-avec-cmd : rouge → vert → nettoyage
- [ ] raccourci.choisir.ponctuation-avec-cmd : rouge → vert → nettoyage
- [ ] raccourci.choisir.autre-touche-avec-ctrl : rouge → vert → nettoyage
- [ ] raccourci.choisir.modificateurs-puis-touche : rouge → vert → nettoyage
- [ ] raccourci.choisir.modificateur-maintenu (partie 1) : rouge → vert → nettoyage
- [ ] raccourci.choisir.verrouillage-des-majuscules : rouge → vert → nettoyage
- [ ] raccourci.refuser-une-touche-de-texte.lettre : rouge → vert → nettoyage
- [ ] raccourci.refuser-une-touche-de-texte.seule : rouge → vert → nettoyage
- [ ] raccourci.refuser-une-touche-de-texte.option : rouge → vert → nettoyage
- [ ] raccourci.refuser-une-touche-de-texte.maj-et-option : rouge → vert → nettoyage
- [ ] raccourci.refuser-une-touche-de-texte.chiffre : rouge → vert → nettoyage
- [ ] raccourci.refuser-une-touche-de-texte.lettre-accentuee : rouge → vert → nettoyage
- [ ] raccourci.refuser-une-touche-speciale-seule.echap-seule : rouge → vert → nettoyage
- [ ] raccourci.refuser-une-touche-speciale-seule.espace-avec-maj : rouge → vert → nettoyage
- [ ] raccourci.refuser-une-touche-speciale-seule.retour-seul : rouge → vert → nettoyage
- [ ] raccourci.refuser-une-touche-speciale-seule.tab-avec-option : rouge → vert → nettoyage
- [ ] raccourci.refuser-une-touche-speciale-seule.fleche-avec-option : rouge → vert → nettoyage
- [ ] raccourci.refuser-une-touche-speciale-seule.espace-avec-maj-et-option : rouge → vert → nettoyage
- [ ] raccourci.refuser-une-touche-speciale-seule.fleche-seule : rouge → vert → nettoyage
- [ ] raccourci.refuser-un-geste-hors-des-formes.deux-modificateurs-tapotes : rouge → vert → nettoyage
- [ ] raccourci.refuser-un-geste-hors-des-formes.suppr-seule : rouge → vert → nettoyage
- [ ] raccourci.refuser-un-geste-hors-des-formes.f13 (partie 1) : rouge → vert → nettoyage
- [ ] raccourci.refuser-un-geste-hors-des-formes.ponctuation-seule : rouge → vert → nettoyage
- [ ] raccourci.refuser-un-geste-hors-des-formes.f19-avec-cmd : rouge → vert → nettoyage
- [ ] raccourci.retablir.defaut : rouge → vert → nettoyage
- [ ] raccourci.retablir.deja-par-defaut (partie 1) : rouge → vert → nettoyage
- [ ] reglages.lire-un-fichier-illisible.valeur-invalide (partie raccourci : « Maj+A » refusé au chargement) : rouge → vert → nettoyage
- [ ] reglages.appliquer.valeurs-par-defaut (partie raccourci : « ⌘ droite ») : rouge → vert → nettoyage

### Étape 3 — Domaine : dictée
- [ ] reglages.choisir-la-langue-de-dictee.pendant-la-dictee : rouge → vert → nettoyage
- [ ] « Ouvrir l'accueil » ne change aucun état et est ignoré après « Quitter » : rouge → vert → nettoyage

### Étape 4 — Cas d'usage AdjustSettings
- [ ] reglages.appliquer.fichier-verrouille (partie 2) : rouge → vert → nettoyage
- [ ] placement des messages (show_save_failed / show_saved par contrôle) : rouge → vert → nettoyage
- [ ] reglages.choisir-la-langue-de-dictee.defaut : rouge → vert → nettoyage
- [ ] reglages.choisir-la-langue-de-dictee.liste : rouge → vert → nettoyage
- [ ] reglages.choisir-la-langue-de-dictee.ordre-alphabetique : rouge → vert → nettoyage
- [ ] reglages.choisir-la-langue-de-dictee.variante : rouge → vert → nettoyage
- [ ] reglages.choisir-la-langue-de-dictee.choix-garde : rouge → vert → nettoyage
- [ ] reglages.choisir-la-langue-de-dictee.premiere-langue-transcrite : rouge → vert → nettoyage
- [ ] reglages.choisir-la-langue-de-dictee.anglais-a-defaut : rouge → vert → nettoyage
- [ ] reglages.choisir-la-langue-de-dictee.choix-plus-transcrit-garde (partie 2) : rouge → vert → nettoyage
- [ ] reglages.choisir-la-langue-de-dictee.catalogue-vide : rouge → vert → nettoyage
- [ ] reglages.choisir-le-micro.liste : rouge → vert → nettoyage
- [ ] reglages.choisir-le-micro.choisi-debranche (affichage) : rouge → vert → nettoyage
- [ ] reglages.choisir-le-micro.aucun-micro-branche : rouge → vert → nettoyage
- [ ] reglages.choisir-le-micro.noms-identiques (affichage) : rouge → vert → nettoyage
- [ ] reglages.choisir-le-micro.nom-unicode : rouge → vert → nettoyage
- [ ] reglages.choisir-le-micro.rebranche (affichage) : rouge → vert → nettoyage
- [ ] reglages.choisir-le-micro.liste-relue-a-l-ouverture : rouge → vert → nettoyage
- [ ] reglages.choisir-le-micro.retour-au-micro-de-macos (partie 2, affichage) : rouge → vert → nettoyage
- [ ] raccourci.refuser-un-raccourci-de-macos.dans-le-fichier : rouge → vert → nettoyage

### Étape 5 — Cas d'usage WatchShortcut : choisir le raccourci
- [ ] raccourci.choisir.pas-de-bascule-pendant-l-attente (partie 2) : rouge → vert → nettoyage
- [ ] raccourci.choisir.s-applique-tout-de-suite (partie 2) : rouge → vert → nettoyage
- [ ] raccourci.choisir.fin-de-l-attente : rouge → vert → nettoyage
- [ ] raccourci.choisir.au-clavier (partie 2) : rouge → vert → nettoyage
- [ ] raccourci.choisir.modificateur-maintenu (partie 2) : rouge → vert → nettoyage
- [ ] raccourci.choisir.cote-de-la-touche-seule : rouge → vert → nettoyage
- [ ] raccourci.choisir.meme-raccourci : rouge → vert → nettoyage
- [ ] raccourci.choisir.pendant-la-dictee : rouge → vert → nettoyage
- [ ] raccourci.refuser-une-touche-de-texte.reste-en-attente : rouge → vert → nettoyage
- [ ] raccourci.refuser-un-geste-hors-des-formes.f13 (partie 2) : rouge → vert → nettoyage
- [ ] raccourci.refuser-un-geste-hors-des-formes.reste-en-attente : rouge → vert → nettoyage
- [ ] raccourci.refuser-un-geste-hors-des-formes.message-remplace : rouge → vert → nettoyage
- [ ] raccourci.refuser-un-raccourci-de-macos.spotlight (partie 2) : rouge → vert → nettoyage
- [ ] raccourci.refuser-un-raccourci-de-macos.autre-application : rouge → vert → nettoyage
- [ ] raccourci.refuser-un-raccourci-de-macos.reste-en-attente : rouge → vert → nettoyage
- [ ] raccourci.refuser-un-raccourci-de-macos.desactive-dans-macos : rouge → vert → nettoyage
- [ ] raccourci.refuser-un-raccourci-de-macos.modificateurs-differents : rouge → vert → nettoyage
- [ ] raccourci.refuser-un-raccourci-de-macos.catalogue-illisible : rouge → vert → nettoyage
- [ ] raccourci.annuler-l-attente.clic-ailleurs : rouge → vert → nettoyage
- [ ] raccourci.annuler-l-attente.second-clic (partie 2) : rouge → vert → nettoyage
- [ ] raccourci.annuler-l-attente.fermeture (partie 2) : rouge → vert → nettoyage
- [ ] raccourci.annuler-l-attente.perte-du-premier-plan (partie 2) : rouge → vert → nettoyage
- [ ] raccourci.retablir.deja-par-defaut (partie 2) : rouge → vert → nettoyage
- [ ] raccourci.retablir.pendant-l-attente : rouge → vert → nettoyage
- [ ] raccourci.retablir.efface-le-message : rouge → vert → nettoyage
- [ ] raccourci.retablir.s-applique-et-se-garde (partie 2) : rouge → vert → nettoyage
- [ ] reglages.ouvrir-une-seule-fenetre.rouverte-a-jour : rouge → vert → nettoyage

### Étape 6 — Cas d'usage SwitchLaunchAtLogin
- [ ] reglages.lancer-a-l-ouverture-de-session.defaut (partie 2) : rouge → vert → nettoyage
- [ ] reglages.lancer-a-l-ouverture-de-session.activer : rouge → vert → nettoyage
- [ ] reglages.lancer-a-l-ouverture-de-session.desactiver : rouge → vert → nettoyage
- [ ] reglages.lancer-a-l-ouverture-de-session.echec : rouge → vert → nettoyage
- [ ] reglages.lancer-a-l-ouverture-de-session.echec-de-la-desactivation : rouge → vert → nettoyage
- [ ] reglages.lancer-a-l-ouverture-de-session.message-efface : rouge → vert → nettoyage
- [ ] reglages.lancer-a-l-ouverture-de-session.etat-reel : rouge → vert → nettoyage
- [ ] reglages.lancer-a-l-ouverture-de-session.reponse-tardive : rouge → vert → nettoyage
- [ ] reglages.lancer-a-l-ouverture-de-session.deux-clics-rapides : rouge → vert → nettoyage
- [ ] reglages.lancer-a-l-ouverture-de-session.approbation-requise : rouge → vert → nettoyage

### Étape 7 — Cas d'usage Dictate : réglages en vigueur
- [ ] reglages.appliquer.tout-de-suite : rouge → vert → nettoyage
- [ ] reglages.appliquer.bips-pendant-la-dictee : rouge → vert → nettoyage
- [ ] reglages.appliquer.fichier-verrouille (partie 2, le bip) : rouge → vert → nettoyage
- [ ] reglages.choisir-la-langue-de-dictee.transmise-au-moteur : rouge → vert → nettoyage
- [ ] reglages.choisir-la-langue-de-dictee.choix-plus-transcrit : rouge → vert → nettoyage
- [ ] reglages.choisir-le-micro.choisi-debranche (moteur) : rouge → vert → nettoyage
- [ ] reglages.choisir-le-micro.choisi-branche : rouge → vert → nettoyage
- [ ] reglages.choisir-le-micro.noms-identiques (moteur) : rouge → vert → nettoyage
- [ ] reglages.choisir-le-micro.rebranche (moteur) : rouge → vert → nettoyage
- [ ] reglages.choisir-le-micro.debranche-pendant-la-dictee : rouge → vert → nettoyage
- [ ] reglages.choisir-le-micro.change-pendant-la-dictee : rouge → vert → nettoyage
- [ ] reglages.choisir-le-micro.retour-au-micro-de-macos (moteur) : rouge → vert → nettoyage
- [ ] reglages.rouvrir-l-accueil.bouton : rouge → vert → nettoyage
- [ ] reglages.rouvrir-l-accueil.pendant-la-dictee : rouge → vert → nettoyage

### Étape 8 — Adaptateur : fichier des réglages
- [ ] reglages.appliquer.relance : rouge → vert → nettoyage
- [ ] reglages.appliquer.valeurs-par-defaut (partie 3) : rouge → vert → nettoyage
- [ ] reglages.appliquer.enregistrement-entier : rouge → vert → nettoyage
- [ ] reglages.appliquer.premier-enregistrement : rouge → vert → nettoyage
- [ ] reglages.appliquer.changements-rapproches : rouge → vert → nettoyage
- [ ] reglages.appliquer.fichier-verrouille (partie 3) : rouge → vert → nettoyage
- [ ] reglages.appliquer.modification-externe : rouge → vert → nettoyage
- [ ] reglages.appliquer.modification-externe-puis-changement : rouge → vert → nettoyage
- [ ] reglages.appliquer.champ-inconnu-garde (partie 3) : rouge → vert → nettoyage
- [ ] reglages.lire-un-fichier-illisible.abime (partie 3) : rouge → vert → nettoyage
- [ ] reglages.lire-un-fichier-illisible.vide (classement et partie 3) : rouge → vert → nettoyage
- [ ] reglages.lire-un-fichier-illisible.tronque (classement et partie 3) : rouge → vert → nettoyage
- [ ] reglages.lire-un-fichier-illisible.pas-un-objet (classement) : rouge → vert → nettoyage
- [ ] reglages.lire-un-fichier-illisible.mis-de-cote-intact : rouge → vert → nettoyage
- [ ] reglages.lire-un-fichier-illisible.deux-fois : rouge → vert → nettoyage
- [ ] reglages.lire-un-fichier-illisible.valeur-invalide (partie 3) : rouge → vert → nettoyage
- [ ] reglages.lire-un-fichier-illisible.encodage-invalide (classement et partie 3) : rouge → vert → nettoyage
- [ ] reglages.lire-un-fichier-illisible.trop-gros (partie fichier) : rouge → vert → nettoyage
- [ ] reglages.lire-un-fichier-illisible.meme-seconde : rouge → vert → nettoyage
- [ ] reglages.lire-un-fichier-illisible.mise-de-cote-impossible : rouge → vert → nettoyage
- [ ] reglages.lire-un-fichier-illisible.lecture-refusee : rouge → vert → nettoyage
- [ ] reglages.lire-un-fichier-illisible.arret-brutal-pendant-la-mise-de-cote : rouge → vert → nettoyage
- [ ] raccourci.choisir.garde-apres-relance : rouge → vert → nettoyage
- [ ] raccourci.refuser-une-touche-de-texte.non-garde : rouge → vert → nettoyage
- [ ] raccourci.retablir.s-applique-et-se-garde (partie 3) : rouge → vert → nettoyage
- [ ] reglages.choisir-la-langue-de-dictee.choix-plus-transcrit-garde (partie 3) : rouge → vert → nettoyage
- [ ] reglages.choisir-le-micro.retour-au-micro-de-macos (partie 3) : rouge → vert → nettoyage

### Étape 9 — Adaptateurs Swift
- [ ] reglages.choisir-la-langue-de-dictee.catalogue-de-macos : rouge → vert → nettoyage
- [ ] reglages.choisir-le-micro.micro-ouvert-par-le-moteur : rouge → vert → nettoyage
- [ ] reglages.choisir-le-micro.micro-de-macos-ouvert-par-le-moteur : rouge → vert → nettoyage
- [ ] raccourci.refuser-un-raccourci-de-macos.spotlight (partie 3) : rouge → vert → nettoyage
- [ ] raccourci.choisir.s-applique-tout-de-suite (partie 3) : rouge → vert → nettoyage
- [ ] Marque des frappes simulées (SYNTHETIC_KEY_TAG) : rouge → vert → nettoyage

### Étape 10 — Interface AppKit des Réglages
- [ ] Libellés du raccourci et des micros, zones des messages, standard_key_action, textes et identifiants (sans fenêtre) : rouge → vert → nettoyage
- [ ] Fenêtre des Réglages (niveau 3) : rouge → vert → nettoyage

### Étape 11 — Assemblage et bout en bout
- [ ] reglages.appliquer.libelles : rouge → vert → nettoyage
- [ ] reglages.recevoir-la-dictee.champ-de-texte : rouge → vert → nettoyage
- [ ] reglages.recevoir-la-dictee.aucun-reglage-change : rouge → vert → nettoyage
- [ ] reglages.recevoir-la-dictee.controle-raccourci-en-attente : rouge → vert → nettoyage
- [ ] reglages.ouvrir-une-seule-fenetre.depuis-le-menu : rouge → vert → nettoyage
- [ ] reglages.ouvrir-une-seule-fenetre.ramenee-au-premier-plan : rouge → vert → nettoyage
- [ ] raccourci.choisir.combinaison (partie 4) : rouge → vert → nettoyage
- [ ] raccourci.choisir.pas-de-bascule-pendant-l-attente (partie 4) : rouge → vert → nettoyage
- [ ] raccourci.choisir.au-clavier (partie 4) : rouge → vert → nettoyage
- [ ] raccourci.annuler-l-attente.second-clic (partie 4) : rouge → vert → nettoyage
- [ ] raccourci.annuler-l-attente.fermeture (partie 4) : rouge → vert → nettoyage
- [ ] raccourci.annuler-l-attente.perte-du-premier-plan (partie 4) : rouge → vert → nettoyage
- [ ] reglages.lire-un-fichier-illisible.trop-gros (icône en 2 s) : rouge → vert → nettoyage
- [ ] reglages.rouvrir-l-accueil.double-clic (attend la fonction Accueil) : rouge → vert → nettoyage

### Critères que le plan technique n'attribue à aucune étape
- [ ] reglages.appliquer.fichier-verrouille-sous-le-controle-change : rouge → vert → nettoyage
- [ ] reglages.recevoir-la-dictee.essai-jamais-enregistre : rouge → vert → nettoyage
- [ ] reglages.recevoir-la-dictee.raccourcis-d-edition : rouge → vert → nettoyage
- [ ] reglages.recevoir-la-dictee.raccourcis-d-edition-champ-vide : rouge → vert → nettoyage
- [ ] reglages.lancer-a-l-ouverture-de-session.approbation-demandee-a-l-ouverture : rouge → vert → nettoyage
- [ ] reglages.lancer-a-l-ouverture-de-session.fichier-sans-effet : rouge → vert → nettoyage
- [ ] reglages.lire-un-fichier-illisible.taille-limite : rouge → vert → nettoyage
- [ ] reglages.ouvrir-une-seule-fenetre.sans-focus-a-l-ouverture : rouge → vert → nettoyage
- [ ] reglages.ouvrir-une-seule-fenetre.cmd-w-ferme : rouge → vert → nettoyage
- [ ] raccourci.choisir.deux-modificateurs-maintenus : rouge → vert → nettoyage
- [ ] raccourci.choisir.ordre-des-modificateurs : rouge → vert → nettoyage
- [ ] raccourci.choisir.cmd-w-pendant-l-attente : rouge → vert → nettoyage

### Fin
- [ ] Étape 12 — Ontologie et traçabilité (noms de code listés dans « Données » du plan technique, reportés par la session principale)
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
| Étapes 2 à 12 | ❌ non fait | hors de cette passe |

## Rapport de cohérence
- Écarts trouvés :
  - Champ `Settings::dictation_shortcut` reporté à l'étape 2 (évolution voulue, à valider) : le plan le place à l'étape 1, mais son décodage passe par `DictationShortcut::from_stored`, qui repasse par `from_gesture` (étape 2, `domain::shortcut`). L'écrire à l'étape 1 aurait demandé de coder les formes et refus du raccourci sans leurs critères, ou de recopier la règle. À l'étape 1, `StoredFields` a déjà son champ `dictation_shortcut`, lu mais pas encore décodé, et `stored_fields` l'écrit absent. L'étape 2 doit : ajouter `Settings::dictation_shortcut`, le décoder dans `Settings::from_fields`, l'écrire dans `stored_fields`, compléter `valeurs-par-defaut` et `valeur-invalide` (« Maj+A » refusé → aucun choix, « ⌘ droite » en vigueur) et la propriété d'aller-retour. Tant que ce n'est pas fait, réécrire le fichier perdrait le raccourci : aucun chemin d'écriture n'existe encore (étapes 4 et 8).
  - `MicrophoneLabel::Numbered(String, usize)` au lieu de `u8` (dérive mineure, évolution voulue) : un rang en `u8` aurait demandé une valeur de repli au-delà de 255 micros de même nom ; `usize` n'en demande aucune.
  - Hypothèse de détail (doute, à reporter par le QA s'il le juge utile) : une langue de dictée ou un identifiant de micro vides dans le fichier sont des valeurs mal formées (défaut de ce seul champ). Prouvé par `lecture::an_empty_language_or_microphone_identifier_is_malformed`.
  - Fichiers touchés hors de `domain::settings` (changement de contenu de `MicrophoneChoice::Chosen` voulu par le plan) : `crates/domain/tests/dictee/autorisations_et_micro.rs` et `crates/application/tests/dicter/demarrer.rs`, aides de test seulement (le micro choisi porte un nom). Aucun code de `domain::dictation` ni de l'application n'a changé.
  - Critères que le plan technique n'attribue à aucune étape : listés dans « Tâches » ci-dessus (douze critères) ; à attribuer par l'architecte.
- Décisions à valider : report du champ du raccourci à l'étape 2 (ci-dessus).
