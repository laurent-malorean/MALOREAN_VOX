# Plan technique — reglages-autorisations

Rédigé par l'architecte le 08/12/2026, d'après `proposal.md`, `spec-extract.md`, `test-plan.md`, l'ontologie, `doc/architecture.md`, `doc/design/evaluation-reglages-autorisations.md`, les maquettes et le code de `crates/domain`, `crates/application`, `crates/macos`, `crates/app`, `crates/infrastructure/tests/mac` et `tools/pilote`.

## Décisions de la session principale (appliquées ci-dessous)
- Écarts verticaux : 22 pt dans un groupe, 32 pt visibles entre deux groupes (8 + 16 + 8) ; la règle est « strictement supérieur » (32 > 22).
- Menu de l'icône : « Réglages… » avec points de suspension, « Accueil » sans.
- Textes allemand, italien, espagnol, portugais : alignés sur le registre des catalogues existants de l'Accueil (le bouton court est le bouton de l'Accueil sans son verbe d'ouverture, plus `…`), dans la limite de 28 caractères par bouton. Table finale dans « Textes ». Le designer la confirme dans son plan d'interface.

## Couches et modules touchés

Sens des dépendances inchangé : `domain` ← `application` ← `infrastructure`, `macos` ← `app`. Aucune crate, aucune interface nouvelle de premier niveau. Un seul port gagne une méthode (`SettingsDisplay::show_permissions`).

