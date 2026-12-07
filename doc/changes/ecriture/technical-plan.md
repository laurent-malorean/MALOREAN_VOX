# Plan technique — ecriture

Rédigé par l'architecte le 07/12/2026, droit de trancher donné par l'utilisateur. Chaque choix est suivi de sa raison.

Point de départ : la branche `ecriture` part de `dictee`. Existent et sont réutilisés : `Dictation` (domaine), `Dictate` et sa file `DictationInput` (cas d'usage), le port `TextWriter` et `WriteDone`, `SwiftKeyboard` et `vox-clavier` (écoute du clavier, lancé pour toute la vie de l'application), `bounded_lines`, le lanceur de tests, l'application cible `cible.swift` et `vox-simulateur.swift`.

Périmètre : texte à écrire (domaine), cas d'usage `Dictate`, adaptateurs de l'écriture et de la saisie sécurisée, `vox-clavier`. Le moteur de dictée, le panneau d'écoute, l'icône, les catalogues de textes et l'assemblage de `app` appartiennent à la branche `dictee` : rien n'y est prévu avant l'étape « Intégration », jouée une fois `dictee` fusionnée dans cette branche.

## Couches et modules touchés

- `crates/domain`
  - `src/writing.rs` (nouveau) :
    - `TextToWrite` : texte prêt à être tapé, seul type que reçoit l'écrivain. `TextToWrite::from_recognized(&str) -> Option<TextToWrite>`, `as_str()`, `into_string()`. Seule implémentation de `ecriture.espace-finale`, `ecriture.rien-si-texte-vide` et des choix du QA sur les retours à la ligne et les caractères de contrôle. Règles appliquées, dans cet ordre :
      1. retirer chaque caractère de contrôle qui n'est pas un blanc (`c.is_control() && !c.is_whitespace()` : U+0000, U+001B, U+007F, U+001C–U+001F, U+0080–U+009F sauf U+0085) ;
      2. remplacer par une seule espace U+0020 toute suite maximale de blancs (`char::is_whitespace`) qui contient au moins un séparateur : LF, CR, U+000B, U+000C, U+0085, U+2028, U+2029, tabulation ; une suite de blancs sans séparateur reste telle quelle (« a  b », espace fine insécable avant « : ») ;
      3. retirer les blancs du début ; retirer les blancs de la fin ;
      4. texte restant vide → `None` (rien à écrire) ; sinon ajouter une espace U+0020 à la fin.
      Rien d'autre n'est changé : aucune normalisation Unicode, les caractères de format (U+200D des émoji joints, U+FE0F) restent. Raison de la règle 3 en entier : « jamais deux espaces à la fin » et « sans aucune espace au début » des critères, y compris pour une espace insécable au bord.
    - `SecureInput::{Active, Inactive, Unreadable}` et `SecureInput::allows_writing(self) -> bool` (vrai pour `Inactive` seulement). Seule implémentation de `ecriture.refusee-en-saisie-securisee` côté décision ; un état illisible refuse.
    - `WriteOutcome::{Written, SecureInput, Failed}` : résultat d'une écriture.
    - `WRITE_TIMEOUT` = 30 s (voir « Délai de l'écriture » plus bas).
  - `src/dictation.rs` (modifié) :
    - `Effect::Write(SessionId, TextToWrite)` à la place de `String`.
    - `Dictation::stop` : le texte à écrire vient de `TextToWrite::from_recognized(&text.text())` ; `None` → retour au repos sans `Write`. `RecognizedText::is_empty` n'est plus utilisé pour l'écriture ; il est retiré s'il ne sert plus (une seule définition du « vide » pour l'écriture). `is_speech` reste la règle du silence, inchangée.
    - `DictationState::Writing { session, after, since: Moment }` : `since` = début de l'écriture.
    - `Dictation::written(session, outcome: WriteOutcome, now)` : retour au repos ; le message montré se décide par `WriteOutcome` (seul endroit) : `Written` → `after` (message d'arrêt du moteur, ou rien) ; `SecureInput` → `Notice::SecureInputRefused` ; `Failed` → `Notice::WriteFailed`. Les deux remplacent `after`.
    - `tick` et `deadline` : en `Writing`, échéance `since + WRITE_TIMEOUT` ; atteinte → même effet que `written(session, Failed)`. Une réponse arrivée ensuite porte une session qui n'est plus en écriture : ignorée (code existant).
    - `Notice::{SecureInputRefused, WriteFailed}` (nouveaux).
- `crates/application`
  - `src/ports.rs` :
    - `TextWriter::write(&self, text: TextToWrite, done: WriteDone)` ; `WriteDone = Box<dyn FnOnce(WriteOutcome) + Send>`. Contrat du port : `done` est appelé au plus une fois, de n'importe quel fil ; `write` ne bloque jamais. L'écrivain ne rend jamais `WriteOutcome::SecureInput` sans avoir constaté la saisie sécurisée lui-même (garde de l'adaptateur, voir « Erreurs et concurrence »).
    - `SecureInputState` (nouveau) : `read(&self) -> SecureInput`. Peut attendre au plus sa propre borne (1 s) ; appelé seulement à l'arrêt, une fois par écriture.
  - `src/dictation_requests.rs` : `DictationInput::Written(SessionId, WriteOutcome)`.
  - `src/dictate.rs` :
    - `DictationPorts` reçoit `secure_input: Box<dyn SecureInputState + Send>`.
    - Effet `Write(session, text)` : lit `secure_input.read()` à cet instant (juste avant la frappe) ; si `allows_writing` est faux, l'écrivain n'est pas appelé et `Dictation::written(session, WriteOutcome::SecureInput, now)` est appliqué aussitôt ; sinon `writer.write(text, done)` avec `done` qui pose `Written(session, outcome)` dans la file.
- `crates/infrastructure`
  - `src/keyboard/contract.rs` : messages ajoutés (voir « Contrats ») : `KeyMessage::Typed { id, outcome }`, `KeyCommand::Type { id, text }`, `SecureInputMessage { active }`. Source unique du contrat, comme aujourd'hui.
  - `src/keyboard/link.rs` (nouveau) : `KeyboardLink`, état partagé entre `SwiftKeyboard` et l'écrivain : entrée du programme en cours (`Option<ChildStdin>`) avec son numéro de lancement (génération), écritures en attente `id → (génération, WriteDone)`. `complete(id, outcome)`, `fail_generation(g)` (toutes les attentes d'un lancement terminé rendent `Failed`), `attach(stdin) -> génération`, `detach()`.
  - `src/keyboard/swift_keyboard.rs` (modifié) : au lancement, l'entrée du programme passe au `KeyboardLink` (`attach`) ; `stop` fait `detach` (fermer l'entrée fait toujours quitter `vox-clavier`). `SwiftKeyboard::text_writer() -> SwiftTextWriter` (à prendre avant de donner `SwiftKeyboard` à `WatchShortcut`).
  - `src/keyboard/reader.rs` (modifié) : `read_signals` reçoit le `KeyboardLink` et sa génération ; une ligne `typed` va à `link.complete`, jamais au raccourci ; fin du flux → `link.fail_generation(g)` puis `Stopped` (ordre gardé). Borne de 1 024 octets inchangée (les réponses sont courtes).
  - `src/keyboard/swift_text_writer.rs` (nouveau) : `SwiftTextWriter` (port `TextWriter`). `write` donne un numéro, enregistre `done`, puis confie la ligne `type` à un fil d'envoi dédié (canal) : le fil de la dictée n'attend jamais un tuyau plein. Sans programme attaché, ou écriture refusée par le tuyau → `done(Failed)`. Ligne de plus de `MAX_COMMAND_BYTES` (1 Mio) → `done(Failed)` sans envoi.
  - `src/keyboard/swift_secure_input.rs` (nouveau) : `SwiftSecureInput` (port `SecureInputState`) : lance `vox-clavier secure-input` (processus court, indépendant du `vox-clavier` qui écoute), lit une ligne ; réponse en 1 s au plus (`SECURE_INPUT_TIMEOUT`), sinon programme tué ; programme absent, ligne illisible, délai dépassé → `Unreadable`. Raison du processus court : l'état doit rester lisible quand le `vox-clavier` qui écoute a été tué (`dictee.ecrire.programme-du-clavier-absent` attend « Le texte n'a pas pu être écrit. », pas le message de la saisie sécurisée), et l'appel à `IsSecureEventInputEnabled` ne peut pas être écrit en Rust hors de `macos` (code non sécurisé). Programme choisi par `installed_program`, comme `SwiftKeyboard`.
  - `swift/vox-clavier.swift` (modifié) :
    - entrée standard lue ligne par ligne sur son fil (au lieu d'attendre la fin) ; fin de l'entrée → sortie (code 0), inchangé ; ligne illisible ou trop longue (plus de 1 Mio) → ignorée ;
    - commande `type` → mise dans une file série de frappe (une écriture à la fois, dans l'ordre reçu) ; la lecture de l'entrée continue pendant la frappe ;
    - frappe : `CGEventSource(stateID: .privateState)` ; texte découpé en graphèmes (`Character`) groupés en morceaux de 20 unités UTF-16 au plus (limite de `keyboardSetUnicodeString`) ; un graphème de plus de 20 unités est coupé entre deux points de code, jamais au milieu d'une paire de substitution ; par morceau, un événement « touche enfoncée » puis « touche relâchée », code de touche 0, `flags = []` (aucune touche de modification portée), chaîne Unicode du morceau, posté sur `.cghidEventTap`. Aucun appel au presse-papiers ;
    - avant chaque morceau : `IsSecureEventInputEnabled()` ; active → la frappe s'arrête, réponse `secure-input` ;
    - réponse `typed` une fois la frappe finie ;
    - argument `secure-input` : écrit `{"type":"secure-input","active":…}` et quitte, sans installer l'écoute du clavier ;
    - le texte n'est jamais écrit ailleurs que dans les événements (aucun journal, aucune erreur qui le reprend).
    - Pause entre deux morceaux : constante `CHUNK_PAUSE`, fixée par les tests de niveau 3 (`long`, `emoji-a-cheval`, `frappe-pendant-l-ecriture`) à la plus petite valeur qui les fait passer ; la durée mesurée pour 2 000 caractères est notée dans `tasks.md` puis dans `doc/architecture.md` (l'essai du 07/12/2026 a mesuré 1,2 s).
  - `swift/tests/cible.swift` (modifié) : champ de plusieurs lignes qui compte les frappes de la touche Entrée ; champ de mot de passe ; relevé des frappes reçues par la fenêtre et des raccourcis déclenchés ; variante sans champ qui a le focus ; sélection posée par le test.
  - `swift/tests/vox-simulateur.swift` (modifié) : touche de modification tenue et relâchée ; disposition du clavier choisie puis remise (`TISSelectInputSource`) ; presse-papiers relevé, rempli (texte, PNG + RTF, vide) et remis, avec son compteur de changements.
  - `swift/tests/vox-saisie-securisee.swift` (nouveau) : programme d'aide qui active la saisie sécurisée sans être au premier plan (`EnableSecureEventInput`) et la relâche à la fin de son entrée ou à sa sortie.
  - `build.rs` : construit `vox-saisie-securisee` pour les tests, comme les autres programmes de test.
  - `tests/clavier/` (barrière) et `tests/mac/` (niveau 3, `#[ignore = "mac: …"]`).
- `crates/app`, `crates/macos` : rien avant l'étape « Intégration ».

Aucune couche ni dépendance nouvelle. Une seule interface nouvelle, `SecureInputState` : elle est exigée par les critères de niveau 2 (faux état de la saisie sécurisée lu par le cas d'usage, écrivain jamais appelé).

## Découpage

Ordre TDD : chaque étape commence par les tests rouges des critères cités.

1. **Domaine : texte à écrire.** `TextToWrite`, `SecureInput`, `WriteOutcome`. Critères (niveau 1) : `dictee.ecrire.sans-espace-au-debut`, `.espace-finale-deja-la`, `.retour-a-la-ligne`, `.retours-a-la-ligne-groupes`, `.retour-a-la-ligne-aux-bords`, `.retour-a-la-ligne-a-la-jonction` (par `RecognizedText` + `TextToWrite`), `.caracteres-de-controle` ; `dictee.rien-si-vide.aucune-parole`, `.seulement-des-espaces`, `.seulement-des-retours-a-la-ligne`, `.espaces-insecables`, `.seulement-des-caracteres-de-controle`. Propriétés `proptest` : le résultat ne commence jamais par un blanc, finit par exactement une espace U+0020, ne contient ni séparateur ni caractère de contrôle ; un texte sans blanc ni contrôle ressort tel quel suivi d'une espace ; `from_recognized` est idempotent sur sa propre sortie.
2. **Domaine : machine d'états.** `Effect::Write(_, TextToWrite)`, `Writing { since }`, `written(_, outcome, _)`, échéance de l'écriture, deux `Notice`. Tests existants de la dictée mis à jour : le texte attendu d'un `Write` gagne son espace finale (« Bonjour. » devient « Bonjour. » suivi d'une espace), conformément à `dictee.ecrire.espace-finale` (« X est écrit » veut dire « X suivi de cette espace ») ; la propriété « au plus un `Write` par session » reste. Critères (niveau 1, appuis des critères du niveau 2) : délai à 29,9 s et 30 s, réponse tardive ignorée, message selon `WriteOutcome`.
3. **Cas d'usage (niveau 2).** Port `SecureInputState`, `WriteDone` avec résultat, faux état de la saisie sécurisée (actif, inactif, actif puis levé, inactif puis activé, illisible), faux écrivain qui réussit, échoue ou reste muet. Critères : `dictee.ecrire.espace-finale` (partie 2), `.sans-espace-au-debut`, `.espace-finale-deja-la`, `.retour-a-la-ligne`, `.retours-a-la-ligne-groupes`, `.retour-a-la-ligne-aux-bords`, `.retour-a-la-ligne-a-la-jonction`, `.caracteres-de-controle` (parties 2) ; `.echec-de-la-frappe`, `.echec-de-la-frappe-apres-arret-du-moteur`, `.frappe-sans-reponse`, `.une-seule-frappe-par-dictee` ; `dictee.rien-si-vide.seulement-des-retours-a-la-ligne` (partie 2), `.ecrivain-jamais-appele` ; `dictee.refuser-en-saisie-securisee.mot-de-passe` (partie 2), `.levee-avant-l-arret`, `.texte-vide`, `.activee-pendant-l-ecoute`, `.message-trois-secondes`, `.apres-arret-du-moteur`, `.etat-illisible` ; `dictee.biper.saisie-securisee` (resté de la dictée). Les faux existants de `tests/dicter/fakes.rs` passent au nouveau `WriteDone`.
4. **Contrat et adaptateurs sans Mac (barrière).** `contract.rs`, `KeyboardLink`, `reader.rs`, `SwiftTextWriter`, `SwiftSecureInput`, avec des faux programmes `/bin/sh` : ligne `type` reçue telle quelle (accents, émoji, 2 000 caractères) ; réponse `typed` → `done` une fois, avec le bon résultat ; programme terminé avec une écriture en attente → `done(Failed)` ; programme relancé : une réponse ou une fin de l'ancien lancement ne touche pas les attentes du nouveau ; écriture sans programme → `Failed` ; ligne trop longue → `Failed` sans envoi ; `write` rend la main avant toute réponse ; `secure-input` actif, inactif, illisible, programme absent, programme muet tué à 1 s (horloge réelle bornée ; seul test lent, 1 s). Les lignes `typed` n'atteignent jamais le raccourci. Contrôle statique : `vox-clavier.swift` ne contient ni `NSPasteboard` ni `pbcopy`/`pbpaste` (garde de `ecriture.sans-presse-papiers`, qui ne remplace pas la preuve de niveau 3). Tient la couverture de l'infrastructure.
5. **Mesure préalable (niveau 3), avant les autres tests du Mac.** Champ de mot de passe de l'application cible au focus : relever si l'écoute du clavier voit le tapotement simulé de « ⌘ droite », et ce que rend `vox-clavier secure-input`. Résultat noté dans `tasks.md` (décision du changement). Puis `dictee.refuser-en-saisie-securisee.etat-lu`.
6. **Frappe réelle (niveau 3, lanceur de tests).** `SwiftKeyboard` + `SwiftTextWriter` + `SwiftSecureInput` réels vers l'application cible. Critères : `dictee.ecrire.caracteres`, `.espace-finale` (partie 3), `.selection-remplacee`, `.long`, `.frappe-pendant-l-ecriture`, `.graphemes-composes`, `.emoji-a-cheval`, `.disposition-du-clavier`, `.touche-de-modification-tenue`, `.retour-a-la-ligne` (partie 3), `.sans-champ-qui-a-le-focus`, `.presse-papiers-intact`, `.presse-papiers-temoin`, `.presse-papiers-riche`, `.presse-papiers-vide`, `.programme-du-clavier-absent` (cas d'usage réel + adaptateurs réels, affichage par un faux : l'interface est dans `dictee`) ; `dictee.refuser-en-saisie-securisee.mot-de-passe` (partie 3), `.champ-reste-vide`, `.tenue-par-une-autre-application` ; `dictee.arreter.tapotement-pendant-l-ecriture` (partie 3, resté de la dictée). Chaque test remet disposition, presse-papiers, touches tenues et saisie sécurisée, même en cas d'échec (garde de nettoyage dans le support des tests). Pour les critères qui disent « par le menu de l'icône » ou « le message apparaît » : au niveau 3, l'arrêt est une demande `Stop` envoyée à `DictationRequests` et le message est lu sur le faux affichage ; la preuve par l'icône réelle revient à l'étape « Intégration ».
7. **Intégration (après la fusion de `dictee` dans cette branche).** Seule étape qui touche des zones de `dictee`, au plus juste :
   - `crates/app` : `PendingTextWriter` remplacé par `SwiftKeyboard::text_writer()`, `SwiftSecureInput` ajouté aux ports ; `PendingTextWriter` supprimé ;
   - `crates/macos` : les deux nouveaux `Notice` reçoivent leur clé dans les six catalogues Fluent (« Champ de mot de passe : rien n'a été écrit. », « Le texte n'a pas pu être écrit. ») et leur correspondance ; le test des traductions de la dictée les prend sans changement (il parcourt les clés) ;
   - niveau 4 (`scripts/ci.sh --fonction`) : `dictee.ecrire.autre-application`, `.rien-garde` (vrai `vox-moteur` sur fichier `say`) ; les parties « est écrit » des critères de niveau 4 de la dictée (`dictee.demarrer.*`, `dictee.arreter.raccourci`) ; mesure de l'interface prévue par le plan de test (message dans les six langues).

## Points d'entrée et règles

- **Action : écrire le texte reconnu.**
  - Points d'entrée : tout arrêt d'une dictée en écoute (raccourci de dictée, menu de l'icône, silence, arrêt du moteur de dictée). Tous passent par la file de `Dictate` puis par `Dictation::stop`, qui seul produit `Effect::Write`. Aucun autre chemin n'appelle `TextWriter`.
  - Cas d'usage unique : `Dictate` (effet `Write`).
  - `ecriture.rien-si-texte-vide`, `ecriture.espace-finale`, retours à la ligne, caractères de contrôle : `domain::writing::TextToWrite::from_recognized`, appelé par `Dictation::stop` seulement. L'écrivain reçoit un `TextToWrite`, jamais un `String` : il ne peut pas recevoir un texte non préparé.
  - `ecriture.refusee-en-saisie-securisee` : décision dans `domain::writing::SecureInput::allows_writing`, sur l'état lu par `Dictate` au moment de l'arrêt (`SecureInputState`), juste avant l'appel à l'écrivain. Garde dans `vox-clavier`, avant chaque morceau frappé : elle ferme la fenêtre entre la lecture et la frappe (séquence « vérifier puis agir ») ; elle ne décide rien d'autre que s'arrêter, et le message vient toujours de `Dictation::written`.
  - `ecriture.sans-presse-papiers` : par construction dans `vox-clavier` (la frappe porte le texte) ; aucun code de l'application n'accède au presse-papiers ; garde statique (étape 4) et preuves de niveau 3.
  - `ecriture.toujours-envoyee` : aucune détection du champ actif ; `vox-clavier` poste les événements au système, qui les donne à l'application au premier plan.
  - `ecriture.vers-le-champ-actif-a-l-arret` : la frappe part à l'arrêt, rien n'est lu au démarrage ; prouvé au niveau 4.
  - `dictee.tout-arret-ecrit` : inchangé (`Dictation::stop`) ; prouvé de bout en bout à l'étape 7.
  - Droits : l'autorisation accessibilité est déjà exigée au démarrage (`autorisation.requise-pour-dicter`, `Dictate`) ; la saisie sécurisée est le seul refus propre à l'écriture, vérifié dans le cas d'usage sur l'état réel du système, jamais par l'interface.
- **Colonne « Appliquée où » de l'ontologie**, à remplir à la livraison :
  - `ecriture.espace-finale`, `ecriture.rien-si-texte-vide` → `domain::writing::TextToWrite::from_recognized`, appelée par `domain::dictation::Dictation` ;
  - `ecriture.refusee-en-saisie-securisee` → `domain::writing::SecureInput::allows_writing`, appelée par `application::dictate::Dictate` ; garde dans `vox-clavier` ;
  - `ecriture.sans-presse-papiers`, `ecriture.toujours-envoyee` → `vox-clavier` (frappe) ;
  - `ecriture.vers-le-champ-actif-a-l-arret` → `domain::dictation::Dictation` (écriture émise à l'arrêt seulement).

## Contrats

### Application → `vox-clavier` (entrée standard, une ligne JSON par commande, UTF-8)

Source unique : `KeyCommand` dans `crates/infrastructure/src/keyboard/contract.rs`.
- `{"type":"type","id":<entier ≥ 1>,"text":"<texte>"}` : taper `text` tel quel. `text` est un `TextToWrite` (jamais de retour à la ligne ni de caractère de contrôle, mais `vox-clavier` ne le suppose pas : il tape ce qu'il reçoit). Ligne bornée à 1 Mio des deux côtés.
- Fin de l'entrée : quitter (inchangé).

### `vox-clavier` → application (sortie standard, ajouts)

Source unique : `KeyMessage` dans le même fichier.
- `{"type":"typed","id":<entier>,"outcome":"written"|"secure-input"|"failed"}` : une réponse par commande `type`, dans l'ordre des commandes. `failed` : événement impossible à créer.
- `ready` et `key` : inchangés.

### `vox-clavier secure-input` (processus court)

- Sortie : une ligne `{"type":"secure-input","active":true|false}`, puis fin (code 0). Aucune écoute du clavier installée.

### Ports internes

- `TextWriter::write` : ne bloque pas ; `done` appelé au plus une fois.
- `SecureInputState::read` : rend en 1 s au plus ; ne rend jamais d'erreur (l'illisible est `Unreadable`).
- `DictationInput::Written(SessionId, WriteOutcome)`.

Aller-retour du contrat au niveau 3 : chaque message ajouté est produit par le vrai `vox-clavier` et lu par les types Rust (texte de 2 000 caractères avec accents et émoji compris).

## Erreurs et concurrence

Aucune donnée gardée : le texte ne vit qu'en mémoire (application, tuyau, `vox-clavier`), jamais sur disque ni dans un journal.

- **Un seul fil décide** (inchangé) : réponses de l'écrivain, délais et demandes passent par la file de `Dictate`. Une demande pendant l'écriture est ignorée (`Writing`).
- **Lecture de la saisie sécurisée** : synchrone sur le fil de la dictée, après le passage en `Writing` ; au plus 1 s (processus tué au-delà). Pendant ce temps, les entrées attendent dans la file et sont traitées ensuite, dans l'ordre. Échec de toute sorte → `Unreadable` → refus et message de la saisie sécurisée.
- **Vérifier puis agir** : la lecture (cas d'usage) et la frappe (`vox-clavier`) sont dans deux processus. La garde de `vox-clavier` relit l'état avant chaque morceau. Si la saisie sécurisée s'active pendant la frappe, ce qui est déjà tapé reste (pas d'annulation), le reste n'est pas tapé, et le message de la saisie sécurisée apparaît.
- **Échec de l'écriture** : programme absent ou tué, tuyau fermé, événement impossible → `Failed` → repos et « Le texte n'a pas pu être écrit. ». **Jamais rejouée** : un texte n'est remis qu'une fois ; aucune nouvelle tentative, ni par `Dictate`, ni par l'adaptateur, ni après relance de `vox-clavier`.
- **Écrivain muet** : `WRITE_TIMEOUT` → repos et « Le texte n'a pas pu être écrit. » ; réponse tardive ignorée (session plus en écriture). `vox-clavier` peut encore être en train de taper : une écriture suivante attend derrière la sienne dans sa file série (jamais mélangées).
- **Écritures successives** : une seule à la fois par construction (`Writing` bloque toute nouvelle dictée jusqu'à la réponse ou au délai) ; dans `vox-clavier`, file série.
- **Frappe de l'utilisateur pendant l'écriture** : jamais bloquée ; ses touches peuvent s'intercaler entre deux morceaux (critère `frappe-pendant-l-ecriture`, position quelconque).
- **Relance de `vox-clavier` par `WatchShortcut`** : chaque lancement a sa génération ; la fin d'un lancement ne fait échouer que ses propres attentes.
- **Programme tué pendant l'écoute** (`programme-du-clavier-absent`) : entre la mort et la relance par `WatchShortcut` (1 s), l'écrivain n'a pas d'entrée attachée → `Failed`. Si la relance a déjà eu lieu au moment de l'arrêt, le texte est écrit : comportement voulu (l'écriture marche de nouveau). Le test arrête donc la dictée aussitôt après avoir tué le programme, avant la relance.
- **Délai de l'écriture (30 s choisi par le QA, revu et gardé)** : la frappe ne dépend pas de l'application cible (les événements sont postés sans attendre qu'elle les lise), sa durée ne dépend que de la longueur du texte. Mesuré : 2 000 caractères en 1,2 s ; 30 s laissent donc environ 50 000 caractères à ce rythme, soit bien plus qu'une dictée ordinaire. Un délai proportionnel à la longueur changerait la règle écrite (critère `frappe-sans-reponse`) pour un cas que rien n'a encore montré : non retenu, risque noté plus bas.

## Résultat de chaque opération

- `TextToWrite::from_recognized` → `Option<TextToWrite>` ; consommé par `Dictation::stop` et les tests de niveau 1.
- `SecureInput::allows_writing` → `bool` ; consommé par `Dictate`.
- `Dictation::written`, `tick` → `Step` (repos, message, icône) ; consommé par `Dictate`.
- `SecureInputState::read` → `SecureInput` ; consommé par `Dictate`.
- `TextWriter::write` → rien ; `done(WriteOutcome)` ramène le résultat dans la file ; consommé par `Dictation::written`.
- `vox-clavier` `typed` → `KeyboardLink::complete` → `WriteDone`.
- Effets constatés par l'utilisateur : texte tapé dans l'application au premier plan, ou un des deux messages du panneau d'écoute ; icône au repos.

## Données

- Aucun modèle gardé, aucune migration, aucun ancien format. Le texte n'est jamais écrit sur disque.
- Volumes : texte à écrire de 2 000 caractères mesurés ; ligne de commande bornée à 1 Mio (une dictée de 30 min reste sous 100 Kio, plan de la dictée) ; réponses de quelques dizaines d'octets.
- Dépendances nouvelles : aucune. `Carbon.HIToolbox` (déjà importé par `vox-clavier`) fournit `IsSecureEventInputEnabled` et `EnableSecureEventInput`.
- Documentation à mettre à jour à la livraison : `doc/architecture.md` (contrat de `vox-clavier` dans les deux sens, durée mesurée de la frappe), `doc/security.md` (frontière : commandes vers `vox-clavier`, texte jamais journalisé ; saisie sécurisée lue par un processus court).

## Noms de code à ajouter à l'ontologie

L'architecte ne modifie pas l'ontologie (consigne de son rôle) : la session principale reporte ces noms dans la colonne « Code ».
- Écriture : `TextToWrite` (texte prêt à être tapé), `WriteOutcome::{Written, SecureInput, Failed}`, `WRITE_TIMEOUT`, `SwiftTextWriter` (adaptateur), `WriteDone`.
- Saisie sécurisée : `SecureInput::{Active, Inactive, Unreadable}`, `SecureInputState` (port), `SwiftSecureInput` (adaptateur).
- Message : `Notice::{PreparationFailed, DictationStopped, NoMicrophone, SecureInputRefused, WriteFailed}`.
- Dictée : `DictationState::Writing` porte le début de l'écriture.

## Risques

- **`dictee.ecrire.reglages-de-vox` ne peut pas être prouvé dans ce changement** : les Réglages n'existent pas encore (fonction à venir). Tranché le 07/12/2026 : déplacé vers la fonction Réglages (`reglages.recevoir-la-dictee.champ-de-texte`), voir la proposition.
- **Conflits avec `dictee`** : `dictation.rs`, `dictate.rs`, `ports.rs`, `dictation_requests.rs` et les tests de la dictée (texte attendu avec espace finale, `WriteDone`, `DictationPorts`) changent ici alors que `dictee` code encore. Parade : faire les étapes 1 à 3 en premier, en commits courts, et fusionner `dictee` dans `ecriture` souvent ; aucune modification de forme hors du besoin.
- **Touches de modification tenues** : la source d'événements privée et `flags = []` doivent suffire pour que ⌘, Maj ou Option tenus ne s'appliquent pas ; certaines applications relisent l'état du clavier matériel. Prouvé au niveau 3 ; si une application cible échoue, le risque remonte avec la mesure.
- **Morceaux de 20 unités UTF-16** : limite connue de `keyboardSetUnicodeString`. Un graphème de plus de 20 unités (rare) est coupé entre points de code ; prouvé par `graphemes-composes` et `emoji-a-cheval` pour les cas du critère seulement.
- **Délai de 30 s et texte très long** : au rythme mesuré, au-delà d'environ 50 000 caractères le délai tomberait pendant une frappe qui continue (message d'échec à tort, frappe complète quand même). Compromis de performance réservé à l'humain si cela arrive (délai proportionnel, ou frappe plus rapide).
- **Lecture de la saisie sécurisée par un processus court** : quelques dizaines de millisecondes à l'arrêt, non mesurées encore ; la durée est relevée au niveau 3 (`etat-lu`) et notée dans `tasks.md`. Si elle gênait, une lecture par le `vox-clavier` qui écoute, avec repli sur le processus court, est la suite prévue.
- **Écoute du clavier en saisie sécurisée** : selon la mesure préalable, le raccourci peut ne pas être vu dans un champ de mot de passe ; les critères de ce changement arrêtent par le menu de l'icône. Les ajustements de `dictee.biper.saisie-securisee` et `raccourci.partout` vont à un changement dédié (plan de test).
- **Nettoyage du Mac de test** : disposition du clavier, presse-papiers, touches tenues, saisie sécurisée tenue par le programme d'aide. Chaque garde de test les remet même en cas d'échec ; le programme d'aide relâche la saisie sécurisée à sa sortie, y compris tué (macOS la relâche à la fin du processus).

## Contrôle de cohérence avec le plan d'interface

Aucun plan d'interface pour ce changement (aucun écran nouveau). L'interface reçoit deux messages de plus dans le panneau d'écoute, déjà prévus par le plan d'interface de la dictée (« le message de la saisie sécurisée arrive avec la fonction suivante ») : **compatible**. Données : `PanelView::Notice(Notice::SecureInputRefused | Notice::WriteFailed)`, sans autre donnée. Clés des six catalogues et mesure dans les six langues à l'étape « Intégration ». Coût d'affichage : nul.
