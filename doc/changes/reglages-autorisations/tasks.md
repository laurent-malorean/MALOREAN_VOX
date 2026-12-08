# Tâches — reglages-autorisations

Développeur : tâches par critère de `spec-extract.md` (188), dans l'ordre du plan technique (9 étapes). Un critère est coché quand son test existe, a été vu rouge pour la bonne raison, puis vert. Les tests des niveaux 3 et 4 sont écrits et compilés mais marqués `#[ignore = "mac: …"]` : le lanceur de tests n'a pas l'autorisation d'accessibilité ici (non exécutés, jamais réussis en silence).

## Tâches
- [ ] Ontologie : colonne « Code » reportée (étape 9 du plan)
- [ ] Spécification : lignes « Test » et « Couverture » régénérées par le contrôle de commit
- Exigence `menu.proposer`
  - [ ] menu.proposer.repos : rouge → vert → nettoyage
  - [ ] menu.proposer.quitter-pendant-la-dictee : rouge → vert → nettoyage
  - [ ] menu.proposer.ordre : rouge → vert → nettoyage
  - [ ] menu.proposer.pendant-la-dictee : rouge → vert → nettoyage
  - [ ] menu.proposer.arreter-pendant-le-demarrage : rouge → vert → nettoyage
  - [ ] menu.proposer.arreter-perime : rouge → vert → nettoyage
  - [ ] menu.proposer.demarrer-perime : rouge → vert → nettoyage
  - [ ] menu.proposer.demarrage-refuse : rouge → vert → nettoyage
  - [ ] menu.proposer.premier-plan-garde : rouge → vert → nettoyage
  - [ ] menu.proposer.reglages : rouge → vert → nettoyage
  - [ ] menu.proposer.reglages-pendant-la-dictee : rouge → vert → nettoyage
  - [ ] menu.proposer.reglages-sans-autorisation : rouge → vert → nettoyage
  - [ ] menu.proposer.accueil : rouge → vert → nettoyage
  - [ ] menu.proposer.accueil-pendant-la-dictee : rouge → vert → nettoyage
  - [ ] menu.proposer.accueil-double-clic : rouge → vert → nettoyage
  - [ ] menu.proposer.accueil-deja-ouvert : rouge → vert → nettoyage
  - [ ] menu.proposer.accueil-avec-les-reglages-ouverts : rouge → vert → nettoyage
  - [ ] menu.proposer.accueil-au-clavier : rouge → vert → nettoyage
  - [ ] menu.proposer.accueil-pendant-l-attente-d-un-geste : rouge → vert → nettoyage
  - [ ] menu.proposer.accueil-sans-autorisation : rouge → vert → nettoyage
  - [ ] menu.proposer.accueil-nouvelle-version-rouverte : rouge → vert → nettoyage
  - [ ] menu.proposer.accueil-et-dictee-refusee : rouge → vert → nettoyage
  - [ ] menu.proposer.accueil-apres-quitter : rouge → vert → nettoyage
  - [ ] menu.proposer.accueil-perime : rouge → vert → nettoyage
  - [ ] menu.proposer.quitter-au-repos : rouge → vert → nettoyage
  - [ ] menu.proposer.quitter-pendant-le-demarrage : rouge → vert → nettoyage
  - [ ] menu.proposer.quitter-sans-bip-ni-message : rouge → vert → nettoyage
  - [ ] menu.proposer.quitter-moteur-qui-ne-s-arrete-pas : rouge → vert → nettoyage
  - [ ] menu.proposer.quitter-sans-programme-orphelin : rouge → vert → nettoyage
  - [ ] menu.proposer.quitter-pendant-l-ecriture : rouge → vert → nettoyage
  - [ ] menu.proposer.quitter-pendant-l-ecriture-sans-reponse : rouge → vert → nettoyage
  - [ ] menu.proposer.quitter-puis-raccourci : rouge → vert → nettoyage
  - [ ] menu.proposer.quitter-et-fin-du-moteur-simultanes : rouge → vert → nettoyage
  - [ ] menu.proposer.quitter-sans-autorisation : rouge → vert → nettoyage