- `domain`
  - `domain::welcome` : `PermissionsSection` (lignes micro et accessibilité + message de nouvelle version), `permissions_section` (seule implémentation du calcul des lignes ; `welcome_view` l'appelle), `WelcomeView::section`, `PermissionsSection::shows`. `domain::dictation` : aucun changement (`Request::OpenWelcome` / `Effect::OpenWelcome` existent et sont déjà honorés dans tous les états, ignorés après « Quitter » : `quit_chosen`).
- `application`
  - `dictation_requests` : `DictationRequests::open_welcome` (le menu de l'icône pose `Request::OpenWelcome`).
  - `welcome_requests` : `WelcomeInput::SettingsOpened`, `WelcomeFeedback::settings_opened`.
  - `welcome` : un seul cas d'usage tient les autorisations pour les deux fenêtres (voir « Points d'entrée et règles »).
  - `adjust_settings` : retrait de `AdjustSettings::open_welcome` et de `SettingsPorts::dictation` ; ajout de `AdjustSettings::show_permissions` ; `opened()` demande l'état du moment à l'accueil.
  - `ports` : `SettingsDisplay::show_permissions(PermissionsSection)`.
- `macos`
  - `presentation` : `MenuAction::OpenWelcome`, six lignes dans `status_menu_entries` (ordre : dictée, séparateur, « Réglages… », « Accueil », séparateur, « Quitter »).
  - `permission_presentation` (nouveau module, justifié par un problème concret : `welcome_presentation` importe déjà `settings_presentation::shortcut_label`, et les deux fenêtres partagent maintenant la pastille, la ligne portant un bouton et la règle du focus ; un module commun évite un import circulaire). Il reçoit, depuis `welcome_presentation`, `ButtonRow`, `FocusChange`, `focus_after_show` (qui prennent `&PermissionsSection` au lieu de `&WelcomeView`) ; `welcome_presentation` les ré-exporte par `pub use` pour ne pas casser les chemins des tests. Il reçoit aussi `badge_look` (symbole et teinte d'une pastille, extraits de `welcome_window::set_badge`).
  - `settings_presentation` : textes de la section, texte d'état d'une ligne (clé choisie par ligne × état, une seule fonction pure), texte du bouton d'une ligne (`settings_button_text`), `MessageZone::Accessibility`.
  - `settings_window` : retrait du bouton « Ouvrir l'accueil » et de son aide ; section « Autorisations » ; nouvelle mise en page (écarts, zones de message) ; `show_permissions`.
  - `display` : `AppKitSettingsDisplay::show_permissions` (garde la dernière section reçue, même fenêtre fermée), `AppKitDisplay` inchangé.
  - `accessibility_ids`, `texts` (+ catalogues des six langues), `welcome_window` (utilise `badge_look`).
- `app` : `main.rs` — `SettingsInputs` reçoit la file de l'accueil, `SettingsPorts` perd `dictation`.
- Outils de test : `tools/pilote/vox-pilote.swift` (nouvelle commande `menu-ouvrir`), `crates/infrastructure/tests/mac/pilote.rs` (constantes), `scripts/` inchangés.

## Réutilisation de l'existant (rien n'est recopié)
- Le suivi des autorisations (`PermissionWatch`), la garde des clics (`ButtonPresses`, 1 s par bouton), la demande d'accès au micro à une seule réponse attendue (`MicrophoneRequest`), l'ouverture des pages (`SystemSettingsOpener`), « déjà autorisé » (`AccessibilityHistory`), le message de nouvelle version, les phrases d'état et le texte « Autoriser le micro » restent ceux de l'Accueil. Les boutons de la section des Réglages postent `WelcomeRequests::press(WelcomeButton)` : le même cas d'usage `Welcome`, le même fil, les mêmes gardes. Ils ne créent aucun cas d'usage.
- Un clic sur « Autoriser le micro » dans une fenêtre et dans l'autre à moins d'1 s : le second est ignoré (garde partagée, voulu : une seule demande de macOS).
- La pastille, la règle du focus après mise à jour et les identifiants d'accessibilité suivent l'Accueil.

## Découpage

Chaque étape est faite en TDD : les tests des critères visés d'abord (au niveau fixé par la spécification), puis le code. L'ordre garde l'Accueil atteignable à tout moment : le menu arrive avant le retrait du bouton.

1. **Entrée « Accueil » du menu de l'icône et sort des tests de `reglages.rouvrir-l-accueil`.**
   - Code : `DictationRequests::open_welcome` ; `MenuAction::OpenWelcome` ; `status_menu_entries` à six lignes ; `accessibility_ids::MENU_WELCOME` (`vox.menu.accueil`) ; `TextKey::MenuWelcome` (id `menu-accueil`) dans les six catalogues (texte = titre de la fenêtre de l'Accueil).
   - Règle « l'attente d'un geste finit à l'ouverture de l'Accueil » : `Welcome` poste `ShortcutRequests::cancel_capture` à chaque `WelcomeInput::Open` (voir « Points d'entrée et règles »).
   - Critères : `menu.proposer.repos`, `.ordre`, `.pendant-la-dictee`, `.demarrage-refuse`, `.accueil`, `.accueil-pendant-la-dictee`, `.accueil-apres-quitter`, `.accueil-perime`, `.accueil-et-dictee-refusee` (niveau 2), `.accueil-pendant-l-attente-d-un-geste`, `.accueil-sans-autorisation`, `.accueil-nouvelle-version-rouverte` ; `interface.parler-la-langue-du-mac.menu-dans-les-six-langues`, `.menu-en-italien` (inchangé).
   - Sort des tests : tableau dans « Sort des tests de `reglages.rouvrir-l-accueil` ».
2. **Retrait du chemin « Ouvrir l'accueil » du cœur.** Supprimer `AdjustSettings::open_welcome`, `SettingsPorts::dictation` (et le champ `Mac::dictation` des bancs de test), mettre à jour `app/src/main.rs`. Critères : aucun nouveau (le comportement est déjà prouvé par l'étape 1) ; les tests migrés ne compilent plus sans cette étape.
3. **Domaine : la section.** `PermissionsSection`, `permissions_section`, `WelcomeView::section`. Critères : `reglages.montrer-les-autorisations.etat-sans-la-couleur` (niveau 1, partie domaine : l'état et la présence du bouton diffèrent) ; les six combinaisons micro × accessibilité ; non-régression de `accueil.guider.*` et `accueil.conclure.*` (niveau 1, `crates/domain/tests/accueil/vue.rs`).
4. **Application : l'état des autorisations dans les Réglages.**
   - Code : `SettingsDisplay::show_permissions` ; `AdjustSettings::show_permissions` (sous le verrou des réglages, comme tout affichage des Réglages) ; `AdjustSettings::opened` pose `WelcomeFeedback::settings_opened` ; `Welcome` : état initial poussé aux Réglages dans `launch`, effet `Show` poussé aux deux affichages, `WelcomeInput::SettingsOpened` (relit macOS même quand tout est accordé).
   - Critères : tous les `reglages.montrer-les-autorisations.*` de niveau 2 (`tout-accorde`, `micro-jamais-demande`, `micro-refuse`, `accessibilite-non-accordee`, `les-deux-manquantes`, `nouvelle-version`, `sans-nouvelle-version`, `etat-a-la-reouverture`, `suivi-micro`, `suivi-accessibilite`, `accord-vu-par-les-deux-fenetres`, `sans-interrogation-si-tout-accorde`, `retrait-pendant-l-ouverture`, `reponse-tardive`) ; tous les `reglages.agir-sur-une-autorisation.*` de niveau 2 (`autoriser-le-micro`, `micro-refuse`, `accessibilite`, `double-clic`, `double-clic-autoriser-le-micro`, `second-clic-plus-tard`, `demande-micro-sans-reponse`, `reponse-micro-accordee`, `reponse-micro-refusee`, `ouverture-des-reglages-systeme-en-echec`, `clic-sur-un-bouton-retire`, `pendant-la-dictee`, `pendant-l-attente-d-un-geste`, `reglages-fermes-avant-la-reponse`) ; `aucune-fenetre-empilee` (partie niveau 2 : le port d'affichage ne reçoit aucune demande de fenêtre).
5. **Textes.** Catalogues et `TextKey` (`ALL` : 57 → 64) : voir « Textes ». Critères : `reglages.parler-les-autorisations.textes-dans-les-six-langues` (neuf textes par langue), `.place` (niveau 1, y compris les deux états de la ligne accessibilité à 14 caractères au plus), contrôle `menu-accueil` = `accueil-titre-fenetre`, `.anciens-textes-retires` ; `interface.parler-la-langue-du-mac.accueil-dans-les-six-langues` (inchangé, doit rester vert).
6. **Présentation macOS sans fenêtre.** `permission_presentation`, textes de la section, `MessageZone::Accessibility` (six zones), identifiants. Critères : `reglages.montrer-les-autorisations.etat-sans-la-couleur` (partie présentation : forme de la pastille et texte), `reglages.autorisations-accessibles.noms-des-boutons` (noms uniques, partie présentation), `focus-apres-mise-a-jour` (fonction `focus_after_show`, niveau 1 ici, niveau 3 à l'étape 7).
7. **Fenêtre des Réglages (niveau 3).** Nouvelle mise en page, section, boutons, ordre de tabulation, focus, annonces, adaptateur d'affichage. Critères : `reglages.mettre-en-page.*` (tous), `reglages.autorisations-accessibles.*` (tous, partie niveau 3), `reglages.agir-sur-une-autorisation.aucune-fenetre-empilee`, `.frappe-de-la-dictee`, `.au-clavier`, `reglages.montrer-les-autorisations.suivi-micro` (partie « ne passe pas au premier plan »), `reglages.recevoir-la-dictee.*` (non-régression : le champ d'essai garde ses règles), `menu.proposer.accueil-double-clic` et `.accueil-et-dictee-refusee` (niveau 3 : deux demandes rapprochées).
8. **Assemblage et niveau 4.** `app/src/main.rs` ; commande `menu-ouvrir` du pilote ; tous les essais de l'Accueil passent par l'entrée « Accueil » (voir « Chemin d'accès des essais de niveau 4 »). Critères : `reglages.appliquer.libelles`, `reglages.montrer-les-autorisations.tout-accorde` (niveau 4), `.ancien-bouton-retire`, `reglages.autorisations-accessibles.phrases-lues`, `.ordre-de-lecture-et-de-tabulation` (niveau 4), `reglages.parler-les-autorisations.section-en-italien`, `menu.proposer.accueil-double-clic`, `.accueil-deja-ouvert`, `.accueil-avec-les-reglages-ouverts`, `.accueil-au-clavier` ; `accueil.guider.titre`, `.sans-bouton-si-tout-accorde`, `.lu-par-l-accessibilite`, `.cmd-w-ferme` ; `accueil.conclure.deja-pret`, `.deja-pret-bout-en-bout` ; `interface.parler-la-langue-du-mac.accueil-en-italien`.
9. **Clôture documentaire** (session principale ou développeur, à la demande) : colonne « Code » de l'ontologie (voir « Noms à reporter dans l'ontologie »), `doc/design/ecrans.md` et `maquettes.html` (déjà listés dans la proposition).

## Points d'entrée et règles

### Ouvrir l'Accueil
- Points d'entrée : l'entrée « Accueil » du menu de l'icône (nouveau) ; une demande de dictée refusée faute d'autorisation (existant) ; le lancement avec une autorisation manquante (existant). Le bouton « Ouvrir l'accueil » des Réglages disparaît : plus aucun chemin depuis les Réglages.
- Chemin unique : menu → `MenuAction::OpenWelcome` → `DictationRequests::open_welcome` → `Request::OpenWelcome` → `Dictation::request` (honoré dans tous les états, y compris fin de l'écoute et écriture ; ignoré après « Quitter », règle `quit_chosen`) → `Effect::OpenWelcome` → `DictationDisplay::open_welcome` → `WelcomeRequests::open` → `Welcome::open`. Le refus de dictée suit le même chemin à partir de `Dictate` (`dictate.rs`, deux appels déjà présents). Aucune règle dans la présentation.
- Règle : « l'accueil ouvert ne touche pas la dictée » est dans `domain::dictation::Dictation::request` (l'effet n'est jamais accompagné d'un changement d'état). « Une seule fenêtre d'accueil » est dans l'adaptateur d'affichage (`AppKitWelcomeDisplay::open` : `get_or_init`, fenêtre créée une fois), comme aujourd'hui.
- Fin de l'attente d'un geste : règle placée dans `Welcome::handle` — à chaque `WelcomeInput::Open` et à chaque `WelcomeInput::Press`, `Welcome` pose `ShortcutRequests::cancel_capture` (idempotent : `WatchShortcut::cancel_capture` ne fait rien hors attente). Ainsi les critères `menu.proposer.accueil-pendant-l-attente-d-un-geste` et `reglages.agir-sur-une-autorisation.pendant-l-attente-d-un-geste` sont prouvés au niveau 2 sans dépendre de la façon dont AppKit rend la main à la fenêtre des Réglages (choix dans le menu, action d'accessibilité sans clic souris). Le filtre de la fenêtre qui annule l'attente à un clic ailleurs (`cancel_wait_on_click_elsewhere`) reste tel quel pour les clics hors boutons.

### Voir l'état des autorisations dans les Réglages
- Points d'entrée : ouverture des Réglages (`SettingsWindow::present` → `AdjustSettings::opened` sur un fil court), changement vu par le suivi (même fil de l'accueil qu'aujourd'hui), réponse de macOS à la demande d'accès au micro.
- Cas d'usage unique : `application::welcome::Welcome` (un seul fil, une seule file). `PermissionWatch` reste le seul propriétaire de l'état des autorisations ; les Réglages n'en gardent aucune copie dans `AdjustSettings`.
- Flux :
  1. Lancement : `Welcome::launch` lit macOS une fois et pousse la section aux Réglages (`AdjustSettings::show_permissions`) ; `AppKitSettingsDisplay` la garde même fenêtre non créée.
  2. Ouverture : la fenêtre montre aussitôt la dernière section reçue (aucun flash vide), puis `AdjustSettings::opened` pose `WelcomeInput::SettingsOpened` ; `Welcome` relit macOS une fois, même quand tout est accordé (`PermissionWatch::poll`), applique les effets et, si l'état a changé, pousse la vue aux deux affichages. Un retrait fait pendant que les Réglages étaient fermés est donc vu à la réouverture (`retrait-pendant-l-ouverture`, `etat-a-la-reouverture`) ; un retrait pendant que les Réglages sont ouverts n'est vu qu'à la réouverture (aucune interrogation régulière quand tout est accordé : `sans-interrogation-si-tout-accorde`).
  3. Suivi : tant qu'une autorisation manque, le fil de l'accueil interroge macOS toutes les secondes (`POLL_INTERVAL`), que l'Accueil ou les Réglages soient ouverts ou non ; chaque changement pousse la vue à l'Accueil (`WelcomeDisplay::show`) et la section aux Réglages (`SettingsDisplay::show_permissions`), sans jamais ouvrir ni activer une fenêtre.
- Règle `autorisation.requise-pour-dicter` : non touchée ; `permissions_section` ne décide pas de `may_dictate` (la conclusion de l'Accueil continue de l'appeler dans `welcome_view`). La colonne « Appliquée où » de l'ontologie reste exacte.
- Droits : sans objet (aucun droit d'utilisateur). Une autorisation de macOS n'est demandée que par un bouton ; vérifiée dans `Welcome::press` sur la vue du moment (`!self.view().shows(button)` ignore un bouton retiré), jamais dans la fenêtre seule.

### Agir sur une autorisation
- Points d'entrée : bouton de la ligne micro, bouton de la ligne accessibilité (Réglages) ; boutons de l'Accueil (existants). Tous appellent `WelcomeRequests::press` puis `Welcome::press`, avec les mêmes gardes : bouton absent de la vue du moment ignoré, second clic sur le même bouton à moins d'1 s ignoré, une seule demande d'accès au micro en attente, ouverture refusée sans effet ni message.
- Écart de rédaction à signaler (pas de changement de code) : `reglages.agir-sur-une-autorisation.accessibilite` écrit que l'inscription dans la liste Accessibilité est « une demande au faux service des autorisations » puis la page « dans cet ordre ». Dans le code et dans `accueil.guider.accessibilite-sans-autre-demande`, l'inscription fait partie de l'appel `SystemSettingsOpener::open(Accessibility)` (adaptateur `WorkspaceSystemSettings`). Le plan ne crée pas de port supplémentaire : les tests de niveau 2 vérifient une seule demande au faux ouvreur, et l'ordre « inscription puis page » reste prouvé par l'adaptateur (`crates/macos/tests/presentation/reglages_systeme.rs`). La spécification est à reformuler par le QA.

## Contrats

- `SettingsDisplay::show_permissions(&self, section: PermissionsSection)` : « montre la section ; sans effet visible fenêtre fermée ; n'active jamais l'application ; ne ramène jamais la fenêtre devant ». Schéma de référence : `domain::welcome::PermissionsSection { microphone: PermissionRow, accessibility: PermissionRow, new_version: NewVersionNotice }`. `PermissionRow`, `RowState`, `WelcomeButton`, `NewVersionNotice` sont réutilisés tels quels.
- `WelcomeInput::SettingsOpened` : entrée de la file de l'accueil, sans donnée.
- `DictationRequests::open_welcome()` : demande de la file de la dictée.
- Textes : clés des catalogues Fluent, source unique par langue (voir « Textes ») ; `TextKey::ALL` passe de 57 à 64 entrées (−2 `SettingsOpenWelcome*`, +6 section, +2 états propres à la ligne accessibilité, +1 `MenuWelcome`).
- Identifiants d'accessibilité (source unique `accessibility_ids`, jamais traduits) : `vox.menu.accueil` ; `vox.reglages.autorisation-micro`, `vox.reglages.autorisation-micro.bouton`, `vox.reglages.autorisation-accessibilite`, `vox.reglages.autorisation-accessibilite.bouton`, `vox.reglages.autorisation-accessibilite.message` ; retiré : `vox.reglages.ouvrir-l-accueil`. `ALL` passe de 30 à 35.
- Programmes Swift, fichier des réglages : aucun échange touché. `vox-pilote` (outil de test) : une commande de plus, `menu-ouvrir <pid> <identifiant-icone>` (ouvre le menu et le laisse ouvert, rend la liste de ses éléments), documentée dans l'en-tête du pilote.

## Textes

Nouveaux : huit clés dans les six catalogues (six de la section + deux états propres à la ligne accessibilité, décision du designer) ; retirées : `reglages-ouvrir-l-accueil` et `reglages-ouvrir-l-accueil-aide` ; ajoutée : `menu-accueil`. Réutilisés : `accueil-micro-*`, `accueil-accessibilite-*`, `accueil-autoriser-le-micro`, `accueil-nouvelle-version`. Table finale arrêtée par le designer (`ui-plan.md`, section « Textes ») :

| Clé (`TextKey`, id) | fr | de | en | es | it | pt-BR |
|---|---|---|---|---|---|---|
| `SettingsMicrophoneAccess` (`reglages-acces-micro`) | Accès au micro | Mikrofonzugriff | Microphone Access | Acceso a micrófono | Accesso microfono | Acesso a microfone |
| `SettingsAccessibility` (`reglages-accessibilite`) | Accessibilité | Bedienungshilfen | Accessibility | Accesibilidad | Accessibilità | Acessibilidade |
| `SettingsStateGranted` (`reglages-etat-accordee`, ligne micro) | Accordée | Erlaubt | Allowed | Permitido | Consentito | Permitido |
| `SettingsStateNotGranted` (`reglages-etat-non-accordee`, ligne micro) | Non accordée | Nicht erlaubt | Not allowed | No permitido | Non consentito | Não permitido |
| `SettingsAccessibilityStateGranted` (`reglages-accessibilite-etat-accordee`, ligne accessibilité) | Accordée | Erlaubt | Allowed | Permitida | Consentita | Permitida |
| `SettingsAccessibilityStateNotGranted` (`reglages-accessibilite-etat-non-accordee`, ligne accessibilité) | Non accordée | Nicht erlaubt | Not allowed | No permitida | Non consentita | Não permitida |
| `SettingsMicrophoneSettings` (`reglages-reglages-du-micro`) | Réglages du micro… | Mikrofoneinstellungen… | Microphone Settings… | Ajustes del micrófono… | Impostazioni microfono… | Ajustes do microfone… |
| `SettingsAccessibilitySettings` (`reglages-reglages-d-accessibilite`) | Réglages d'accessibilité… | Bedienungshilfen öffnen… | Accessibility Settings… | Ajustes de accesibilidad… | Impostazioni accessibilità… | Ajustes de acessibilidade… |
| `MenuWelcome` (`menu-accueil`) | Accueil | Willkommen | Welcome | Bienvenida | Benvenuto | Boas-vindas |

« Autoriser le micro » du bouton de la ligne micro est `WelcomeAllowMicrophone` (texte exact de l'Accueil).

Choix du texte d'état : le domaine ne porte que `RowState` ; la clé dépend de la ligne (micro ou accessibilité) et de l'état. Une seule fonction pure de `settings_presentation` choisit la clé (ligne × état) ; la fenêtre ne choisit rien. Limites de la spécification respectées : nom 18 caractères au plus (« Acceso a micrófono » et « Acesso a microfone » : 18), état 14 au plus (« Non consentita » : 14), bouton 28 au plus (« Impostazioni accessibilità… » : 27). `menu-accueil` égal à `accueil-titre-fenetre` dans chaque langue : un contrôle du catalogue le vérifie (test de l'étape 5).

Alignement sur le registre des catalogues de l'Accueil, constaté ligne à ligne : chaque bouton court est le bouton de l'Accueil sans son verbe d'ouverture (« Open », « Abrir », « Apri », « öffnen ») et suivi de `…`. Décisions du designer, confirmées ; écarts avec le tableau de la spécification, que le QA reporte :
- allemand, bouton du micro : « Mikrofoneinstellungen… » (écriture de l'Accueil, sans trait d'union) au lieu de « Mikrofon-Einstellungen… ».
- allemand, bouton de l'accessibilité : « Bedienungshilfen öffnen… » (24) confirmé ; « Bedienungshilfen-Einstellungen… » compte 31 caractères (> 28).
- italien, bouton de l'accessibilité : « Impostazioni accessibilità… » (27), sans « di » : pas d'écart avec la spécification.
- espagnol, italien, portugais : genre tranché par le designer. Deux clés d'état propres à la ligne accessibilité (« Permitida / No permitida », « Consentita / Non consentita », « Permitida / Não permitida ») ; la ligne micro garde le masculin. Le critère de textes passe de sept à neuf textes par langue.
- portugais du Brésil : « Acesso a microfone » (18) au lieu de « Acesso microfone ». À faire relire.

## Mise en page de la fenêtre des Réglages (valeurs confirmées par le plan d'interface)

Valeurs de la spécification, reprises telles quelles par le designer (`ui-plan.md`, section « Fenêtre « Réglages » : mise en page »), que le développeur écrit en constantes dérivées l'une de l'autre (aucune hauteur écrite en dur à côté d'une autre qui en dépend), avec une assertion de compilation que le total reste 579 pt dans 580 pt :
- Groupes, du haut : « Raccourci » 86 pt, « Langue et micro » 172 pt, « Sons et démarrage » 116 pt, « Autorisations » 117 pt ; marges de 20 pt ; 16 pt entre deux groupes. Total 20 + 86 + 16 + 172 + 16 + 116 + 16 + 117 + 20 = 579 pt : 1 pt de réserve, aucun point de plus n'est disponible.
- Dans un groupe : contrôle de 24 pt, 2 pt, zone de message de 16 pt, 4 pt, contrôle suivant (pas de 46 pt, écart de 22 pt) ; « Rétablir le raccourci par défaut » à 22 pt sous le contrôle, aligné à droite.
- `MessageZone` : six zones ; une ligne (16 pt) sous « Raccourci », « Langue de dictée », « Micro » et la case des bips ; deux lignes (30 pt) sous « Lancer à l'ouverture de session » et sous la ligne « Accessibilité » ; bord gauche = bord gauche du contenu du groupe, 488 pt de large ; le retrait de 22 pt des zones sous les cases disparaît (`CHECKBOX_INDENT`).
- Section « Autorisations » : lignes de 40 pt séparées d'un trait d'un pixel ; pastille de 16 pt au bord gauche, bord gauche du nom et de l'état à 20 pt du bord gauche de la pastille (écart visible de 4 pt, lecture du designer) sur 164 pt, zone de bouton de 292 pt, bouton aligné à droite sur le même bord que « Rétablir », zone de message de la ligne « Accessibilité » sous la seconde ligne.
- Le message de nouvelle version est un état durable, pas un message transitoire : `reset()` (appelé à chaque ouverture) ne retire pas la zone `MessageZone::Accessibility`, et `show_zone` ne l'annonce pas à VoiceOver (aucune annonce à l'ouverture, `reglages.autorisations-accessibles.annonces`).
- Accessibilité : par ligne, un élément texte dont la valeur est la phrase de l'Accueil (`vox.reglages.autorisation-micro`, `…-accessibilite`) ; le nom visible, l'état visible et la pastille ne sont pas des éléments. Un bouton masqué n'est ni dans l'arbre ni dans la boucle de tabulation (la boucle explicite garde les neuf vues, AppKit saute les masquées, comme dans l'Accueil). Aucun bouton par défaut, aucun focus à l'ouverture.

## Erreurs et concurrence

Aucune donnée de l'utilisateur n'est modifiée par ce changement : le fichier des réglages n'est jamais écrit par la section (critère `autoriser-le-micro` : octet pour octet). L'état après échec :

| Opération | Échec | État après | Rejouable |
|---|---|---|---|
| Lecture de macOS à l'ouverture des Réglages | macOS lit « jamais demandée » (constante illisible : lue comme non accordée, comportement existant) | la section montre « Non accordée » et son bouton | oui, à la réouverture ou au suivi |
| `Autoriser le micro` | pas de réponse | ligne et bouton inchangés ; seconde demande refusée tant qu'aucune réponse (`MicrophoneRequest`) | oui, après la réponse |
| `Autoriser le micro` | réponse « refusée » | bouton « Réglages du micro… », aucun message, aucune page ouverte | oui |
| Réponse de macOS après fermeture des Réglages | — | l'état est retenu par `PermissionWatch` et par l'adaptateur ; rien ne s'ouvre ; la réouverture relit macOS | sans objet |
| Ouverture d'une page des Réglages système | refusée par macOS | aucun changement, aucun message | oui, un clic de plus (la garde de 1 s est comptée dès le clic retenu) |
| Clic sur un bouton retiré | arrive après la mise à jour | ignoré par `Welcome::press` (vue du moment) | sans objet |

Appels simultanés et séquences « vérifier puis agir » :
- Un seul fil (`Welcome`) lit et écrit l'état des autorisations ; ouverture des Réglages, ouverture de l'Accueil, clics, réponses de macOS et échéances arrivent dans sa file et sont traités un par un. La séquence « vérifier le bouton dans la vue du moment puis agir » de `press` est protégée par ce fil unique (déjà le cas).
- `AdjustSettings::show_permissions` prend le verrou des réglages le temps d'un appel de port non bloquant (poste sur le fil principal) : même règle que les autres affichages des Réglages, aucun verrou pris dans l'autre sens (le fil de l'accueil lit les réglages avant d'afficher, jamais pendant). `AdjustSettings::opened` pose `settings_opened` sans bloquer.
- Deux demandes d'ouverture de l'Accueil rapprochées (double choix, choix et demande de dictée refusée à 10 ms) : deux `WelcomeInput::Open` en file, une seule fenêtre (créée une fois sur le fil principal) ; chacune montre la vue du moment. Un choix « Accueil » après « Quitter » est ignoré par `Dictation::request` (`quit_chosen`) : aucune ouverture.
- Une mise à jour (accord vu par le suivi) ne passe jamais une fenêtre devant : `show_permissions` et `WelcomeDisplay::show` n'activent pas l'application.
- Pas de nouvelle file ni de nouveau fil. Un seul accroc possible : des ouvertures de Réglages en rafale repoussent d'1 s la prochaine échéance du suivi (`schedule` après chaque `poll`) ; l'effet est borné par le rythme des gestes de l'utilisateur et ne retarde aucune autre chose qu'un essai de mise en route du clavier.

## Résultat de chaque opération (effets constatés et consommateurs)

- `Welcome::press`, `Welcome::settings_opened`, `Welcome::open` : ne renvoient rien ; l'effet constaté est la vue montrée au port (`WelcomeDisplay::open/show`, `SettingsDisplay::show_permissions`), observable par les faux d'affichage. Consommateurs : les deux fenêtres, les tests de niveau 2.
- `AdjustSettings::show_permissions` : ne renvoie rien (comme `show_launch_at_login`) ; consommateur : `AppKitSettingsDisplay`.
- `DictationRequests::open_welcome` : ne renvoie rien ; l'effet constaté est `DictationDisplay::open_welcome` (une fois par choix, jamais après « Quitter »).
- Aucun résultat d'opération n'est nouveau : `SaveOutcome` reste réservé aux changements de réglages, que la section ne fait pas.

## Données

Aucune : pas de modèle, pas de migration, pas de format de fichier ni de droit modifié. Volumes : deux lignes, trois boutons, un message ; une lecture de macOS de plus à chaque ouverture des Réglages (rapide : `AXIsProcessTrusted` et l'état d'autorisation AVFoundation, sur le fil de l'accueil, jamais le fil principal). Dépendances : aucune nouvelle (AppKit, Fluent et `objc2` déjà utilisés ; `NSImageView`, `NSBox`, `NSButton`, `NSTextField` déjà importés).

## Sort des tests de `reglages.rouvrir-l-accueil`

Les huit critères de l'exigence retirée n'ont plus de test attendu. Les lignes `// @spec` ont été retirées par le QA ; le sort de chaque test est ci-dessous. Principe : un test qui prouve un comportement conservé est re-tagué vers `menu.proposer.accueil*` ; un test qui n'existait que pour le bouton est supprimé.

| Test existant | Sort |
|---|---|
| `crates/application/tests/accueil/rouvrir.rs` (fichier) | Renommé `menu.rs` (module `menu` dans `accueil/main.rs`), en-tête réécrit (« Entrée Accueil du menu »). `open_from_settings` du banc (`support.rs`) devient `open_from_menu` (pose `DictationRequests::open_welcome`). |
| `open_the_welcome_in_the_settings_opens_it_through_the_dictation` | Re-tagué `menu.proposer.accueil`, renommé `choosing_welcome_in_the_menu_…`. |
| `opening_the_welcome_during_a_dictation_leaves_it_listening` | Re-tagué `menu.proposer.accueil-pendant-la-dictee` ; étendu aux cinq états du critère (démarrage, préparation de la langue, écoute, fin de l'écoute, écriture avec faux écrivain lent) et à l'arrêt suivant par le raccourci (« Bonjour. » écrit une seule fois). |
| `opening_the_welcome_ends_the_wait_for_a_gesture_and_keeps_right_command` | Re-tagué `menu.proposer.accueil-pendant-l-attente-d-un-geste` ; réécrit pour ne plus mettre `.cancel()` dans le script du faux clavier : la fin de l'attente vient de `Welcome` (file du raccourci confiée à une vraie surveillance par `Rig::take_shortcut_inputs`). Le banc accepte `ShortcutInput::CancelCapture` en plus de `StartListening` (`pump`). |
| `the_welcome_reopened_without_permissions_offers_both_buttons_and_asks_nothing` | Re-tagué `menu.proposer.accueil-sans-autorisation`. |
| `the_welcome_reopened_shows_the_new_version_message_again` | Re-tagué `menu.proposer.accueil-nouvelle-version-rouverte`. |
| `crates/domain/tests/dictee/accueil.rs` (3 tests) | Conservé comme appui de niveau 1 ; en-tête et noms réécrits (« entrée Accueil du menu ») ; tags `menu.proposer.accueil` et `menu.proposer.accueil-pendant-la-dictee` ; test ajouté : demande d'accueil ignorée après « Quitter » (appui de `menu.proposer.accueil-apres-quitter`, prouvé au niveau 2 par `Dictate`). |
| `crates/application/tests/dicter/reglages.rs` : `open_the_welcome_in_the_settings_opens_the_welcome`, `open_the_welcome_during_a_dictation_asks_once…` | Déplacés dans `crates/application/tests/dicter/menu.rs`, avec `DictationRequests::open_welcome` à la place de `settings.open_welcome()` ; tags `menu.proposer.accueil` et `menu.proposer.accueil-apres-quitter` (« Quitter » puis « Accueil » 100 ms après : la fin de l'application est demandée, aucune ouverture). |
| `…open_the_welcome_after_the_dictation_queue_is_closed_posts_nothing_and_does_not_fail` | Supprimé (la méthode `AdjustSettings::open_welcome` n'existe plus). |
| `crates/application/tests/surveiller/mise_en_route.rs` : `opening_the_welcome_while_waiting_for_a_gesture_ends_the_wait_without_keyboard_listening` | Supprimé (remplacé par le test de `accueil/menu.rs` ci-dessus, qui prouve la même chose par le vrai chemin). |
| Niveau 4 `crates/infrastructure/tests/mac/accueil.rs` : `two_clicks_100_ms_apart_on_open_welcome_open_a_single_welcome` | Réécrit : deux choix de l'entrée « Accueil » (`menu.proposer.accueil-double-clic`) ; l'intervalle de 100 ms est prouvé au niveau 3 (deux demandes d'ouverture rapprochées), le niveau 4 prouve la fenêtre unique après deux choix successifs. |
| `tab_to_open_welcome_then_space_opens_the_welcome_in_front_of_the_settings` | Supprimé (plus de bouton) ; remplacé par `menu.proposer.accueil-au-clavier` (commande `menu-ouvrir` du pilote, flèche bas jusqu'à « Accueil », Retour). |
| `reopening_a_hidden_welcome_brings_it_in_front_without_a_second_window` | Re-tagué `menu.proposer.accueil-deja-ouvert` ; le clic sur le bouton devient `app.choose(MENU_WELCOME)`. |
| Niveau 3 `crates/macos/tests/appkit/reglages.rs` : `restore_and_open_welcome_post_their_request` | Réduit à « Rétablir » seul ; la partie « Ouvrir l'accueil » est supprimée. Les lignes qui comptent `SETTINGS_OPEN_WELCOME` dans la boucle de tabulation (huit contrôles) deviennent les sept contrôles plus les boutons visibles de la section. |
| `crates/macos/tests/presentation/reglages.rs`, `appkit/reglages_faux.rs`, `appkit/affichage.rs`, `infrastructure/tests/mac/reglages.rs`, `accueil/lancement.rs`, `accueil/guider.rs` | Mises à jour mécaniques : textes et identifiants retirés (« Ouvrir l'accueil », aide, `SETTINGS_OPEN_WELCOME`), comptes d'identifiants (30 → 35) et de textes (57 → 64), messages d'assertion et commentaires qui citent « Ouvrir l'accueil » des Réglages. |

## Chemin d'accès des essais de niveau 4 de l'Accueil
- Tout essai qui ouvrait l'Accueil par le bouton des Réglages l'ouvre par l'entrée « Accueil » du menu de l'icône : `app.choose(MENU_WELCOME)` (nouvelle constante `MENU_WELCOME = "vox.menu.accueil"` dans `pilote.rs`) puis `app.wait_for(WELCOME, true, SCREEN_TIMEOUT_MS)`. Le pilote choisit déjà un élément de menu par son identifiant : aucune commande de plus pour les choix.
- Aide commune dans `crates/infrastructure/tests/mac/accueil.rs` : `open_welcome_from_menu(app)` remplace `open_welcome_by_click`. `welcome_from_settings` devient `welcome_from_menu` (sans Réglages) ; les essais qui exigent les Réglages ouverts (`accueil-deja-ouvert`, `accueil-avec-les-reglages-ouverts`, `cmd-w-ferme`) ouvrent d'abord les Réglages par `MENU_SETTINGS`, comme aujourd'hui, puis l'Accueil par le menu.
- L'application d'essai garde les autorisations accessibilité et micro du lanceur de tests : l'Accueil ne s'ouvre donc pas au lancement ; l'entrée « Accueil » est le chemin unique, sans commande propre aux tests dans l'interface (point ouvert par le designer : résolu).
- `menu.proposer.accueil-au-clavier` : nouvelle commande `menu-ouvrir` de `vox-pilote` (appui sur l'icône, attente que le menu ait ses éléments, menu laissé ouvert, éléments rendus) ; le simulateur envoie ensuite la flèche bas jusqu'à « Accueil » (la première flèche surligne le premier élément) puis Retour.
- L'état refusé ou non demandé (Accueil avec boutons) n'est pas atteignable au niveau 4 (autorisations héritées) : il reste prouvé au niveau 2, comme aujourd'hui.

## Noms à reporter dans l'ontologie (colonne « Code »)
Le plan n'écrit pas dans l'ontologie. À reporter à la clôture (étape 9), après vérification contre le code :
- Menu de l'icône : `MenuAction::OpenWelcome`, `DictationRequests::open_welcome`, `vox.menu.accueil`, `TextKey::MenuWelcome` ; `status_menu_entries` à six lignes.
- Réglages : `PermissionsSection`, `permissions_section`, `WelcomeView::section`, `SettingsDisplay::show_permissions`, `AdjustSettings::show_permissions`, `MessageZone::Accessibility`, `SettingsInputs::welcome`, `settings_button_text`, `permission_presentation` (`badge_look`, `BadgeLook`, `ButtonRow`, `FocusChange`, `focus_after_show`), les huit `TextKey` de la section (dont `SettingsAccessibilityStateGranted` et `SettingsAccessibilityStateNotGranted`), les identifiants `vox.reglages.autorisation-*`. Retirés de la cellule : `AdjustSettings::open_welcome`, `SettingsPorts::dictation`, `SettingsOpenWelcome`, `SettingsOpenWelcomeHelp`, `SETTINGS_OPEN_WELCOME`.
- Accueil / Suivi des autorisations : `WelcomeInput::SettingsOpened`, `WelcomeFeedback::settings_opened`, `Welcome::press` pose `cancel_capture`.
- « Mots à ne pas confondre » : rien à ajouter.

## Contrôle de l'ontologie (écarts à signaler)
- **Autorisation, transitions** : « accordée → refusée : … vu seulement au lancement ». La spécification (`reglages.montrer-les-autorisations.etat-a-la-reouverture`, `.retrait-pendant-l-ouverture`) fait relire macOS à chaque ouverture des Réglages : un retrait est vu aussi à la réouverture. Écart à corriger dans l'ontologie (et dans la cellule « Suivi des autorisations » : « n'a jamais lieu si elles le sont au lancement » devient « aucun suivi régulier ; une lecture à l'ouverture des Réglages »).
- **Attente d'un geste** : la liste des fins de l'attente ne cite ni l'ouverture de l'Accueil ni un clic sur un bouton de la section « Autorisations » (le premier est une fin par `Welcome`, le second aussi). À ajouter.
- **Réglages** : la cellule cite encore `AdjustSettings::open_welcome` et `SettingsPorts::dictation` (retirés).
- **Comportements par concept, Réglages** : la ligne sur les boutons de la section (« mêmes règles que les clics de l'accueil ») correspond au plan (file et gardes partagées).
- Relations, Identité, « Ce qui peut entrer dans un conteneur » : répondent aux besoins (une seule fenêtre d'accueil, aucun conteneur). Aucun sous-type nouveau ni modifié.
- Règles critiques (`dictee.son-reste-sur-le-mac`, `dictee.tout-arret-ecrit`, `ecriture.refusee-en-saisie-securisee`, `ecriture.sans-presse-papiers`, `panneau-d-ecoute.sans-focus`) : non touchées ; « Accueil » et les boutons de la section n'arrêtent jamais la dictée.

## Risques
- **Hauteur de la fenêtre** : 579 pt dans 580 pt, 1 pt de réserve ; toute marge qui change d'un point casse `reglages.mettre-en-page.taille-de-la-fenetre`. Les valeurs de la spécification sont calculées, pas mesurées ; le niveau 3 mesure sur le dessin réel (six langues, +30 %) et peut obliger à revoir un écart.
- **Annonces VoiceOver** : le critère `reglages.autorisations-accessibles.annonces` est en niveau 2 (faux d'interface qui note les annonces). L'annonce est un comportement de présentation (aucune règle métier) et dépend de la visibilité des fenêtres, que le cas d'usage ne connaît pas. Le plan la prouve au niveau 3 : la fenêtre des Réglages n'annonce un changement que si elle est visible et si l'Accueil ne l'est pas (sinon l'Accueil annonce, une seule fois) ; fenêtre fermée, jamais. Le QA doit requalifier ce critère au niveau 3 (partie « une seule annonce, pas une par fenêtre ») ; le niveau 2 garde « aucune annonce à l'ouverture ».
- **Fin de l'attente d'un geste** par l'Accueil : décidée dans `Welcome` pour être prouvable au niveau 2. À confirmer par l'ontologie (écart ci-dessus).
- **Essai de niveau 4 au clavier** (`accueil-au-clavier`) : dépend du menu laissé ouvert par le pilote et de frappes simulées reçues par la boucle de suivi du menu ; non prouvé tant que le lanceur de tests n'a pas tourné. Les 100 ms du double choix ne sont pas tenables à travers le pilote (une demande de menu dure plusieurs centaines de millisecondes) : prouvées au niveau 3.
- **Texte allemand** du bouton de l'accessibilité hors du registre (« Bedienungshilfen öffnen… ») : voir « Textes ». Genre es/it/pt tranché (deux clés de plus). Traductions à faire relire, déjà relevé par le designer.
- **Réserves de 1 pt** : fenêtre (579 pt dans 580 pt) et nom de 18 caractères à +30 % (« Acesso a microfone », « Acceso a micrófono » : 163 pt dans 164 pt). Valeurs calculées ; si le niveau 3 les contredit, le développeur le signale au designer avant de changer une valeur (repli du designer : « Uso do microfone »). Marges basses des groupes (4 à 8 pt) : à mesurer.
- **Contraste des pastilles** (vert, orange) probablement sous 3:1 : porté par la forme, le texte et le bouton ; mesure reportée au test final (`test-plan.md`).
- **Étendue des tests existants à adapter** : `focus_after_show` et `ButtonRow::button` prennent une section (re-export conservé, tests de `accueil_vue.rs` à ajuster mécaniquement), `SettingsDisplay` gagne une méthode (six implémentations à compléter : `application/tests/regler/fakes.rs` (`FakeSettingsDisplay`, qui note `Shown::Permissions`), `application/tests/lancer/fakes.rs`, `infrastructure/tests/mac/assemblee.rs`, `infrastructure/tests/mac/raccourci_choisi.rs`, `infrastructure/tests/reglages/support.rs`, et l'adaptateur `macos::display`), `Mac::dictation` disparaît des bancs. Changement mécanique mais large : à faire dans l'étape 2 et 4, avec la CI à chaque étape.
- **Garde partagée entre les deux fenêtres** : deux clics sur « Autoriser le micro » (un dans chaque fenêtre) à moins d'1 s ne font qu'une demande : voulu, à ne pas « corriger ».

## Ordre de travail pour le développeur
1. Étape 1 (menu), puis étape 2 (retrait) : commit après chaque étape qui passe la barrière.
2. Étape 3 (domaine), 4 (application), 5 (textes), 6 (présentation sans fenêtre) : niveaux 1 et 2, rapides, sans le Mac.
3. Étape 7 (fenêtre, niveau 3) : écrire d'abord les tests de mesure (cadres, textes à +30 %), puis la mise en page. Le niveau 3 se joue avec `scripts/ci.sh --fonction`.
4. Étape 8 (assemblage, niveau 4, pilote) : à la fin de la fonction.
5. Étape 9 : reporter les noms dans l'ontologie, mettre à jour `doc/design` si la session le demande.
6. Livraison : `scripts/ci.sh --livraison` (mutation du code métier : `domain::welcome` gagne une fonction pure, à couvrir à 90 % lignes et branches).

## Contrôle de cohérence avec le plan d'interface
Passe légère faite le 08/12/2026 sur `ui-plan.md` (designer, option A validée par l'humain). Verdict : **compatible**. Quatre ajustements du plan technique, déjà appliqués ci-dessus ; aucun point à reprendre côté designer.

Ajustements appliqués :
- Textes : deux clés de plus (états de la ligne accessibilité, accord de genre es/it/pt) ; `TextKey::ALL` passe de 57 à 64 ; neuf textes par langue ; clé d'état choisie par ligne × état dans `settings_presentation`.
- Textes retenus par le designer : de « Mikrofoneinstellungen… » et « Bedienungshilfen öffnen… » ; pt-BR « Acesso a microfone » ; it « Impostazioni accessibilità… » ; table de « Textes » mise à jour.
- Mise en page : valeurs (86, 172, 116, 117 ; 22 et 32 pt ; zones de 16 et 30 pt ; 520 × 117 ; lignes de 40 pt ; 292 pt de zone de bouton) identiques au plan technique ; lecture « 20 pt du bord gauche de la pastille au bord gauche du nom » écrite.
- Menu : « Accueil » sans points de suspension, égal à `accueil-titre-fenetre` : contrôle du catalogue ajouté à l'étape 5.

Points vérifiés, sans écart :
- Données manquantes : aucune ; `PermissionsSection` porte l'état de chaque ligne, la présence du bouton et le message de nouvelle version. Pastille : `badge_look` (même symbole et même teinte que l'Accueil, 16 pt).
- États non gérés : ni chargement, ni erreur, ni désactivé (concordance totale) ; section connue dès l'ouverture (dernière section gardée par l'adaptateur), relue une fois, correction sur place sans annonce.
- Message de nouvelle version : état durable (pas retiré par `reset()`, pas annoncé), absent de l'arbre d'accessibilité quand vide ; identifiants (cinq) et `ALL` à 35 identiques.
- Boutons : bouton de la ligne micro unique (titre « Autoriser le micro » puis « Réglages du micro… », même identifiant) ; ordre de tabulation (neuf vues, masquées sautées) ; focus après mise à jour (`focus_after_show`) ; garde partagée entre les fenêtres. Détail de présentation à écrire à l'étape 7 : la notification d'accessibilité « titre changé » quand le bouton micro change de titre en gardant le focus (règle de l'Accueil, à reprendre dans la fenêtre des Réglages).
- Annonce VoiceOver unique, fenêtre visible seulement : prouvée au niveau 3 (voir « Risques »), conforme au plan d'interface.
- Tab et « Navigation au clavier » de macOS : `reglages.agir-sur-une-autorisation.au-clavier` (niveau 3) s'écrit comme les essais de l'Accueil, sans dépendre de ce réglage.
- Coût d'affichage : une lecture de macOS par ouverture, aucun suivi régulier quand tout est accordé ; 30 pt vides sous la ligne « Accessibilité » assumés (message qui apparaît sans rien déplacer).
- Mesure réelle : réserves de 1 pt (fenêtre ; nom de 18 caractères à +30 %) et marges basses de 4 à 8 pt, voir « Risques ».
