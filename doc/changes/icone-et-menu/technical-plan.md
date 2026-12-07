# Plan technique — icone-et-menu

Rédigé par l'architecte le 07/12/2026, droit de trancher donné par l'utilisateur. Ce changement part de la branche `ecriture` : `Dictation`, `Dictate`, `DictationRequests`, `DictationDisplay`, `StatusIcon`, `IconLook`, `MenuAction`, `Texts`, les catalogues Fluent, le pilote `vox-pilote` et le lanceur des tests du Mac existent et sont réutilisés.

Principe, inchangé : le domaine décide (état de la dictée, ce que « Quitter » et « Réglages… » font selon l'état), le cas d'usage `Dictate` applique sur son seul fil, l'interface AppKit ne fait que poser la demande dans la file. Aucune dépendance nouvelle.

## Décisions sur les points ouverts du QA

- **Où vit le choix de la langue de l'interface** : dans le domaine, module `domain::interface_language`. Raisons : les critères sont de niveau 1 (domaine), `doc/architecture.md` range déjà « langue de l'interface » dans `domain`, et le seuil de mutation du code métier s'y applique. Le domaine ne dépend de rien : la lecture de l'identifiant est écrite à la main (quelques lignes), sans `unic_langid`. La couche macOS garde seulement la lecture des langues préférées (`preferred_languages`, adaptateur) et le catalogue de chaque langue (`include_str!`, ressource de l'interface).
- **`pt-PT` et espaces** : corrigés dans la nouvelle fonction du domaine (étape « Domaine : langue de l'interface »). Tout portugais (`pt`, `pt-BR`, `pt-PT`, `pt-AO`…) donne `pt-BR` ; les blancs autour de l'identifiant sont retirés ; `_` vaut `-` ; la casse est ignorée. Le test actuel `pick_language(&["pt-PT", "es-ES"]) == Spanish` contredit la spécification : il est remplacé, pas gardé.
- **« Quitter » et la boucle de la dictée** : la boucle ne compte plus sur la fermeture de la file pour finir. Le domaine passe dans un état terminal explicite ; `Dictate::run` rend la main dès que cet état est atteint et que tous les moteurs de dictée sont finis ou tués (2 s au plus, `ENGINE_KILL_DELAY` existant). Raison : chaque moteur vivant garde un envoyeur fort (`EngineSink`), donc la file ne se ferme pas tant qu'il vit ; c'est le risque noté par la dictée, supprimé ici sans toucher à `Feedback`.

## Couches et modules touchés

- `crates/domain` (aucune dépendance hors tests)
  - `src/interface_language.rs` (nouveau) : `InterfaceLanguage::{German, English, Spanish, French, Italian, BrazilianPortuguese}` **déplacé** depuis `macos::texts`, avec `ALL`, `tag()`, `from_tag()` (repris tels quels). Nouveau : `InterfaceLanguage::from_preferred_languages(preferred: &[&str]) -> Self` (seule implémentation du choix) et, privée, `of_preferred(&str) -> Option<Self>`.
  - `src/dictation.rs` (ajouts) : `Request::OpenSettings`, `Request::Quit` ; `DictationState::WritingBeforeQuit { session, since }`, `DictationState::Quitting`, `DictationState::Quit` ; `Effect::OpenSettings`, `Effect::QuitApplication` ; `Dictation::engines_finished() -> Step`.
  - `src/lib.rs` : `pub mod interface_language;`.
- `crates/application`
  - `src/dictation_requests.rs` : `DictationRequests::open_settings()` et `DictationRequests::quit()` (postent `Request::OpenSettings` et `Request::Quit`).
  - `src/ports.rs` : `DictationDisplay::open_settings(&self)` et `DictationDisplay::quit_application(&self)`. Réutilisation du port existant de l'interface (il ouvre déjà l'accueil) : aucun port nouveau.
  - `src/dictate.rs` : applique `Effect::OpenSettings` et `Effect::QuitApplication` ; appelle `engines_finished` quand aucun moteur de dictée ne vit ; `run` rend la main à l'état `Quit`.
- `crates/macos`
  - `src/texts.rs` : `InterfaceLanguage` importé du domaine ; `catalog()` devient la fonction `catalog(InterfaceLanguage) -> &'static str` du module ; `pick_language` supprimée. `TextKey::MenuSettings` (`menu-reglages`) et `TextKey::MenuQuit` (`menu-quitter`) ; `TextKey::ALL` passe à 16.
  - `locales/<langue>/vox.ftl` (6 fichiers) : deux textes de plus (voir « Contrats »).
  - `src/presentation.rs` : `MenuAction::{Start, Stop, OpenSettings, Quit}` (deux valeurs de plus, `send` les poste) ; nouveau `StatusMenuEntry::{Item { id: &'static str, label: TextKey, action: MenuAction }, Separator}` et `status_menu_entries(IconState) -> [StatusMenuEntry; 5]`, seule description du menu.
  - `src/accessibility_ids.rs` : `MENU_SETTINGS = "vox.menu.reglages"`, `MENU_QUIT = "vox.menu.quitter"`, ajoutés à `ALL`.
  - `src/status_item.rs` : le menu est construit depuis `status_menu_entries` (trois éléments, deux séparateurs, aucun équivalent clavier) ; `show` ne change que le premier élément et son action. La cible `MenuTarget` garde une action par élément (le premier dans une `Cell`, comme aujourd'hui).
  - `src/display.rs` : `AppKitDisplay::open_settings` (sans effet tant que la fenêtre des Réglages n'existe pas, comme `open_welcome`) ; `AppKitDisplay::quit_application` (poste `NSApplication::terminate` sur le fil principal).
  - `src/application.rs` : `interface_language()` appelle `InterfaceLanguage::from_preferred_languages`.
  - `examples/panneau-d-essai.rs` : import de `InterfaceLanguage` depuis le domaine.
- `crates/app/src/main.rs` : aucun changement de logique (l'import de `InterfaceLanguage` suit le déplacement si besoin).
- `tools/pilote/vox-pilote.swift` : commande `menu-elements` (liste ordonnée des éléments du menu de l'icône : rôle, titre, identifiant, équivalent clavier) ; la commande `menu … choisir` existante sert déjà à choisir un élément par identifiant.
- `crates/infrastructure/tests/mac/` : tests du niveau 4 (`menu.rs` nouveau), relevé des processus enfants par `pgrep -P` avant « Quitter » puis 3 s après.

## Découpage

Ordre TDD : chaque étape commence par les tests rouges des critères cités. Niveau 2 : `Dictate` avec les faux existants de `crates/application/tests/dicter/fakes.rs`, complétés ; fausse horloge.

1. **Domaine : langue de l'interface.** Créer `domain::interface_language` (déplacement de l'énumération, `tag`, `from_tag`, `ALL`). Écrire `from_preferred_languages` : pour chaque identifiant, dans l'ordre, retirer les blancs autour (`trim`), remplacer `_` par `-`, prendre la première partie avant `-` ; elle doit faire 2 ou 3 lettres ASCII, sinon l'identifiant est illisible et sauté ; la mettre en minuscules ; `de`, `en`, `es`, `fr`, `it` donnent leur langue, `pt` donne `BrazilianPortuguese` quelle que soit la région, toute autre langue est sautée. Aucune trouvée : `English`. Les parties suivantes (écriture, région) ne comptent pas.
   Tests dans `crates/domain/tests/langue_de_l_interface/` : `interface.parler-la-langue-du-mac.italien`, `.japonais`, `.portugais-du-bresil`, `.portugais-du-portugal`, `.variante`, `.premiere-des-six`, `.anglais-du-mac`, `.aucune-langue`, `.identifiant-illisible`, `.seulement-illisibles`, `.portugais-seul`, `.ecriture-et-region`, `.ancien-format`, `.espace-finale`. Propriété `proptest` : pour toute liste de chaînes, le résultat est l'une des six langues et ne change pas si l'on ajoute des blancs autour de chaque identifiant. Supprimer les tests de `pick_language` de `crates/macos/tests/presentation/textes.rs` (repris ici) et adapter `crates/macos/tests/systeme/langues.rs` à la nouvelle fonction.

2. **Textes du menu.** `TextKey::MenuSettings`, `TextKey::MenuQuit`, les deux textes dans les six catalogues. Test dans `crates/macos/tests/presentation/textes.rs` : `interface.parler-la-langue-du-mac.menu-dans-les-six-langues` (quatre textes non vides, sans blanc au début ni à la fin ; celui de « Réglages… » finit par `…`, un seul caractère, jamais `...`). Les tests existants de place des traductions (allongement de 30 %) couvrent les deux nouveaux textes sans changement.

3. **Présentation du menu.** `MenuAction` à quatre valeurs, `StatusMenuEntry`, `status_menu_entries`, identifiants d'accessibilité. Tests sans fenêtre dans `crates/macos/tests/presentation/` : au repos, l'ordre est « Démarrer la dictée », séparateur, « Réglages… », séparateur, « Quitter » ; pendant une dictée, seul le premier élément change (libellé et action), à la même place ; `MenuAction::OpenSettings` et `MenuAction::Quit` postent `Request::OpenSettings` et `Request::Quit` (lus dans la file). Appui de `menu.proposer.ordre` et `menu.proposer.pendant-la-dictee`.

4. **Domaine : « Quitter » et « Réglages… ».** Dans `Dictation` (règles de transition détaillées dans « Points d'entrée et règles »). Tests de niveau 1 dans `crates/domain/tests/dictee/quitter.rs` : chaque état de départ, aucune `Effect::Write`, `Effect::Beep`, `Effect::Show(PanelView::Notice(_))` ni `Effect::StartEngine` après `Request::Quit` ; `Effect::QuitApplication` émis une seule fois. Propriété `proptest` : après `Request::Quit`, quelle que soit la suite d'entrées (demandes, signaux, délais, fins d'écriture), aucune dictée ne démarre et aucun texte n'est remis à l'écriture une seconde fois. Mettre à jour la propriété existante de `crates/domain/tests/dictee/proprietes.rs` si elle énumère les `Request`.

5. **Cas d'usage `Dictate`.** `DictationRequests::open_settings`, `quit` ; `DictationDisplay::open_settings`, `quit_application` ; application des deux effets ; appel de `engines_finished` ; sortie de `run`. Faux : `FakeDisplay` relève `Shown::Settings` et `Shown::QuitApplication`, et `menu_items()` rend les trois libellés déduits de l'icône (comme `menu_item()` aujourd'hui). Tests dans `crates/application/tests/dicter/menu.rs` (nouveau) : `menu.proposer.repos` (partie 2), `.pendant-la-dictee` (partie 2), `.arreter-pendant-le-demarrage`, `.arreter-perime`, `.demarrer-perime`, `.demarrage-refuse`, `.reglages`, `.reglages-pendant-la-dictee`, `.reglages-sans-autorisation`, `.quitter-au-repos` (partie 2), `.quitter-pendant-la-dictee` (partie 2), `.quitter-pendant-le-demarrage`, `.quitter-sans-bip-ni-message`, `.quitter-moteur-qui-ne-s-arrete-pas`, `.quitter-pendant-l-ecriture`, `.quitter-pendant-l-ecriture-sans-reponse`, `.quitter-puis-raccourci`, `.quitter-et-fin-du-moteur-simultanes`, `.quitter-sans-autorisation`. Le critère `quitter-moteur-qui-ne-s-arrete-pas` passe par `run` sur son propre fil, avec un faux moteur qui ignore l'arrêt et garde son récepteur (donc la file reste ouverte) et une horloge qui avance à chaque lecture : `run` doit rendre la main, la fin forcée doit dater de 2 000 ms au plus après le choix.

6. **Interface AppKit.** `StatusIcon` construit depuis `status_menu_entries` ; `AppKitDisplay::open_settings`, `quit_application`. Test de niveau 3 dans `crates/macos/tests/appkit/icone.rs` : le `NSMenu` a cinq éléments dans l'ordre attendu, séparateurs compris, chaque `keyEquivalent` est vide, les identifiants sont ceux de `accessibility_ids`, et `show(IconState::Dictating)` ne change que le premier élément. Le menu est construit avec `autoenablesItems = false` : les trois éléments sont actifs (`isEnabled`), au repos comme pendant une dictée. Aucun élément n'a d'image, de coche ni de sous-menu (plan d'interface). `application.rs` branché sur `from_preferred_languages`.

7. **Bout en bout (niveau 4).** Pilote : commande `menu-elements`. Tests dans `crates/infrastructure/tests/mac/menu.rs` (marqués `#[ignore = "mac: …"]`, lancés par `scripts/ci.sh --fonction`) : `menu.proposer.repos` (partie 4), `.ordre`, `.pendant-la-dictee` (partie 4), `.premier-plan-garde`, `.quitter-au-repos` (partie 4), `.quitter-pendant-la-dictee` (partie 4), `.quitter-sans-programme-orphelin` ; `interface.parler-la-langue-du-mac.menu-en-italien`, `.menu-en-anglais-a-defaut` (application lancée avec `-AppleLanguages (it-IT)` puis `(ja-JP)`, déjà lu par `preferred_languages`). Relevé des processus : identifiants des enfants de l'application (`pgrep -P <pid>`) avant le choix, puis vérification 3 s après qu'aucun ne tourne et que l'application est finie.

8. **Ontologie et traçabilité.** Le développeur ne modifie pas l'ontologie ; les noms à y ajouter sont listés dans « Données » et remontés par le résumé de l'architecte.

## Points d'entrée et règles

- **Démarrer / Arrêter la dictée (menu)** : point d'entrée `MenuTarget` (élément `vox.menu.dicter`) → `MenuAction::{Start, Stop}::send` → `DictationRequests::{start, stop}` → file → `Dictate::handle` → `Dictation::request`. Inchangé. Règles `dictee.une-seule-a-la-fois`, `raccourci.bascule` (choix périmés) dans `domain::dictation::Dictation` ; droits (`autorisation.requise-pour-dicter`) vérifiés dans `Dictate::request` par `may_dictate`, lus à cet instant.
- **Réglages…** : point d'entrée `MenuTarget` (élément `vox.menu.reglages`) → `MenuAction::OpenSettings::send` → `DictationRequests::open_settings` → file → `Dictate::handle` → `Dictation::request(Request::OpenSettings)`. Le domaine rend `Effect::OpenSettings` dans tous les états sauf `WritingBeforeQuit`, `Quitting` et `Quit` ; l'état de la dictée ne change pas. `Dictate` appelle `DictationDisplay::open_settings`. Aucune autorisation demandée (`menu.proposer.reglages-sans-autorisation`) : `Dictation::starts` reste faux pour cette demande. Choix de l'architecte : « Réglages… » est honoré aussi pendant l'écriture (il ne touche pas la dictée) ; voir l'écart signalé à l'ontologie.
- **Quitter** : point d'entrée `MenuTarget` (élément `vox.menu.quitter`) → `MenuAction::Quit::send` → `DictationRequests::quit` → file → `Dictate::handle` → `Dictation::request(Request::Quit)`. Seul chemin : l'interface n'appelle jamais `NSApplication::terminate` elle-même. Transitions, seule implémentation dans `Dictation` :
  - `Idle` → `Quitting` ; panneau caché s'il montrait un message (`Effect::Show(Hidden)`), échéance du message oubliée.
  - `Starting`, `Preparing`, `Listening` → `Quitting` ; `Effect::StopEngine(session)`, `Effect::Show(Hidden)`. Aucun bip, aucun message, aucune écriture : c'est l'exception écrite de `dictee.tout-arret-ecrit` (« Seul « Quitter » arrête sans écrire »), appliquée au même endroit que la règle.
  - Dans aucune de ces transitions l'icône ne change (pas de `set_icon`) : elle reste `Dictating` si elle l'était, jusqu'à la fin de l'application (plan d'interface : menu rouvert « montré tel quel »).
  - `Writing { session, since }` → `WritingBeforeQuit { session, since }`, sans effet. La fin de l'écriture de cette session, ou l'échéance `since + WRITE_TIMEOUT`, mène à `Quitting`, sans message ni icône.
  - `WritingBeforeQuit`, `Quitting`, `Quit` : toute demande est ignorée ; tout signal du moteur de dictée est ignoré (`session()` rend `None` pour `Quitting` et `Quit` ; `WritingBeforeQuit` est traité comme l'écriture).
  - `Dictation::engines_finished()` : `Quitting` → `Quit` avec `Effect::QuitApplication` ; dans tout autre état, rien. Une seule émission possible.
  - `Dictate::handle`, après `finish_engines` : si aucun moteur de dictée ne vit (`engine` vide et `stopping` vide), appelle `engines_finished` et applique le résultat ; `Effect::QuitApplication` → `DictationDisplay::quit_application`. `Dictate::run` rend la main dès que `dictation.state()` vaut `Quit`.
- **Choix de la langue de l'interface** : point d'entrée unique au lancement : `macos::application::interface_language()` (lit `preferred_languages()`) → `InterfaceLanguage::from_preferred_languages`, appelé par `app::main`. Pas de cas d'usage : aucun port, aucun droit, une fonction pure appelée une fois par l'assemblage.
- **Règles critiques touchées** : `dictee.tout-arret-ecrit` seulement (exception « Quitter »), appliquée dans `domain::dictation::Dictation`, conforme à la colonne « Appliquée où ». `panneau-d-ecoute.sans-focus` : non touchée (le panneau est seulement caché). `ecriture.*` : non touchées (« Quitter » pendant l'écriture laisse l'écriture en cours finir, jamais rejouée).

## Contrats

- File de la dictée (`DictationInput::Request`) : `Request::{Toggle, Start, Stop, OpenSettings, Quit}`. Échange interne à un processus ; schéma de référence : l'énumération `domain::dictation::Request`.
- Port `DictationDisplay` : deux méthodes de plus, `open_settings(&self)` et `quit_application(&self)`, qui ne bloquent jamais (postées sur le fil principal, ordre gardé).
- Catalogues Fluent (`crates/macos/locales/<langue>/vox.ftl`), deux identifiants de plus ; schéma de référence : `TextKey::id`. Textes retenus (usage d'Apple pour chaque langue) :
  - `de` : `menu-reglages = Einstellungen…`, `menu-quitter = Beenden`
  - `en` : `Settings…`, `Quit`
  - `es` : `Ajustes…`, `Salir`
  - `fr` : `Réglages…`, `Quitter`
  - `it` : `Impostazioni…`, `Esci`
  - `pt-BR` : `Ajustes…`, `Sair`
- Pilote `vox-pilote` : nouvelle commande `menu-elements <pid> <identifiant-icone>` ; sortie une ligne JSON `{"trouve": bool, "elements": [{"role": "AXMenuItem"|"separateur", "titre": str|null, "identifiant": str|null, "raccourci": str|null}]}`, menu refermé ensuite.
- Contrats de `vox-moteur` et `vox-clavier` : inchangés (arrêt par `stop` ou entrée fermée, déjà en place).

## Erreurs et concurrence

Aucune donnée n'est enregistrée par ce changement. Ce qui compte : l'ordre des demandes et la fin des programmes.

- **Ordre** : toutes les demandes (raccourci, trois éléments du menu), les signaux du moteur de dictée, la fin de l'écriture et le temps passent par la même file, traitée par un seul fil. Aucune séquence « vérifier puis agir » hors de ce fil : le menu ne lit jamais l'état de la dictée, il poste ce que montre son libellé, et le domaine juge à l'arrivée (`arreter-perime`, `demarrer-perime`).
- **« Quitter » et « fin » simultanés** : le premier arrivé dans la file gagne (`quitter-et-fin-du-moteur-simultanes`) ; si « fin » arrive d'abord, la dictée passe en écriture et « Quitter » devient `WritingBeforeQuit`.
- **Après « Quitter »** : toute demande est ignorée par le domaine ; un double « Quitter » ne fait rien de plus. Après la sortie de `run`, la file n'a plus de lecteur : `post` abandonne volontairement les entrées (comportement existant).
- **Moteur de dictée qui ne s'arrête pas** : il reçoit l'ordre d'arrêt, puis `kill` à `ENGINE_KILL_DELAY` (2 s) ; `Dictate::deadline` inclut déjà cette échéance, donc la boucle se réveille sans entrée. La fin de l'application n'est demandée qu'après : aucun programme du moteur de dictée n'est laissé orphelin.
- **Écrivain lent ou muet** : `WritingBeforeQuit` attend la fin de l'écriture ou `WRITE_TIMEOUT` (30 s) ; le texte n'est jamais remis une seconde fois (aucune `Effect::Write` hors de `stop`). Un `done` tardif, après `Quit`, trouve la file sans lecteur et n'a aucun effet.
- **Échec à chaque étape de « Quitter »** :
  - ordre d'arrêt impossible à écrire (programme déjà mort) : ignoré, le programme est déjà fini (comportement existant de `SwiftEngineSession::stop`) ;
  - `kill` sans effet sur un programme déjà fini : ignoré ;
  - `NSApplication::terminate` posté mais l'application ne se termine pas (cas non connu) : le fil de la dictée est déjà fini, les demandes suivantes sont perdues ; risque accepté, prouvé absent par le niveau 4 (`quitter-au-repos`, 3 s).
- **Écoute du clavier** : `vox-clavier` quitte à la fin de son entrée standard, fermée par le système quand l'application se termine (comportement existant, `SwiftKeyboard`). Rien à ajouter ; prouvé par `quitter-sans-programme-orphelin`.
- **Rejouable** : « Quitter » n'est pas rejouable (état terminal) ; « Réglages… » l'est (chaque choix demande une ouverture ; l'unicité de la fenêtre revient à la fonction Réglages).

## Résultat de chaque opération

- `Dictation::request(Request::Quit)` rend la liste des effets : `StopEngine` éventuel, `Show(Hidden)` éventuel ; consommateur : `Dictate::apply`, et les tests de niveau 1.
- `Dictation::engines_finished()` rend `[QuitApplication]` une fois, sinon vide ; consommateur : `Dictate::handle`.
- `Dictation::request(Request::OpenSettings)` rend `[OpenSettings]` ou vide ; consommateur : `Dictate::apply`.
- `Dictate::run` rend la main (unité) à `Quit` ; consommateur : le fil lancé par `app::main` (rien à lire de plus).
- `InterfaceLanguage::from_preferred_languages` rend une des six langues ; consommateurs : `Texts::new` (via `interface_language`), les tests.

## Données

- Aucun fichier, aucun format, aucune migration. Volumes : trois éléments de menu, liste des langues préférées du Mac (quelques identifiants), aucune borne nouvelle.
- Anciens formats : identifiants de langue avec `_`, casse inhabituelle, blancs autour (`interface.parler-la-langue-du-mac.ancien-format`, `.espace-finale`).
- **Noms de code à ajouter à l'ontologie** (le développeur ne la modifie pas ; à reporter par la session principale) :
  - Langue de l'interface : `InterfaceLanguage::{German, English, Spanish, French, Italian, BrazilianPortuguese}` (`domain::interface_language`), `InterfaceLanguage::from_preferred_languages`, `InterfaceLanguage::tag`, `preferred_languages` (lecture, `macos::application`).
  - Menu de l'icône : `StatusMenuEntry::{Item, Separator}`, `status_menu_entries`, `MenuAction::{Start, Stop, OpenSettings, Quit}` (`macos::presentation`) ; identifiants `vox.menu.dicter`, `vox.menu.reglages`, `vox.menu.quitter`.
  - Dictée : `Request::{OpenSettings, Quit}`, `DictationState::{WritingBeforeQuit, Quitting, Quit}`, `Effect::{OpenSettings, QuitApplication}`, `Dictation::engines_finished`, `DictationRequests::{open_settings, quit}`.
  - Réglages : `DictationDisplay::open_settings` ; Quitter : `DictationDisplay::quit_application`.

## Risques

- **Choix d'un élément du menu et application au premier plan** : une application « accessoire » dont on ouvre le menu de l'icône ne devient normalement pas l'application active ; aucun appel d'activation ne doit être ajouté pour « Démarrer » ou « Arrêter ». Prouvé par `menu.proposer.premier-plan-garde` (niveau 4).
- **Fin de l'application par un autre chemin** (fermeture de session, `kill`) : ne passe pas par `Dictate`. `vox-moteur` et `vox-clavier` s'arrêtent à la fermeture de leur entrée ; aucun texte n'est écrit. Hors critères, comportement acceptable.
- **Faux menu du niveau 2** : il déduit ses libellés de l'icône, comme le vrai ; la vraie correspondance est prouvée par les tests de présentation (étape 3) et le niveau 4. Un écart entre faux et vrai serait vu au niveau 4.
- **Tests de niveau 4 et processus** : relever les enfants par `pgrep -P` avant le choix, car après la fin de l'application ils seraient rattachés à `launchd`. Le lanceur ne doit compter que ces identifiants, pas tous les `vox-moteur` du Mac.
- **Lecture souple de l'identifiant** : seule la première partie compte ; `fr-!!` donne le français. Choix de l'architecte (aucun critère contraire), pour ne jamais tomber en anglais sur un suffixe que macOS ajouterait.

## Contrôle de cohérence avec le plan d'interface

Plan d'interface relu (`ui-plan.md`, designer, 07/12/2026). Verdict : compatible, avec deux précisions ajoutées aux étapes.

- **Contenu et ordre** : cinq lignes (dictée, séparateur, « Réglages… », séparateur, « Quitter ») ; c'est exactement `status_menu_entries(IconState) -> [StatusMenuEntry; 5]`. Identifiants `vox.menu.dicter`, `vox.menu.reglages`, `vox.menu.quitter` identiques à `accessibility_ids`.
- **Textes** : les douze libellés des deux nouveaux identifiants sont ceux de « Contrats » ; `…` en un caractère, sans concaténation.
- **États** : « Arrêter la dictée » pendant démarrage, préparation, écoute et écriture. Le domaine garde déjà `IconState::Dictating` pendant `Writing` ; il le garde aussi pendant `WritingBeforeQuit` et `Quitting` (aucun `set_icon` dans ces transitions). Le menu rouvert après « Quitter » est donc montré tel quel, et tout choix est ignoré par le domaine, comme le demande le plan d'interface.
- **Aucun élément désactivé** : le plan d'interface l'exige, y compris pendant la fin de l'application. `StatusMenuEntry` n'a pas de champ d'activation, donc rien à lire côté données. Précision ajoutée à l'étape « Interface AppKit » : `NSMenu` sans validation automatique (`autoenablesItems = false`), chaque élément actif (`isEnabled`), et le test de niveau 3 le vérifie. Il vérifie aussi l'absence d'image, de coche et de sous-menu.
- **Équivalents clavier, focus** : `keyEquivalent` vide, aucun appel d'activation ; déjà couverts par les étapes « Interface AppKit » et « Bout en bout ».
- **Pas de confirmation avant « Quitter »** : conforme au domaine (aucun effet d'interface entre `Request::Quit` et `Effect::QuitApplication`).
- **Coût d'affichage** : trois éléments, construits une fois ; un changement d'état ne modifie que le premier élément. Aucune donnée manquante, aucun chargement.
- **Langue** : lue une fois au lancement par `InterfaceLanguage::from_preferred_languages` ; un changement de langue du Mac vaut au prochain lancement, comme le dit le plan d'interface.