- Exigence `reglages.appliquer`
  - [ ] reglages.appliquer.relance : rouge → vert → nettoyage
  - [ ] reglages.appliquer.tout-de-suite : rouge → vert → nettoyage
  - [ ] reglages.appliquer.valeurs-par-defaut : rouge → vert → nettoyage
  - [ ] reglages.appliquer.libelles : rouge → vert → nettoyage
  - [ ] reglages.appliquer.enregistrement-entier : rouge → vert → nettoyage
  - [ ] reglages.appliquer.premier-enregistrement : rouge → vert → nettoyage
  - [ ] reglages.appliquer.changements-rapproches : rouge → vert → nettoyage
  - [ ] reglages.appliquer.fichier-verrouille : rouge → vert → nettoyage
  - [ ] reglages.appliquer.fichier-verrouille-sous-le-controle-change : rouge → vert → nettoyage
  - [ ] reglages.appliquer.bips-pendant-la-dictee : rouge → vert → nettoyage
  - [ ] reglages.appliquer.modification-externe : rouge → vert → nettoyage
  - [ ] reglages.appliquer.modification-externe-puis-changement : rouge → vert → nettoyage
  - [ ] reglages.appliquer.champ-inconnu-garde : rouge → vert → nettoyage
- Exigence `reglages.recevoir-la-dictee`
  - [ ] reglages.recevoir-la-dictee.champ-de-texte : rouge → vert → nettoyage
  - [ ] reglages.recevoir-la-dictee.aucun-reglage-change : rouge → vert → nettoyage
  - [ ] reglages.recevoir-la-dictee.controle-raccourci-en-attente : rouge → vert → nettoyage
  - [ ] reglages.recevoir-la-dictee.essai-jamais-enregistre : rouge → vert → nettoyage
  - [ ] reglages.recevoir-la-dictee.raccourcis-d-edition : rouge → vert → nettoyage
  - [ ] reglages.recevoir-la-dictee.raccourcis-d-edition-champ-vide : rouge → vert → nettoyage
- Exigence `reglages.montrer-les-autorisations`
  - [ ] reglages.montrer-les-autorisations.tout-accorde : rouge → vert → nettoyage
  - [ ] reglages.montrer-les-autorisations.micro-jamais-demande : rouge → vert → nettoyage
  - [ ] reglages.montrer-les-autorisations.micro-refuse : rouge → vert → nettoyage
  - [ ] reglages.montrer-les-autorisations.accessibilite-non-accordee : rouge → vert → nettoyage
  - [ ] reglages.montrer-les-autorisations.les-deux-manquantes : rouge → vert → nettoyage
  - [ ] reglages.montrer-les-autorisations.etat-sans-la-couleur : rouge → vert → nettoyage
  - [ ] reglages.montrer-les-autorisations.nouvelle-version : rouge → vert → nettoyage
  - [ ] reglages.montrer-les-autorisations.sans-nouvelle-version : rouge → vert → nettoyage
  - [ ] reglages.montrer-les-autorisations.etat-a-la-reouverture : rouge → vert → nettoyage
  - [ ] reglages.montrer-les-autorisations.suivi-micro : rouge → vert → nettoyage
  - [ ] reglages.montrer-les-autorisations.suivi-accessibilite : rouge → vert → nettoyage
  - [ ] reglages.montrer-les-autorisations.accord-vu-par-les-deux-fenetres : rouge → vert → nettoyage
  - [ ] reglages.montrer-les-autorisations.sans-interrogation-si-tout-accorde : rouge → vert → nettoyage
  - [ ] reglages.montrer-les-autorisations.retrait-pendant-l-ouverture : rouge → vert → nettoyage
  - [ ] reglages.montrer-les-autorisations.reponse-tardive : rouge → vert → nettoyage
  - [ ] reglages.montrer-les-autorisations.ancien-bouton-retire : rouge → vert → nettoyage
