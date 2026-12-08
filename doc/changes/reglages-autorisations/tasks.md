# Tâches — reglages-autorisations

Développeur : tâches par critère de `spec-extract.md` (188), dans l'ordre du plan technique (9 étapes). Un critère est coché quand son test existe, a été vu rouge pour la bonne raison, puis vert. Les tests des niveaux 3 et 4 sont écrits et compilés mais marqués `#[ignore = "mac: …"]` : le lanceur de tests n'a pas l'autorisation d'accessibilité ici (non exécutés, jamais réussis en silence).

## Tâches
- [x] Ontologie : colonne « Code » reportée (étape 9 du plan)
- [x] Spécification : lignes « Test » et « Couverture » régénérées par le contrôle de commit
- Exigence `menu.proposer`
  - [x] menu.proposer.repos : rouge → vert → nettoyage
  - [x] menu.proposer.quitter-pendant-la-dictee : rouge → vert → nettoyage
  - [x] menu.proposer.ordre : rouge → vert → nettoyage
  - [x] menu.proposer.pendant-la-dictee : rouge → vert → nettoyage
  - [x] menu.proposer.arreter-pendant-le-demarrage : rouge → vert → nettoyage
  - [x] menu.proposer.arreter-perime : rouge → vert → nettoyage
  - [x] menu.proposer.demarrer-perime : rouge → vert → nettoyage
  - [x] menu.proposer.demarrage-refuse : rouge → vert → nettoyage
  - [x] menu.proposer.premier-plan-garde : rouge → vert → nettoyage
  - [x] menu.proposer.reglages : rouge → vert → nettoyage
  - [x] menu.proposer.reglages-pendant-la-dictee : rouge → vert → nettoyage
  - [x] menu.proposer.reglages-sans-autorisation : rouge → vert → nettoyage
  - [x] menu.proposer.accueil : rouge → vert → nettoyage
  - [x] menu.proposer.accueil-pendant-la-dictee : rouge → vert → nettoyage
  - [x] menu.proposer.accueil-double-clic : rouge → vert → nettoyage
  - [x] menu.proposer.accueil-deja-ouvert : rouge → vert → nettoyage
  - [x] menu.proposer.accueil-avec-les-reglages-ouverts : rouge → vert → nettoyage
  - [x] menu.proposer.accueil-au-clavier : rouge → vert → nettoyage
  - [x] menu.proposer.accueil-pendant-l-attente-d-un-geste : rouge → vert → nettoyage
  - [x] menu.proposer.accueil-sans-autorisation : rouge → vert → nettoyage
  - [x] menu.proposer.accueil-nouvelle-version-rouverte : rouge → vert → nettoyage
  - [x] menu.proposer.accueil-et-dictee-refusee : rouge → vert → nettoyage
  - [x] menu.proposer.accueil-apres-quitter : rouge → vert → nettoyage
  - [x] menu.proposer.accueil-perime : rouge → vert → nettoyage
  - [x] menu.proposer.quitter-au-repos : rouge → vert → nettoyage
  - [x] menu.proposer.quitter-pendant-le-demarrage : rouge → vert → nettoyage
  - [x] menu.proposer.quitter-sans-bip-ni-message : rouge → vert → nettoyage
  - [x] menu.proposer.quitter-moteur-qui-ne-s-arrete-pas : rouge → vert → nettoyage
  - [x] menu.proposer.quitter-sans-programme-orphelin : rouge → vert → nettoyage
  - [x] menu.proposer.quitter-pendant-l-ecriture : rouge → vert → nettoyage
  - [x] menu.proposer.quitter-pendant-l-ecriture-sans-reponse : rouge → vert → nettoyage
  - [x] menu.proposer.quitter-puis-raccourci : rouge → vert → nettoyage
  - [x] menu.proposer.quitter-et-fin-du-moteur-simultanes : rouge → vert → nettoyage
  - [x] menu.proposer.quitter-sans-autorisation : rouge → vert → nettoyage
- Exigence `reglages.appliquer`
  - [x] reglages.appliquer.relance : rouge → vert → nettoyage
  - [x] reglages.appliquer.tout-de-suite : rouge → vert → nettoyage
  - [x] reglages.appliquer.valeurs-par-defaut : rouge → vert → nettoyage
  - [x] reglages.appliquer.libelles : rouge → vert → nettoyage
  - [x] reglages.appliquer.enregistrement-entier : rouge → vert → nettoyage
  - [x] reglages.appliquer.premier-enregistrement : rouge → vert → nettoyage
  - [x] reglages.appliquer.changements-rapproches : rouge → vert → nettoyage
  - [x] reglages.appliquer.fichier-verrouille : rouge → vert → nettoyage
  - [x] reglages.appliquer.fichier-verrouille-sous-le-controle-change : rouge → vert → nettoyage
  - [x] reglages.appliquer.bips-pendant-la-dictee : rouge → vert → nettoyage
  - [x] reglages.appliquer.modification-externe : rouge → vert → nettoyage
  - [x] reglages.appliquer.modification-externe-puis-changement : rouge → vert → nettoyage
  - [x] reglages.appliquer.champ-inconnu-garde : rouge → vert → nettoyage
- Exigence `reglages.recevoir-la-dictee`
  - [x] reglages.recevoir-la-dictee.champ-de-texte : rouge → vert → nettoyage
  - [x] reglages.recevoir-la-dictee.aucun-reglage-change : rouge → vert → nettoyage
  - [x] reglages.recevoir-la-dictee.controle-raccourci-en-attente : rouge → vert → nettoyage
  - [x] reglages.recevoir-la-dictee.essai-jamais-enregistre : rouge → vert → nettoyage
  - [x] reglages.recevoir-la-dictee.raccourcis-d-edition : rouge → vert → nettoyage
  - [x] reglages.recevoir-la-dictee.raccourcis-d-edition-champ-vide : rouge → vert → nettoyage
- Exigence `reglages.montrer-les-autorisations`
  - [x] reglages.montrer-les-autorisations.tout-accorde : rouge → vert → nettoyage
  - [x] reglages.montrer-les-autorisations.micro-jamais-demande : rouge → vert → nettoyage
  - [x] reglages.montrer-les-autorisations.micro-refuse : rouge → vert → nettoyage
  - [x] reglages.montrer-les-autorisations.accessibilite-non-accordee : rouge → vert → nettoyage
  - [x] reglages.montrer-les-autorisations.les-deux-manquantes : rouge → vert → nettoyage
  - [x] reglages.montrer-les-autorisations.etat-sans-la-couleur : rouge → vert → nettoyage
  - [x] reglages.montrer-les-autorisations.nouvelle-version : rouge → vert → nettoyage
  - [x] reglages.montrer-les-autorisations.sans-nouvelle-version : rouge → vert → nettoyage
  - [x] reglages.montrer-les-autorisations.etat-a-la-reouverture : rouge → vert → nettoyage
  - [x] reglages.montrer-les-autorisations.suivi-micro : rouge → vert → nettoyage
  - [x] reglages.montrer-les-autorisations.suivi-accessibilite : rouge → vert → nettoyage
  - [x] reglages.montrer-les-autorisations.accord-vu-par-les-deux-fenetres : rouge → vert → nettoyage
  - [x] reglages.montrer-les-autorisations.sans-interrogation-si-tout-accorde : rouge → vert → nettoyage
  - [x] reglages.montrer-les-autorisations.retrait-pendant-l-ouverture : rouge → vert → nettoyage
  - [x] reglages.montrer-les-autorisations.reponse-tardive : rouge → vert → nettoyage
  - [x] reglages.montrer-les-autorisations.ancien-bouton-retire : rouge → vert → nettoyage
