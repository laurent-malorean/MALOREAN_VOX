# Plan technique — dictee

Rédigé par l'architecte le 07/12/2026, droit de trancher donné par l'utilisateur (dépendances comprises). Chaque choix est suivi de sa raison. Ce changement part de la branche `raccourci-de-dictee` : `WatchShortcut`, `DictationToggle`, `Clock`, `SystemClock`, `SwiftKeyboard`, `build.rs` et le lanceur de tests existent et sont réutilisés tels quels.

Principe : un **noyau pur** (domaine) décide de tout ce que disent les critères (états, texte reconnu, silence, causes d'arrêt, message, bip) ; un **seul cas d'usage** `Dictate`, sur **un seul fil**, applique ses décisions aux ports ; les adaptateurs (`vox-moteur`, AppKit) ne décident de rien.

## Couches et modules touchés

- `crates/domain` (aucune dépendance hors tests)
  - `src/time.rs` (nouveau) : `Moment` **déplacé** depuis `application::ports` (le domaine en a besoin pour le silence et les délais ; remaniement sans changement de comportement). `application::ports` le réexporte (`pub use domain::time::Moment`) : `WatchShortcut` et `SystemClock` ne changent pas.
  - `src/dictation.rs` (nouveau) :
    - `SessionId(u64)` : numéro de la dictée, porté par chaque événement du moteur de dictée.
    - `EngineEvent::{Preparing, PreparationFailed, NoMicrophone, MicrophoneOpened(MicrophoneId), Listening, Provisional(String), Fixed(String), Level(MicLevel), Failed, Ended}` et `EngineSignal::{Event(EngineEvent), Closed}` (`Closed` = sortie du programme fermée sans « fin » ; aussi utilisé pour « programme impossible à lancer », voir plus bas).
    - `MicLevel` : nombre de 0 à 1 ; `MicLevel::new(f32)` ramène à la borne la plus proche (`dictee.montrer-l-ecoute.niveau-hors-bornes`).
    - `RecognizedText` : `fixed_text: Vec<String>`, `provisional_text: String` ; `add_fixed` (remplace le texte provisoire en cours), `set_provisional` (remplace le précédent, vide compris) ; `text() -> String` assemble selon la règle de jonction (une espace ajoutée seulement si aucun des deux morceaux n'en a une à la jonction ; rien n'est normalisé) ; `is_empty()` vrai si le texte n'a que des espaces. Une seule implémentation de la jonction, ici.
    - `is_speech(&str) -> bool` : contient autre chose que des espaces (règle `dictee.silence-arrete`, une seule implémentation).
    - `Request::{Toggle, Start, Stop}` : `Toggle` vient du raccourci de dictée (`raccourci.bascule`) ; `Start` et `Stop` viennent du menu de l'icône, d'après le libellé montré. Raison : un clic « Arrêter la dictée » parti juste après un arrêt par le silence ne doit pas démarrer une nouvelle dictée (`dictee.arreter.arret-simultane`, `dictee.arreter.menu-pendant-l-ecriture-ignore`).
    - `DictationState` : `Idle` ; `Starting { session, since: Moment }` ; `Preparing { session }` ; `Listening { session, text: RecognizedText, level: MicLevel, last_speech: Moment }` ; `Writing { session, after: Option<Notice> }`. Type explicite, aucune combinaison de booléens.
    - `EndCause::{Requested, Silence, EngineStopped, NoMicrophone, PreparationFailed}` avec `notice() -> Option<Notice>` et `end_beep() -> bool` : seul endroit qui dit quel message et quel bip suivent un arrêt (`dictee.biper`, `dictee.echec-de-preparation.sans-bip`, `dictee.arreter.pendant-la-preparation-sans-message`).
    - `Notice::{PreparationFailed, DictationStopped, NoMicrophone}` (le message de la saisie sécurisée viendra avec la fonction suivante).
    - `Dictation` : la machine d'états. `request(Request, now) -> Step`, `engine(SessionId, EngineSignal, now) -> Step`, `launch_failed(SessionId, now) -> Step`, `tick(now) -> Step`, `written(SessionId) -> Step`, `deadline() -> Option<Moment>`, `state() -> &DictationState`. `Step` est une liste de `Effect` : `StartEngine(SessionId)`, `StopEngine(SessionId)`, `Show(PanelView)`, `Level(MicLevel)`, `Icon(IconState)`, `Beep(Beep)`, `Write(SessionId, String)`, `Ended(EndCause)`. Le domaine ne joue rien : il dit quoi faire (testable au niveau 1 sans faux).
    - Constantes : `SILENCE_TIMEOUT` = 30 s, `STARTING_TIMEOUT` = 10 s.
    - `PanelView::{Hidden, Starting, Preparing, Listening, Notice(Notice)}` et `IconState::{Idle, Dictating}` : ce que l'affichage doit montrer, décidé ici (le voyant n'existe que dans `Listening`).
  - `src/permission.rs` (nouveau) : `PermissionState::{NeverAsked, Refused, Granted}` ; `Permissions { microphone: PermissionState, accessibility: AccessibilityState }` avec `AccessibilityState::{NotGranted, Granted}` (macOS ne distingue pas jamais demandée et refusée, ontologie) ; `may_dictate(&Permissions) -> bool` : seule implémentation de `autorisation.requise-pour-dicter`.
  - `src/settings.rs` (nouveau, partiel) : `Settings { beeps: Beeps, microphone: MicrophoneChoice, dictation_language: Option<DictationLanguage> }`, `Beeps::{On, Off}` (défaut `Off`), `MicrophoneChoice::{MacDefault, Chosen(MicrophoneId)}`, `MicrophoneId(String)`, `DictationLanguage(String)`. `None` pour la langue de dictée veut dire « celle du Mac », résolue par `vox-moteur` (comportement repris de MALOREAN_NOTES). La fonction Réglages complétera ce type (raccourci, lancement, format du fichier) sans le changer.
  - `microphone_to_open(&MicrophoneChoice, connected: &[MicrophoneId]) -> Option<MicrophoneId>` : micro choisi branché → son identifiant ; sinon `None` (micro de macOS). Une seule implémentation.