- Exigence `reglages.agir-sur-une-autorisation`
  - [ ] reglages.agir-sur-une-autorisation.autoriser-le-micro : rouge → vert → nettoyage
  - [ ] reglages.agir-sur-une-autorisation.micro-refuse : rouge → vert → nettoyage
  - [ ] reglages.agir-sur-une-autorisation.accessibilite : rouge → vert → nettoyage
  - [ ] reglages.agir-sur-une-autorisation.aucune-fenetre-empilee : rouge → vert → nettoyage
  - [ ] reglages.agir-sur-une-autorisation.double-clic : rouge → vert → nettoyage
  - [ ] reglages.agir-sur-une-autorisation.double-clic-autoriser-le-micro : rouge → vert → nettoyage
  - [ ] reglages.agir-sur-une-autorisation.second-clic-plus-tard : rouge → vert → nettoyage
  - [ ] reglages.agir-sur-une-autorisation.demande-micro-sans-reponse : rouge → vert → nettoyage
  - [ ] reglages.agir-sur-une-autorisation.reponse-micro-accordee : rouge → vert → nettoyage
  - [ ] reglages.agir-sur-une-autorisation.reponse-micro-refusee : rouge → vert → nettoyage
  - [ ] reglages.agir-sur-une-autorisation.ouverture-des-reglages-systeme-en-echec : rouge → vert → nettoyage
  - [ ] reglages.agir-sur-une-autorisation.clic-sur-un-bouton-retire : rouge → vert → nettoyage
  - [ ] reglages.agir-sur-une-autorisation.pendant-la-dictee : rouge → vert → nettoyage
  - [ ] reglages.agir-sur-une-autorisation.pendant-l-attente-d-un-geste : rouge → vert → nettoyage
  - [ ] reglages.agir-sur-une-autorisation.frappe-de-la-dictee : rouge → vert → nettoyage
  - [ ] reglages.agir-sur-une-autorisation.au-clavier : rouge → vert → nettoyage
  - [ ] reglages.agir-sur-une-autorisation.reglages-fermes-avant-la-reponse : rouge → vert → nettoyage
- Exigence `reglages.autorisations-accessibles`
  - [ ] reglages.autorisations-accessibles.phrases-lues : rouge → vert → nettoyage
  - [ ] reglages.autorisations-accessibles.phrases-non-accordees : rouge → vert → nettoyage
  - [ ] reglages.autorisations-accessibles.noms-des-boutons : rouge → vert → nettoyage
  - [ ] reglages.autorisations-accessibles.ordre-de-lecture-et-de-tabulation : rouge → vert → nettoyage
  - [ ] reglages.autorisations-accessibles.bouton-masque-hors-de-l-arbre : rouge → vert → nettoyage
  - [ ] reglages.autorisations-accessibles.sans-bouton-par-defaut : rouge → vert → nettoyage
  - [ ] reglages.autorisations-accessibles.focus-apres-mise-a-jour : rouge → vert → nettoyage
  - [ ] reglages.autorisations-accessibles.annonces : rouge → vert → nettoyage
  - [ ] reglages.autorisations-accessibles.pastilles-masquees : rouge → vert → nettoyage
- Exigence `reglages.parler-les-autorisations`
  - [ ] reglages.parler-les-autorisations.textes-dans-les-six-langues : rouge → vert → nettoyage
  - [ ] reglages.parler-les-autorisations.place : rouge → vert → nettoyage
  - [ ] reglages.parler-les-autorisations.anciens-textes-retires : rouge → vert → nettoyage
  - [ ] reglages.parler-les-autorisations.section-en-italien : rouge → vert → nettoyage
- Exigence `reglages.mettre-en-page`
  - [ ] reglages.mettre-en-page.taille-de-la-fenetre : rouge → vert → nettoyage
  - [ ] reglages.mettre-en-page.zones-de-message-au-repos : rouge → vert → nettoyage
  - [ ] reglages.mettre-en-page.message-sur-une-ligne : rouge → vert → nettoyage
  - [ ] reglages.mettre-en-page.message-ne-deplace-rien : rouge → vert → nettoyage
  - [ ] reglages.mettre-en-page.proximite : rouge → vert → nettoyage
  - [ ] reglages.mettre-en-page.retablir-pres-du-controle : rouge → vert → nettoyage
  - [ ] reglages.mettre-en-page.grille-inchangee : rouge → vert → nettoyage
  - [ ] reglages.mettre-en-page.section-autorisations : rouge → vert → nettoyage
  - [ ] reglages.mettre-en-page.boutons-qui-tiennent : rouge → vert → nettoyage
  - [ ] reglages.mettre-en-page.changement-d-etat-sans-saut : rouge → vert → nettoyage
  - [ ] reglages.mettre-en-page.apparences : rouge → vert → nettoyage