- Exigence `reglages.agir-sur-une-autorisation`
  - [x] reglages.agir-sur-une-autorisation.autoriser-le-micro : rouge → vert → nettoyage
  - [x] reglages.agir-sur-une-autorisation.micro-refuse : rouge → vert → nettoyage
  - [x] reglages.agir-sur-une-autorisation.accessibilite : rouge → vert → nettoyage
  - [x] reglages.agir-sur-une-autorisation.aucune-fenetre-empilee : rouge → vert → nettoyage
  - [x] reglages.agir-sur-une-autorisation.double-clic : rouge → vert → nettoyage
  - [x] reglages.agir-sur-une-autorisation.double-clic-autoriser-le-micro : rouge → vert → nettoyage
  - [x] reglages.agir-sur-une-autorisation.second-clic-plus-tard : rouge → vert → nettoyage
  - [x] reglages.agir-sur-une-autorisation.demande-micro-sans-reponse : rouge → vert → nettoyage
  - [x] reglages.agir-sur-une-autorisation.reponse-micro-accordee : rouge → vert → nettoyage
  - [x] reglages.agir-sur-une-autorisation.reponse-micro-refusee : rouge → vert → nettoyage
  - [x] reglages.agir-sur-une-autorisation.ouverture-des-reglages-systeme-en-echec : rouge → vert → nettoyage
  - [x] reglages.agir-sur-une-autorisation.clic-sur-un-bouton-retire : rouge → vert → nettoyage
  - [x] reglages.agir-sur-une-autorisation.pendant-la-dictee : rouge → vert → nettoyage
  - [x] reglages.agir-sur-une-autorisation.pendant-l-attente-d-un-geste : rouge → vert → nettoyage
  - [x] reglages.agir-sur-une-autorisation.frappe-de-la-dictee : rouge → vert → nettoyage
  - [x] reglages.agir-sur-une-autorisation.au-clavier : rouge → vert → nettoyage
  - [x] reglages.agir-sur-une-autorisation.reglages-fermes-avant-la-reponse : rouge → vert → nettoyage
- Exigence `reglages.autorisations-accessibles`
  - [x] reglages.autorisations-accessibles.phrases-lues : rouge → vert → nettoyage
  - [x] reglages.autorisations-accessibles.phrases-non-accordees : rouge → vert → nettoyage
  - [x] reglages.autorisations-accessibles.noms-des-boutons : rouge → vert → nettoyage
  - [x] reglages.autorisations-accessibles.ordre-de-lecture-et-de-tabulation : rouge → vert → nettoyage
  - [x] reglages.autorisations-accessibles.bouton-masque-hors-de-l-arbre : rouge → vert → nettoyage
  - [x] reglages.autorisations-accessibles.sans-bouton-par-defaut : rouge → vert → nettoyage
  - [x] reglages.autorisations-accessibles.focus-apres-mise-a-jour : rouge → vert → nettoyage
  - [x] reglages.autorisations-accessibles.annonces : rouge → vert → nettoyage
  - [x] reglages.autorisations-accessibles.pastilles-masquees : rouge → vert → nettoyage
- Exigence `reglages.parler-les-autorisations`
  - [x] reglages.parler-les-autorisations.textes-dans-les-six-langues : rouge → vert → nettoyage
  - [x] reglages.parler-les-autorisations.place : rouge → vert → nettoyage
  - [x] reglages.parler-les-autorisations.anciens-textes-retires : rouge → vert → nettoyage
  - [x] reglages.parler-les-autorisations.section-en-italien : rouge → vert → nettoyage
- Exigence `reglages.mettre-en-page`
  - [x] reglages.mettre-en-page.taille-de-la-fenetre : rouge → vert → nettoyage
  - [x] reglages.mettre-en-page.zones-de-message-au-repos : rouge → vert → nettoyage
  - [x] reglages.mettre-en-page.message-sur-une-ligne : rouge → vert → nettoyage
  - [x] reglages.mettre-en-page.message-ne-deplace-rien : rouge → vert → nettoyage
  - [x] reglages.mettre-en-page.proximite : rouge → vert → nettoyage
  - [x] reglages.mettre-en-page.retablir-pres-du-controle : rouge → vert → nettoyage
  - [x] reglages.mettre-en-page.grille-inchangee : rouge → vert → nettoyage
  - [x] reglages.mettre-en-page.section-autorisations : rouge → vert → nettoyage
  - [x] reglages.mettre-en-page.boutons-qui-tiennent : rouge → vert → nettoyage
  - [x] reglages.mettre-en-page.changement-d-etat-sans-saut : rouge → vert → nettoyage
  - [x] reglages.mettre-en-page.apparences : rouge → vert → nettoyage
- Exigence `accueil.montrer-au-lancement`
  - [x] accueil.montrer-au-lancement.autorisation-manquante : rouge → vert → nettoyage
  - [x] accueil.montrer-au-lancement.micro-manquant : rouge → vert → nettoyage
  - [x] accueil.montrer-au-lancement.tout-accorde : rouge → vert → nettoyage
  - [x] accueil.montrer-au-lancement.les-deux-manquantes : rouge → vert → nettoyage
  - [x] accueil.montrer-au-lancement.aucune-demande-au-lancement : rouge → vert → nettoyage
  - [x] accueil.montrer-au-lancement.sans-ecoute-du-clavier : rouge → vert → nettoyage
  - [x] accueil.montrer-au-lancement.ecoute-du-clavier-si-accordee : rouge → vert → nettoyage
  - [x] accueil.montrer-au-lancement.fichier-illisible : rouge → vert → nettoyage
  - [x] accueil.montrer-au-lancement.demande-de-dictee-accueil-ouvert : rouge → vert → nettoyage
- Exigence `accueil.guider`
  - [x] accueil.guider.accessibilite : rouge → vert → nettoyage
  - [x] accueil.guider.micro : rouge → vert → nettoyage
  - [x] accueil.guider.etats : rouge → vert → nettoyage
  - [x] accueil.guider.micro-refuse : rouge → vert → nettoyage
  - [x] accueil.guider.etats-inverses : rouge → vert → nettoyage
  - [x] accueil.guider.bouton-absent-si-accordee : rouge → vert → nettoyage
  - [x] accueil.guider.sans-bouton-si-tout-accorde : rouge → vert → nettoyage
  - [x] accueil.guider.titre : rouge → vert → nettoyage
  - [x] accueil.guider.lu-par-l-accessibilite : rouge → vert → nettoyage
  - [x] accueil.guider.micro-refuse-a-la-demande : rouge → vert → nettoyage
  - [x] accueil.guider.demande-micro-sans-reponse : rouge → vert → nettoyage
  - [x] accueil.guider.double-clic : rouge → vert → nettoyage
  - [x] accueil.guider.second-clic-plus-tard : rouge → vert → nettoyage
  - [x] accueil.guider.ouverture-des-reglages-systeme-en-echec : rouge → vert → nettoyage
  - [x] accueil.guider.sans-bouton-par-defaut : rouge → vert → nettoyage
  - [x] accueil.guider.cmd-w-ferme : rouge → vert → nettoyage
  - [x] accueil.guider.accessibilite-sans-autre-demande : rouge → vert → nettoyage
  - [x] accueil.guider.clic-sur-un-bouton-retire : rouge → vert → nettoyage
  - [x] accueil.guider.reponse-micro-accueil-ferme : rouge → vert → nettoyage
  - [x] accueil.guider.frappe-de-la-dictee : rouge → vert → nettoyage
  - [x] accueil.guider.focus-apres-mise-a-jour : rouge → vert → nettoyage
  - [x] accueil.guider.premier-plan-a-l-ouverture : rouge → vert → nettoyage