- `crates/application`
  - `src/ports.rs` (ajouts) :
    - `Transcriber` : `start(&mut self, request: EngineRequest, sink: EngineSink) -> Result<Box<dyn EngineSession>, EngineUnavailable>` ; `EngineRequest { session, language: Option<DictationLanguage>, microphone: Option<MicrophoneId> }` ; `EngineSink = Box<dyn FnMut(EngineSignal) + Send>`.
    - `EngineSession` : `stop(&self)` (ordre d'arrêt), `kill(&self)` (fin forcée), `is_finished(&self) -> bool`.
    - `TextWriter` : `write(&self, text: String, done: WriteDone)` ; `WriteDone` = rappel à appeler une fois l'écriture finie (de n'importe quel fil). Raison : le cas d'usage ne doit jamais attendre l'écrivain, sinon un tapotement pendant l'écriture serait traité après elle et démarrerait une dictée (`dictee.arreter.tapotement-pendant-l-ecriture-ignore`).
    - `BeepPlayer` : `play(&self, beep: Beep) -> Result<(), BeepUnavailable>`.
    - `DictationDisplay` : `show_panel(&self, view: PanelView)`, `show_level(&self, level: MicLevel)`, `show_icon(&self, state: IconState)`, `open_welcome(&self)`. Ne bloque jamais (l'adaptateur passe la main au fil principal).
    - `PermissionsSource` : `current(&self) -> Permissions` (lu à chaque demande de démarrage, jamais gardé).
    - `SettingsStore` : `load(&self) -> Settings` (lecture seule ici).
    - `MicrophoneCatalog` : `connected(&self) -> Vec<MicrophoneId>`.
  - `src/dictate.rs` (nouveau) : cas d'usage `Dictate`.
    - `Dictate::handle(&mut self, input: DictationInput)` avec `DictationInput::{Request(Request), Engine(SessionId, EngineSignal), Written(SessionId), Tick}` : lit l'heure par `Clock`, appelle `Dictation`, applique chaque `Effect` aux ports.
    - Demande de démarrage : `PermissionsSource::current` → `may_dictate` ; refus → `open_welcome` et rien d'autre. Sinon `SettingsStore::load`, `MicrophoneCatalog::connected` (seulement si un micro est choisi), puis `Transcriber::start`.
    - Moteurs à finir : liste `(SessionId, Box<dyn EngineSession>, kill_at: Moment)` ; à chaque `Tick`, une session non finie à `kill_at` reçoit `kill` (`ENGINE_KILL_DELAY` = 2 s). Une ancienne session peut finir pendant qu'une nouvelle dictée tourne.
    - Message du panneau d'écoute : `notice_until: Option<Moment>` (`NOTICE_DURATION` = 3 s, constante du domaine) ; à l'échéance, `show_panel(Hidden)` sauf si une dictée a démarré entre-temps.
    - Envoi à l'affichage seulement quand la vue change (`dictee.montrer-la-preparation.annoncee-deux-fois`).
    - `Dictate::deadline() -> Option<Moment>` : la plus proche des échéances (domaine, message, moteurs à finir).
    - `run(self, inputs: Receiver<DictationInput>)` : la boucle du fil de la dictée ; attend l'entrée suivante au plus jusqu'à `deadline()` (`recv_timeout`), puis envoie `Tick`. Fin quand tous les émetteurs sont fermés (application qui quitte).
  - `src/dictation_requests.rs` (nouveau) : `DictationRequests` (contient un `Sender<DictationInput>`) : `start()`, `stop()`, et `impl DictationToggle` (`toggle()` envoie `Request::Toggle`). Ne bloque jamais (règle du port posée par le plan du raccourci). Le même objet est donné à `WatchShortcut` et au menu de l'icône.
- `crates/infrastructure`
  - `swift/vox-moteur.swift` (nouveau) : repris de `tmp/ref/MALOREAN_NOTES/crates/infrastructure/swift/voice.swift` (AGPL-3.0-or-later, même licence que le projet ; origine citée en tête du fichier), commande `listen` seulement, adaptée au contrat ci-dessous : clé `type`, événements `no-microphone`, `preparation-failed`, `microphone-opened`, option `--microphone <id>`, option `--audio-file <chemin>` (couture des tests). Plus une commande `microphones` (liste des micros branchés, pour `MicrophoneCatalog`). `swift/vox-moteur-Info.plist` lié au programme (texte de la demande d'accès au micro), comme dans MALOREAN_NOTES.
  - `build.rs` : ajoute `vox-moteur` (variable `VOX_MOTEUR`), avec la cible `-target <arch>-apple-macos26.0` et `-parse-as-library` (SpeechAnalyzer exige macOS 26, repris de MALOREAN_NOTES).
  - `src/engine/contract.rs` (nouveau) : types serde des messages de `vox-moteur`, source unique du contrat ; `parse_line(&str) -> Option<EngineEvent>`.
  - `src/engine/reader.rs` (nouveau) : `read_engine(impl BufRead, EngineSink)` : une ligne → un événement ou rien ; fin du flux → `EngineSignal::Closed`, une fois. Lecture bornée (64 Kio par ligne, au-delà la ligne est ignorée).
  - `src/engine/swift_transcriber.rs` (nouveau) : `SwiftTranscriber` (port `Transcriber`) et `SwiftEngineSession` (port `EngineSession`) : lance `vox-moteur listen`, lit sa sortie sur un fil dédié, `stop` écrit `stop` puis ferme l'entrée, `kill` tue le programme et l'attend. Chemin du programme en paramètre (vrai `vox-moteur`, ou faux programme `/bin/sh` dans les tests de la barrière), comme `SwiftKeyboard`.
  - `src/engine/swift_microphones.rs` (nouveau) : `SwiftMicrophoneCatalog` (port `MicrophoneCatalog`), par `vox-moteur microphones` ; programme absent ou réponse illisible → liste vide (le micro de macOS est alors pris, ce qui est le comportement d'un micro choisi absent).
  - `src/default_settings.rs` (nouveau) : `DefaultSettings` (port `SettingsStore`) rend `Settings::default()` (bips désactivés, micro de macOS, langue du Mac) tant que la fonction Réglages n'existe pas. Raison : brancher l'application réelle sans écrire ici le fichier des réglages, dont le format est une décision de la fonction Réglages.
  - `src/programs.rs` (nouveau) : `installed_program(name, built)` : le programme rangé à côté de l'exécutable de l'application (paquet `.app`), sinon celui construit par `cargo` (repris de `AppleTranscriber::installed` de MALOREAN_NOTES). `SwiftKeyboard` et `SwiftTranscriber` s'en servent.
  - `tests/` : tests de la barrière (faux programmes `/bin/sh`), et niveaux 3 et 4 marqués `#[ignore = "mac: …"]` (voir « Découpage »). Les tests du niveau 4 vivent ici car ils lancent l'application construite (`std::process` n'est permis que dans `infrastructure`, `scripts/controle-graphe.sh`).
- `crates/macos` (AppKit par `objc2` ; seul endroit du code non sécurisé)
  - `src/main_thread.rs` : passage au fil principal (`dispatch2`, file principale).
  - `src/display.rs` : `AppKitDisplay` (port `DictationDisplay`) : chaque appel est posté sur le fil principal, jamais attendu.
  - `src/listening_panel.rs` : `ListeningPanel` : `NSPanel` sans bordure, style `nonactivatingPanel`, `becomesKeyOnlyIfNeeded`, niveau flottant, `collectionBehavior` `canJoinAllSpaces | fullScreenAuxiliary | stationary`, fond `NSVisualEffectView` (matériau HUD). Un panneau sans bordure ne devient jamais fenêtre clé : aucune sous-classe à écrire pour `panneau-d-ecoute.sans-focus`. Voyant et barres du niveau : des `NSView` à calque, sans sous-classe ; accessibilité par les modificateurs de `NSAccessibility` (`setAccessibilityLabel`, `setAccessibilityRole` « indicateur de niveau », `setAccessibilityValue`). Le voyant est retiré de la hiérarchie hors écoute (l'élément « Voyant d'écoute » n'existe alors pas). Message : `NSTextField` en deux lignes au plus, largeur du panneau bornée à 520 pt.
  - `src/panel_layout.rs` : fonctions pures, sans AppKit : `panel_frame(screens: &[ScreenFrame], kept: Option<ScreenId>, front_window: Option<Rect>, size: Size) -> Rect` (écran gardé depuis l'apparition s'il est encore branché ; sinon écran qui contient le plus de la fenêtre de l'application au premier plan, sinon l'écran principal ; centré, bas à 56 pt au-dessus du bas de la zone visible), `bar_heights(level)` et `accessibility_ids.rs` (identifiants fixes, voir le contrôle de cohérence) et `panel_size(view, message_width)` (168 pt ; texte + 56 pt ; 520 pt au plus, puis deux lignes). Raison : règles de mise en page, propres à la présentation, prouvées sans Mac.
  - `src/front_window.rs` : cadre de la première fenêtre (couche 0) de l'application au premier plan, par `CGWindowListCopyWindowInfo` (`objc2-core-graphics`) et `NSWorkspace.frontmostApplication`.
  - `src/status_item.rs` : `StatusIcon` (`NSStatusItem`, image modèle) et `StatusMenu` réduit à son premier élément (« Démarrer la dictée » / « Arrêter la dictée ») ; l'action appelle `DictationRequests::start` ou `stop` selon le libellé affiché. Cible des actions : une classe Objective-C déclarée par `define_class!`. « Réglages… » et « Quitter » viennent avec la fonction « Icône et menu ».
  - `src/beep_player.rs` : `SystemBeepPlayer` (port `BeepPlayer`) : `NSSound` des sons système (« Tink » au début, « Pop » à la fin, choix de l'agent, remplaçables sans changer le contrat).
  - `src/permissions.rs` : `SystemPermissions` (port `PermissionsSource`) : micro par `AVCaptureDevice.authorizationStatusForMediaType` (`objc2-av-foundation`) ; accessibilité par `AXIsProcessTrusted` (déclaration `extern "C"` liée au cadre ApplicationServices, sans dépendance).
  - `src/texts.rs` et `locales/<langue>/vox.ftl` : textes de l'interface (Fluent) pour les six langues ; choix de la langue : `pick_language(preferred, available)`, fonction pure (première langue préférée du Mac disponible, anglais sinon). Le réglage complet de la langue de l'interface reste à la fonction « Icône et menu ».
  - `src/application.rs` : `NSApplication` en politique « accessoire » (aucune icône dans le Dock, aucune fenêtre principale).
  - `examples/panneau-d-essai.rs` : montre le panneau d'écoute avec un message donné en argument (appui du critère `dictee.echec-de-preparation.message-allonge`, lu par l'accessibilité).
- `crates/app` : `main` assemble : `SystemClock`, `SwiftKeyboard` (programme installé), `SwiftTranscriber`, `SwiftMicrophoneCatalog`, `DefaultSettings`, `SystemPermissions`, `SystemBeepPlayer`, `AppKitDisplay`, `PendingTextWriter` ; lance `WatchShortcut::run` et `Dictate::run` sur deux fils, puis la boucle d'AppKit sur le fil principal. `PendingTextWriter` (dans `app`, aucune règle) : appelle `done` aussitôt sans rien écrire ; remplacé par l'écrivain réel de la fonction « Écriture dans le champ actif » (décision de découpage de `proposal.md`). Fonction `couture-audio` (fonction Cargo de `app`, absente du binaire livré) : passe `--audio-file` à `vox-moteur` d'après la variable `MALOREAN_VOX_FICHIER_AUDIO`. Raison : le binaire livré ne peut pas lire un fichier à la place du micro.
- Outils et scripts
  - `scripts/construire-app.sh` (nouveau) et sa preuve `scripts/tests/test-construire-app.sh` : construit `MALOREAN_VOX.app` (binaire `malorean-vox`, `vox-moteur`, `vox-clavier` dans `Contents/MacOS`, `Info.plist` avec `LSUIElement`, `NSMicrophoneUsageDescription`), signée localement (pas de signature de développeur : décision de cadrage). `--essais` : avec la fonction `couture-audio`, et le pilote de test.
  - `tools/pilote/vox-pilote.swift` (nouveau) : pilote de test du niveau 4 : lit par l'accessibilité la fenêtre « Panneau d'écoute », ses éléments et leurs cadres, l'icône et le menu ; lit les niveaux de fenêtre par `CGWindowListCopyWindowInfo` ; simule un clic. Une commande par mesure, résultat en une ligne JSON.
  - `crates/infrastructure/swift/tests/cible.swift` : ajout du passage en plein écran et d'une seconde instance nommée (cibles A et B de `raccourci.partout.arret-depuis-une-autre-application`).
  - `scripts/ci.sh --fonction` : construit l'application d'essai par `scripts/construire-app.sh --essais` avant les tests du Mac.
  - Fichiers audio de test : produits par `say -o` au moment des tests (dans `tmp/`), jamais suivis par Git.

## Découpage

Ordre TDD : chaque étape commence par les tests rouges des critères cités. « Niveau 2 » : `Dictate` avec des faux (moteur qui rejoue des signaux écrits d'avance, écrivain qui garde `done` jusqu'à ce que le test le libère, lecteur de sons, affichage, autorisations, réglages, catalogue des micros), et fausse horloge ; le test appelle `handle` dans l'ordre voulu.

1. **Domaine : texte reconnu, niveau, silence.** `RecognizedText`, `is_speech`, `MicLevel`. Critères (niveau 1) : `dictee.arreter.provisoire-fixe`, `.plusieurs-textes-fixes`, `.provisoire-corrige`, `.jonction-espace-ajoutee`, `.jonction-espace-deja-la`, `.jonction-tel-quel`, `.provisoire-remplace-par-le-fixe`, `.provisoire-efface`, `.unicode-intact` ; `dictee.montrer-l-ecoute.niveau-hors-bornes` (partie 1). Propriété `proptest` : `text()` ne contient jamais deux espaces ajoutées par la jonction, et chaque morceau y figure tel quel.
2. **Domaine : machine d'états `Dictation`.** États, `Request`, `EngineSignal`, `EndCause`, `deadline`, `tick`. Critères (niveau 1) : `dictee.demarrer.une-seule`, `dictee.arreter.pendant-la-preparation`, `dictee.montrer-la-preparation.silence-ne-compte-pas`, tous les `dictee.arreter-au-silence.*` de niveau 1 (`trente-secondes`, `niveau-ne-compte-pas`, `vingt-neuf-secondes`, `parole-relance-le-delai`, `texte-vide-ne-compte-pas`, `espaces-ne-comptent-pas`, `sans-aucune-parole`, `texte-fixe-relance-le-delai`). Propriété `proptest` sur des suites quelconques d'entrées : au plus une dictée, au plus un `Write` par session, aucun effet pour un `SessionId` qui n'est pas celui en cours.
3. **Domaine : autorisations, micro à ouvrir.** `may_dictate`, `microphone_to_open` (tests unitaires ; les critères sont prouvés à l'étape 4).
4. **Cas d'usage `Dictate` (niveau 2).** Ports, `DictationRequests`, faux. Critères :
   - démarrage et refus : `dictee.demarrer.raccourci`, `.menu`, `.deux-tapotements-rapides`, `.efface-le-message`, `.evenements-de-l-ancienne-dictee` (deux faux moteurs) ; `dictee.refuser-sans-autorisation.*` ; `dictee.aucun-micro.micro-choisi-debranche` (le faux `SettingsStore` n'a reçu aucune écriture) ;
   - affichage : `dictee.montrer-le-demarrage.sans-voyant`, `dictee.montrer-l-ecoute.niveau`, `.voyant`, `.niveau-hors-bornes` (partie 2), `dictee.montrer-la-preparation.premier-usage`, `.langue-prete`, `.annoncee-deux-fois` ; `dictee.montrer-l-etat-dans-l-icone.preparation`, `.demarrage`, `.pendant-l-ecriture`, `.retour-au-repos` (partie 2), `.retour-au-repos-apres-un-echec` ;
   - arrêts : `dictee.arreter.raccourci` (partie 2), `.menu`, `.provisoire-efface` (partie 2), `.unicode-intact` (partie 2), `.pendant-la-preparation` (partie 2), `.pendant-la-preparation-sans-message`, `.echap-n-annule-pas` (partie 2 : un événement Échap passé à `WatchShortcut`, aucune demande), `.arret-simultane`, `.tapotement-pendant-l-ecriture` (partie 2), `.tapotement-pendant-l-ecriture-ignore`, `.evenement-tardif`, `.moteur-arrete` (partie 2, `kill` à 2 s), `.menu-pendant-l-ecriture-ignore` ; `dictee.arreter-au-silence.arret-simultane` ;
   - moteur : `dictee.echec-de-preparation.sans-reseau`, `.nouvelle-tentative`, `.sans-bip` ; `dictee.arret-du-moteur.texte-garde`, `.provisoire-garde`, `.programme-termine` (partie 2), `.message-trois-secondes`, `.texte-vide`, `.muet-au-demarrage`, `.pendant-la-preparation`, `.echec-pendant-la-preparation`, `.preparation-annoncee`, `.micro-debranche`, `.fin-inattendue`, `.lancement-impossible` (partie 2), `.muet-puis-tardif`, `.echec-de-preparation-pendant-l-ecoute`, `.aucun-micro-pendant-l-ecoute` ; `dictee.aucun-micro.debranche`, `.apres-la-preparation` ;
   - bips : tous les `dictee.biper.*`, sauf `dictee.biper.saisie-securisee` (voir plus bas).
5. **Contrat du moteur et lecture des lignes (barrière, sans Mac).** `contract.rs`, `reader.rs`. Critères : `dictee.arret-du-moteur.ligne-illisible`, `.lignes-inattendues` : lignes écrites d'avance lues par `read_engine`, puis passées à `Dictate` avec les faux de l'étape 4 (même choix que `raccourci.tapoter.message-illisible` : le test vit dans `infrastructure`, seule crate qui voit à la fois le lecteur et le cas d'usage).
6. **Adaptateurs `SwiftTranscriber` et `SwiftMicrophoneCatalog` sans Mac (barrière).** Faux programmes `/bin/sh` : événements dans l'ordre, `Closed` une fois en fin de flux, `stop` écrit `stop` et ferme l'entrée, `kill` met fin à un programme qui ignore `stop`, programme absent → `EngineUnavailable`. Tient la couverture de l'infrastructure (≥ 80 %) dans la barrière.
7. **Programme `vox-moteur` (niveau 3, par le lanceur de tests).** Critères : `dictee.arreter.moteur-arrete` (partie 3 : alimenté par un fichier `say`, terminé au plus 2 s après l'ordre d'arrêt), `dictee.arret-du-moteur.programme-termine` (partie 3 : programme tué, `Closed` reçu), `dictee.arret-du-moteur.lancement-impossible` (partie 3 : chemin absent). Aller-retour du contrat : chaque type de message produit par le vrai programme (fichier audio de 3 s avec accents) est lu par `parse_line`. Règle `dictee.son-reste-sur-le-mac` (niveau 3, testable selon l'ontologie) : pendant une dictée alimentée par un fichier, `lsof -p` du programme ne montre aucune connexion réseau ni fichier ouvert en écriture.
8. **Interface AppKit (barrière pour le pur, niveau 3 pour le reste).** `panel_layout` : `dictee.montrer-l-ecoute.autre-ecran` (niveau 1, fonction pure), écran gardé pendant la dictée et repli sur l'écran principal, hauteurs des barres. `examples/panneau-d-essai.rs` + pilote : `dictee.echec-de-preparation.message-allonge` (niveau 3). Textes : chaque clé existe dans les six catalogues, test pur. Test des traductions (niveau 3, panneau d'essai, dessin réel) : pour chaque message du catalogue et chacune des six langues, le texte allongé de 30 % tient en deux lignes de 464 pt au plus (détail dans « Contrôle de cohérence avec le plan d'interface »). Symboles de l'icône : `mic` et `mic.and.signal.meter.fill` existent sous macOS 26 (niveau 3).
9. **Application construite et bout en bout (niveau 4, `scripts/ci.sh --fonction`).** `scripts/construire-app.sh`, `vox-pilote`, assemblage dans `app`. Critères : `dictee.demarrer.raccourci`, `.menu` (parties 4 : panneau visible) ; `dictee.montrer-l-ecoute.niveau-reel`, `.voyant-reel`, `.focus-garde`, `.position`, `.clic-sans-focus` ; `dictee.echec-de-preparation.message-entier` (moteur d'essai : faux `vox-moteur` en `/bin/sh` placé dans le paquet d'essai, qui envoie `preparing` puis `preparation-failed`) ; `dictee.montrer-l-etat-dans-l-icone.en-cours`, `.retour-au-repos` (partie 4) ; `dictee.arreter.raccourci` (partie 4 : panneau disparu) ; `dictee.arreter.echap-n-annule-pas` (partie 3 : Échap simulé par `vox-simulateur`) ; `raccourci.partout.autre-application`, `.arret-depuis-une-autre-application`. Mesure du critère de succès (début de l'écoute < 500 ms après le tapotement), relevée, non bloquante.

Restent à la fonction « Écriture dans le champ actif », d'après le découpage de `proposal.md` :
- la partie « est écrit » des critères de niveau 4 (`dictee.demarrer.*`, `dictee.arreter.raccourci`) et la partie 3 de `dictee.arreter.tapotement-pendant-l-ecriture` (application cible) ;
- `dictee.biper.saisie-securisee` : il exige le faux état de la saisie sécurisée, qui appartient à l'écriture. Avec le découpage, l'écriture se termine toujours par `done` ici ; le critère se prouve avec la fonction suivante. À confirmer par le juge.

## Points d'entrée et règles

- **Action : démarrer, arrêter, basculer la dictée.**
  - Points d'entrée : raccourci de dictée (`vox-clavier` → `SwiftKeyboard` → `WatchShortcut` → `DictationRequests::toggle`) ; menu de l'icône (`StatusMenu` → `DictationRequests::start` ou `stop`). Tous deux finissent dans la même file, consommée par le seul cas d'usage `Dictate`.
  - `raccourci.bascule` : `Dictation::request(Request::Toggle)` (domaine), seul endroit.
  - `dictee.une-seule-a-la-fois` : par construction, une seule valeur `Dictation` possédée par le seul fil de `Dictate` ; prouvée au niveau 1 (propriété) et 2.
  - `dictee.pas-d-annulation` : aucun `Request` ni effet ne stoppe sans `Ended` ; Échap n'est reconnu nulle part (`ShortcutDetector` ne le connaît pas).
  - `autorisation.requise-pour-dicter` (droit) : dans `Dictate`, à chaque demande de démarrage, sur l'état réel lu par `PermissionsSource` (jamais gardé, jamais vérifié par le menu) ; règle écrite dans `domain::permission::may_dictate`.
- **Action : recevoir les événements du moteur de dictée.**
  - Point d'entrée : `vox-moteur` → `read_engine` → `EngineSink` (fermeture qui pose `DictationInput::Engine(session, signal)` dans la file) → `Dictate`.
  - `dictee.tout-arret-ecrit` : `Dictation` produit `Write` pour tout arrêt depuis l'écoute avec un texte non vide (demande, silence, arrêt du moteur) ; seul endroit. « Quitter » (fonction « Icône et menu ») fermera la file sans arrêt : aucun `Write`.
  - `dictee.silence-arrete` : `Dictation::tick` et `deadline` (domaine), heure donnée par `Clock`.
  - Événements tardifs ou d'une ancienne dictée : écartés par `SessionId` dans `Dictation`, seul endroit.
  - `dictee.son-reste-sur-le-mac` : dans `vox-moteur` seulement (le son n'en sort jamais ; le contrat ne transporte que du texte et un niveau) ; aucun chemin Rust ne touche le son.
- **Action : montrer la dictée.** `Dictate` → `DictationDisplay` → `AppKitDisplay` → fil principal. `panneau-d-ecoute.sans-focus` : `ListeningPanel` (style non activant, sans bordure), seul endroit ; prouvé au niveau 4.
- **Colonne « Appliquée où » de l'ontologie** (vide pour ces règles), à remplir à la livraison : `raccourci.bascule`, `dictee.une-seule-a-la-fois`, `dictee.tout-arret-ecrit`, `dictee.pas-d-annulation`, `dictee.silence-arrete` → `domain::dictation::Dictation` ; `autorisation.requise-pour-dicter` → `domain::permission::may_dictate`, appelée par `application::dictate::Dictate` ; `panneau-d-ecoute.sans-focus` → `macos::listening_panel::ListeningPanel` ; `dictee.son-reste-sur-le-mac` → `vox-moteur`.

## Contrats

### Application → `vox-moteur`

- Lancement : `vox-moteur listen [--language <identifiant>] [--microphone <identifiant>] [--audio-file <chemin>]`. Sans `--language` : langue du Mac (première langue préférée que macOS sait transcrire, sinon `en-US`). Sans `--microphone` : micro par défaut de macOS. `--audio-file` : seulement avec la fonction `couture-audio`.
- Entrée standard : une ligne `stop` = ordre d'arrêt ; la fin de l'entrée vaut aussi ordre d'arrêt (application arrêtée ou plantée : pas de programme orphelin qui garde le micro).
- `vox-moteur microphones` : une ligne `{"microphones":[{"id":"<texte>","name":"<texte>"}…]}` puis fin.

### `vox-moteur` → application (sortie standard, une ligne JSON par message, UTF-8, vidée aussitôt)

Source unique : les types serde de `crates/infrastructure/src/engine/contract.rs`. Les faux du niveau 2 rejouent les mêmes `EngineEvent`.

- `{"type":"preparing"}` : le modèle de la langue de dictée se télécharge.
- `{"type":"preparation-failed"}` : téléchargement impossible.
- `{"type":"no-microphone"}` : aucun micro à ouvrir au démarrage (file audio impossible à créer ou à démarrer avant l'écoute).
- `{"type":"microphone-opened","id":"<texte>"}` : l'identifiant du micro ouvert (sert aux tests de la fonction Réglages ; ignoré par la dictée).
- `{"type":"listening"}` : début de l'écoute.
- `{"type":"provisional","text":"<texte>"}`, `{"type":"fixed","text":"<texte>"}` : textes, point de code pour point de code.
- `{"type":"level","value":<nombre>}` : niveau du micro, environ dix fois par seconde.
- `{"type":"failed","reason":"<texte>"}` : toute autre panne (accès refusé, langue non prise en charge, micro perdu pendant l'écoute, macOS trop ancien). La raison n'est lue que pour le journal de développement ; jamais montrée.
- `{"type":"ended"}` : toujours le dernier message.
- Lecture côté Rust : champs inconnus tolérés ; ligne non JSON, vide, de type inconnu, champ manquant ou de mauvais type (`"text":42`, `"value":"fort"`, `null`), ou de plus de 64 Kio → ignorée, lecture poursuivie. Fin du flux → `EngineSignal::Closed`.
- Correspondance avec MALOREAN_NOTES : `event` devient `type` (comme `vox-clavier`) ; `failed/noMicrophone` avant l'écoute devient `no-microphone` ; `failed/languageDownload` devient `preparation-failed`.

### Ports internes

- `EngineSink` : appelé depuis le fil de lecture de l'adaptateur ; ne bloque pas (envoi dans un canal).
- `WriteDone` : appelé une fois par l'écrivain, de n'importe quel fil ; un second appel est sans effet.
- `DictationDisplay` : jamais bloquant ; l'ordre des appels est gardé (file principale en série).

## Erreurs et concurrence

Aucune donnée gardée : rien n'est écrit sur le disque par l'application.

- **Un seul fil décide** : `Dictate::run` reçoit tout par une seule file (`Request`, `Engine`, `Written`, `Tick`) et traite une entrée à la fois. Aucun état partagé, aucune séquence « vérifier puis agir » entre fils : la vérification (état courant) et l'action (effets) se font dans le même appel `handle`. Deux arrêts simultanés (raccourci + menu à 10 ms, raccourci + silence au même instant) : le premier traité fait passer la dictée en écriture ; le second y est ignoré → un seul `Write`.
- **Démarrage**
  - Autorisation manquante : `open_welcome`, aucun autre effet ; rejouable (`accordee-ensuite`).
  - `Transcriber::start` échoue (programme absent ou impossible à lancer) : `Dictation::launch_failed` → arrêt du moteur depuis le démarrage : repos, message « La dictée s'est arrêtée. », bip de fin. Rejouable.
  - Moteur muet : `STARTING_TIMEOUT` → arrêt du moteur ; l'ordre d'arrêt part à 10 s ; un « listening » tardif porte l'ancien `SessionId` : ignoré (`muet-puis-tardif`).
- **Écoute** : `Closed`, `failed`, `ended` non demandé, `preparation-failed`, `no-microphone` → arrêt du moteur : `Write` si texte non vide, puis message après `Written`. Ligne illisible : ignorée, rien ne change.
- **Écriture** : l'écrivain réel n'existe pas encore (`PendingTextWriter`). Toute demande reçue pendant l'écriture est ignorée ; l'icône reste « dictée en cours » jusqu'à `Written`. Non rejouable : un texte remis n'est jamais remis une seconde fois (`Writing` n'émet aucun `Write`). Un écrivain qui n'appelle jamais `done` bloquerait la dictée en écriture : la fonction suivante devra garantir l'appel (risque ci-dessous).
- **Arrêt du programme du moteur** : `stop` à l'arrêt ; `kill` à `ENGINE_KILL_DELAY` (2 s) si la session n'est pas finie ; `kill` d'un programme déjà terminé : sans effet. À la destruction de `SwiftEngineSession` (application qui quitte), le programme est tué.
- **Bip impossible** : résultat ignoré, aucun message, la dictée continue (`son-impossible`).
- **Affichage** : appels postés sur la file principale, dans l'ordre ; si la boucle d'AppKit n'a pas démarré, ils attendent dans la file.
- **Fil de la dictée qui panique** : interdit par les lints (`panic`, `unwrap_used`, `expect_used` refusés) ; aucun traitement prévu.

## Résultat de chaque opération

- `Dictation::{request, engine, launch_failed, tick, written}` → `Step` (liste d'`Effect`) ; consommé par `Dictate` seulement, et par les tests de niveau 1.
- `Dictate::handle` → rien ; effets constatés par les ports : moteur lancé ou arrêté, vue du panneau, niveau, état de l'icône, bips, texte remis à `TextWriter`, accueil ouvert. Consommés par l'interface (`AppKitDisplay`, `SystemBeepPlayer`) et l'écrivain (fonction suivante).
- `EndCause` (dans `Effect::Ended`) : consommé par `Dictate` pour le message et le bip ; servira à la fonction « Icône et menu » si elle doit montrer autre chose.
- `Transcriber::start` → session ou `EngineUnavailable` ; consommé par `Dictate`.
- `MicrophoneCatalog::connected` → liste ; consommée par `Dictate` (micro à ouvrir), plus tard par les Réglages.
- `BeepPlayer::play` → `Result` ; ignoré volontairement par `Dictate`.
- `DictationRequests::{toggle, start, stop}` → rien (envoi dans la file) ; consommés par `WatchShortcut` et `StatusMenu`.

## Données

- Aucun modèle gardé, aucune migration, aucun ancien format. Le format du fichier des réglages reste à la fonction Réglages (`DefaultSettings` ne lit rien).
- Volumes : niveau du micro dix fois par seconde (un appel d'affichage chacun) ; textes provisoires quelques fois par seconde ; texte reconnu : 2 000 caractères mesurés (`doc/architecture.md`), aucune borne en mémoire (une dictée de 30 min reste sous 100 Kio). Ligne du moteur bornée à 64 Kio.
- Dépendances nouvelles, toutes dans `crates/macos` sauf mention, à vérifier avant ajout par `cargo deny` dans la barrière (maintenance, sécurité, licence, dépendances indirectes). Choix de l'agent, droit donné par l'utilisateur : la famille `objc2` est celle annoncée par `doc/architecture.md` (AppKit par `objc2`), maintenue, sous licence MIT, générée depuis les en-têtes d'Apple.
  - `objc2`, `objc2-foundation`, `objc2-app-kit` (fonctions : `NSApplication`, `NSPanel`, `NSStatusBar`, `NSStatusItem`, `NSMenu`, `NSMenuItem`, `NSVisualEffectView`, `NSTextField`, `NSSound`, `NSScreen`, `NSWorkspace`, `NSAccessibility`) : l'interface native.
  - `objc2-core-graphics` (et `objc2-core-foundation`, indirecte) : liste des fenêtres pour l'écran de l'application au premier plan.
  - `objc2-av-foundation` : état de l'autorisation micro sans lancer de programme (budget de 500 ms avant l'écoute).
  - `dispatch2` : file principale (passage au fil d'AppKit).
  - `block2` : indirecte des précédentes.
  - `fluent-bundle` et `unic-langid` : textes de l'interface en Fluent (`doc/architecture.md`) ; licences MIT ou Apache-2.0 ; indirectes `fluent-syntax`, `fluent-langneg`, `intl-memoizer`, `intl_pluralrules`, `self_cell`, `smallvec`, `rustc-hash`, `type-map`, `unic-langid-impl`, `tinystr`, `displaydoc` à confirmer par `cargo deny`.
  - Aucune dépendance nouvelle dans `domain`, `application`, `infrastructure` (`serde`, `serde_json`, `proptest` existent déjà).
- Code non sécurisé dans `macos` : les lints de l'espace de travail refusent `unsafe_code` et `[lints] workspace = true` ne peut pas en relâcher un seul ; chaque bloc ou module qui appelle AppKit porte donc `#[expect(unsafe_code, reason = "…")]` (motif obligatoire, `allow` est refusé). Écart de forme avec `doc/architecture.md`, qui parle d'« exception écrite dans son manifeste » : à corriger dans `doc/architecture.md` à la livraison.

## Risques

- **Couverture de `crates/macos`** (seuil 80 % des lignes et des branches) : le code AppKit ne tourne pas dans la barrière (pas de fil principal ni d'autorisations). Parade : tout ce qui décide est pur et testé dans la barrière (`panel_layout`, `pick_language`, textes, correspondance `PanelView` → éléments montrés) ; la colle AppKit est gardée mince. Si le seuil tombe quand même, exclure la colle de la mesure est une modification de contrôle : décision réservée à l'humain, à remonter, jamais prise par le développeur.
- **Autorisation micro rattachée au bon programme** : macOS attribue l'accès au micro au programme « responsable ». Lancé depuis `MALOREAN_VOX.app`, `vox-moteur` devrait hériter de celui de l'application (comme dans MALOREAN_NOTES) ; lancé par le lanceur de tests au niveau 3, il dépend de l'autorisation du lanceur. Levé en premier à l'étape 7 par un test minimal (`vox-moteur listen` sur fichier, sans micro : aucun accès demandé) ; le micro réel n'est jamais exigé par les tests (fichier audio).
- **Budget de 500 ms** entre tapotement et début de l'écoute : lancement d'un processus par dictée, plus lecture des autorisations. MALOREAN_NOTES mesure 376 à 443 ms ; la marge est mince. Mesuré au niveau 4, non bloquant ; au-delà, compromis de performance réservé à l'humain (par exemple garder un `vox-moteur` lancé d'avance).
- **Fichier audio et silence** : `vox-moteur` doit pousser le fichier au rythme réel (sinon niveau et silence n'ont pas de sens) et finir par une écoute qui reste ouverte après la fin du fichier, jusqu'à l'ordre d'arrêt. À écrire dans la couture, prouvé par `moteur-arrete` (niveau 3).
- **Plein écran au niveau 4** (`dictee.montrer-l-ecoute.position`) : le passage en plein écran de l'application cible est animé et change d'espace ; le test attend l'état stable lu par l'accessibilité. Risque de lenteur et d'instabilité ; aucune attente fixe.
- **Clic sur le panneau** (`clic-sans-focus`) : un panneau non activant sans bordure reçoit le clic sans activer l'application ; si macOS l'activait quand même, `ignoresMouseEvents` le ferait passer à la fenêtre dessous, ce qui peut déplacer le curseur de l'application cible : à éviter, le test le montrerait.
- **Écrivain qui ne rend jamais la main** : la dictée resterait en écriture. Garde à poser par la fonction suivante (délai de l'écrivain), hors de ce changement.
- **Textes dans six langues** : les catalogues sont livrés ici pour les seuls textes de ce changement ; les traductions non françaises sont faites par l'agent et à relire par un humain au besoin.
- **Moteur d'essai pour `message-entier`** : le paquet d'essai remplace `vox-moteur` par un faux programme ; s'il restait dans le paquet livré, la dictée ne marcherait plus. `scripts/construire-app.sh` ne le place qu'avec `--essais`, et sa preuve le vérifie.

## Contrôle de cohérence avec le plan d'interface

Contrôle fait avec `doc/changes/dictee/ui-plan.md` (designer, 07/12/2026), qui précise `doc/design/ecrans.md`. **Compatible.** Aucune donnée manquante : tout ce que l'interface montre vient de `PanelView`, `MicLevel`, `Notice` et `IconState`, décidés par le domaine ; aucune règle ne passe dans la présentation. Les précisions du plan d'interface se rangent ainsi dans `crates/macos`, sans nouvelle couche ni interface.

### Mise en page (fonctions pures de `panel_layout`, barrière)

- `panel_size(view, text_width)` suit les chiffres du plan d'interface :
  - 168 pt fixe en démarrage et en écoute ;
  - texte arrondi au point supérieur + 56 pt en préparation et pour un message, borné à 168 pt au moins et 520 pt au plus ;
  - au-delà, deux lignes de 464 pt ; hauteur 40 pt pour une ligne, 58 pt pour deux.
- `bar_heights(level: MicLevel) -> [f32; 12]` (nouvelle fonction pure) : hauteur = 4 + 16 × min(1, niveau × k[i] × 1,6), arrondie au demi-point, avec le profil fixe du plan d'interface. Seule implémentation ; `ListeningPanel` ne fait que l'appliquer. Elle aide aussi la couverture de `crates/macos`.
- Disposition de l'écoute et du démarrage : place du voyant réservée en démarrage (barres immobiles), calculée par la même fonction pure que l'écoute.
- **Écran gardé pendant la dictée** : écart avec la signature prévue. `panel_frame` reçoit en plus `kept: Option<ScreenId>`, l'écran choisi à l'apparition du panneau. Il est gardé par `ListeningPanel` jusqu'à `Hidden`. Si cet écran n'est plus dans `screens`, l'écran principal est pris. L'écran de l'application au premier plan n'est lu qu'à l'apparition, plus à chaque changement de largeur. Un test pur de plus : panneau recentré sur le même écran quand la largeur change après un changement d'application.

### Panneau d'écoute (`ListeningPanel`)

- Ajouts au style prévu : `isMovable = false` (aucun glisser), `animationBehavior` sans animation, changements de cadre sans animation.
- Niveau reçu hors écoute : ignoré par `ListeningPanel` (aucun redessin d'un panneau caché). Le domaine n'émet déjà `Level` qu'en écoute ; cette garde ne décide rien, elle évite seulement un redessin.
- Éléments décoratifs (indicateur de chargement, pictogramme, barres une à une) : `setAccessibilityElement(false)`.
- Annonce VoiceOver d'un message : notification d'accessibilité « annonce demandée », priorité haute, à l'affichage d'un `PanelView::Notice` seulement. Aucune annonce dans les autres vues.
- Couleurs : `labelColor`, `systemRed`, `systemOrange` seulement, aucune couleur brute.

### Icône et menu (`StatusIcon`, `StatusMenu`)

- `NSStatusItem` de longueur carrée. Symbole configuré à 15 pt, graisse normale, échelle moyenne, dans une image modèle de 18 × 18 pt.
- Description accessible prise au catalogue : « MALOREAN_VOX » et « MALOREAN_VOX — dictée en cours ». Ce sont deux phrases complètes, sans concaténation.
- Libellé du menu changé à chaque `show_icon`, menu ouvert compris. Le libellé se déduit de `IconState` seulement. L'action envoie `start` ou `stop` d'après le libellé affiché (déjà prévu).
- Aucun équivalent clavier sur l'élément du menu.

### Noms d'accessibilité et tests du niveau 4 (point ouvert du designer, tranché)

Choix : **identifiants d'accessibilité fixes, non traduits, en plus des noms traduits.** Raison : le pilote ne dépend pas de la langue du Mac, et les noms traduits restent ce que VoiceOver lit.
- Chaque élément exposé reçoit `setAccessibilityIdentifier` avec une valeur fixe, jamais traduite, définie une seule fois dans `crates/macos/src/accessibility_ids.rs` (nouveau) :
  - `vox.panneau-d-ecoute` : la fenêtre ;
  - `vox.voyant-d-ecoute` : le voyant ;
  - `vox.niveau-du-micro` : le niveau ;
  - `vox.message` : le message ;
  - `vox.icone` : l'icône ;
  - `vox.menu.dicter` : l'élément du menu.
- Les noms traduits (`setAccessibilityLabel`) restent au catalogue Fluent, inchangés.
- `vox-pilote` cherche les éléments par identifiant seulement, jamais par nom ni par texte. L'identifiant lui est donné en argument par le test.
- Les tests du niveau 4 gardent ces valeurs dans un seul module de test. Une divergence avec `accessibility_ids.rs` ne passe pas sous silence : l'élément est introuvable et le test échoue.
- Quand un test compare un texte (valeur du message, libellé du menu), l'application d'essai est lancée avec l'argument standard `-AppleLanguages (fr)`. `pick_language` le voit par les langues préférées, sans code de test dans l'application.
- Un test pur de plus : chaque nom d'accessibilité a sa clé dans les six catalogues (inclus dans le test des clés).

### Test des traductions des messages (proposé par le designer, intégré)

- Niveau 3, par le lanceur de tests, sur le dessin réel. `examples/panneau-d-essai.rs` accepte une langue et une clé de message, et un facteur d'allongement.
- Pour chacune des six langues et chacun des messages (« Préparation de la langue… » et les trois messages d'arrêt) :
  - le texte du catalogue est allongé de 30 % (caractères ajoutés jusqu'à l'arrondi supérieur de 1,3 × la longueur, en mots séparés par des espaces pour que la coupure aux espaces s'applique) ;
  - le pilote lit le cadre de la fenêtre `vox.panneau-d-ecoute` et de l'élément `vox.message` ;
  - attendu : largeur de la fenêtre ≤ 520 pt, hauteur ≤ 58 pt (deux lignes au plus), valeur de l'élément égale au texte entier (aucune troncature).
- Un test pur de la barrière en premier filet : chaque message, dans chaque langue, fait au plus 104 caractères une fois allongé de 30 %. Il échoue vite sans Mac ; le test du niveau 3 reste la preuve.
- Le même test couvre les messages de la fonction suivante (saisie sécurisée) dès qu'ils entrent au catalogue : il parcourt les clés de messages, pas une liste écrite à la main.

### Points à reprendre

- Symboles de l'icône : `mic.and.signal.meter.fill` reste un remplaçant du dessin validé (micro plein avec ondes), à fournir en image modèle ; `IconState` ne change pas.
- Menu de l'icône : un seul élément dans ce changement ; « Réglages… » et « Quitter » viennent avec « Icône et menu ». Entre-temps, les tests arrêtent l'application par son processus.
- Hypothèse du designer, gardée : toute zone visible fait plus de 520 pt de large ; aucun repli prévu en dessous.
- Coût d'affichage : dix mises à jour par seconde de douze barres, sans animation ; négligeable. Aucun état du plan d'interface non géré ; le message de la saisie sécurisée arrive avec la fonction suivante.