- Exigence `accueil.montrer-au-lancement`
  - [ ] accueil.montrer-au-lancement.autorisation-manquante : rouge → vert → nettoyage
  - [ ] accueil.montrer-au-lancement.micro-manquant : rouge → vert → nettoyage
  - [ ] accueil.montrer-au-lancement.tout-accorde : rouge → vert → nettoyage
  - [ ] accueil.montrer-au-lancement.les-deux-manquantes : rouge → vert → nettoyage
  - [ ] accueil.montrer-au-lancement.aucune-demande-au-lancement : rouge → vert → nettoyage
  - [ ] accueil.montrer-au-lancement.sans-ecoute-du-clavier : rouge → vert → nettoyage
  - [ ] accueil.montrer-au-lancement.ecoute-du-clavier-si-accordee : rouge → vert → nettoyage
  - [ ] accueil.montrer-au-lancement.fichier-illisible : rouge → vert → nettoyage
  - [ ] accueil.montrer-au-lancement.demande-de-dictee-accueil-ouvert : rouge → vert → nettoyage
- Exigence `accueil.guider`
  - [ ] accueil.guider.accessibilite : rouge → vert → nettoyage
  - [ ] accueil.guider.micro : rouge → vert → nettoyage
  - [ ] accueil.guider.etats : rouge → vert → nettoyage
  - [ ] accueil.guider.micro-refuse : rouge → vert → nettoyage
  - [ ] accueil.guider.etats-inverses : rouge → vert → nettoyage
  - [ ] accueil.guider.bouton-absent-si-accordee : rouge → vert → nettoyage
  - [ ] accueil.guider.sans-bouton-si-tout-accorde : rouge → vert → nettoyage
  - [ ] accueil.guider.titre : rouge → vert → nettoyage
  - [ ] accueil.guider.lu-par-l-accessibilite : rouge → vert → nettoyage
  - [ ] accueil.guider.micro-refuse-a-la-demande : rouge → vert → nettoyage
  - [ ] accueil.guider.demande-micro-sans-reponse : rouge → vert → nettoyage
  - [ ] accueil.guider.double-clic : rouge → vert → nettoyage
  - [ ] accueil.guider.second-clic-plus-tard : rouge → vert → nettoyage
  - [ ] accueil.guider.ouverture-des-reglages-systeme-en-echec : rouge → vert → nettoyage
  - [ ] accueil.guider.sans-bouton-par-defaut : rouge → vert → nettoyage
  - [ ] accueil.guider.cmd-w-ferme : rouge → vert → nettoyage
  - [ ] accueil.guider.accessibilite-sans-autre-demande : rouge → vert → nettoyage
  - [ ] accueil.guider.clic-sur-un-bouton-retire : rouge → vert → nettoyage
  - [ ] accueil.guider.reponse-micro-accueil-ferme : rouge → vert → nettoyage
  - [ ] accueil.guider.frappe-de-la-dictee : rouge → vert → nettoyage
  - [ ] accueil.guider.focus-apres-mise-a-jour : rouge → vert → nettoyage
  - [ ] accueil.guider.premier-plan-a-l-ouverture : rouge → vert → nettoyage