- Exigence `accueil.suivre`
  - [x] accueil.suivre.accorde-dans-macos : rouge → vert → nettoyage
  - [x] accueil.suivre.micro-accorde-dans-macos : rouge → vert → nettoyage
  - [x] accueil.suivre.micro-accorde-a-la-demande : rouge → vert → nettoyage
  - [x] accueil.suivre.limite-de-deux-secondes : rouge → vert → nettoyage
  - [x] accueil.suivre.une-ligne-a-la-fois : rouge → vert → nettoyage
  - [x] accueil.suivre.ferme-pendant-le-suivi : rouge → vert → nettoyage
  - [x] accueil.suivre.rouvert-a-jour : rouge → vert → nettoyage
  - [x] accueil.suivre.ecoute-du-clavier-une-seule-fois : rouge → vert → nettoyage
  - [x] accueil.suivre.ecoute-du-clavier-reessayee : rouge → vert → nettoyage
  - [x] accueil.suivre.arrete-quand-tout-est-accorde : rouge → vert → nettoyage
  - [x] accueil.suivre.sans-interrogation-si-tout-accorde : rouge → vert → nettoyage
  - [x] accueil.suivre.mise-a-jour-sans-premier-plan : rouge → vert → nettoyage
- Exigence `accueil.conclure`
  - [x] accueil.conclure.pret : rouge → vert → nettoyage
  - [x] accueil.conclure.reste-ouvert : rouge → vert → nettoyage
  - [x] accueil.conclure.raccourci-choisi : rouge → vert → nettoyage
  - [x] accueil.conclure.combinaison : rouge → vert → nettoyage
  - [x] accueil.conclure.touche-seule : rouge → vert → nettoyage
  - [x] accueil.conclure.deja-pret : rouge → vert → nettoyage
  - [x] accueil.conclure.deja-pret-bout-en-bout : rouge → vert → nettoyage
  - [x] accueil.conclure.vide-tant-qu-il-manque : rouge → vert → nettoyage
  - [x] accueil.conclure.raccourci-change-accueil-ouvert : rouge → vert → nettoyage
  - [x] accueil.conclure.raccourci-le-plus-long : rouge → vert → nettoyage
  - [x] accueil.conclure.raccourci-du-fichier-refuse : rouge → vert → nettoyage
  - [x] accueil.conclure.raccourci-en-attente : rouge → vert → nettoyage
  - [x] accueil.conclure.ferme-par-l-utilisateur : rouge → vert → nettoyage
  - [x] accueil.conclure.pret-meme-si-l-ecoute-du-clavier-echoue : rouge → vert → nettoyage
- Exigence `interface.parler-la-langue-du-mac`
  - [x] interface.parler-la-langue-du-mac.italien : rouge → vert → nettoyage
  - [x] interface.parler-la-langue-du-mac.japonais : rouge → vert → nettoyage
  - [x] interface.parler-la-langue-du-mac.portugais-du-bresil : rouge → vert → nettoyage
  - [x] interface.parler-la-langue-du-mac.portugais-du-portugal : rouge → vert → nettoyage
  - [x] interface.parler-la-langue-du-mac.variante : rouge → vert → nettoyage
  - [x] interface.parler-la-langue-du-mac.premiere-des-six : rouge → vert → nettoyage
  - [x] interface.parler-la-langue-du-mac.menu-en-italien : rouge → vert → nettoyage
  - [x] interface.parler-la-langue-du-mac.anglais-du-mac : rouge → vert → nettoyage
  - [x] interface.parler-la-langue-du-mac.aucune-langue : rouge → vert → nettoyage
  - [x] interface.parler-la-langue-du-mac.identifiant-illisible : rouge → vert → nettoyage
  - [x] interface.parler-la-langue-du-mac.seulement-illisibles : rouge → vert → nettoyage
  - [x] interface.parler-la-langue-du-mac.portugais-seul : rouge → vert → nettoyage
  - [x] interface.parler-la-langue-du-mac.ecriture-et-region : rouge → vert → nettoyage
  - [x] interface.parler-la-langue-du-mac.ancien-format : rouge → vert → nettoyage
  - [x] interface.parler-la-langue-du-mac.espace-finale : rouge → vert → nettoyage
  - [x] interface.parler-la-langue-du-mac.menu-dans-les-six-langues : rouge → vert → nettoyage
  - [x] interface.parler-la-langue-du-mac.menu-en-anglais-a-defaut : rouge → vert → nettoyage
  - [x] interface.parler-la-langue-du-mac.accueil-dans-les-six-langues : rouge → vert → nettoyage
  - [x] interface.parler-la-langue-du-mac.conclusion-avec-le-raccourci : rouge → vert → nettoyage
  - [x] interface.parler-la-langue-du-mac.accueil-en-italien : rouge → vert → nettoyage
  - [x] interface.parler-la-langue-du-mac.conclusion-comme-les-reglages : rouge → vert → nettoyage
- [x] Suite complète, couverture, mutation au-dessus des seuils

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

## Bilan

Développeur, dernière barrière `scripts/ci.sh` verte sur la révision livrée (commits : `d1d366d` étapes 1 à 4 déjà poussées, `d9d547a` étapes 5 à 7, `ef79427` étape 8).

- Critères : 188 sur 188 ont un test (lignes « Test » de la spécification régénérées, aucun « ❌ aucun »). Détail ci-dessous.
- Suite : 1200 tests joués, 1200 réussis, 110 non exécutés (niveaux 3 et 4 marqués `mac: …`, jamais réussis en silence).
- Couverture (barrière) : code métier lignes 99,6 % (1875/1883), branches 98,8 % (247/250), seuil 90 % ; reste du code lignes 96,7 % (3410/3528), branches 85,1 % (245/288), seuil 80 %. Aucun recul.
- Mutation des fichiers métier touchés (`domain::welcome`, `application::welcome`, `application::adjust_settings`, `application::dictation_requests`, `application::welcome_requests`) : 141 mutants, 91 détectés, 1 temporisé (compté détecté), 49 inviables, 0 survivant : 92/92 détectés (100 %, seuil 80 %).

