# Spécification — Section « Autorisations » des Réglages et mise en page

État : critères écrits par le QA le 08/12/2026 pour le changement `reglages-autorisations` (design validé par l'humain le 08/12/2026, option A). Les tests restent à écrire par le développeur.

## Objet
Montrer l'état des deux autorisations là où l'utilisateur règle l'application, lui laisser agir sur place quand il en manque une, sans ouvrir aucune autre fenêtre ; et disposer la fenêtre des Réglages sans vides inutiles.

Cette fiche est séparée de `accueil-et-reglages.md` (qui dépasse la quinzaine d'exigences) ; elle remplace l'ancienne exigence `reglages.rouvrir-l-accueil`, retirée le 08/12/2026 (ses critères sont devenus `menu.proposer.accueil*`, voir `accueil-et-reglages.md`).

## Concepts utilisés
Réglages, Autorisation, Accueil, Suivi des autorisations, Nouvelle version, Message, Menu de l'icône, Langue de l'interface, Raccourci de dictée, Dictée.

## Couverture
57 critères, 57 testés, 0 sans test.

Sauf mention contraire, les textes attendus sont ceux d'un Mac dont la langue préférée est `fr-FR`. Les Réglages se lisent au niveau 4 par l'accessibilité (autorisations accordées, héritées du lanceur de tests : seul l'état « tout accordé » s'y observe), au niveau 3 par la fenêtre AppKit réelle avec une vue donnée par le test (tous les états, mesures de cadres), au niveau 2 par un faux d'interface. Les mesures en points (pt) sont celles du design validé (`doc/design/evaluation-reglages-autorisations.md`, calculées d'après le code) : elles se vérifient à 1 pt près sur le dessin réel au niveau 3, et le développeur les corrige dans ce document, avec l'accord du designer, si la mesure réelle les contredit. « Pseudo-traduction +30 % » : chaque texte de la langue testée allongé de 30 %, arrondi à l'entier supérieur.

## Exigences

### reglages.montrer-les-autorisations
Le système doit montrer, dans la section « Autorisations » des Réglages, l'état de l'autorisation micro et de l'autorisation accessibilité, avec un bouton sur une ligne seulement si son autorisation manque.

#### Critères d'acceptation

##### reglages.montrer-les-autorisations.tout-accorde
- Étant donné les deux autorisations accordées
- Quand l'utilisateur ouvre les Réglages
- Alors la section « Autorisations » est le dernier groupe de la fenêtre et montre deux lignes, dans cet ordre : « Accès au micro » puis « Accessibilité »
- Et chaque ligne montre la pastille « accordée » (une coche verte) et l'état « Accordée »
- Et aucun bouton n'est montré dans la section, et la zone de message de la section est vide
- Niveau : 2 (cas d'usage, faux état des autorisations, faux d'interface) et 4 (bout en bout, Réglages lus par l'accessibilité : les deux phrases de `reglages.appliquer.libelles`, aucun bouton dans la section)
- Test : ✅ crates/application/tests/accueil/section.rs

##### reglages.montrer-les-autorisations.micro-jamais-demande
- Étant donné l'autorisation micro jamais demandée et l'autorisation accessibilité accordée
- Quand l'utilisateur ouvre les Réglages
- Alors la ligne « Accès au micro » montre la pastille « non accordée » (un point d'exclamation orange), l'état « Non accordée » et le bouton « Autoriser le micro »
- Et la ligne « Accessibilité » montre la pastille « accordée », l'état « Accordée » et aucun bouton
- Niveau : 2 (cas d'usage, faux état des autorisations, faux d'interface)
- Test : ✅ crates/application/tests/accueil/section.rs

##### reglages.montrer-les-autorisations.micro-refuse
- Étant donné l'autorisation micro refusée et l'autorisation accessibilité accordée
- Quand l'utilisateur ouvre les Réglages
- Alors la ligne « Accès au micro » montre la pastille « non accordée », l'état « Non accordée » et le bouton « Réglages du micro… », et non « Autoriser le micro »
- Et la ligne « Accessibilité » ne montre aucun bouton
- Niveau : 2 (cas d'usage, faux état des autorisations, faux d'interface)
- Test : ✅ crates/application/tests/accueil/section.rs

##### reglages.montrer-les-autorisations.accessibilite-non-accordee
- Étant donné l'autorisation micro accordée et l'autorisation accessibilité non accordée
- Quand l'utilisateur ouvre les Réglages
- Alors la ligne « Accessibilité » montre la pastille « non accordée », l'état « Non accordée » et le bouton « Réglages d'accessibilité… »
- Et la ligne « Accès au micro » montre la pastille « accordée », l'état « Accordée » et aucun bouton
- Niveau : 2 (cas d'usage, faux état des autorisations, faux d'interface)
- Test : ✅ crates/application/tests/accueil/section.rs

##### reglages.montrer-les-autorisations.les-deux-manquantes
- Étant donné l'autorisation micro jamais demandée et l'autorisation accessibilité non accordée
- Quand l'utilisateur ouvre les Réglages
- Alors la section montre les deux boutons « Autoriser le micro » et « Réglages d'accessibilité… », chacun sur sa ligne, et aucun autre bouton
- Niveau : 2 (cas d'usage, faux état des autorisations, faux d'interface)
- Test : ✅ crates/application/tests/accueil/section.rs

##### reglages.montrer-les-autorisations.etat-sans-la-couleur
- Étant donné chacun des deux états d'une ligne (accordée, non accordée), pour la ligne micro puis pour la ligne accessibilité
- Quand la vue de la section est formée
- Alors la forme de la pastille (coche ou point d'exclamation) et le texte de l'état (« Accordée » ou « Non accordée ») diffèrent d'un état à l'autre, indépendamment de la couleur
- Et la présence d'un bouton distingue aussi l'état non accordé de l'état accordé
- Niveau : 1 (domaine : vue de la section) et 2 (cas d'usage)
- Test : ✅ crates/domain/tests/accueil/section.rs, crates/macos/tests/presentation/autorisations_vue.rs

##### reglages.montrer-les-autorisations.nouvelle-version
- Étant donné un fichier des réglages qui garde « déjà autorisé » et l'autorisation accessibilité non accordée
- Quand l'utilisateur ouvre les Réglages
- Alors le message « Nouvelle version : désactivez puis réactivez MALOREAN_VOX dans Accessibilité. » s'affiche sous la ligne « Accessibilité », dans la zone de message de la section, et la ligne montre aussi l'état « Non accordée » et le bouton « Réglages d'accessibilité… »
- Niveau : 2 (cas d'usage, faux fichier des réglages, faux état des autorisations, faux d'interface)
- Test : ✅ crates/application/tests/accueil/section.rs, crates/macos/tests/appkit/reglages_autorisations.rs

##### reglages.montrer-les-autorisations.sans-nouvelle-version
- Étant donné un fichier des réglages sans « déjà autorisé » (première installation) et l'autorisation accessibilité non accordée, puis, dans un second essai, un fichier avec « déjà autorisé » et l'autorisation accessibilité accordée
- Quand l'utilisateur ouvre les Réglages
- Alors aucun message de nouvelle version n'est affiché dans la section, dans les deux essais
- Niveau : 2 (cas d'usage, faux fichier des réglages, faux état des autorisations, faux d'interface)
- Test : ✅ crates/application/tests/accueil/section.rs

##### reglages.montrer-les-autorisations.etat-a-la-reouverture
- Étant donné les Réglages fermés, l'autorisation micro refusée, puis accordée dans les Réglages système pendant que les Réglages sont fermés
- Quand l'utilisateur ouvre les Réglages, 1 s après l'accord
- Alors la ligne « Accès au micro » montre dès l'ouverture la pastille « accordée », l'état « Accordée » et aucun bouton : l'état montré est celui du moment, jamais celui de la fermeture précédente
- Et le port d'affichage n'a reçu aucune demande d'ouverture des Réglages entre l'accord et l'ouverture
- Niveau : 2 (cas d'usage, faux état des autorisations qui change, faux d'interface, horloge de test)
- Test : ✅ crates/application/tests/accueil/section.rs, crates/macos/tests/appkit/reglages_autorisations.rs

##### reglages.montrer-les-autorisations.suivi-micro
- Étant donné les Réglages ouverts, l'autorisation micro refusée et l'autorisation accessibilité accordée
- Quand l'utilisateur accorde l'autorisation micro dans les Réglages système
- Alors en 2 s au plus la ligne « Accès au micro » passe à la pastille « accordée » et à l'état « Accordée », et son bouton « Réglages du micro… » disparaît, sans relancer l'application et sans fermer ni rouvrir les Réglages
- Et la fenêtre des Réglages ne passe pas au premier plan et ne prend pas le focus du fait de la mise à jour
- Niveau : 2 (cas d'usage, faux état des autorisations qui change, faux d'interface, horloge de test) et 3 (adaptateur : fenêtre AppKit, une mise à jour ne rend pas MALOREAN_VOX active)
- Test : ✅ crates/application/tests/accueil/section.rs, crates/macos/tests/appkit/accueil.rs

##### reglages.montrer-les-autorisations.suivi-accessibilite
- Étant donné les Réglages ouverts, l'autorisation micro accordée, l'autorisation accessibilité non accordée et le message de nouvelle version affiché
- Quand l'utilisateur accorde l'autorisation accessibilité dans les Réglages système
- Alors en 2 s au plus la ligne « Accessibilité » passe à « Accordée », son bouton disparaît et le message de nouvelle version est retiré
- Et l'écoute du clavier est mise en route une seule fois (`accueil.suivre.ecoute-du-clavier-une-seule-fois`)
- Niveau : 2 (cas d'usage, faux état des autorisations qui change, fausse écoute du clavier, faux d'interface, horloge de test)
- Test : ✅ crates/application/tests/accueil/section.rs

##### reglages.montrer-les-autorisations.accord-vu-par-les-deux-fenetres
- Étant donné les Réglages et l'accueil ouverts, l'autorisation micro refusée
- Quand l'utilisateur accorde l'autorisation micro dans les Réglages système
- Alors en 2 s au plus la section « Autorisations » des Réglages et l'accueil montrent tous deux « accordée » pour le micro, sans bouton dans cette ligne
- Niveau : 2 (cas d'usage, faux état des autorisations qui change, faux d'interface, horloge de test)
- Test : ✅ crates/application/tests/accueil/section.rs

##### reglages.montrer-les-autorisations.sans-interrogation-si-tout-accorde
- Étant donné les deux autorisations accordées au lancement et les Réglages ouverts
- Quand l'horloge de test avance de 60 s
- Alors le faux état des autorisations n'est interrogé que pour l'ouverture des Réglages : aucun suivi régulier ne tourne du fait des Réglages ouverts
- Niveau : 2 (cas d'usage, faux état des autorisations qui compte les interrogations, horloge de test)
- Test : ✅ crates/application/tests/accueil/section.rs

##### reglages.montrer-les-autorisations.retrait-pendant-l-ouverture
- Étant donné les Réglages ouverts avec les deux autorisations accordées
- Quand l'autorisation accessibilité est retirée dans les Réglages système pendant que les Réglages sont ouverts, puis l'horloge de test avance de 60 s
- Alors la section montre toujours « Accordée » (le retrait n'est vu qu'à la réouverture, comme dans l'accueil : `accueil.suivre.sans-interrogation-si-tout-accorde`) ; fermés puis rouverts, les Réglages montrent « Non accordée » et le bouton « Réglages d'accessibilité… »
- Niveau : 2 (cas d'usage, faux état des autorisations qui change, faux d'interface, horloge de test)
- Test : ✅ crates/application/tests/accueil/section.rs

##### reglages.montrer-les-autorisations.reponse-tardive
- Étant donné l'autorisation micro jamais demandée, les Réglages ouverts, et un faux service des autorisations qui répond « accordée » seulement quand le test le décide
- Quand l'utilisateur clique sur « Autoriser le micro », ferme les Réglages, puis la réponse « accordée » arrive
- Alors la réponse ne rouvre pas les Réglages : le port d'affichage ne reçoit aucune demande d'ouverture des Réglages, ni de l'accueil
- Et les Réglages rouverts montrent « Accordée » pour le micro, sans bouton dans cette ligne
- Niveau : 2 (cas d'usage, faux service des autorisations, faux d'interface, horloge de test)
- Test : ✅ crates/application/tests/accueil/section.rs

##### reglages.montrer-les-autorisations.ancien-bouton-retire
- Étant donné l'application construite lancée
- Quand l'utilisateur ouvre les Réglages
- Alors la fenêtre « Réglages », lue par l'accessibilité, ne contient aucun bouton « Ouvrir l'accueil » ni aucun texte « Autorisations micro et accessibilité », et un seul groupe est consacré aux autorisations
- Niveau : 4 (bout en bout, Réglages lus par l'accessibilité)
- Test : ✅ crates/infrastructure/tests/mac/autorisations.rs

### reglages.agir-sur-une-autorisation
Quand l'utilisateur choisit le bouton d'une ligne de la section « Autorisations », le système doit demander l'autorisation ou ouvrir la page des Réglages système où l'accorder, sans ouvrir aucune fenêtre de l'application.

#### Critères d'acceptation

##### reglages.agir-sur-une-autorisation.autoriser-le-micro
- Étant donné l'autorisation micro jamais demandée et les Réglages ouverts
- Quand l'utilisateur clique sur « Autoriser le micro »
- Alors la demande d'accès au micro est faite une fois au faux service des autorisations
- Et aucune page des Réglages système n'est demandée au faux ouvreur des Réglages système, et aucune demande d'ouverture de l'accueil n'est faite au port d'affichage
- Et le fichier des réglages est inchangé, octet pour octet
- Niveau : 2 (cas d'usage, faux service des autorisations, faux ouvreur des Réglages système, faux d'interface, faux fichier des réglages)
- Test : ✅ crates/application/tests/accueil/section.rs

##### reglages.agir-sur-une-autorisation.micro-refuse
- Étant donné l'autorisation micro refusée et les Réglages ouverts
- Quand l'utilisateur clique sur « Réglages du micro… »
- Alors la page « Confidentialité et sécurité › Micro » des Réglages système est demandée une fois au faux ouvreur des Réglages système
- Et aucune demande d'accès au micro n'est faite, et aucune demande d'ouverture de l'accueil n'est faite au port d'affichage
- Niveau : 2 (cas d'usage, faux ouvreur des Réglages système, faux service des autorisations, faux d'interface)
- Test : ✅ crates/application/tests/accueil/section.rs

##### reglages.agir-sur-une-autorisation.accessibilite
- Étant donné l'autorisation accessibilité non accordée et les Réglages ouverts
- Quand l'utilisateur clique sur « Réglages d'accessibilité… »
- Alors une seule demande est faite au faux ouvreur des Réglages système : ouvrir la page « Confidentialité et sécurité › Accessibilité » (l'inscription de l'application dans la liste Accessibilité fait partie de cette ouverture, dans l'adaptateur : elle n'est pas une demande à part)
- Et aucune demande d'accès au micro n'est faite, et aucune demande d'ouverture de l'accueil n'est faite au port d'affichage
- Niveau : 2 (cas d'usage, faux ouvreur des Réglages système, faux d'interface) ; l'ordre « inscription puis page » est prouvé au niveau 3 par l'adaptateur de l'ouverture des Réglages système (`accueil.guider.accessibilite-sans-autre-demande`)
- Test : ✅ crates/application/tests/accueil/section.rs

##### reglages.agir-sur-une-autorisation.aucune-fenetre-empilee
- Étant donné la fenêtre AppKit des Réglages au premier plan avec une vue qui montre les trois boutons possibles, un cas par essai : « Autoriser le micro », « Réglages du micro… », « Réglages d'accessibilité… », et le faux ouvreur des Réglages système qui accepte
- Quand le bouton est actionné
- Alors la fenêtre « Réglages » est toujours la seule fenêtre de MALOREAN_VOX visible, aucune fenêtre « Accueil » n'existe, et la fenêtre « Réglages » est toujours la fenêtre principale
- Niveau : 3 (adaptateur : fenêtre AppKit, fausses dépendances) et 2 (cas d'usage : le port d'affichage ne reçoit aucune demande de fenêtre)
- Test : ✅ crates/application/tests/accueil/section.rs, crates/macos/tests/appkit/reglages_autorisations.rs

##### reglages.agir-sur-une-autorisation.double-clic
- Étant donné les Réglages ouverts, l'autorisation micro refusée et l'autorisation accessibilité non accordée
- Quand l'utilisateur clique deux fois de suite, à 100 ms d'intervalle, sur « Réglages d'accessibilité… », puis deux fois de suite, à 100 ms d'intervalle, sur « Réglages du micro… »
- Alors le faux ouvreur des Réglages système reçoit exactement deux demandes : « Confidentialité et sécurité › Accessibilité », puis « Confidentialité et sécurité › Micro »
- Niveau : 2 (cas d'usage, faux ouvreur des Réglages système, horloge de test)
- Test : ✅ crates/application/tests/accueil/section.rs

##### reglages.agir-sur-une-autorisation.double-clic-autoriser-le-micro
- Étant donné les Réglages ouverts et l'autorisation micro jamais demandée
- Quand l'utilisateur clique deux fois de suite, à 100 ms d'intervalle, sur « Autoriser le micro »
- Alors une seule demande d'accès au micro est faite au faux service des autorisations
- Niveau : 2 (cas d'usage, faux service des autorisations, horloge de test)
- Test : ✅ crates/application/tests/accueil/section.rs

##### reglages.agir-sur-une-autorisation.second-clic-plus-tard
- Étant donné les Réglages ouverts et l'autorisation accessibilité non accordée
- Quand l'utilisateur clique sur « Réglages d'accessibilité… », puis de nouveau 5 s plus tard
- Alors le faux ouvreur des Réglages système reçoit deux demandes de la page « Confidentialité et sécurité › Accessibilité »
- Niveau : 2 (cas d'usage, faux ouvreur des Réglages système, horloge de test)
- Test : ✅ crates/application/tests/accueil/section.rs

##### reglages.agir-sur-une-autorisation.demande-micro-sans-reponse
- Étant donné les Réglages ouverts, l'autorisation micro jamais demandée et un faux service des autorisations qui ne répond jamais
- Quand l'utilisateur clique sur « Autoriser le micro », puis de nouveau 5 s plus tard
- Alors une seule demande d'accès au micro est faite, et la ligne « Accès au micro » reste « Non accordée » avec le bouton « Autoriser le micro »
- Niveau : 2 (cas d'usage, faux service des autorisations muet, faux d'interface, horloge de test)
- Test : ✅ crates/application/tests/accueil/section.rs

##### reglages.agir-sur-une-autorisation.reponse-micro-accordee
- Étant donné les Réglages ouverts, l'autorisation micro jamais demandée et un faux service des autorisations qui répond « accordée »
- Quand l'utilisateur clique sur « Autoriser le micro »
- Alors en 2 s au plus la ligne « Accès au micro » montre la pastille « accordée », l'état « Accordée » et aucun bouton
- Niveau : 2 (cas d'usage, faux service des autorisations, faux d'interface, horloge de test)
- Test : ✅ crates/application/tests/accueil/section.rs

##### reglages.agir-sur-une-autorisation.reponse-micro-refusee
- Étant donné les Réglages ouverts, l'autorisation micro jamais demandée et un faux service des autorisations qui répond « refusée »
- Quand l'utilisateur clique sur « Autoriser le micro »
- Alors la ligne « Accès au micro » reste « Non accordée » et son bouton devient « Réglages du micro… » ; aucun message n'est affiché et aucune page des Réglages système n'est demandée par cette réponse
- Niveau : 2 (cas d'usage, faux service des autorisations, faux ouvreur des Réglages système, faux d'interface)
- Test : ✅ crates/application/tests/accueil/section.rs

##### reglages.agir-sur-une-autorisation.ouverture-des-reglages-systeme-en-echec
- Étant donné les Réglages ouverts, l'autorisation accessibilité non accordée et un faux ouvreur des Réglages système qui échoue
- Quand l'utilisateur clique sur « Réglages d'accessibilité… », puis de nouveau 5 s plus tard
- Alors l'application ne s'arrête pas, la section reste inchangée, sans message, et la seconde demande est faite au faux ouvreur des Réglages système
- Niveau : 2 (cas d'usage, faux ouvreur des Réglages système en échec, faux d'interface, horloge de test)
- Test : ✅ crates/application/tests/accueil/section.rs

##### reglages.agir-sur-une-autorisation.clic-sur-un-bouton-retire
- Étant donné les Réglages ouverts, l'autorisation accessibilité non accordée, puis accordée dans les Réglages système, et un clic sur « Réglages d'accessibilité… » arrivé après que la section a retiré le bouton
- Quand le clic est traité
- Alors aucune page des Réglages système n'est demandée au faux ouvreur des Réglages système, aucune inscription n'est demandée au faux service des autorisations, et aucun message n'est affiché
- Niveau : 2 (cas d'usage, faux état des autorisations qui change, faux ouvreur des Réglages système, faux d'interface, horloge de test)
- Test : ✅ crates/application/tests/accueil/section.rs

##### reglages.agir-sur-une-autorisation.pendant-la-dictee
- Étant donné les Réglages ouverts, une dictée en écoute dont le texte fixé est « Bonjour. », et l'autorisation accessibilité non accordée ou l'autorisation micro refusée, un cas par essai
- Quand l'utilisateur clique sur « Réglages d'accessibilité… » ou sur « Réglages du micro… »
- Alors la page demandée est celle du bouton choisi, la dictée reste en écoute, rien n'est écrit et le faux moteur de dictée ne reçoit aucun ordre d'arrêt
- Niveau : 2 (cas d'usage, faux moteur, faux ouvreur des Réglages système, faux d'interface)
- Test : ✅ crates/application/tests/accueil/section.rs

##### reglages.agir-sur-une-autorisation.pendant-l-attente-d-un-geste
- Étant donné les Réglages ouverts, le raccourci de dictée « ⌘ droite », le contrôle « Raccourci » en attente d'un geste et l'autorisation accessibilité non accordée
- Quand l'utilisateur clique sur « Réglages d'accessibilité… »
- Alors l'attente d'un geste prend fin sans changer le raccourci de dictée (« ⌘ droite », aucun message) et la page « Confidentialité et sécurité › Accessibilité » est demandée une fois
- Niveau : 2 (cas d'usage de l'Accueil, qui met fin à l'attente à chaque clic sur un bouton de la section ; faux ouvreur des Réglages système, faux d'interface)
- Test : ✅ crates/application/tests/accueil/section.rs

##### reglages.agir-sur-une-autorisation.frappe-de-la-dictee
- Étant donné la fenêtre AppKit des Réglages au premier plan avec une vue qui montre un bouton d'autorisation, le focus sur ce bouton
- Quand la fenêtre reçoit les frappes simulées de l'écriture (marquées comme telles) Espace, puis Retour, puis « a »
- Alors le bouton n'est pas actionné : aucune demande d'accès au micro et aucune page des Réglages système n'est demandée, et aucun réglage ne change
- Niveau : 3 (adaptateur : fenêtre AppKit, frappes marquées)
- Test : ✅ crates/macos/tests/appkit/reglages_autorisations.rs

##### reglages.agir-sur-une-autorisation.au-clavier
- Étant donné la fenêtre AppKit des Réglages au premier plan avec une vue qui montre le bouton « Réglages d'accessibilité… », sans focus
- Quand l'utilisateur presse Tab jusqu'à ce bouton, puis Espace
- Alors la page « Confidentialité et sécurité › Accessibilité » est demandée une fois, aucune fenêtre ne s'ouvre et aucun réglage ne change
- Et ce résultat est le même que le réglage « Navigation au clavier » de macOS soit activé ou non : Tab atteint le bouton dans les deux cas, et la même vérification est faite pour « Autoriser le micro » et « Réglages du micro… »
- Niveau : 3 (adaptateur : fenêtre AppKit, événements simulés, réglage « Navigation au clavier » activé puis désactivé)
- Test : ✅ crates/macos/tests/appkit/reglages_autorisations.rs

##### reglages.agir-sur-une-autorisation.reglages-fermes-avant-la-reponse
- Étant donné les Réglages ouverts, l'autorisation micro jamais demandée et un faux service des autorisations qui répond « refusée » quand le test le décide
- Quand l'utilisateur clique sur « Autoriser le micro », ferme les Réglages, puis la réponse arrive, puis l'utilisateur rouvre les Réglages
- Alors aucune fenêtre ne s'est ouverte du fait de la réponse, et les Réglages rouverts montrent « Non accordée » avec le bouton « Réglages du micro… »
- Niveau : 2 (cas d'usage, faux service des autorisations, faux d'interface, horloge de test)
- Test : ✅ crates/application/tests/accueil/section.rs

### reglages.autorisations-accessibles
Le système doit rendre la section « Autorisations » utilisable avec VoiceOver et au clavier, avec les mêmes règles que l'accueil.

#### Critères d'acceptation

##### reglages.autorisations-accessibles.phrases-lues
- Étant donné l'application construite lancée avec les deux autorisations accordées (héritées du lanceur de tests)
- Quand l'utilisateur ouvre les Réglages
- Alors la fenêtre « Réglages », lue par l'accessibilité, contient les deux éléments texte « Micro : accordée. Pour entendre votre voix. » et « Accessibilité : accordée. Pour écrire le texte et reconnaître le raccourci de dictée dans les autres applications. », dans cet ordre
- Et le nom visible de la ligne (« Accès au micro », « Accessibilité ») et l'état visible (« Accordée ») ne sont pas des éléments lus en plus
- Et un seul élément de la fenêtre est nommé « Micro » : le menu local de choix du micro
- Niveau : 4 (bout en bout, Réglages lus par l'accessibilité)
- Test : ✅ crates/infrastructure/tests/mac/autorisations.rs

##### reglages.autorisations-accessibles.phrases-non-accordees
- Étant donné la fenêtre AppKit des Réglages avec une vue où le micro et l'accessibilité sont non accordés
- Quand la fenêtre est lue par l'accessibilité
- Alors les éléments texte de la section sont « Micro : non accordée. Pour entendre votre voix. » et « Accessibilité : non accordée. Pour écrire le texte et reconnaître le raccourci de dictée dans les autres applications. »
- Niveau : 3 (adaptateur : fenêtre AppKit lue par l'accessibilité)
- Test : ✅ crates/macos/tests/appkit/reglages_autorisations.rs, crates/macos/tests/presentation/autorisations_vue.rs

##### reglages.autorisations-accessibles.noms-des-boutons
- Étant donné la fenêtre AppKit des Réglages avec une vue qui montre les deux boutons « Autoriser le micro » et « Réglages d'accessibilité… », puis une vue avec « Réglages du micro… »
- Quand la fenêtre est lue par l'accessibilité
- Alors le nom accessible de chaque bouton est son libellé visible, et chaque nom est unique dans la fenêtre
- Niveau : 3 (adaptateur : fenêtre AppKit lue par l'accessibilité)
- Test : ✅ crates/macos/tests/appkit/reglages_autorisations.rs, crates/macos/tests/presentation/autorisations_vue.rs

##### reglages.autorisations-accessibles.ordre-de-lecture-et-de-tabulation
- Étant donné la fenêtre AppKit des Réglages avec une vue qui montre les deux boutons de la section, puis une vue qui n'en montre aucun
- Quand l'utilisateur parcourt la fenêtre avec Tab, et que la fenêtre est lue dans l'ordre de l'accessibilité
- Alors l'ordre est celui des contrôles des Réglages, puis (à la place de l'ancien bouton « Ouvrir l'accueil ») le bouton de la ligne micro, puis le bouton de la ligne accessibilité, chacun seulement s'il est visible
- Et avec une vue sans bouton, Tab après « Lancer à l'ouverture de session » ne s'arrête sur aucun élément de la section
- Niveau : 3 (adaptateur : fenêtre AppKit, événements simulés) et 4 (bout en bout : aucun arrêt de tabulation dans la section quand tout est accordé)
- Test : ✅ crates/infrastructure/tests/mac/autorisations.rs, crates/macos/tests/appkit/reglages_autorisations.rs

##### reglages.autorisations-accessibles.bouton-masque-hors-de-l-arbre
- Étant donné la fenêtre AppKit des Réglages qui montre le bouton « Réglages d'accessibilité… », puis une mise à jour de la vue qui le retire
- Quand la fenêtre est lue par l'accessibilité et parcourue avec Tab
- Alors le bouton retiré n'est ni dans l'arbre d'accessibilité ni dans la boucle de tabulation
- Niveau : 3 (adaptateur : fenêtre AppKit)
- Test : ✅ crates/macos/tests/appkit/reglages_autorisations.rs

##### reglages.autorisations-accessibles.sans-bouton-par-defaut
- Étant donné les Réglages ouverts avec une vue qui montre un bouton d'autorisation
- Quand la fenêtre est ouverte, puis l'utilisateur presse Retour sans avoir déplacé le focus
- Alors aucun bouton de la section n'est le bouton par défaut et aucun bouton de la section n'a le focus à l'ouverture : aucune demande d'accès au micro et aucune page des Réglages système n'est demandée
- Niveau : 3 (adaptateur : fenêtre AppKit, événements simulés)
- Test : ✅ crates/macos/tests/appkit/reglages_autorisations.rs

##### reglages.autorisations-accessibles.focus-apres-mise-a-jour
- Étant donné la fenêtre AppKit des Réglages avec les deux boutons de la section visibles, le focus sur le bouton de la ligne micro, un cas par essai : le micro est accordé et l'accessibilité reste non accordée ; puis les deux sont accordées ; puis, le focus sur le bouton de la ligne accessibilité, une mise à jour qui ne retire que le bouton du micro
- Quand la vue est mise à jour
- Alors dans le premier essai le focus passe au bouton de la ligne accessibilité ; dans le deuxième il ne reste sur aucun bouton retiré (aucun élément de la section n'a le focus) ; dans le troisième il reste sur le bouton de la ligne accessibilité
- Niveau : 3 (adaptateur : fenêtre AppKit)
- Test : ✅ crates/macos/tests/appkit/reglages_autorisations.rs, crates/macos/tests/presentation/autorisations_vue.rs

##### reglages.autorisations-accessibles.annonces
- Étant donné les Réglages visibles, l'autorisation micro non accordée
- Quand l'autorisation micro devient accordée, puis les Réglages sont fermés et l'autorisation accessibilité devient accordée
- Alors une seule annonce VoiceOver est demandée : « Micro : accordée. Pour entendre votre voix. » ; l'ouverture des Réglages n'annonce rien en elle-même, et rien n'est annoncé Réglages fermés
- Et hypothèse acceptée (inoffensive) : un état qui a changé pendant que les Réglages étaient fermés peut être annoncé au premier relevé après l'ouverture, quand il diffère de la dernière section montrée ; une seule annonce, jamais une par fenêtre
- Et quand l'accueil et les Réglages sont tous deux visibles, chaque changement d'état est annoncé une seule fois, pas une fois par fenêtre
- Niveau : 3 (adaptateur : fenêtres des Réglages et de l'accueil, visibilité des fenêtres, annonces VoiceOver notées) pour « une seule annonce, pas une par fenêtre » ; 2 (cas d'usage, faux d'interface) pour « aucune annonce à l'ouverture des Réglages »
- Test : ✅ crates/macos/tests/presentation/autorisations_vue.rs

##### reglages.autorisations-accessibles.pastilles-masquees
- Étant donné la fenêtre AppKit des Réglages
- Quand la fenêtre est lue par l'accessibilité
- Alors les pastilles ne sont pas des éléments séparés de l'arbre d'accessibilité : l'état n'est dit que par la phrase de la ligne
- Niveau : 3 (adaptateur : fenêtre AppKit lue par l'accessibilité)
- Test : ✅ crates/macos/tests/appkit/reglages_autorisations.rs

### reglages.parler-les-autorisations
Le système doit écrire la section « Autorisations » dans la langue de l'interface, avec des textes qui tiennent dans leur place même allongés de 30 %.

#### Critères d'acceptation

##### reglages.parler-les-autorisations.textes-dans-les-six-langues
- Étant donné chacune des six langues de l'interface
- Quand les textes de la section « Autorisations » sont lus dans son catalogue
- Alors les deux noms de ligne, les deux états de la ligne micro, les deux états de la ligne accessibilité et les trois boutons (neuf textes) sont, dans l'ordre (nom micro, nom accessibilité, état micro accordé, état micro non accordé, état accessibilité accordé, état accessibilité non accordé, bouton « autoriser », bouton « page du micro », bouton « page d'accessibilité ») :
  - français : « Accès au micro », « Accessibilité », « Accordée », « Non accordée », « Accordée », « Non accordée », « Autoriser le micro », « Réglages du micro… », « Réglages d'accessibilité… »
  - allemand : « Mikrofonzugriff », « Bedienungshilfen », « Erlaubt », « Nicht erlaubt », « Erlaubt », « Nicht erlaubt », « Mikrofon erlauben », « Mikrofoneinstellungen… », « Bedienungshilfen öffnen… »
  - anglais : « Microphone Access », « Accessibility », « Allowed », « Not allowed », « Allowed », « Not allowed », « Allow Microphone », « Microphone Settings… », « Accessibility Settings… »
  - espagnol : « Acceso a micrófono », « Accesibilidad », « Permitido », « No permitido », « Permitida », « No permitida », « Permitir micrófono », « Ajustes del micrófono… », « Ajustes de accesibilidad… »
  - italien : « Accesso microfono », « Accessibilità », « Consentito », « Non consentito », « Consentita », « Non consentita », « Consenti microfono », « Impostazioni microfono… », « Impostazioni accessibilità… »
  - portugais du Brésil : « Acesso a microfone », « Acessibilidade », « Permitido », « Não permitido », « Permitida », « Não permitida », « Permitir microfone », « Ajustes do microfone… », « Ajustes de acessibilidade… »
- Et en espagnol, en italien et en portugais du Brésil les états de la ligne accessibilité sont au féminin (accord avec « Accesibilidad », « Accessibilità », « Acessibilidade ») et diffèrent de ceux de la ligne micro, au masculin ; en français, en allemand et en anglais les deux lignes ont les mêmes états
- Et le texte de l'entrée « Accueil » du menu de l'icône est exactement le titre de la fenêtre de l'accueil dans la même langue (« Accueil », « Willkommen », « Welcome », « Bienvenida », « Benvenuto », « Boas-vindas »)
- Et « Autoriser le micro » est exactement le texte du bouton de l'accueil dans la même langue, et le message de nouvelle version de la section est exactement celui de l'accueil dans la même langue
- Et les trois boutons ont trois textes différents, les deux boutons qui ouvrent une page des Réglages système finissent par des points de suspension (`…`, un seul caractère) et « Autoriser le micro » n'en a pas
- Et les phrases d'état lues par l'accessibilité sont exactement celles de l'accueil dans la même langue (`accueil.guider.etats`)
- Niveau : 1 (catalogues des textes)
- Test : ✅ crates/macos/tests/presentation/autorisations.rs

##### reglages.parler-les-autorisations.place
- Étant donné chacune des six langues de l'interface
- Quand la longueur de chaque texte de la section est mesurée dans son catalogue
- Alors chaque nom de ligne compte 18 caractères au plus (« Acesso a microfone » : 18), chaque état, y compris les deux états propres à la ligne accessibilité (« Non consentita » : 14), 14 au plus, chaque bouton 28 au plus, et aucun n'a d'espace au début ni à la fin
- Et avec la pseudo-traduction +30 %, un nom de ligne tient sur une ligne dans 164 pt (13 pt, 6,8 pt par caractère au plus), un état tient sur une ligne dans 164 pt (11 pt, 5,5 pt par caractère au plus) et un bouton tient dans 292 pt avec ses 24 pt de marges
- Niveau : 1 (catalogues des textes, calcul de place) et 3 (adaptateur : fenêtre AppKit, mesure réelle de `reglages.mettre-en-page.boutons-qui-tiennent`)
- Test : ✅ crates/macos/tests/appkit/reglages_autorisations.rs, crates/macos/tests/presentation/autorisations.rs

##### reglages.parler-les-autorisations.anciens-textes-retires
- Étant donné chacune des six langues de l'interface
- Quand les textes des Réglages sont lus dans son catalogue
- Alors le catalogue ne contient plus le bouton « Ouvrir l'accueil » (« Willkommensfenster öffnen » en allemand, etc.) ni son texte d'aide « Autorisations micro et accessibilité » : aucun texte d'une section « Accueil » des Réglages ne subsiste
- Niveau : 1 (catalogues des textes)
- Test : ✅ crates/macos/tests/presentation/textes.rs

##### reglages.parler-les-autorisations.section-en-italien
- Étant donné l'application construite lancée avec la langue préférée `it-IT` et les deux autorisations accordées
- Quand l'utilisateur ouvre les Réglages
- Alors la fenêtre « Réglages », lue par l'accessibilité, montre les deux phrases d'état de l'accueil en italien (« Microfono: consentito. Per sentire la tua voce. » et celle de l'accessibilité) et aucun texte en français ni en anglais dans la section
- Niveau : 4 (bout en bout, Réglages lus par l'accessibilité)
- Test : ✅ crates/infrastructure/tests/mac/autorisations.rs

### reglages.mettre-en-page
Le système doit disposer la fenêtre des Réglages sans espace réservé inutile, avec un écart plus grand entre les groupes qu'à l'intérieur d'un groupe, et sans que l'apparition d'un message ne déplace rien.

#### Critères d'acceptation

##### reglages.mettre-en-page.taille-de-la-fenetre
- Étant donné la fenêtre AppKit des Réglages, un cas par état : tout accordé ; micro jamais demandé et accessibilité non accordée avec le message de nouvelle version ; micro refusé seul ; et chacune des six langues, en texte réel puis en pseudo-traduction +30 %
- Quand la fenêtre est ouverte
- Alors le contenu de la fenêtre mesure 560 × 580 pt dans tous les cas, et sa taille ne change pas d'un état à l'autre
- Et la fenêtre entière, barre de titre comprise, tient dans 616 pt de haut (zone utile du plus petit écran visé ; 612 pt mesurés sur le macOS de développement, la hauteur de la barre de titre dépendant du système) et dans la largeur de l'écran
- Niveau : 3 (adaptateur : fenêtre AppKit, cadres mesurés)
- Test : ✅ crates/macos/tests/appkit/reglages_autorisations.rs

##### reglages.mettre-en-page.zones-de-message-au-repos
- Étant donné la fenêtre AppKit des Réglages sans aucun message, dans les six langues
- Quand les cadres des zones de message sont mesurés
- Alors les zones sous « Raccourci », « Langue de dictée », « Micro » et la case des bips mesurent 16 pt de haut au plus, 488 pt de large, et leur bord gauche est celui du contenu de leur groupe (non celui de la colonne des contrôles)
- Et seules deux zones font 30 pt de haut (deux lignes) : celle sous « Lancer à l'ouverture de session » et celle sous la ligne « Accessibilité » de la section « Autorisations »
- Et aucune autre zone de message n'est plus haute
- Niveau : 3 (adaptateur : fenêtre AppKit, cadres mesurés)
- Test : ✅ crates/macos/tests/appkit/reglages_autorisations.rs

##### reglages.mettre-en-page.message-sur-une-ligne
- Étant donné la fenêtre AppKit des Réglages dans chacune des six langues en pseudo-traduction +30 %, et un cas par message : chacun des quatre messages du raccourci (dont, en allemand, « Dieser Kurzbefehl würde Text eingeben: ⌘ oder ⌃ hinzufügen. »), « Impossible d'enregistrer les réglages. » sous chacun des quatre contrôles (Raccourci, Langue de dictée, Micro, bips), et le message du micro
- Quand le message s'affiche sous son contrôle
- Alors le message tient sur une ligne dans les 472 pt de texte de la zone (488 pt moins le pictogramme de 12 pt et son écart de 4 pt), sans être tronqué ni passer sur deux lignes
- Et les messages de la zone sous « Lancer à l'ouverture de session » (les deux messages d'échec) et de la zone sous la ligne « Accessibilité » (le message de nouvelle version) tiennent sur deux lignes au plus, sans être tronqués
- Niveau : 3 (adaptateur : fenêtre AppKit, texte mesuré)
- Test : ✅ crates/macos/tests/appkit/reglages_autorisations.rs

##### reglages.mettre-en-page.message-ne-deplace-rien
- Étant donné la fenêtre AppKit des Réglages sans message, le cadre de chaque élément et la taille de la fenêtre relevés, un cas par zone de message (six zones : quatre contrôles, « Lancer à l'ouverture de session », ligne « Accessibilité »)
- Quand un message s'affiche dans la zone, puis est retiré
- Alors le cadre de chaque autre élément et la taille de la fenêtre sont identiques, au point près, avant, pendant et après le message
- Niveau : 3 (adaptateur : fenêtre AppKit, cadres mesurés)
- Test : ✅ crates/macos/tests/appkit/reglages_autorisations.rs

##### reglages.mettre-en-page.proximite
- Étant donné la fenêtre AppKit des Réglages sans message
- Quand les écarts entre bords des éléments sont mesurés
- Alors l'écart entre deux contrôles voisins d'un même groupe est de 22 pt (contrôle de 24 pt, 2 pt, zone de 16 pt, 4 pt), l'écart entre deux boîtes de groupes voisins est de 16 pt, et l'écart visible entre le dernier contrôle d'un groupe et le premier du suivant (8 pt de marge, 16 pt, 8 pt de marge) est de 32 pt
- Et l'écart visible entre deux groupes est supérieur à tout écart à l'intérieur d'un groupe
- Niveau : 3 (adaptateur : fenêtre AppKit, cadres mesurés)
- Test : ✅ crates/macos/tests/appkit/reglages_autorisations.rs

##### reglages.mettre-en-page.retablir-pres-du-controle
- Étant donné la fenêtre AppKit des Réglages sans message
- Quand les cadres du contrôle « Raccourci » et du bouton « Rétablir le raccourci par défaut » sont mesurés
- Alors le bouton est à 22 pt sous le bord bas du contrôle, aligné à droite sur le bord droit du contenu du groupe
- Niveau : 3 (adaptateur : fenêtre AppKit, cadres mesurés)
- Test : ✅ crates/macos/tests/appkit/reglages_autorisations.rs

##### reglages.mettre-en-page.grille-inchangee
- Étant donné la fenêtre AppKit des Réglages
- Quand les cadres des groupes et de leurs libellés sont mesurés
- Alors les marges de la fenêtre sont de 20 pt, les groupes mesurent 520 pt de large, la colonne des libellés 180 pt et celle des contrôles 296 pt, et l'ordre des groupes est : « Raccourci », « Langue et micro », « Sons et démarrage », « Autorisations »
- Niveau : 3 (adaptateur : fenêtre AppKit, cadres mesurés)
- Test : ✅ crates/macos/tests/appkit/reglages_autorisations.rs

##### reglages.mettre-en-page.section-autorisations
- Étant donné la fenêtre AppKit des Réglages avec la vue la plus chargée (micro jamais demandé, accessibilité non accordée, message de nouvelle version)
- Quand les cadres de la section « Autorisations » sont mesurés
- Alors le groupe mesure 520 × 117 pt et les deux lignes 40 pt de haut chacune, séparées par un trait de 1 pixel
- Et la pastille mesure 16 pt, touche le bord gauche du contenu du groupe et est centrée verticalement dans sa ligne ; le nom est à 20 pt de la pastille sur 164 pt de large, l'état est sous le nom, au même bord
- Et chaque bouton mesure 24 pt de haut au moins, est centré verticalement dans sa ligne, mesure la largeur de son libellé et est aligné à droite sur le même bord que « Rétablir le raccourci par défaut »
- Et la zone de message mesure 488 pt de large et 30 pt de haut, sous la ligne « Accessibilité »
- Niveau : 3 (adaptateur : fenêtre AppKit, cadres mesurés)
- Test : ✅ crates/macos/tests/appkit/reglages_autorisations.rs

##### reglages.mettre-en-page.boutons-qui-tiennent
- Étant donné la fenêtre AppKit des Réglages dans chacune des six langues en pseudo-traduction +30 %, avec la vue qui montre les deux boutons et le message de nouvelle version
- Quand les cadres de la section sont mesurés
- Alors chaque nom de ligne et chaque état tiennent sur une ligne dans leur colonne de 164 pt, sans être tronqués
- Et chaque bouton tient dans les 292 pt à droite du nom, sans être tronqué, sans recouvrir le nom ni la pastille, et reste dans la fenêtre
- Et le message de nouvelle version tient sur deux lignes au plus
- Niveau : 3 (adaptateur : fenêtre AppKit, texte mesuré)
- Test : ✅ crates/macos/tests/appkit/reglages_autorisations.rs

##### reglages.mettre-en-page.changement-d-etat-sans-saut
- Étant donné la fenêtre AppKit des Réglages avec les deux boutons visibles
- Quand la vue passe à « tout accordé » (les deux boutons et le message disparaissent), puis revient
- Alors la taille de la fenêtre et les cadres de tous les éléments hors des deux lignes de la section ne changent pas, et la hauteur des deux lignes reste de 40 pt
- Niveau : 3 (adaptateur : fenêtre AppKit, cadres mesurés)
- Test : ✅ crates/macos/tests/appkit/reglages_autorisations.rs

##### reglages.mettre-en-page.apparences
- Étant donné la fenêtre AppKit des Réglages, un cas par apparence : claire, sombre
- Quand la section « Autorisations » est montrée dans l'état le plus chargé
- Alors les textes de la section sont en couleur de texte principal du système, les pastilles en vert et en orange du système, le trait entre les lignes en couleur de séparation du système, et le bouton est un bouton poussoir standard
- Niveau : 3 (adaptateur : fenêtre AppKit, jetons de couleur lus)
- Test : ✅ crates/macos/tests/appkit/reglages_autorisations.rs

## Critères de succès
- Un utilisateur qui a refusé l'autorisation micro la réactive depuis les Réglages en un clic, sans quitter la fenêtre ni ouvrir de seconde fenêtre.
- La fenêtre des Réglages n'a plus de grand vide : seules les zones de message qui peuvent avoir besoin de deux lignes en réservent deux.

## Choix validés
Choix du QA du changement `reglages-autorisations`, retenus le 08/12/2026 (détails mineurs délégués), chacun prouvé par son critère :
- L'état de la section est lu à chaque ouverture des Réglages et suit le suivi des autorisations tant qu'une autorisation manque (1 s, mise à jour en 2 s au plus) ; rien n'est relu quand tout est accordé. Une autorisation retirée pendant que les Réglages sont ouverts n'est vue qu'à la réouverture (`reglages.montrer-les-autorisations.sans-interrogation-si-tout-accorde`, `.retrait-pendant-l-ouverture`, `.suivi-micro`, `.suivi-accessibilite`).
- Les boutons de la section suivent les règles des clics de l'accueil : un second clic sur le même bouton moins d'1 s après est ignoré, « Autoriser le micro » ne fait rien tant que macOS n'a pas répondu, un clic sur un bouton retiré est ignoré, une page des Réglages système qui ne s'ouvre pas ne montre aucun message (`reglages.agir-sur-une-autorisation.*`).
- Une réponse de macOS arrivée Réglages fermés ne rouvre rien et n'affiche rien ; l'état est relu à la réouverture (`reglages.montrer-les-autorisations.reponse-tardive`, `reglages.agir-sur-une-autorisation.reglages-fermes-avant-la-reponse`).
- La demande d'accès au micro refusée par macOS laisse la ligne « Non accordée » avec le bouton « Réglages du micro… », sans message (`reglages.agir-sur-une-autorisation.reponse-micro-refusee`).
- La section est le quatrième et dernier groupe ; la ligne « Accès au micro » précède la ligne « Accessibilité » (`reglages.montrer-les-autorisations.tout-accorde`, `reglages.mettre-en-page.grille-inchangee`).
- Les boutons des Réglages portent un libellé plus court que ceux de l'accueil pour la même action (« Réglages d'accessibilité… » contre « Ouvrir les réglages d'accessibilité »), pour tenir à +30 % ; « Autoriser le micro » est identique (`reglages.parler-les-autorisations.textes-dans-les-six-langues`, `.place`).
- La pastille « jamais demandée » reste orange comme dans l'accueil (point déjà relevé dans l'évaluation de l'accueil) ; l'état est porté par la forme et le texte, jamais par la couleur seule (`reglages.montrer-les-autorisations.etat-sans-la-couleur`).
- Sous la case des bips, la zone de message garde 16 pt (une ligne) : « Impossible d'enregistrer les réglages. » y tient sur une ligne dans les six langues à +30 % (`reglages.mettre-en-page.message-sur-une-ligne`).
- Les mesures en points sont celles calculées par le designer : le développeur les confronte au dessin réel au niveau 3 et signale tout écart au designer avant de modifier un critère.
- Un état d'autorisation qui a changé pendant que les Réglages étaient fermés peut être annoncé à VoiceOver au premier relevé qui suit l'ouverture (la section se corrige alors sur place) : hypothèse acceptée, inoffensive (un état que VoiceOver n'a pas lu vaut mieux annoncé que passé sous silence ; une seule annonce, jamais une par fenêtre ; aucune règle critique touchée) (`reglages.autorisations-accessibles.annonces`).
- Hauteur de la fenêtre : contenu de 560 × 580 pt, fenêtre entière dans 616 pt ; la barre de titre dépend du système (612 pt mesurés), aucun critère ne fige 608 pt (`reglages.mettre-en-page.taille-de-la-fenetre`).
- Deux écrans de lecture seule : l'accueil et les Réglages montrent le même état au même moment (`reglages.montrer-les-autorisations.accord-vu-par-les-deux-fenetres`).

## Hors périmètre
- Le mode d'emploi de l'accueil (évaluation de l'accueil) : changement à part.
- Le retrait d'une autorisation pendant que l'application tourne : vu seulement à la réouverture des Réglages ou au lancement (comme l'accueil).
- Un interrupteur dans les Réglages qui accorde l'autorisation lui-même : macOS seul accorde, par sa demande ou ses Réglages système.