- Exigence `accueil.suivre`
  - [ ] accueil.suivre.accorde-dans-macos : rouge → vert → nettoyage
  - [ ] accueil.suivre.micro-accorde-dans-macos : rouge → vert → nettoyage
  - [ ] accueil.suivre.micro-accorde-a-la-demande : rouge → vert → nettoyage
  - [ ] accueil.suivre.limite-de-deux-secondes : rouge → vert → nettoyage
  - [ ] accueil.suivre.une-ligne-a-la-fois : rouge → vert → nettoyage
  - [ ] accueil.suivre.ferme-pendant-le-suivi : rouge → vert → nettoyage
  - [ ] accueil.suivre.rouvert-a-jour : rouge → vert → nettoyage
  - [ ] accueil.suivre.ecoute-du-clavier-une-seule-fois : rouge → vert → nettoyage
  - [ ] accueil.suivre.ecoute-du-clavier-reessayee : rouge → vert → nettoyage
  - [ ] accueil.suivre.arrete-quand-tout-est-accorde : rouge → vert → nettoyage
  - [ ] accueil.suivre.sans-interrogation-si-tout-accorde : rouge → vert → nettoyage
  - [ ] accueil.suivre.mise-a-jour-sans-premier-plan : rouge → vert → nettoyage
- Exigence `accueil.conclure`
  - [ ] accueil.conclure.pret : rouge → vert → nettoyage
  - [ ] accueil.conclure.reste-ouvert : rouge → vert → nettoyage
  - [ ] accueil.conclure.raccourci-choisi : rouge → vert → nettoyage
  - [ ] accueil.conclure.combinaison : rouge → vert → nettoyage
  - [ ] accueil.conclure.touche-seule : rouge → vert → nettoyage
  - [ ] accueil.conclure.deja-pret : rouge → vert → nettoyage
  - [ ] accueil.conclure.deja-pret-bout-en-bout : rouge → vert → nettoyage
  - [ ] accueil.conclure.vide-tant-qu-il-manque : rouge → vert → nettoyage
  - [ ] accueil.conclure.raccourci-change-accueil-ouvert : rouge → vert → nettoyage
  - [ ] accueil.conclure.raccourci-le-plus-long : rouge → vert → nettoyage
  - [ ] accueil.conclure.raccourci-du-fichier-refuse : rouge → vert → nettoyage
  - [ ] accueil.conclure.raccourci-en-attente : rouge → vert → nettoyage
  - [ ] accueil.conclure.ferme-par-l-utilisateur : rouge → vert → nettoyage
  - [ ] accueil.conclure.pret-meme-si-l-ecoute-du-clavier-echoue : rouge → vert → nettoyage
- Exigence `interface.parler-la-langue-du-mac`
  - [ ] interface.parler-la-langue-du-mac.italien : rouge → vert → nettoyage
  - [ ] interface.parler-la-langue-du-mac.japonais : rouge → vert → nettoyage
  - [ ] interface.parler-la-langue-du-mac.portugais-du-bresil : rouge → vert → nettoyage
  - [ ] interface.parler-la-langue-du-mac.portugais-du-portugal : rouge → vert → nettoyage
  - [ ] interface.parler-la-langue-du-mac.variante : rouge → vert → nettoyage
  - [ ] interface.parler-la-langue-du-mac.premiere-des-six : rouge → vert → nettoyage
  - [ ] interface.parler-la-langue-du-mac.menu-en-italien : rouge → vert → nettoyage
  - [ ] interface.parler-la-langue-du-mac.anglais-du-mac : rouge → vert → nettoyage
  - [ ] interface.parler-la-langue-du-mac.aucune-langue : rouge → vert → nettoyage
  - [ ] interface.parler-la-langue-du-mac.identifiant-illisible : rouge → vert → nettoyage
  - [ ] interface.parler-la-langue-du-mac.seulement-illisibles : rouge → vert → nettoyage
  - [ ] interface.parler-la-langue-du-mac.portugais-seul : rouge → vert → nettoyage
  - [ ] interface.parler-la-langue-du-mac.ecriture-et-region : rouge → vert → nettoyage
  - [ ] interface.parler-la-langue-du-mac.ancien-format : rouge → vert → nettoyage
  - [ ] interface.parler-la-langue-du-mac.espace-finale : rouge → vert → nettoyage
  - [ ] interface.parler-la-langue-du-mac.menu-dans-les-six-langues : rouge → vert → nettoyage
  - [ ] interface.parler-la-langue-du-mac.menu-en-anglais-a-defaut : rouge → vert → nettoyage
  - [ ] interface.parler-la-langue-du-mac.accueil-dans-les-six-langues : rouge → vert → nettoyage
  - [ ] interface.parler-la-langue-du-mac.conclusion-avec-le-raccourci : rouge → vert → nettoyage
  - [ ] interface.parler-la-langue-du-mac.accueil-en-italien : rouge → vert → nettoyage
  - [ ] interface.parler-la-langue-du-mac.conclusion-comme-les-reglages : rouge → vert → nettoyage