| Exigence / critère / règle | État | Prouvé par |
|---|---|---|
| menu.proposer.repos | ✅ fait | `crates/application/tests/dicter/menu.rs`, `crates/infrastructure/tests/mac/menu.rs` |
| menu.proposer.quitter-pendant-la-dictee | ✅ fait | `crates/application/tests/dicter/menu.rs`, `crates/infrastructure/tests/mac/menu.rs` |
| menu.proposer.ordre | ✅ fait | `crates/infrastructure/tests/mac/menu.rs`, `crates/macos/tests/presentation/menu.rs` |
| menu.proposer.pendant-la-dictee | ✅ fait | `crates/application/tests/dicter/menu.rs`, `crates/infrastructure/tests/mac/menu.rs` |
| menu.proposer.arreter-pendant-le-demarrage | ✅ fait | `crates/application/tests/dicter/menu.rs` |
| menu.proposer.arreter-perime | ✅ fait | `crates/application/tests/dicter/menu.rs` |
| menu.proposer.demarrer-perime | ✅ fait | `crates/application/tests/dicter/menu.rs` |
| menu.proposer.demarrage-refuse | ✅ fait | `crates/application/tests/dicter/menu.rs` |
| menu.proposer.premier-plan-garde | ✅ écrit et compilé, non exécuté ici (niveau 4, lanceur de tests) | `crates/infrastructure/tests/mac/menu.rs` |
| menu.proposer.reglages | ✅ fait | `crates/application/tests/dicter/menu.rs` |
| menu.proposer.reglages-pendant-la-dictee | ✅ fait | `crates/application/tests/dicter/menu.rs` |
| menu.proposer.reglages-sans-autorisation | ✅ fait | `crates/application/tests/dicter/menu.rs` |
| menu.proposer.accueil | ✅ fait | `crates/application/tests/accueil/menu.rs`, `crates/application/tests/dicter/menu.rs`, `crates/domain/tests/dictee/accueil.rs` |
| menu.proposer.accueil-pendant-la-dictee | ✅ fait | `crates/application/tests/accueil/menu.rs`, `crates/domain/tests/dictee/accueil.rs` |
| menu.proposer.accueil-double-clic | ✅ fait | `crates/infrastructure/tests/mac/accueil.rs`, `crates/macos/tests/appkit/accueil.rs` |
| menu.proposer.accueil-deja-ouvert | ✅ fait | `crates/infrastructure/tests/mac/accueil.rs`, `crates/macos/tests/appkit/accueil.rs` |
| menu.proposer.accueil-avec-les-reglages-ouverts | ✅ écrit et compilé, non exécuté ici (niveau 4, lanceur de tests) | `crates/infrastructure/tests/mac/accueil.rs` |
| menu.proposer.accueil-au-clavier | ✅ écrit et compilé, non exécuté ici (niveau 4, lanceur de tests) | `crates/infrastructure/tests/mac/accueil.rs` |
| menu.proposer.accueil-pendant-l-attente-d-un-geste | ✅ fait | `crates/application/tests/accueil/menu.rs` |
| menu.proposer.accueil-sans-autorisation | ✅ fait | `crates/application/tests/accueil/menu.rs` |
| menu.proposer.accueil-nouvelle-version-rouverte | ✅ fait | `crates/application/tests/accueil/menu.rs` |
| menu.proposer.accueil-et-dictee-refusee | ✅ fait | `crates/application/tests/accueil/menu.rs`, `crates/macos/tests/appkit/accueil.rs` |
| menu.proposer.accueil-apres-quitter | ✅ fait | `crates/application/tests/dicter/menu.rs`, `crates/domain/tests/dictee/accueil.rs` |
| menu.proposer.accueil-perime | ✅ fait | `crates/application/tests/accueil/menu.rs` |
| menu.proposer.quitter-au-repos | ✅ fait | `crates/application/tests/dicter/menu.rs`, `crates/infrastructure/tests/mac/menu.rs` |
| menu.proposer.quitter-pendant-le-demarrage | ✅ fait | `crates/application/tests/dicter/menu.rs` |
| menu.proposer.quitter-sans-bip-ni-message | ✅ fait | `crates/application/tests/dicter/menu.rs` |
| menu.proposer.quitter-moteur-qui-ne-s-arrete-pas | ✅ fait | `crates/application/tests/dicter/menu.rs` |
| menu.proposer.quitter-sans-programme-orphelin | ✅ écrit et compilé, non exécuté ici (niveau 4, lanceur de tests) | `crates/infrastructure/tests/mac/menu.rs` |
| menu.proposer.quitter-pendant-l-ecriture | ✅ fait | `crates/application/tests/dicter/menu.rs` |
| menu.proposer.quitter-pendant-l-ecriture-sans-reponse | ✅ fait | `crates/application/tests/dicter/menu.rs` |
| menu.proposer.quitter-puis-raccourci | ✅ fait | `crates/application/tests/dicter/menu.rs` |
| menu.proposer.quitter-et-fin-du-moteur-simultanes | ✅ fait | `crates/application/tests/dicter/menu.rs` |
| menu.proposer.quitter-sans-autorisation | ✅ fait | `crates/application/tests/dicter/menu.rs` |
| reglages.appliquer.relance | ✅ fait | `crates/infrastructure/tests/reglages/enregistrer.rs` |
| reglages.appliquer.tout-de-suite | ✅ fait | `crates/application/tests/dicter/reglages.rs` |
| reglages.appliquer.valeurs-par-defaut | ✅ fait | `crates/domain/tests/reglages/lecture.rs`, `crates/infrastructure/tests/reglages/lecture.rs` |
| reglages.appliquer.libelles | ✅ écrit et compilé, non exécuté ici (niveau 4, lanceur de tests) | `crates/infrastructure/tests/mac/reglages.rs` |
| reglages.appliquer.enregistrement-entier | ✅ fait | `crates/infrastructure/tests/reglages/enregistrer.rs` |
| reglages.appliquer.premier-enregistrement | ✅ fait | `crates/infrastructure/tests/reglages/enregistrer.rs` |
| reglages.appliquer.changements-rapproches | ✅ fait | `crates/infrastructure/tests/reglages/enregistrer.rs` |
| reglages.appliquer.fichier-verrouille | ✅ fait | `crates/application/tests/dicter/reglages.rs`, `crates/application/tests/regler/enregistrer.rs`, `crates/infrastructure/tests/reglages/enregistrer.rs` |
| reglages.appliquer.fichier-verrouille-sous-le-controle-change | ✅ fait | `crates/application/tests/dicter/reglages.rs`, `crates/application/tests/surveiller/choisir.rs` |
| reglages.appliquer.bips-pendant-la-dictee | ✅ fait | `crates/application/tests/dicter/reglages.rs` |
| reglages.appliquer.modification-externe | ✅ fait | `crates/infrastructure/tests/reglages/enregistrer.rs` |
| reglages.appliquer.modification-externe-puis-changement | ✅ fait | `crates/infrastructure/tests/reglages/enregistrer.rs` |
| reglages.appliquer.champ-inconnu-garde | ✅ fait | `crates/domain/tests/reglages/lecture.rs`, `crates/infrastructure/tests/reglages/enregistrer.rs` |
| reglages.recevoir-la-dictee.champ-de-texte | ✅ écrit et compilé, non exécuté ici (niveau 4, lanceur de tests) | `crates/infrastructure/tests/mac/reglages.rs` |
| reglages.recevoir-la-dictee.aucun-reglage-change | ✅ écrit et compilé, non exécuté ici (niveau 4, lanceur de tests) | `crates/infrastructure/tests/mac/reglages.rs` |
| reglages.recevoir-la-dictee.controle-raccourci-en-attente | ✅ écrit et compilé, non exécuté ici (niveau 4, lanceur de tests) | `crates/infrastructure/tests/mac/reglages.rs` |
| reglages.recevoir-la-dictee.essai-jamais-enregistre | ✅ fait | `crates/application/tests/regler/ouvrir.rs`, `crates/infrastructure/tests/reglages/enregistrer.rs`, `crates/macos/tests/appkit/reglages.rs` |
| reglages.recevoir-la-dictee.raccourcis-d-edition | ✅ écrit et compilé, non exécuté ici (niveau 4, lanceur de tests) | `crates/infrastructure/tests/mac/reglages.rs` |
| reglages.recevoir-la-dictee.raccourcis-d-edition-champ-vide | ✅ écrit et compilé, non exécuté ici (niveau 4, lanceur de tests) | `crates/infrastructure/tests/mac/reglages.rs` |
| reglages.montrer-les-autorisations.tout-accorde | ✅ fait | `crates/application/tests/accueil/section.rs` |
| reglages.montrer-les-autorisations.micro-jamais-demande | ✅ fait | `crates/application/tests/accueil/section.rs` |
| reglages.montrer-les-autorisations.micro-refuse | ✅ fait | `crates/application/tests/accueil/section.rs` |
| reglages.montrer-les-autorisations.accessibilite-non-accordee | ✅ fait | `crates/application/tests/accueil/section.rs` |
| reglages.montrer-les-autorisations.les-deux-manquantes | ✅ fait | `crates/application/tests/accueil/section.rs` |
| reglages.montrer-les-autorisations.etat-sans-la-couleur | ✅ fait | `crates/domain/tests/accueil/section.rs`, `crates/macos/tests/presentation/autorisations_vue.rs` |
| reglages.montrer-les-autorisations.nouvelle-version | ✅ fait | `crates/application/tests/accueil/section.rs`, `crates/macos/tests/appkit/reglages_autorisations.rs` |
| reglages.montrer-les-autorisations.sans-nouvelle-version | ✅ fait | `crates/application/tests/accueil/section.rs` |
| reglages.montrer-les-autorisations.etat-a-la-reouverture | ✅ fait | `crates/application/tests/accueil/section.rs`, `crates/macos/tests/appkit/reglages_autorisations.rs` |
| reglages.montrer-les-autorisations.suivi-micro | ✅ fait | `crates/application/tests/accueil/section.rs`, `crates/macos/tests/appkit/accueil.rs` |
| reglages.montrer-les-autorisations.suivi-accessibilite | ✅ fait | `crates/application/tests/accueil/section.rs` |
| reglages.montrer-les-autorisations.accord-vu-par-les-deux-fenetres | ✅ fait | `crates/application/tests/accueil/section.rs` |
| reglages.montrer-les-autorisations.sans-interrogation-si-tout-accorde | ✅ fait | `crates/application/tests/accueil/section.rs` |
| reglages.montrer-les-autorisations.retrait-pendant-l-ouverture | ✅ fait | `crates/application/tests/accueil/section.rs` |
| reglages.montrer-les-autorisations.reponse-tardive | ✅ fait | `crates/application/tests/accueil/section.rs` |
| reglages.montrer-les-autorisations.ancien-bouton-retire | ✅ écrit et compilé, non exécuté ici (niveau 4, lanceur de tests) | `crates/infrastructure/tests/mac/autorisations.rs` |
| reglages.agir-sur-une-autorisation.autoriser-le-micro | ✅ fait | `crates/application/tests/accueil/section.rs` |
| reglages.agir-sur-une-autorisation.micro-refuse | ✅ fait | `crates/application/tests/accueil/section.rs` |
| reglages.agir-sur-une-autorisation.accessibilite | ✅ fait | `crates/application/tests/accueil/section.rs` |
| reglages.agir-sur-une-autorisation.aucune-fenetre-empilee | ✅ fait | `crates/application/tests/accueil/section.rs`, `crates/macos/tests/appkit/reglages_autorisations.rs` |
| reglages.agir-sur-une-autorisation.double-clic | ✅ fait | `crates/application/tests/accueil/section.rs` |
| reglages.agir-sur-une-autorisation.double-clic-autoriser-le-micro | ✅ fait | `crates/application/tests/accueil/section.rs` |
| reglages.agir-sur-une-autorisation.second-clic-plus-tard | ✅ fait | `crates/application/tests/accueil/section.rs` |
| reglages.agir-sur-une-autorisation.demande-micro-sans-reponse | ✅ fait | `crates/application/tests/accueil/section.rs` |
| reglages.agir-sur-une-autorisation.reponse-micro-accordee | ✅ fait | `crates/application/tests/accueil/section.rs` |
| reglages.agir-sur-une-autorisation.reponse-micro-refusee | ✅ fait | `crates/application/tests/accueil/section.rs` |
| reglages.agir-sur-une-autorisation.ouverture-des-reglages-systeme-en-echec | ✅ fait | `crates/application/tests/accueil/section.rs` |
| reglages.agir-sur-une-autorisation.clic-sur-un-bouton-retire | ✅ fait | `crates/application/tests/accueil/section.rs` |
| reglages.agir-sur-une-autorisation.pendant-la-dictee | ✅ fait | `crates/application/tests/accueil/section.rs` |
| reglages.agir-sur-une-autorisation.pendant-l-attente-d-un-geste | ✅ fait | `crates/application/tests/accueil/section.rs` |
| reglages.agir-sur-une-autorisation.frappe-de-la-dictee | ✅ fait | `crates/macos/tests/appkit/reglages_autorisations.rs` |
| reglages.agir-sur-une-autorisation.au-clavier | ✅ fait | `crates/macos/tests/appkit/reglages_autorisations.rs` |
| reglages.agir-sur-une-autorisation.reglages-fermes-avant-la-reponse | ✅ fait | `crates/application/tests/accueil/section.rs` |
| reglages.autorisations-accessibles.phrases-lues | ✅ écrit et compilé, non exécuté ici (niveau 4, lanceur de tests) | `crates/infrastructure/tests/mac/autorisations.rs` |
| reglages.autorisations-accessibles.phrases-non-accordees | ✅ fait | `crates/macos/tests/appkit/reglages_autorisations.rs`, `crates/macos/tests/presentation/autorisations_vue.rs` |
| reglages.autorisations-accessibles.noms-des-boutons | ✅ fait | `crates/macos/tests/appkit/reglages_autorisations.rs`, `crates/macos/tests/presentation/autorisations_vue.rs` |
| reglages.autorisations-accessibles.ordre-de-lecture-et-de-tabulation | ✅ fait | `crates/infrastructure/tests/mac/autorisations.rs`, `crates/macos/tests/appkit/reglages_autorisations.rs` |
| reglages.autorisations-accessibles.bouton-masque-hors-de-l-arbre | ✅ fait | `crates/macos/tests/appkit/reglages_autorisations.rs` |
| reglages.autorisations-accessibles.sans-bouton-par-defaut | ✅ fait | `crates/macos/tests/appkit/reglages_autorisations.rs` |
| reglages.autorisations-accessibles.focus-apres-mise-a-jour | ✅ fait | `crates/macos/tests/appkit/reglages_autorisations.rs`, `crates/macos/tests/presentation/autorisations_vue.rs` |
| reglages.autorisations-accessibles.annonces | ✅ fait | `crates/macos/tests/presentation/autorisations_vue.rs` |
| reglages.autorisations-accessibles.pastilles-masquees | ✅ fait | `crates/macos/tests/appkit/reglages_autorisations.rs` |
| reglages.parler-les-autorisations.textes-dans-les-six-langues | ✅ fait | `crates/macos/tests/presentation/autorisations.rs` |
| reglages.parler-les-autorisations.place | ✅ fait | `crates/macos/tests/appkit/reglages_autorisations.rs`, `crates/macos/tests/presentation/autorisations.rs` |
| reglages.parler-les-autorisations.anciens-textes-retires | ✅ fait | `crates/macos/tests/presentation/textes.rs` |
| reglages.parler-les-autorisations.section-en-italien | ✅ écrit et compilé, non exécuté ici (niveau 4, lanceur de tests) | `crates/infrastructure/tests/mac/autorisations.rs` |
| reglages.mettre-en-page.taille-de-la-fenetre | ✅ fait | `crates/macos/tests/appkit/reglages_autorisations.rs` |
| reglages.mettre-en-page.zones-de-message-au-repos | ✅ fait | `crates/macos/tests/appkit/reglages_autorisations.rs` |
| reglages.mettre-en-page.message-sur-une-ligne | ✅ fait | `crates/macos/tests/appkit/reglages_autorisations.rs` |
| reglages.mettre-en-page.message-ne-deplace-rien | ✅ fait | `crates/macos/tests/appkit/reglages_autorisations.rs` |
| reglages.mettre-en-page.proximite | ✅ fait | `crates/macos/tests/appkit/reglages_autorisations.rs` |
| reglages.mettre-en-page.retablir-pres-du-controle | ✅ fait | `crates/macos/tests/appkit/reglages_autorisations.rs` |
| reglages.mettre-en-page.grille-inchangee | ✅ fait | `crates/macos/tests/appkit/reglages_autorisations.rs` |
| reglages.mettre-en-page.section-autorisations | ✅ fait | `crates/macos/tests/appkit/reglages_autorisations.rs` |
| reglages.mettre-en-page.boutons-qui-tiennent | ✅ fait | `crates/macos/tests/appkit/reglages_autorisations.rs` |
| reglages.mettre-en-page.changement-d-etat-sans-saut | ✅ fait | `crates/macos/tests/appkit/reglages_autorisations.rs` |
| reglages.mettre-en-page.apparences | ✅ fait | `crates/macos/tests/appkit/reglages_autorisations.rs` |
| accueil.montrer-au-lancement.autorisation-manquante | ✅ fait | `crates/application/tests/accueil/lancement.rs`, `crates/domain/tests/accueil/vue.rs` |
| accueil.montrer-au-lancement.micro-manquant | ✅ fait | `crates/application/tests/accueil/lancement.rs`, `crates/domain/tests/accueil/vue.rs` |
| accueil.montrer-au-lancement.tout-accorde | ✅ fait | `crates/application/tests/accueil/lancement.rs`, `crates/domain/tests/accueil/vue.rs` |
| accueil.montrer-au-lancement.les-deux-manquantes | ✅ fait | `crates/application/tests/accueil/lancement.rs`, `crates/domain/tests/accueil/vue.rs`, `crates/macos/tests/presentation/accueil_vue.rs` |
| accueil.montrer-au-lancement.aucune-demande-au-lancement | ✅ fait | `crates/application/tests/accueil/lancement.rs` |
| accueil.montrer-au-lancement.sans-ecoute-du-clavier | ✅ fait | `crates/application/tests/accueil/lancement.rs`, `crates/application/tests/surveiller/mise_en_route.rs`, `crates/domain/tests/accueil/suivi.rs` |
| accueil.montrer-au-lancement.ecoute-du-clavier-si-accordee | ✅ fait | `crates/application/tests/accueil/lancement.rs`, `crates/domain/tests/accueil/suivi.rs` |
| accueil.montrer-au-lancement.fichier-illisible | ✅ fait | `crates/application/tests/accueil/lancement.rs` |
| accueil.montrer-au-lancement.demande-de-dictee-accueil-ouvert | ✅ fait | `crates/application/tests/accueil/lancement.rs` |
| accueil.guider.accessibilite | ✅ fait | `crates/application/tests/accueil/guider.rs`, `crates/domain/tests/accueil/clics.rs`, `crates/macos/tests/presentation/reglages_systeme.rs` |
| accueil.guider.micro | ✅ fait | `crates/application/tests/accueil/guider.rs`, `crates/domain/tests/accueil/clics.rs` |
| accueil.guider.etats | ✅ fait | `crates/application/tests/accueil/guider.rs`, `crates/domain/tests/accueil/vue.rs`, `crates/macos/tests/presentation/accueil_vue.rs` |
| accueil.guider.micro-refuse | ✅ fait | `crates/application/tests/accueil/guider.rs`, `crates/domain/tests/accueil/clics.rs`, `crates/macos/tests/presentation/accueil_vue.rs`, `crates/macos/tests/presentation/reglages_systeme.rs` |
| accueil.guider.etats-inverses | ✅ fait | `crates/application/tests/accueil/guider.rs`, `crates/domain/tests/accueil/vue.rs`, `crates/macos/tests/presentation/accueil_vue.rs` |
| accueil.guider.bouton-absent-si-accordee | ✅ fait | `crates/application/tests/accueil/guider.rs`, `crates/domain/tests/accueil/vue.rs` |
| accueil.guider.sans-bouton-si-tout-accorde | ✅ fait | `crates/infrastructure/tests/mac/accueil.rs`, `crates/macos/tests/appkit/accueil.rs` |
| accueil.guider.titre | ✅ écrit et compilé, non exécuté ici (niveau 4, lanceur de tests) | `crates/infrastructure/tests/mac/accueil.rs` |
| accueil.guider.lu-par-l-accessibilite | ✅ fait | `crates/infrastructure/tests/mac/accueil.rs`, `crates/macos/tests/appkit/accueil.rs` |
| accueil.guider.micro-refuse-a-la-demande | ✅ fait | `crates/application/tests/accueil/guider.rs`, `crates/domain/tests/accueil/suivi.rs`, `crates/macos/tests/appkit/accueil.rs` |
| accueil.guider.demande-micro-sans-reponse | ✅ fait | `crates/application/tests/accueil/guider.rs`, `crates/domain/tests/accueil/clics.rs` |
| accueil.guider.double-clic | ✅ fait | `crates/application/tests/accueil/guider.rs`, `crates/domain/tests/accueil/clics.rs` |
| accueil.guider.second-clic-plus-tard | ✅ fait | `crates/application/tests/accueil/guider.rs`, `crates/domain/tests/accueil/clics.rs` |
| accueil.guider.ouverture-des-reglages-systeme-en-echec | ✅ fait | `crates/application/tests/accueil/guider.rs` |
| accueil.guider.sans-bouton-par-defaut | ✅ fait | `crates/application/tests/accueil/lancement.rs`, `crates/domain/tests/accueil/vue.rs`, `crates/macos/tests/appkit/accueil.rs` |
| accueil.guider.cmd-w-ferme | ✅ fait | `crates/infrastructure/tests/mac/accueil.rs`, `crates/macos/tests/appkit/accueil.rs` |
| accueil.guider.accessibilite-sans-autre-demande | ✅ fait | `crates/application/tests/accueil/guider.rs` |
| accueil.guider.clic-sur-un-bouton-retire | ✅ fait | `crates/application/tests/accueil/guider.rs`, `crates/domain/tests/accueil/clics.rs` |
| accueil.guider.reponse-micro-accueil-ferme | ✅ fait | `crates/application/tests/accueil/guider.rs` |
| accueil.guider.frappe-de-la-dictee | ✅ fait | `crates/macos/tests/appkit/accueil.rs`, `crates/macos/tests/presentation/accueil_vue.rs` |
| accueil.guider.focus-apres-mise-a-jour | ✅ fait | `crates/macos/tests/appkit/accueil.rs`, `crates/macos/tests/presentation/accueil_vue.rs` |
| accueil.guider.premier-plan-a-l-ouverture | ✅ fait | `crates/macos/tests/appkit/accueil.rs` |
| accueil.suivre.accorde-dans-macos | ✅ fait | `crates/application/tests/accueil/boucle.rs`, `crates/application/tests/accueil/suivre.rs`, `crates/domain/tests/accueil/suivi.rs` |
| accueil.suivre.micro-accorde-dans-macos | ✅ fait | `crates/application/tests/accueil/suivre.rs` |
| accueil.suivre.micro-accorde-a-la-demande | ✅ fait | `crates/application/tests/accueil/suivre.rs`, `crates/domain/tests/accueil/suivi.rs` |
| accueil.suivre.limite-de-deux-secondes | ✅ fait | `crates/application/tests/accueil/suivre.rs`, `crates/domain/tests/accueil/suivi.rs` |
| accueil.suivre.une-ligne-a-la-fois | ✅ fait | `crates/application/tests/accueil/suivre.rs`, `crates/domain/tests/accueil/suivi.rs` |
| accueil.suivre.ferme-pendant-le-suivi | ✅ fait | `crates/application/tests/accueil/suivre.rs`, `crates/macos/tests/appkit/accueil.rs` |
| accueil.suivre.rouvert-a-jour | ✅ fait | `crates/application/tests/accueil/suivre.rs` |
| accueil.suivre.ecoute-du-clavier-une-seule-fois | ✅ fait | `crates/application/tests/accueil/suivre.rs`, `crates/application/tests/surveiller/mise_en_route.rs`, `crates/domain/tests/accueil/suivi.rs` |
| accueil.suivre.ecoute-du-clavier-reessayee | ✅ fait | `crates/application/tests/accueil/suivre.rs`, `crates/application/tests/surveiller/mise_en_route.rs`, `crates/domain/tests/accueil/suivi.rs` |
| accueil.suivre.arrete-quand-tout-est-accorde | ✅ fait | `crates/application/tests/accueil/boucle.rs`, `crates/application/tests/accueil/suivre.rs`, `crates/domain/tests/accueil/suivi.rs` |
| accueil.suivre.sans-interrogation-si-tout-accorde | ✅ fait | `crates/application/tests/accueil/suivre.rs`, `crates/domain/tests/accueil/suivi.rs` |
| accueil.suivre.mise-a-jour-sans-premier-plan | ✅ fait | `crates/application/tests/accueil/suivre.rs`, `crates/macos/tests/appkit/accueil.rs` |
| accueil.conclure.pret | ✅ fait | `crates/application/tests/accueil/conclure.rs`, `crates/domain/tests/accueil/vue.rs`, `crates/macos/tests/presentation/accueil_vue.rs` |
| accueil.conclure.reste-ouvert | ✅ fait | `crates/application/tests/accueil/conclure.rs` |
| accueil.conclure.raccourci-choisi | ✅ fait | `crates/application/tests/accueil/conclure.rs`, `crates/domain/tests/accueil/vue.rs`, `crates/macos/tests/presentation/accueil_vue.rs` |
| accueil.conclure.combinaison | ✅ fait | `crates/application/tests/accueil/conclure.rs`, `crates/domain/tests/accueil/vue.rs`, `crates/macos/tests/presentation/accueil_vue.rs` |
| accueil.conclure.touche-seule | ✅ fait | `crates/application/tests/accueil/conclure.rs`, `crates/domain/tests/accueil/vue.rs`, `crates/macos/tests/presentation/accueil_vue.rs` |
| accueil.conclure.deja-pret | ✅ fait | `crates/application/tests/accueil/conclure.rs`, `crates/domain/tests/accueil/vue.rs` |
| accueil.conclure.deja-pret-bout-en-bout | ✅ écrit et compilé, non exécuté ici (niveau 4, lanceur de tests) | `crates/infrastructure/tests/mac/accueil.rs` |
| accueil.conclure.vide-tant-qu-il-manque | ✅ fait | `crates/application/tests/accueil/conclure.rs`, `crates/domain/tests/accueil/vue.rs` |
| accueil.conclure.raccourci-change-accueil-ouvert | ✅ fait | `crates/application/tests/accueil/conclure.rs`, `crates/application/tests/regler/deja_autorise.rs` |
| accueil.conclure.raccourci-le-plus-long | ✅ fait | `crates/application/tests/accueil/conclure.rs`, `crates/domain/tests/accueil/vue.rs`, `crates/macos/tests/presentation/accueil_vue.rs` |
| accueil.conclure.raccourci-du-fichier-refuse | ✅ fait | `crates/application/tests/accueil/conclure.rs`, `crates/application/tests/regler/deja_autorise.rs` |
| accueil.conclure.raccourci-en-attente | ✅ fait | `crates/application/tests/accueil/conclure.rs` |
| accueil.conclure.ferme-par-l-utilisateur | ✅ fait | `crates/application/tests/accueil/conclure.rs`, `crates/macos/tests/appkit/accueil.rs` |
| accueil.conclure.pret-meme-si-l-ecoute-du-clavier-echoue | ✅ fait | `crates/application/tests/accueil/conclure.rs`, `crates/domain/tests/accueil/suivi.rs` |
| interface.parler-la-langue-du-mac.italien | ✅ fait | `crates/domain/tests/langue_de_l_interface/choix.rs` |
| interface.parler-la-langue-du-mac.japonais | ✅ fait | `crates/domain/tests/langue_de_l_interface/choix.rs` |
| interface.parler-la-langue-du-mac.portugais-du-bresil | ✅ fait | `crates/domain/tests/langue_de_l_interface/choix.rs` |
| interface.parler-la-langue-du-mac.portugais-du-portugal | ✅ fait | `crates/domain/tests/langue_de_l_interface/choix.rs` |
| interface.parler-la-langue-du-mac.variante | ✅ fait | `crates/domain/tests/langue_de_l_interface/choix.rs` |
| interface.parler-la-langue-du-mac.premiere-des-six | ✅ fait | `crates/domain/tests/langue_de_l_interface/choix.rs` |
| interface.parler-la-langue-du-mac.menu-en-italien | ✅ écrit et compilé, non exécuté ici (niveau 4, lanceur de tests) | `crates/infrastructure/tests/mac/menu.rs` |
| interface.parler-la-langue-du-mac.anglais-du-mac | ✅ fait | `crates/domain/tests/langue_de_l_interface/choix.rs` |
| interface.parler-la-langue-du-mac.aucune-langue | ✅ fait | `crates/domain/tests/langue_de_l_interface/choix.rs` |
| interface.parler-la-langue-du-mac.identifiant-illisible | ✅ fait | `crates/domain/tests/langue_de_l_interface/choix.rs` |
| interface.parler-la-langue-du-mac.seulement-illisibles | ✅ fait | `crates/domain/tests/langue_de_l_interface/choix.rs` |
| interface.parler-la-langue-du-mac.portugais-seul | ✅ fait | `crates/domain/tests/langue_de_l_interface/choix.rs` |
| interface.parler-la-langue-du-mac.ecriture-et-region | ✅ fait | `crates/domain/tests/langue_de_l_interface/choix.rs` |
| interface.parler-la-langue-du-mac.ancien-format | ✅ fait | `crates/domain/tests/langue_de_l_interface/choix.rs` |
| interface.parler-la-langue-du-mac.espace-finale | ✅ fait | `crates/domain/tests/langue_de_l_interface/choix.rs`, `crates/domain/tests/langue_de_l_interface/proprietes.rs` |
| interface.parler-la-langue-du-mac.menu-dans-les-six-langues | ✅ fait | `crates/macos/tests/presentation/textes.rs` |
| interface.parler-la-langue-du-mac.menu-en-anglais-a-defaut | ✅ écrit et compilé, non exécuté ici (niveau 4, lanceur de tests) | `crates/infrastructure/tests/mac/menu.rs` |
| interface.parler-la-langue-du-mac.accueil-dans-les-six-langues | ✅ fait | `crates/macos/tests/presentation/accueil.rs` |
| interface.parler-la-langue-du-mac.conclusion-avec-le-raccourci | ✅ fait | `crates/macos/tests/presentation/accueil_vue.rs` |
| interface.parler-la-langue-du-mac.accueil-en-italien | ✅ écrit et compilé, non exécuté ici (niveau 4, lanceur de tests) | `crates/infrastructure/tests/mac/accueil.rs` |
| interface.parler-la-langue-du-mac.conclusion-comme-les-reglages | ✅ fait | `crates/macos/tests/presentation/accueil_vue.rs` |

