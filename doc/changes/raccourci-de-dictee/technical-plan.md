# Plan technique — raccourci-de-dictee

Rédigé par l'architecte le 07/12/2026. Point tranché en cours de route : une touche de combinaison est reconnue par le **caractère** qu'elle donne dans la disposition du clavier en cours (hypothèse de `doc/specs/raccourci.md`). Le domaine ne connaît qu'un caractère, jamais un code de touche ; le passage code de touche → caractère est fait à un seul endroit (le programme Swift, seul à lire la disposition du clavier), voir « Où se branche la reconnaissance par caractère ».

## Couches et modules touchés

- `crates/domain` (règles pures, aucune dépendance hors tests)
  - `src/keyboard.rs` (nouveau) : ce que le domaine sait d'un événement du clavier.
    - `Modifier` (`Command`, `Option`, `Control`, `Shift`), `Side` (`Left`, `Right`), `SidedModifier { modifier, side }`.
    - `Modifiers` : ensemble sans côté des quatre modificateurs (4 bits) ; `PressedModifiers` : ensemble avec côté des huit touches de modificateur enfoncées (8 bits), avec `unsided() -> Modifiers`.
    - `Key` : `Modifier(SidedModifier)` ; `Function(FunctionKey)` (F1 à F19, `FunctionKey` borné à 1..=19 par son constructeur) ; `Named(NamedKey)` (`Return`, `Tab`, `Space`, `Escape`, `Delete`, `LeftArrow`, `RightArrow`, `UpArrow`, `DownArrow`) ; `Character(KeyCharacter)` ; `Unknown` (touche sans caractère ni nom : jamais un raccourci, mais elle compte comme « autre touche » pendant un tapotement).
    - `KeyCharacter` : un caractère, mis en minuscules par son constructeur (« D » et « d » sont la même touche). C'est la seule règle de comparaison des touches de combinaison, écrite une fois ici.
    - `KeyAction` : `Press`, `Release`, `Repeat` (type explicite, pas de booléens « enfoncée » et « répétée »).
    - `KeyTime` : heure de l'événement du clavier, en nanosecondes depuis le démarrage du Mac (`u64`) ; `KeyTime::since(earlier) -> Option<Duration>`.
    - `KeyboardEvent { key, action, modifiers: PressedModifiers, at: KeyTime }`. Aucun champ pour le verrouillage des majuscules ni pour Fn : ils ne sont pas représentables dans le domaine (voir les critères concernés dans « Découpage »).
  - `src/shortcut.rs` (nouveau) : le raccourci de dictée et sa reconnaissance.
    - `Tap(SidedModifier)` : la touche seule (nom de l'ontologie).
    - `DictationShortcut` : `Tap(Tap)` ; `FunctionKey { key: FunctionKey, modifiers: Modifiers }` ; `Combination { key: CombinationKey, modifiers: Modifiers }` avec `CombinationKey` = `Character(KeyCharacter)` ou `Named(NamedKey)`. Les trois formes de l'ontologie, sans combinaison de booléens. `DEFAULT_SHORTCUT` = `Tap` de ⌘ droite.
    - Les refus de forme (lettre sans ⌘ ni ⌃, F13 à F19, etc.) ne sont **pas** écrits ici : ils viennent avec la fonction Réglages. Ce changement ne construit un raccourci que depuis `DEFAULT_SHORTCUT` et les tests ; les variantes sont publiques pour que la fonction Réglages y ajoute un constructeur qui refuse.
    - `TAP_LIMIT_MS = 500`.
    - `TapDetector` : état explicite `Idle` ou `Pressed { since: KeyTime }` (règle `tapotement.limite`).
    - `ShortcutDetector` (nouveau nom, absent de l'ontologie, voir points ouverts) : le raccourci de dictée et, pour une touche seule, son `TapDetector`. `on_event(&mut self, &KeyboardEvent) -> Recognition` ; `reset(&mut self)` (oublie une pression vue avant un arrêt de l'écoute du clavier).
    - `Recognition` : `Toggle` ou `Nothing`.
- `crates/application` (cas d'usage et ports)
  - `src/ports.rs` (nouveau) :
    - `KeyboardEvents` (écoute du clavier) : `start(&mut self) -> Result<Receiver<KeyboardSignal>, KeyboardUnavailable>` ; `KeyboardSignal` = `Event(KeyboardEvent)` ou `Stopped` (un seul canal : l'ordre entre les derniers événements et l'arrêt est garanti).
    - `DictationToggle` (port de la dictée) : `toggle(&self)`. Implémenté par la fonction dictée ; ici, seulement par un faux qui compte les demandes de bascule.
    - `Clock` (port de l'horloge annoncé par `doc/architecture.md`, créé ici) : `now() -> Moment` (millisecondes monotones) et `wait(Duration)`.
  - `src/watch_shortcut.rs` (nouveau) : cas d'usage `WatchShortcut` (reconnaître le raccourci de dictée). `run(self) -> WatchEnded` : démarre l'écoute du clavier, passe chaque événement au `ShortcutDetector`, envoie une demande de bascule à `DictationToggle` pour chaque `Toggle`, et relance l'écoute du clavier quand elle s'arrête (`RESTART_DELAY` = 1 s, `MAX_RESTARTS_PER_WINDOW` = 3, `RESTART_WINDOW` = 60 s).
- `crates/infrastructure` (seule crate des processus)
  - `swift/vox-clavier.swift` (nouveau) : le programme d'écoute du clavier (repris de l'essai `essais/coutures/pilote.swift`, partie `CGEvent.tapCreate`).
  - `build.rs` (nouveau) : construction des programmes Swift, repris de MALOREAN_NOTES (`crates/infrastructure/build.rs`).
  - `src/keyboard/contract.rs` (nouveau) : types serde des messages de `vox-clavier`, source unique du contrat.
  - `src/keyboard/translate.rs` (nouveau) : `event_of(KeyMessage) -> Option<KeyboardEvent>` et `key_of(code, character) -> Key` : seul endroit où un code de touche devient une `Key` (codes des modificateurs, des touches de fonction, des touches nommées), et où le verrouillage des majuscules et Fn sont écartés.
  - `src/keyboard/reader.rs` (nouveau) : `read_signals(impl BufRead, Sender<KeyboardSignal>)` : une ligne → un message ou rien ; fin du flux → `Stopped`.
  - `src/keyboard/swift_keyboard.rs` (nouveau) : `SwiftKeyboard`, adaptateur de `KeyboardEvents` : lance le programme, attend `ready`, lit sa sortie sur un fil dédié. Le chemin du programme est un paramètre (le vrai `vox-clavier` par défaut, un faux programme `/bin/sh` dans les tests de la barrière).
  - `src/system_clock.rs` (nouveau) : `SystemClock`, adaptateur de `Clock`. Seul endroit qui lit l'heure ; exception au lint `disallowed_methods` écrite avec sa raison (`#[expect(clippy::disallowed_methods, reason = "adaptateur du port de l'horloge")]`).
  - `tests/` (niveau 3) : tests marqués `#[ignore = "mac: …"]`, plus deux appuis de test Swift construits par `build.rs` : `swift/tests/vox-simulateur.swift` (envoie des événements `CGEvent` écrits d'avance) et `swift/tests/cible.swift` (application cible de test, reprise de l'essai, mise au premier plan avant tout envoi).
- `crates/macos`, `crates/app` : non touchés. Le cas d'usage n'est branché dans `app` qu'avec la fonction dictée (le seul `DictationToggle` réel vient avec elle) ; d'ici là, aucun code sans test dans le binaire.
- Outils et scripts
  - `tools/lanceur-de-tests/` (nouveau) : `lanceur.swift` et `Info.plist` du lanceur de tests (repris de `essais/coutures/lanceur.swift` et `LanceurInfo.plist`).
  - `scripts/lanceur-de-tests.sh` (nouveau) et sa preuve `scripts/tests/test-lanceur-de-tests.sh`.
  - `scripts/ci.sh` : `mac_tests` passe par le lanceur de tests.
  - `.config/nextest.toml` (nouveau) : les tests de niveau 3 tournent un par un.
- `Cargo.toml` (espace de travail) : `[workspace.dependencies]` pour les dépendances nouvelles et les crates du projet.

## Découpage

Ordre TDD : chaque étape commence par les tests rouges des critères cités.

1. **Domaine : événement du clavier et touche seule.** `keyboard.rs`, `Tap`, `DEFAULT_SHORTCUT`, `TapDetector`, `ShortcutDetector` pour la forme `Tap`. Critères (niveau 1) : `raccourci.tapoter.rapide`, `.trop-long`, `.combinaison`, `.autre-cote`, `.limite-500`, `.limite-501`, `.autre-modificateur`, `.autre-touche-seule`, `.modificateur-deja-presse`, `.touche-relachee-pendant`, `.touche-repetee-pendant`, `.deux-tapotements`, `.apres-combinaison`, `.zero-ms`, `.relachement-sans-pression`, `.reception-tardive`, `.reception-groupee` (les deux derniers : les événements portent leur heure ; l'heure de réception n'entre jamais dans le domaine, le test le montre en donnant des événements dont l'ordre d'arrivée et l'heure diffèrent de la réception simulée).
   Règle de la touche seule (écrite une fois dans `TapDetector`) :
   - `Idle` + pression de la touche du raccourci, modificateurs enfoncés exactement égaux à cette seule touche → `Pressed { since }`.
   - `Pressed` + relâchement de cette touche, écart ≤ `TAP_LIMIT_MS` → `Toggle`, puis `Idle` ; écart plus long → `Idle`.
   - `Pressed` + pression ou répétition de toute autre touche (modificateur compris) → `Idle`. Le relâchement d'une autre touche ne change rien.
   - `Idle` + relâchement ou répétition → rien.
   Un tapotement se décide au relâchement : aucun minuteur, aucune horloge dans le domaine.
2. **Domaine : touche de fonction et combinaison.** `FunctionKey`, `Combination`, `KeyCharacter`, `NamedKey`. Règle (sans état) : seule une **pression** (jamais une répétition) de la touche du raccourci, avec `modifiers.unsided()` exactement égal aux modificateurs du raccourci, donne `Toggle`. Critères (niveau 1) : `raccourci.ignorer-la-repetition.maintien`, `.combinaison`, `.nouvelle-pression`, `.represser-la-touche`, `.modificateur-relache-puis-repris`, `.repetition-sans-pression`, `.a-la-pression` ; `raccourci.reconnaitre-exactement.modificateur-en-trop`, `.modificateur-en-moins`, `.tous-les-ensembles` (les seize ensembles énumérés un par un, plus des propriétés `proptest` sur des suites quelconques : une répétition ne bascule jamais ; au plus une bascule par pression), `.cote-indifferent`, `.autre-touche`, `.modificateur-tapote`, `.touche-de-fonction-seule`, `.touche-de-fonction-avec-modificateur`.
3. **Adaptateur : contrat et traduction (tests purs, barrière).** `contract.rs`, `translate.rs`, `reader.rs`. Critères : `raccourci.tapoter.message-illisible` (lignes écrites d'avance lues par `read_signals` puis passées au `ShortcutDetector` : test sans Mac, joué à chaque commit) ; parties « niveau 1 » de `raccourci.tapoter.verrouillage-majuscules`, `raccourci.reconnaitre-exactement.verrouillage-majuscules` et `.touche-de-fonction-avec-fn` : un message portant `caps-lock` ou `fn` donne le même `KeyboardEvent` que sans, puis bascule. Le domaine ne pouvant pas représenter ces indicateurs, la preuve de niveau 1 porte sur la traduction, fonction pure ; à confirmer par le juge (points ouverts).
4. **Cas d'usage `WatchShortcut` (niveau 2).** Ports `KeyboardEvents`, `DictationToggle`, `Clock` ; faux programme d'écoute (rejoue des signaux écrits d'avance, ou s'arrête aussitôt), fausse horloge (avance sans attendre), faux `DictationToggle` (compte). Critères : `raccourci.tapoter.relances-limitees` ; partie logique de `raccourci.tapoter.ecoute-relancee` (après `Stopped`, le `ShortcutDetector` est remis à zéro : un relâchement reçu après la relance ne bascule pas) ; `raccourci.tapoter.deux-tapotements` rejoué à travers le cas d'usage (deux demandes reçues, dans l'ordre).
5. **Adaptateur `SwiftKeyboard` sans Mac (barrière).** Lancement d'un faux programme `/bin/sh` qui écrit `ready`, des lignes puis s'arrête : `start` rend un canal, les événements arrivent dans l'ordre, la fin du programme donne `Stopped`, un programme qui s'arrête avant `ready` donne `KeyboardUnavailable`. Tient la couverture de l'adaptateur (≥ 80 %) dans la barrière, où les tests de niveau 3 ne tournent pas.
6. **Lanceur de tests et `ci.sh --fonction`.** `tools/lanceur-de-tests/`, `scripts/lanceur-de-tests.sh`, `.config/nextest.toml`, modification de `mac_tests`. Preuve du script : `scripts/tests/test-lanceur-de-tests.sh` (statut rendu, statut absent = échec, verrou entre dossiers de travail, refus de reconstruire sans `--reconstruire`). Premier test de niveau 3, le plus simple : `vox-clavier` lancé par le lanceur écrit `ready` (lève tout de suite le risque d'héritage de l'autorisation à travers `sh`, `cargo`, `nextest`).
7. **Programme `vox-clavier`, construit par `cargo` (niveau 3).** `swift/vox-clavier.swift`, `build.rs`, appuis `vox-simulateur` et `cible`. Critères : `raccourci.reconnaitre-exactement.evenements-transmis` (le contrat, par aller-retour avec le vrai programme), puis `raccourci.tapoter.rapide` (niveau 3), `raccourci.tapoter.chaque-touche-seule`, `raccourci.tapoter.verrouillage-majuscules` (niveau 3), `raccourci.reconnaitre-exactement.verrouillage-majuscules` (niveau 3), `raccourci.reconnaitre-exactement.touche-de-fonction-avec-fn` (niveau 3), `raccourci.ignorer-la-repetition.combinaison` (niveau 3), `raccourci.tapoter.ecoute-relancee` (le test arrête le vrai programme ; `SwiftKeyboard` réel enveloppé dans un appui de test qui signale chaque `start` réussi, pour savoir quand envoyer la suite).

## Points d'entrée et règles

- **Action : basculer la dictée par le raccourci de dictée.**
  - Point d'entrée unique : le clavier de tout le Mac, vu par `vox-clavier`, lu par `SwiftKeyboard`, consommé par le cas d'usage `WatchShortcut`, qui appelle le port `DictationToggle`. Le menu de l'icône (fonction « Icône et menu ») appellera le même port, sans passer par la reconnaissance du raccourci.
  - `tapotement.limite` : appliquée dans `TapDetector` seulement (domaine). Ni `vox-clavier` ni l'adaptateur ne mesurent une durée : le programme Swift transmet l'heure de chaque événement, rien d'autre.
  - `raccourci.une-pression-une-bascule` : appliquée dans `ShortcutDetector` seulement (une répétition ne donne jamais `Toggle`). `vox-clavier` transmet les répétitions telles quelles.
  - `raccourci.bascule` (démarrer s'il n'y a pas de dictée, arrêter sinon) : **pas ici**. Ce changement envoie une demande de bascule ; la décision revient au cas d'usage de la dictée (fonction dictée), qui l'appliquera à un seul endroit pour le raccourci et le menu.
  - Modificateurs exacts, côté indifférent dans une combinaison, verrouillage des majuscules et Fn ignorés : le domaine compare des ensembles (`ShortcutDetector`) ; l'adaptateur écarte `caps-lock` et `fn` dans `translate.rs` (un seul endroit).
  - Droits : l'autorisation accessibilité est vérifiée par macOS à la création de l'écoute (`CGEvent.tapCreate` rend `nil` sans elle) ; `vox-clavier` s'arrête alors sans écrire `ready`, l'adaptateur rend `KeyboardUnavailable`. La règle `autorisation.requise-pour-dicter` reste au cas d'usage de la dictée (hors périmètre). Aucun droit à vérifier dans `WatchShortcut` : il ne touche aucune ressource de l'utilisateur.
- **Colonne « Appliquée où » de l'ontologie** (vide aujourd'hui), à remplir à la livraison : `tapotement.limite` → `domain::shortcut::TapDetector` ; `raccourci.une-pression-une-bascule` → `domain::shortcut::ShortcutDetector`.

## Contrats

### `vox-clavier` → application (sortie standard, une ligne JSON par message, UTF-8)

Source unique : les types serde de `crates/infrastructure/src/keyboard/contract.rs`. Le programme Swift les suit ; le niveau 3 prouve l'accord par aller-retour (`raccourci.reconnaitre-exactement.evenements-transmis`).

- Prêt : `{"type":"ready"}`. Écrit une fois, quand l'écoute est installée et active. Aucun autre message avant lui.
- Touche :
  `{"type":"key","action":"down"|"up"|"repeat","code":<entier 0..=127>,"character":<texte d'un caractère ou null>,"flags":[<texte>…],"time_ns":<entier ≥ 0>}`
  - `code` : code de touche virtuel de macOS.
  - `character` : le caractère que donne la touche, sans modificateur, dans la disposition du clavier en cours (voir plus bas) ; `null` pour une touche qui n'en donne pas (modificateurs, touches de fonction, flèches…).
  - `flags` : modificateurs enfoncés après l'événement, parmi `cmd-left`, `cmd-right`, `option-left`, `option-right`, `control-left`, `control-right`, `shift-left`, `shift-right`, `caps-lock`, `fn`. Le côté vient des bits par appareil de `CGEventFlags` ; un bit général sans bit par appareil (événement simulé incomplet) est rapporté côté gauche. Aucun autre indicateur n'est transmis.
  - `action` : pour un événement de modificateur (`flagsChanged`), `down` si le bit par appareil de cette touche est mis, `up` sinon ; pour les autres, `repeat` quand le champ « répétition automatique » de l'événement vaut 1.
  - `time_ns` : `CGEvent.timestamp` tel quel, déjà en nanosecondes depuis le démarrage, même base que l'heure des événements d'AppKit (corrigé le 08/12/2026 : la conversion par `mach_timebase_info` gonflait chaque durée ×41,67 sur Apple silicon et empêchait tout tapotement).
- Écoute seule : seuls `keyDown`, `keyUp`, `flagsChanged` sont écoutés (un clic n'est pas une touche, hypothèse de la spécification). Écoute désactivée par macOS (`tapDisabledByTimeout`, `tapDisabledByUserInput`) : réactivée aussitôt, sans message.
- Chaque ligne est vidée aussitôt (`fflush`) : sans cela, les événements arriveraient par paquets.
- Lecture côté Rust : champs inconnus tolérés ; type inconnu, champ manquant, mauvais type, `code` > 127, `time_ns` négatif, `character` de plus d'un caractère, ligne de plus de 1 024 octets, ligne non JSON ou vide → ligne ignorée, lecture poursuivie (`raccourci.tapoter.message-illisible`).

### Application → `vox-clavier` (entrée standard)

- Aucun message. La fin de l'entrée standard (application arrêtée ou plantée) fait quitter `vox-clavier` : pas de programme orphelin qui écoute le clavier.
- Code de sortie : 0 après la fin de l'entrée standard ; 2 si l'écoute ne peut pas être installée (autorisation accessibilité absente).

### Où se branche la reconnaissance par caractère

- Code de touche → caractère : **une seule fonction Swift** dans `vox-clavier` (`characterOf(code)`), car seul Swift lit la disposition du clavier : `UCKeyTranslate` sur la disposition en cours (`TISCopyCurrentKeyboardLayoutInputSource`), sans modificateur, touches mortes rendues telles quelles (`kUCKeyTranslateNoDeadKeysBit`). La disposition est relue à chaque pression : un passage d'AZERTY à QWERTY s'applique à la touche suivante.
- Code de touche → `Key` : **une seule fonction Rust** (`translate::key_of`) : d'abord les codes qui ne dépendent pas de la disposition (huit modificateurs, F1 à F19, touches nommées : Retour 36 et 76, Tab 48, Espace 49, Échap 53, Suppr 51 et 117, flèches 123 à 126), puis `character` → `Key::Character`, sinon `Key::Unknown`.
- Le domaine ne voit que `KeyCharacter` : si la décision changeait un jour (position), seules ces deux fonctions et le contrat bougeraient.
- Le fichier des réglages gardera le caractère (fonction Réglages) : son format sera écrit avec elle.

### Lanceur de tests (`scripts/lanceur-de-tests.sh` ↔ application `LanceurDeTests.app`)

- Emplacement stable, hors de tout dossier de travail (supprimés après fusion) : `tmp/lanceur-de-tests/LanceurDeTests.app` à la racine du dépôt principal (trouvée par `git rev-parse --git-common-dir`), ignorée par Git.
- `scripts/lanceur-de-tests.sh --installer` : construit et signe localement l'application si elle manque, la lance une fois pour la demande d'autorisation accessibilité (attente de l'humain, unique). Refuse de reconstruire une application présente sans `--reconstruire` (une reconstruction fait perdre l'autorisation).
- `scripts/lanceur-de-tests.sh <commande…>` (utilisé par `ci.sh`) : écrit un fichier de tâche (`cd` du dossier de travail, `PATH`, `HOME`, `CARGO_HOME`, `RUSTUP_HOME`, puis la commande), lance `open -n -W --stdout <journal> --stderr <journal> LanceurDeTests.app --args <tâche> <fichier de statut>`, recopie le journal, rend le code écrit dans le fichier de statut. Statut absent = échec. `open` lance par les services de macOS, sans l'environnement du terminal : d'où le fichier de tâche.
- L'application : vérifie l'autorisation **sans la demander** (`AXIsProcessTrusted`) ; non accordée → statut 77 et message « autoriser une fois : scripts/lanceur-de-tests.sh --installer » ; sinon lance `/bin/sh <tâche>`, attend, écrit son code dans le fichier de statut. Elle ne connaît ni Rust ni les tests : rien ne devrait obliger à la reconstruire.
- `scripts/ci.sh --fonction` : `mac_tests` construit d'abord les tests hors lanceur (`cargo nextest run --workspace --run-ignored only --no-run`), puis appelle `scripts/lanceur-de-tests.sh cargo nextest run --workspace --run-ignored only --no-tests=warn`. Aucune demande d'autorisation : l'application n'est jamais reconstruite, et tout ce qu'elle lance (`sh`, `cargo`, `nextest`, les tests, `vox-clavier`, `vox-simulateur`) hérite de son autorisation (prouvé par l'essai des coutures pour un enfant direct ; la chaîne plus longue est vérifiée par le premier test de l'étape 6).

## Erreurs et concurrence

Ce changement ne modifie aucune donnée gardée : rien n'est écrit sur le disque par l'application.

- `vox-clavier` ne démarre pas (programme absent, autorisation absente, arrêt avant `ready` dans les 5 s) : `start` rend `KeyboardUnavailable`. `WatchShortcut` le traite comme un arrêt : relance selon la même règle.
- `vox-clavier` s'arrête en cours de route : `Stopped` arrive après tous les événements déjà lus (même canal). `WatchShortcut` remet le `ShortcutDetector` à zéro (une pression vue avant l'arrêt est oubliée : `raccourci.tapoter.ecoute-relancee`), attend 1 s par `Clock::wait`, relance. Plus de trois relances dans une fenêtre glissante de 60 s → `run` rend `WatchEnded::GaveUp` et ne relance plus jusqu'au prochain lancement de l'application. Une relance est toujours rejouable (aucun état extérieur).
- Ligne illisible : ignorée, la lecture continue ; rien n'est relancé.
- Demande de bascule : envoyée de façon synchrone, sur le fil du cas d'usage, dans l'ordre des événements. `DictationToggle::toggle` ne doit pas bloquer (l'implémentation de la fonction dictée passera la main au fil principal) : à respecter par la fonction dictée.
- Concurrence : un seul fil possède le `ShortcutDetector` et le compteur de relances ; le fil de lecture de `SwiftKeyboard` n'a que l'émetteur du canal. Aucun état partagé, aucune séquence « vérifier puis agir » entre fils. Deux tapotements rapprochés donnent deux demandes, jamais fusionnées (`raccourci.tapoter.deux-tapotements`).
- Arrêt de l'application : `SwiftKeyboard` ferme l'entrée standard de `vox-clavier` et l'attend (à sa destruction), puis le fil de lecture finit sur la fin du flux.
- Tests de niveau 3 simultanés : les événements simulés sont globaux au Mac. Deux protections :
  - `.config/nextest.toml` : groupe de tests `mac` à un seul fil pour les tests ignorés (`max-threads = 1`).
  - `scripts/lanceur-de-tests.sh` prend un verrou (`mkdir` d'un dossier de verrou dans `tmp/` du dépôt principal) : deux `ci.sh --fonction` lancés depuis deux dossiers de travail passent l'un après l'autre. Verrou périmé (processus disparu) : repris.

## Résultat de chaque opération

- `ShortcutDetector::on_event` → `Recognition::{Toggle, Nothing}` ; consommé par `WatchShortcut` seulement.
- `KeyboardEvents::start` → canal de `KeyboardSignal`, ou `KeyboardUnavailable` ; consommé par `WatchShortcut`.
- `WatchShortcut::run` → `WatchEnded::GaveUp { restarts }` (relances épuisées) ou `WatchEnded::Closed` (écoute arrêtée par l'application) ; consommé plus tard par la fonction « Icône et menu », qui montre ce que voit alors l'utilisateur (spécification, hypothèses) ; aujourd'hui par les tests seulement.
- `DictationToggle::toggle` → rien ; l'effet (dictée démarrée ou arrêtée) se constate dans la fonction dictée.
- `lanceur-de-tests.sh` → code de sortie de la commande lancée ; consommé par `ci.sh`.

## Données

- Aucun modèle gardé, aucune migration, aucun ancien format.
- Volume : un message par événement du clavier (quelques dizaines par seconde en frappe rapide, une trentaine par seconde pour une touche maintenue) ; lecture ligne à ligne, aucune accumulation.
- Dépendances nouvelles, à vérifier avant ajout (maintenance, sécurité, licence, dépendances indirectes) par `cargo deny` dans la barrière :
  - `serde` (avec `derive`) et `serde_json`, dans `infrastructure` : lecture des messages de `vox-clavier`, et types du contrat comme source unique (`doc/architecture.md`). Déjà employées par MALOREAN_NOTES pour le même usage. Licences MIT ou Apache-2.0 ; indirectes : `serde_derive`, `proc-macro2`, `quote`, `syn`, `unicode-ident` (Unicode-3.0, permise), `itoa`, `ryu`, `memchr`. Serviront aussi aux réglages en JSON.
  - `proptest`, en dépendance de test du domaine seulement (permise par `scripts/controle-graphe.sh`) : propriétés sur des suites d'événements quelconques, outil prévu par `doc/tests/strategie.md`. Licence MIT ou Apache-2.0 ; indirectes plus nombreuses (`rand`, `rand_chacha`, `regex-syntax`, `bit-set`, `rusty-fork`, `tempfile`, `wait-timeout`, `unarray`, `num-traits`, `bitflags`, `lazy_static`) : à confirmer par `cargo deny`. Si l'humain la juge trop lourde, l'énumération exhaustive des seize ensembles suffit au critère `tous-les-ensembles`, et les propriétés tombent.
  - `cargo-nextest` est déjà utilisé ; `.config/nextest.toml` n'ajoute pas d'outil.

## Risques

- **Héritage de l'autorisation à travers une longue chaîne** (lanceur → `sh` → `cargo` → `nextest` → test → `vox-clavier`) : prouvé seulement pour un enfant direct. Levé en premier à l'étape 6 par un test minimal ; s'il échoue, le lanceur lance directement le binaire de test construit d'avance.
- **Événements simulés reçus par l'application au premier plan** : `⌘ Suppr` dans le Finder met la sélection à la corbeille. `vox-simulateur` met d'abord l'application cible de test au premier plan et refuse d'envoyer quoi que ce soit si elle n'y est pas.
- **Modificateurs simulés restés enfoncés** dans l'état du système après un test interrompu : chaque scénario de `vox-simulateur` se termine par le relâchement de toutes les touches qu'il a pressées, même en cas d'échec.
- **Saisie sécurisée** : pendant la frappe d'un mot de passe, macOS cache les touches aux écoutes du clavier ; une combinaison ou une touche de fonction ne serait alors pas vue (une touche seule l'est sans doute encore). Non couvert par ce changement : à observer au niveau 4 avec la fonction dictée.
- **Horodatage** : unités de `CGEvent.timestamp` différentes selon le processeur ; la conversion est prouvée par l'écart à 10 ms près de `evenements-transmis`.
- **Disposition du clavier** : `UCKeyTranslate` rend parfois un caractère de la zone privée (touches sans caractère) ; `key_of` donne alors `Key::Unknown`. Les dispositions sans données `uchr` (méthodes de saisie) : `character` à `null`, la combinaison sur caractère n'y est pas reconnue. À noter pour la fonction Réglages.
- **Coût de la barrière** : `build.rs` compile trois programmes Swift (quelques secondes chacun, seulement quand leur source change) ; `cargo llvm-cov` les construit dans son propre dossier, donc une seconde fois.
- **Couverture de l'infrastructure** : le code de lancement n'est exercé que si l'étape 5 (faux programme `/bin/sh`) est faite ; sinon le seuil de 80 % tombe dans la barrière.

## Contrôle de cohérence avec le plan d'interface

Sans objet : ce changement n'a pas d'interface ni de plan d'interface.
