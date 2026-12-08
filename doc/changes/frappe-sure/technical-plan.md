# Plan technique — frappe-sure

## Couches et modules touchés
- Domaine (`crates/domain`)
  - `domain::writing` : nouvelle issue `WriteOutcome::Interrupted` ; nouvelle constante `STOP_CONFIRM_TIMEOUT` (2 s), à côté de `WRITE_TIMEOUT`.
  - `domain::dictation` : nouveau message `Notice::WriteInterrupted` ; `Dictation::after_writing` traite `Interrupted` ; nouvel effet `Effect::StopExpiredWrite`, émis par `Dictation::tick` seulement quand le délai de 30 s de l'écriture échoit (états `Writing` et `WritingBeforeQuit`).
- Cas d'usage (`crates/application`)
  - `application::ports::TextWriter` : nouvelle méthode `stop_expired(&self)`.
  - `application::dictate::Dictate::apply` : `Effect::StopExpiredWrite` appelle `writer.stop_expired()`. Rien d'autre ne change dans `Dictate::write`.
- Adaptateurs (`crates/infrastructure`)
  - `infrastructure::keyboard::contract` : commande `KeyCommand::Stop { id }`, réponse `KeyMessage::Stopped { id }`, issue `TypedOutcome::Interrupted`.
  - `infrastructure::keyboard::reader` : la réponse `stopped` va à `KeyboardLink::stopped`.
  - `infrastructure::keyboard::link` (`KeyboardLink`) : barrière des écritures (état `WriteGate`), écritures retenues, ordre d'arrêt, fin forcée du lancement muet.
  - `infrastructure::keyboard::swift_text_writer` (`SwiftTextWriter`) : `stop_expired`, et minuteur de 2 s.
  - `infrastructure::keyboard::swift_keyboard` (`SwiftKeyboard`) : programme partagé avec le lien pour la fin forcée ; horloge donnée à l'écrivain.
  - `crates/infrastructure/swift/vox-clavier.swift` : registre des commandes (numéros, arrêt), destination lue puis relue, ordre des gardes, coutures de test.
- Présentation (`crates/macos`)
  - `macos::texts` : `TextKey::WriteInterrupted` (clé `message-ecriture-interrompue`) ; `macos/locales/<langue>/vox.ftl` dans les six langues.
  - `macos::presentation` : `Notice::WriteInterrupted` donne `TextKey::WriteInterrupted`.