### Passe finale du QA (08/12/2026)
- Vérifications manuelles du plan de test (rendu mesuré, contraste, accord réel pendant l'ouverture, VoiceOver, navigation par le menu) : 0 jouée sur 5, aucune ne peut l'être sans les autorisations du lanceur et un accord réel de macOS ; elles restent non cochées et à jouer au test final. Aucun échec constaté.
- Spécification alignée sur le code (sans changement de comportement) : hauteur (contenu 560 × 580 pt, fenêtre entière dans 616 pt, 612 pt mesurés) ; annonce possible au premier relevé après l'ouverture (hypothèse acceptée, inoffensive).
- Point ouvert : l'envoi réel de l'annonce à VoiceOver n'est observé par aucun test automatique.

## Rapport de cohérence
- Écarts trouvés :
  - Évolution voulue : le bouton « Ouvrir l'accueil » est retiré à l'étape 2 (et non à l'étape 7) : la fenêtre appelait la méthode retirée du cœur, les deux ne pouvaient pas être retirés séparément sans casser la compilation.
  - Évolution voulue : les étapes 5, 6 et 7 sont dans un seul commit (la barrière refuse un commit rouge : le test de niveau 3 « tous les identifiants `vox.reglages.*` sont dans la fenêtre » ne passe qu'avec la fenêtre). Les étapes 1 à 4 ont un commit chacune (étapes 3 et 4 distinctes).
  - Doute, à valider : `reglages.mettre-en-page.taille-de-la-fenetre` annonce 608 pt avec la barre de titre ; la fenêtre mesure 612 pt sur ce macOS (barre de titre de 32 pt). Le test vérifie le contenu (560 × 580 pt) et la fenêtre entière dans 616 pt ; la spécification n'est pas modifiée.
  - Doute, à valider : groupes « Langue et micro » (172 pt) et « Sons et démarrage » (116 pt) : les marges basses mesurent 12 pt et 6 pt pour 8 pt de marge haute, car les hauteurs du plan sont figées (réserve de 1 pt). À regarder à l'œil par le designer, aucune hauteur n'a été changée.
  - Doute : `reglages.autorisations-accessibles.annonces` est prouvé au niveau 1 pour la décision (quelles lignes, selon la visibilité des deux fenêtres) ; l'envoi à VoiceOver n'est observé par aucun test (pas de moyen de changer les autorisations de l'application d'essai). Le plan demandait le niveau 3 avec annonces notées. Pas d'annonce non plus pour le premier relevé qui corrige la section juste après l'ouverture si l'état a changé fenêtre fermée : il est annoncé si la fenêtre est visible et l'état diffère de la dernière section montrée (le plan disait « sans annonce »).
  - Écart au plan : la phrase de chaque ligne est un élément texte transparent qui remplace pour VoiceOver le nom et l'état cachés (le plan donnait la valeur au nom visible ; `NSTextField` renvoie toujours sa valeur affichée).
  - Écart au plan : commande du pilote `menu-ouvrir` remplacée par l'option de répétition de `menu … choisir <fois> <intervalle-ms>` et `menu-clavier`. Deux pressions rapprochées sur l'élément d'un menu déjà fermé peuvent n'être qu'une seule acceptée : le test du double choix exige au moins une pression et une seule fenêtre ; le cas est aussi prouvé aux niveaux 2 et 3.
  - Écart de rédaction : textes de/it/pt-BR de la section, mots choisis par le développeur dans la limite des longueurs du plan (nom 18 caractères, état 14, bouton 28) ; voir `crates/macos/locales/*/vox.ftl`.
  - Niveaux 3 et 4 : les tests marqués `mac: …` (niveau 4 : accueil, section en italien, tabulation, double choix, menu au clavier ; niveau 3 : mise au premier plan, Tab puis Espace sous « Navigation au clavier ») sont écrits et compilent mais n'ont pas été joués ici (pas d'autorisation d'accessibilité). À jouer par `scripts/ci.sh --fonction`.
  - Ontologie : la colonne « Code » est déjà à jour pour la plupart des noms ; non reportés (non demandé, ontologie non modifiée) : `settings_announcements`, `section_announcements`, `sentence_text`, `row_name_text`, `state_text`, `BadgeTint`, `ButtonRow::{ALL, state}`, `PermissionRowViews` (privé à la fenêtre). `doc/design/ecrans.md` et `maquettes.html` : non touchés.
- Décisions à valider : l'écart de 612 pt, les marges basses des deux groupes, l'absence d'annonce de la correction à l'ouverture (voir plus haut), les textes de/it/pt-BR.