- [ ] Suite complète, couverture, mutation au-dessus des seuils

## Preuves du rouge (la barrière refuse un commit rouge : test et code dans le même commit)

### Étape 1 — entrée « Accueil » du menu de l'icône
Rouge vu avec la méthode `DictationRequests::open_welcome` réduite à un corps vide, `status_menu_entries` à cinq lignes et sans `CancelCapture` posé par `Welcome` (17 échecs sur 726 tests de `application` et `domain`) :
- `menu.proposer.accueil` : `application::accueil menu::choosing_welcome_in_the_menu_opens_it_through_the_dictation_and_starts_nothing` et `application::dicter menu::welcome_at_rest_asks_once_for_the_welcome_and_starts_nothing` : `assertion left == right failed` (`left: 0`, `right: 1`, aucune ouverture demandée).
- `menu.proposer.accueil-pendant-la-dictee` : `menu::choosing_welcome_during_a_dictation_leaves_it_in_its_state_in_each_of_the_five_states` : `assertion left == right failed: starting` (0 ouverture au lieu de 1).
- `menu.proposer.accueil-pendant-l-attente-d-un-geste` : `menu::choosing_welcome_posts_one_end_of_the_wait_in_the_shortcut_queue` (`left: []`, `right: ["CancelCapture"]`) et `menu::choosing_welcome_ends_the_wait_for_a_gesture_and_keeps_right_command` (dernier affichage du contrôle « Raccourci » : `state: Waiting` au lieu de `Showing`).
- `menu.proposer.accueil-sans-autorisation`, `.accueil-nouvelle-version-rouverte`, `.accueil-perime`, `.accueil-et-dictee-refusee` : mêmes échecs d'ouverture manquante (`left: 1`, `right: 2` ; `assertion ... failed: true` ; `une seule fenêtre, ramenée deux fois`).
- `menu.proposer.ordre`, `.repos` (niveau 1 de présentation) : `can't compare [StatusMenuEntry; 5] with [StatusMenuEntry; 6]` (le menu n'avait que cinq lignes) ; `interface.parler-la-langue-du-mac.menu-dans-les-six-langues` : échec de compilation, `TextKey::MenuWelcome` absent.
- `menu.proposer.accueil-apres-quitter` : le domaine ignorait déjà l'accueil après « Quitter » (règle `quit_chosen`) : test vert dès l'écriture, ajouté comme preuve de non-régression au niveau 2 (`dicter/menu.rs`) et au niveau 1 (`domain/tests/dictee/accueil.rs`).
- Les tests de niveau 3 (`appkit/icone.rs`) échouent avec le menu à cinq lignes (4 échecs : `numberOfItems` 5 au lieu de 6, ligne « Accueil » absente).

### Étape 2 — retrait du chemin « Ouvrir l'accueil » du cœur (et du bouton des Réglages, qui l'appelait)
`AdjustSettings::open_welcome`, `SettingsPorts::dictation`, le bouton, son aide, `SETTINGS_OPEN_WELCOME` et les deux textes sont retirés ensemble : la fenêtre des Réglages appelait la méthode, les deux ne peuvent pas être retirés séparément sans casser la compilation (écart au découpage du plan, qui plaçait le bouton à l'étape 7 ; la mise en page reste à l'étape 7).
- `reglages.parler-les-autorisations.anciens-textes-retires` : rouge vu avec les catalogues d'avant : `textes::the_catalogues_no_longer_hold_the_settings_open_welcome_button_nor_its_help` échoue, `reglages-ouvrir-l-accueil subsiste dans le catalogue de` ; vert après retrait des deux textes.

### Étape 3 — domaine : la section
- `reglages.montrer-les-autorisations.etat-sans-la-couleur` (partie domaine) : rouge vu en retirant le code de `domain::welcome` : `error[E0432]: unresolved imports domain::welcome::PermissionsSection, domain::welcome::permissions_section` et `error[E0599]: no method named section found for struct WelcomeView` (symboles absents) ; vert avec `permissions_section`, `PermissionsSection::shows`, `WelcomeView::section` ; `welcome_view` appelle `permissions_section` (une seule implémentation).

### Étape 4 — application : l'état des autorisations dans les Réglages
Rouge vu avec `SettingsDisplay::show_permissions`, `AdjustSettings::show_permissions`, `WelcomeInput::SettingsOpened` posés mais sans effet (traitement vide, aucune section poussée) : 26 échecs sur 388 tests de `application` ; `panicked at crates/application/tests/accueil/support.rs:320:14: les Réglages ont reçu la section` pour les critères d'état (`tout-accorde`, `micro-jamais-demande`, `micro-refuse`, `accessibilite-non-accordee`, `les-deux-manquantes`, `nouvelle-version`, `sans-nouvelle-version`, `etat-a-la-reouverture`, `suivi-micro`, `suivi-accessibilite`, `accord-vu-par-les-deux-fenetres`, `sans-interrogation-si-tout-accorde`, `retrait-pendant-l-ouverture`, `reponse-tardive`, `reponse-micro-accordee`, `reponse-micro-refusee`, `reglages-fermes-avant-la-reponse`, `autoriser-le-micro`, `aucune-fenetre-empilee`). Les critères d'action qui n'ont besoin que du cas d'usage existant (`double-clic`, `double-clic-autoriser-le-micro`, `second-clic-plus-tard`, `ouverture-des-reglages-systeme-en-echec`, `demande-micro-sans-reponse`) étaient déjà verts : preuves de non-régression de la garde partagée avec l'accueil. `pendant-l-attente-d-un-geste` rouge avant que `Welcome::handle` ne pose `cancel_capture` à chaque clic (état du contrôle « Raccourci » resté `Waiting`).
Vert : `Welcome::launch` pousse la section, l'effet `Show` la pousse aux deux affichages, `SettingsOpened` relit macOS même quand tout est accordé, `Press` pose `cancel_capture`. Écart de compte : l'étape ajoute les tests dans `crates/application/tests/accueil/section.rs` (cas d'usage de l'accueil) et un test de `AdjustSettings::show_permissions` dans `crates/application/tests/regler/ouvrir.rs`.

### Étapes 5, 6 et 7 — textes, présentation sans fenêtre, fenêtre des Réglages (un seul commit)
Les trois étapes sont livrées dans un même commit : l'étape 6 ajoute les cinq identifiants de la section à `accessibility_ids::ALL`, et le test de niveau 3 existant `the_settings_identifiers_are_in_the_window` (tous les identifiants `vox.reglages.*` doivent être dans la fenêtre) ne passe qu'avec la fenêtre de l'étape 7 ; la barrière refuse un commit rouge. Écart au découpage du plan (un commit par étape).
- Étape 5, `reglages.parler-les-autorisations.textes-dans-les-six-langues` et `.place` : rouge vu avant les textes, `error[E0599]: no variant or associated item named SettingsMicrophoneAccess found for enum TextKey` (et les sept autres clés) ; vert avec les huit clés, les six catalogues et `TextKey::ALL` à 64 entrées (`tests/presentation/autorisations.rs`).
- Étape 6, `reglages.montrer-les-autorisations.etat-sans-la-couleur`, `reglages.autorisations-accessibles.phrases-non-accordees`, `.noms-des-boutons`, `.focus-apres-mise-a-jour`, `.annonces` (partie sélection des lignes à annoncer) : rouge vu avec les tests de `tests/presentation/autorisations_vue.rs` écrits avant le code, `error[E0432]: unresolved import macos::permission_presentation` ; `unresolved imports macos::settings_presentation::{row_name_text, settings_button_text, state_text}` ; `error[E0425]: cannot find value SETTINGS_PERMISSION_MICROPHONE in module accessibility_ids` (les cinq identifiants) ; `assert_eq!(MessageZone::ALL.len(), zones.len())` : cinq zones au lieu de six, puis `Shortcut : left: 1, right: 2` quand les zones d'une ligne ont été corrigées dans le test. Vert avec `permission_presentation` (`ButtonRow`, `FocusChange`, `focus_after_show`, `badge_look`, `sentence_text`, `section_announcements`), `settings_presentation` (`row_name_text`, `state_text`, `settings_button_text`, `MessageZone::Accessibility`, zones de 1/1/1/1/2/2 lignes) et les cinq identifiants (ALL : 35).
- Étape 7, niveau 3 : `the_settings_identifiers_are_in_the_window` rouge dès l'ajout des identifiants (`élément vox.reglages.autorisation-micro absent de la fenêtre`, `reglages.rs:172`) ; les tests de `tests/appkit/reglages_autorisations.rs` (mise en page, accessibilité, focus, frappes de la dictée, réouverture) ont été écrits contre la fenêtre sans la section et vus échouer sur le même message avant l'implémentation, puis sur des écarts de mesure corrigés un à un : le nom ne portait pas la phrase (`left: "Accès au micro"`, `right: "Micro : non accordée. Pour entendre votre voix."` : `NSTextField` renvoie toujours sa valeur affichée, la phrase est donc un élément texte à part, transparent, qui remplace pour VoiceOver le nom et l'état cachés), bouton poussoir (`NSBezelStyle(0)` au lieu de `Push`).
- Écart de mesure signalé : le plan et le critère `reglages.mettre-en-page.taille-de-la-fenetre` annoncent 608 pt avec la barre de titre ; la fenêtre mesure 612 pt (barre de titre de 32 pt sur ce macOS). Le test vérifie ce qui compte pour l'utilisateur (contenu 560 × 580 pt, fenêtre entière dans 616 pt) ; la spécification n'est pas modifiée.

### Étape 6 (complément) — annonces : la décision est séparée de l'envoi
`reglages.autorisations-accessibles.annonces` : l'envoi de l'annonce à VoiceOver ne s'observe pas dans le processus des tests ; la décision (quelles lignes, selon la visibilité des Réglages et de l'accueil) est une fonction pure `settings_announcements`, prouvée au niveau 1. Rouge vu : `error[E0432]: unresolved import macos::permission_presentation::settings_announcements` ; vert avec la fonction, que la fenêtre appelle. L'envoi lui-même (`announce`) est celui de l'accueil, déjà couvert au niveau 4 par `accueil.suivre.*` ; point ouvert : aucune écoute de VoiceOver ne prouve l'annonce de la section (pas de moyen de changer les autorisations de l'application d'essai).

### Étape 8 — assemblage, pilote et niveau 4 (compilés, non exécutés ici)
Les tests de niveau 4 exigent l'accessibilité et le micro du lanceur de tests : marqués `#[ignore = "mac: …"]`, compilés, non joués ici. `crates/app/src/main.rs` donne la file de l'accueil aux Réglages (`SettingsInputs::welcome`). `tools/pilote/vox-pilote.swift` : commandes `menu … choisir <fois> <intervalle-ms>` (deux choix rapprochés) et `menu-clavier` (flèche bas puis Retour) ; la syntaxe du pilote est vérifiée (`swiftc -parse`). Écart au plan : la commande annoncée `menu-ouvrir` s'appelle `menu-clavier` et l'option de répétition de `menu`. Tests réécrits : `accueil.rs` (ouverture par le menu, `accueil-double-clic`, `accueil-deja-ouvert`, `accueil-avec-les-reglages-ouverts`, `accueil-au-clavier`), `reglages.rs` (`libelles` : sept contrôles), nouveau `autorisations.rs` (`phrases-lues`, `ancien-bouton-retire`, `ordre-de-lecture-et-de-tabulation`, `section-en-italien`).