- Assemblage (`crates/app/src/main.rs`) : inchangé. `SwiftKeyboard::vox_clavier()` porte lui-même son horloge système.
- Documentation : `doc/architecture.md` (protocole de `vox-clavier`, lecture de l'application au premier plan), `doc/security.md` (coutures de test de `vox-clavier`, qui ne peuvent que restreindre).

## Découpage
Chaque étape commence par ses tests (TDD), au niveau fixé par la spécification.

1. Domaine : issue « interrompue » et ordre d'arrêt à l'expiration.
   - `WriteOutcome::Interrupted`, `Notice::WriteInterrupted`, `after_writing` (l'issue remplace le message de l'arrêt, comme les autres échecs).
   - `Effect::StopExpiredWrite` émis une seule fois, à 30 s et jamais à 29,9 s, dans la branche du délai de `tick`, avant les effets de `written(Failed)`.
   - `STOP_CONFIRM_TIMEOUT`.
   - Critères (niveau 1) : `dictee.ecrire-vers-la-destination.message`, `.apres-arret-du-moteur`, `dictee.arreter-une-ecriture-expiree.ordre-d-arret` (partie domaine).
2. Cas d'usage : application de l'effet par `Dictate`.
   - `TextWriter::stop_expired` ; le faux écrivain de `application/tests/dicter/fakes.rs` relève l'heure de chaque ordre d'arrêt.
   - Critères (niveau 2) : `dictee.arreter-une-ecriture-expiree.ordre-d-arret`, `.reponse-avant-expiration` (aucun ordre d'arrêt dans les quatre cas), `dictee.ecrire-vers-la-destination.reponse-tardive`, `.message`, `.apres-arret-du-moteur`, `.avant-quitter`.
   - Non-régression : `dictee.ecrire.frappe-sans-reponse`, `dictee.ecrire.echec-de-la-frappe`.
3. Présentation : texte du message.
   - `TextKey::WriteInterrupted` et les six traductions exactes du critère.
   - Critères : `dictee.ecrire-vers-la-destination.six-langues` (niveau 2), `.message-dans-le-panneau` (niveau 3, cadres lus par l'accessibilité, patron des tests existants du panneau d'écoute).
4. Contrat et lecture des réponses.
   - `KeyCommand::Stop`, `KeyMessage::Stopped`, `TypedOutcome::Interrupted` et sa conversion vers `WriteOutcome::Interrupted`.
   - `read_signals` passe `stopped` au lien.
   - Critère (niveau 2) : `dictee.arreter-une-ecriture-expiree.reponse-illisible` (avec l'étape suivante). Tests du contrat dans `infrastructure/tests/clavier/contrat_frappe.rs`.
5. Lien du clavier : barrière, retenue, fin forcée.
   - `WriteGate`, `KeyboardLink::stop_expired`, `KeyboardLink::stopped`, `KeyboardLink::end_unconfirmed` ; `attach` reçoit la fin forcée de son lancement.
   - `SwiftTextWriter::stop_expired` lance le minuteur de `STOP_CONFIRM_TIMEOUT`.
   - `SwiftKeyboard` partage son programme avec la fin forcée.
   - Critères (niveau 2, `infrastructure/tests/clavier/lien.rs`, faux programme, heures données par le test) : `.nouvelle-ecriture-attend`, `.programme-muet`, `.reponse-ancienne-ignoree`, `.confirmation-en-double`, `.reponse-avant-expiration` (partie lien : l'écriture suivante part sans attendre), `.relance-epuisee`, `.deja-finie` (partie lien), `.reponse-illisible`.
6. `vox-clavier` : registre des commandes, destination, gardes, coutures de test.
   - Critères (niveau 3, programme réel, `infrastructure/tests/mac/ecriture.rs`) :
     - `dictee.arreter-une-ecriture-expiree` : `.pas-commencee`, `.en-cours`, `.deja-finie`, `.numero-deja-recu`, `.ordre-d-arret-illisible`, `.numero-apres-relance`, `.fermeture-de-l-application`, `.ecoute-intacte` ;
     - `dictee.ecrire-vers-la-destination` : `.sans-changement`, `.illisible-au-debut`, `.illisible-pendant-l-ecriture`, `.changement-avant-le-premier-morceau`, `.limite-d-un-morceau`, `.interruption-sans-emoji-coupe`, `.meme-nom-autre-processus`, `.destination-fermee`, `.nouvelle-destination-a-chaque-ecriture`, `.changement-de-champ` ;
     - `dictee.refuser-en-saisie-securisee` : `.apparue-pendant-la-frappe`, `.illisible-pendant-la-frappe`, `.avant-le-changement-d-application` ;
     - `dictee.ecrire.programme-du-clavier-termine-pendant-la-frappe`.
   - Non-régression : tous les critères de niveau 3 de `dictee.ecrire` (frappe par morceaux, presse-papiers, émoji à cheval, disposition du clavier).
7. Bout en bout et mesures.
   - Critères (niveau 4, `infrastructure/tests/mac/bout_en_bout.rs`) : `dictee.ecrire-vers-la-destination.changement-d-application`, `.pas-de-reprise`, `.panneau-sans-fausse-interruption` ; non-régression `dictee.ecrire.autre-application`.
   - Les quantités reçues par B et A2 sont écrites dans la sortie du lanceur de tests puis copiées dans `test-plan.md`.
   - Mise à jour de `doc/architecture.md` et de `doc/security.md`.

## Points d'entrée et règles

### Écrire le texte reconnu
- Points d'entrée : tout arrêt de dictée (raccourci de dictée, menu de l'icône, silence, arrêt du moteur de dictée). Tous passent par la file unique de `Dictate::handle`, puis par `Dictation`, qui émet `Effect::Write`. Ensuite `Dictate::write`, puis `TextWriter::write`, puis `KeyboardLink::type_text`, puis la commande `type` de `vox-clavier`.
- Cas d'usage unique : `application::dictate::Dictate` (inchangé dans son chemin).
- Règles critiques :
  - `ecriture.refusee-en-saisie-securisee` : inchangée.
    - Décision dans `SecureInput::allows_writing`, lue par `Dictate::write` avant l'écrivain.
    - Garde de `vox-clavier`, au début de l'écriture et avant chaque morceau, toujours la première des deux gardes.
  - `ecriture.jamais-hors-de-la-destination` : appliquée dans `vox-clavier` seulement (`typeText`), sans copie côté Rust.
    - La relecture avant chaque morceau se fait entre deux frappes, toutes les 10 ms. Seul le programme qui frappe peut la faire : un aller-retour vers l'application à chaque morceau serait plus lent, et pas plus sûr.
    - Côté Rust, seule l'issue `Interrupted` existe. Le message qui en découle est décidé à un seul endroit : `Dictation::after_writing`.
  - `ecriture.sans-presse-papiers` : inchangée (`typeText`).
- Ordre des lectures dans `typeText`, pour une commande :
  1. au début : saisie sécurisée (active ou illisible : `secure-input`), puis destination = application au premier plan (illisible : `failed`, rien n'est frappé) ;
  2. avant chaque morceau, le premier compris : ordre d'arrêt reçu pour ce numéro (`stopped`), puis saisie sécurisée (`secure-input`), puis application au premier plan (autre processus ou illisible : `interrupted`) ;
  3. sinon le morceau est posté, puis pause de 10 ms.
- Destination : identifiée par l'identifiant de processus (`pid_t`) de l'application au premier plan, jamais par son nom ni son identifiant d'application (critère `.meme-nom-autre-processus`).
  - Lue par une seule fonction Swift, `frontmostProcess()` : `NSWorkspace.shared.frontmostApplication?.processIdentifier`, lu sur le fil principal par `DispatchQueue.main.sync`. La boucle principale (`CFRunLoopRun`) y traite les annonces d'activation de macOS ; une lecture depuis la file de frappe risquerait de voir une valeur périmée.
  - Aucune application au premier plan, ou fil principal indisponible : illisible.
  - Ajout de `import AppKit` dans `vox-clavier.swift` : cadre de macOS, pas une dépendance nouvelle.
  - Le type Swift `Destination` porte ce processus. Il est créé à chaque commande, jamais gardé d'une écriture à l'autre (critère `.nouvelle-destination-a-chaque-ecriture`).
- Droits : aucun droit nouveau.
  - Lire l'application au premier plan n'exige aucune autorisation.
  - L'autorisation accessibilité reste vérifiée par `may_dictate` dans `Dictate::request`, sur l'état réel lu à chaque demande.

### Arrêter une écriture expirée
- Point d'entrée unique : le passage du temps dans la boucle de `Dictate::run`.
  - `Dictation::tick` émet `Effect::StopExpiredWrite`, puis `Dictate::apply` appelle `TextWriter::stop_expired`.
  - Aucun autre chemin n'émet l'ordre d'arrêt.
- Cas d'usage unique : `Dictate`. La décision « 30 s sans réponse : expirée » est prise au seul endroit qui la prenait déjà : `Dictation::tick`, avec `WRITE_TIMEOUT`.
- Règle critique `ecriture.jamais-apres-expiration`, répartie sans doublon :
  - Expiration (quand) : `domain::dictation::Dictation::tick`.
  - Barrière (aucune nouvelle écriture tant que l'expirée n'est ni confirmée ni terminée avec son programme), fin forcée à `STOP_CONFIRM_TIMEOUT`, envoi au seul lancement suivant : `infrastructure::keyboard::link::KeyboardLink` (état `WriteGate`). C'est l'endroit indiqué par l'ontologie, et le niveau 2 fixé par la spécification (« lien du clavier, faux programme qui frappe »).
  - Une commande arrêtée ne commence jamais ; une commande en cours s'arrête avant son morceau suivant ; un numéro déjà reçu n'est jamais exécuté : registre des commandes de `vox-clavier`.
- Relance : le lien ne relance rien lui-même. La fin forcée ferme la sortie du programme, puis `read_signals` envoie `KeyboardSignal::Stopped`. Le chemin de relance existant de `WatchShortcut::restart` prend alors le relais : 1 s, au plus 3 fois par minute, abandon ensuite. La relance compte donc dans la même limite, sans règle recopiée.
- Droits : sans objet (aucune action de l'utilisateur).

### Afficher le message
- Point d'entrée : `Effect::Show(PanelView::Notice(Notice::WriteInterrupted))`, émis par `Dictation::end_display` (patron existant, 3 s).
- Présentation : `macos::presentation` traduit le message en `TextKey` ; aucune règle dans la présentation.

## Contrats
Schéma de référence unique : `crates/infrastructure/src/keyboard/contract.rs`. L'en-tête de `vox-clavier.swift` le recopie en commentaire et doit suivre.

- Entrée de `vox-clavier` (une ligne JSON par commande) :
  - `{"type":"type","id":N,"text":"…"}` : inchangé. `N` est un entier ≥ 1.
    - Un nombre décimal, négatif, une chaîne ou un booléen ne sont pas des numéros. Côté Swift, un `NSNumber` booléen est refusé explicitement : `CFBooleanGetTypeID`, sinon `true` passerait pour 1.
    - Un `N` inférieur ou égal au plus grand numéro déjà reçu par ce lancement : ignoré, sans réponse.
  - `{"type":"stop","id":N}` : nouveau.
    - Numéro illisible, numéro jamais reçu, ou commande déjà finie : ignoré, sans réponse.
    - Commande pas encore commencée : retirée, réponse `stopped` aussitôt.
    - Commande en cours : arrêt avant le morceau suivant, puis réponse `stopped`.
- Sortie de `vox-clavier` :
  - `{"type":"typed","id":N,"outcome":"written"|"secure-input"|"failed"|"interrupted"}` : `interrupted` est nouveau.
  - `{"type":"stopped","id":N}` : nouveau.
  - Une seule réponse finale par commande : `typed` ou `stopped`, jamais les deux. Le lien reste tolérant aux doublons (critère `.confirmation-en-double`).
- Arguments de test de `vox-clavier` (nouveaux), comme `event-time` réservés aux tests. Ils ne peuvent que restreindre : une lecture forcée ne permet jamais une frappe que la lecture réelle refuserait.
  - `--test-frontmost-from <k>:other|unreadable` : à partir de la lecture `k` d'une commande (0 au début, `k` ≥ 1 avant le morceau `k`), l'application au premier plan lue vaut « un autre processus » ou « illisible ».
  - `--test-secure-input-from <k>:active|unreadable` : même numérotation. La lecture vaut « active » ou « illisible », combinée à la lecture réelle (active si l'une des deux l'est).
  - Valeur mal formée : code 2, comme les autres arguments illisibles.
- Port `TextWriter` (`application::ports`) :
  - `write(&self, text: TextToWrite, done: WriteDone)` : inchangé ; `done` peut maintenant recevoir `WriteOutcome::Interrupted`.
  - `stop_expired(&self)` : nouveau. Arrête l'écriture remise par le dernier `write` si elle n'a pas encore rendu son résultat ; sans effet sinon. Ne bloque jamais. Après cet appel, `done` de cette écriture n'est plus jamais appelé.
  - Un seul paramètre implicite suffit : le cas d'usage ne remet jamais une écriture tant que la précédente est en cours de son point de vue (`dictee.une-seule-a-la-fois`), et il appelle `stop_expired` dans le même pas que l'expiration.
- Aucun échange enregistré, aucun format de fichier touché.

## Erreurs et concurrence

### État du lien (`WriteGate`, type explicite, jamais une combinaison de booléens)
- `Open` : les écritures partent dès qu'un lancement est attaché ; sans lancement, `Failed` aussitôt (comportement actuel).
- `Stopping { generation, id, kill_at }` : ordre d'arrêt envoyé. Toute nouvelle écriture est retenue, dans l'ordre d'arrivée.
- `Relaunching` : le lancement de l'écriture expirée a été terminé de force, ou s'est terminé seul. Toute écriture est retenue jusqu'au prochain `attach`.

### Transitions, toutes sous le verrou unique du lien
Les rappels `done` et la fin forcée sont appelés hors du verrou (patron actuel).
- `stop_expired(now)` :
  - dernière écriture retenue : retirée, rien n'est envoyé ;
  - dernière écriture envoyée et en attente, de son lancement encore attaché : son `done` est oublié, l'ordre `stop` part sur le même fil d'envoi (donc après la commande `type`), et `Stopping` commence avec `kill_at = now + STOP_CONFIRM_TIMEOUT` ;
  - écriture déjà finie, ou dont le lancement est fini : rien.
- `stopped(generation, id)` ou `complete(generation, id, _)` qui désigne l'écriture de `Stopping` : passage à `Open`, puis les écritures retenues partent, une fois chacune, avec des numéros plus grands. Une seconde réponse ne trouve plus rien : sans effet.
- `end_unconfirmed(now)`, en `Stopping` avec `now >= kill_at` :
  - passage à `Relaunching` et détachement de l'entrée de ce lancement, dans le même pas ;
  - puis fin forcée du programme, hors du verrou.
  - Une confirmation arrivée ensuite est ignorée. Ainsi aucune écriture retenue ne part vers le lancement condamné.
- `fail_generation(g)` en `Stopping { generation: g }` : `Relaunching` (programme fini seul).
- `attach` : `Open`, puis les écritures retenues partent vers le nouveau lancement. Une écriture expirée n'est jamais retenue, donc jamais renvoyée.

### Appels simultanés
- Réponse de l'écriture expirée contre minuteur de 2 s : le premier qui prend le verrou gagne. L'autre trouve un état qui ne le concerne plus.
- `stop_expired` contre réponse `typed` déjà en route : si la réponse passe d'abord, l'écriture n'est plus en attente et `stop_expired` ne fait rien. Si l'ordre passe d'abord, la réponse `typed` vaut confirmation (critère `.deja-finie`).
- Réponse d'un autre lancement, d'un numéro inconnu, ou ligne illisible : ignorées (critères `.reponse-ancienne-ignoree` et `.reponse-illisible`).

### Côté `vox-clavier`
Registre `CommandLedger` sous un `NSLock` : plus grand numéro reçu, numéros en file, numéro en cours, numéros arrêtés.
- Vérifier puis agir, sous le verrou dans chaque cas, réponse écrite sous ce même verrou :
  - lecteur des commandes : « numéro nouveau ? » puis mise en file ; « arrêté ? » puis réponse `stopped` ;
  - file de frappe : « arrêté ? » avant de commencer et avant chaque morceau, puis réponse `stopped` ; à la fin, réponse `typed`.
  - Ainsi, une seule réponse finale par numéro.
- Jamais de verrou tenu pendant `DispatchQueue.main.sync` ni pendant la frappe d'un morceau : aucun interblocage avec l'écoute du clavier, qui tourne sur le fil principal.

### État après échec, à chaque étape
- Ordre d'arrêt non écrit (tuyau refusé) : le fil d'envoi ne peut plus écrire. Le minuteur de 2 s termine le programme ; ses écritures en attente échouent par `fail_generation`.
- Programme muet : fin forcée à 2 s, puis relance par `WatchShortcut`. L'écriture retenue part vers le nouveau lancement, ou expire à ses propres 30 s.
- Relance épuisée ou ratée : `Relaunching` reste. Chaque écriture retenue expire à 30 s (message « Le texte n'a pas pu être écrit. ») et n'est jamais envoyée ensuite.
- Fermeture de l'application : fin de l'entrée, puis `exit(0)` immédiat de `vox-clavier`, frappe comprise (inchangé).

### Rejouable ou non
- Aucune écriture n'est rejouée : une écriture expirée n'est jamais retenue ni renvoyée ; une écriture interrompue rend `interrupted` et finit.
- Côté programme, un numéro déjà reçu n'est jamais exécuté.
- L'ordre d'arrêt est idempotent : un second ordre pour le même numéro ne fait rien.

## Résultat de chaque opération
- `TextWriter::write` : effet rendu par `done`, une fois, avec `WriteOutcome::{Written, SecureInput, Failed, Interrupted}`.
  - Consommateur : `Dictation::written`, par la file de `Dictate`. Il choisit l'état (repos ou fin de l'application) et le message (`after_writing`).
  - `Interrupted` se lit « une partie a pu être frappée, le reste est perdu ». Rien de ce qui a été frappé n'est compté ni rendu : l'application ne peut pas le savoir.
- `TextWriter::stop_expired` : ne rend rien au cas d'usage. Pour la dictée, l'écriture a déjà échoué à 30 s ; la confirmation n'affiche rien.
- `KeyboardLink::stop_expired` : rend un `StopOrder::{Sent, Dropped, Nothing}`. Consommateur : `SwiftTextWriter`, qui lance le minuteur de 2 s seulement pour `Sent`. Les tests de niveau 2 le lisent aussi.
- `KeyboardLink::end_unconfirmed` : rend `Ended::{Killed, AlreadySettled}`. Consommateurs : les tests de niveau 2 (critère `.programme-muet`).
- `vox-clavier` : une réponse finale par commande. Consommateur : `read_signals`, qui la passe à `KeyboardLink::complete` ou `KeyboardLink::stopped`.

## Données
- Aucune donnée enregistrée, aucune migration, aucun ancien format : le protocole de `vox-clavier` est livré dans le même paquet que l'application, et ses deux côtés changent ensemble.
- Mémoire : une écriture retenue garde son texte dans le lien au plus jusqu'à son expiration (30 s), puis l'oublie.
  - Le commentaire de tête de `link.rs` (« le texte n'est jamais gardé ailleurs que dans la commande en cours d'envoi ») est à corriger dans ce sens.
  - `dictee.son-reste-sur-le-mac` reste tenue : rien n'est écrit sur disque.
- Volumes : au plus une écriture expirée en arrêt et une écriture retenue à la fois en usage réel ; le lien n'en suppose pas de limite (file des retenues).
- Coût : une lecture `NSWorkspace` par morceau (environ 100 lectures pour 2 000 caractères). Elle est négligeable devant la pause de 10 ms, mais à relever par le test de niveau 3 `.sans-changement` (durée totale de l'écriture), sans seuil nouveau.

## Risques
- Lecture de l'application au premier plan : `NSWorkspace.frontmostApplication` dans un programme sans `NSApplication` suit les annonces de macOS seulement si la boucle principale tourne. C'est le cas (`CFRunLoopRun`), et la lecture se fait sur le fil principal.
  - Si la mesure de niveau 3 montre une valeur périmée, la solution de repli reste interne au même module : propriétaire de la fenêtre de premier plan par `CGWindowListCopyWindowInfo`. Elle serait à décider dans ce changement, sans dépendance nouvelle.
- Limites de macOS (dans la spécification) : relecture et frappe non atomiques ; activation annoncée en retard. La quantité reçue par la nouvelle application est mesurée, sans seuil.
- Coutures de test dans le programme livré : elles ne peuvent que restreindre la frappe. À écrire dans `doc/security.md`.
- Après abandon de l'écoute du clavier (relances épuisées) pendant un arrêt, chaque écriture suivante attend 30 s avant « Le texte n'a pas pu être écrit. » au lieu d'échouer aussitôt. C'est conforme au critère `.relance-epuisee`, mais c'est un recul de confort dans un cas rare. Point ouvert, à décider si on veut un échec immédiat quand l'écoute du clavier est abandonnée (cela demanderait que `WatchShortcut` le dise au lien).
- La fin forcée coupe le raccourci de dictée environ 1 s et compte dans les 3 relances par minute (assumé par la proposition).
- Logique Swift hors de la mutation Rust : le registre et les gardes sont prouvés au niveau 3 seulement, et ces tests n'ont jamais été joués sur le Mac autorisé (écart connu de l'ontologie). Le registre est gardé petit, et ses issues sont des types explicites (`TypingEnd`).
- Interblocage possible si un verrou était tenu pendant `DispatchQueue.main.sync` : interdit par le plan, à vérifier en revue.

## Contrôle de cohérence avec le plan d'interface
Pas de `ui-plan.md` : pas de designer pour ce changement. Le seul ajout d'interface est un texte dans le message existant du panneau d'écoute, mesuré par `dictee.ecrire-vers-la-destination.message-dans-le-panneau` (six langues, deux lignes au plus, 520 points au plus). Compatible.

## Écarts avec l'ontologie (à reporter par la session principale)
- Noms à inscrire dans la colonne « Code » :
  - Destination : `Destination`, `frontmostProcess` (`vox-clavier.swift`).
  - Écriture interrompue : `WriteOutcome::Interrupted`, `TypedOutcome::Interrupted`, `Notice::WriteInterrupted`.
  - Arrêt d'une écriture expirée : `Effect::StopExpiredWrite`, `TextWriter::stop_expired`, `STOP_CONFIRM_TIMEOUT`, `KeyCommand::Stop`, `KeyMessage::Stopped`, `KeyboardLink::stop_expired`, `KeyboardLink::end_unconfirmed`, `WriteGate`, `CommandLedger`.
- « Appliquée où » :
  - `ecriture.jamais-apres-expiration` : ajouter `domain::dictation::Dictation::tick` (moment de l'expiration) et `domain::writing::STOP_CONFIRM_TIMEOUT`.
  - `ecriture.jamais-hors-de-la-destination` : remplacer « issue interrompue à nommer » par `WriteOutcome::Interrupted` et `Dictation::after_writing` (message).
- « Comportements par concept » n'a pas de ligne « Écriture ». Elle manque pour : réponses tardives, doublons de confirmation, lignes illisibles du programme qui frappe, écritures retenues pendant un arrêt.
- « États et transitions » n'a pas de ligne pour l'arrêt d'une écriture expirée. États proposés : ouvert, arrêt demandé, relance attendue (`WriteGate`).
