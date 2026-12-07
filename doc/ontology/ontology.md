# Ontologie — MALOREAN_VOX

État : **validé par l'utilisateur** (07/12/2026). Aucun code n'existe encore : la colonne « Code » donne les noms à employer, repris de MALOREAN_NOTES quand la notion y existe.

## Concepts

### Dictée

| Mot | Code | Définition |
|---|---|---|
| Dictée | `Dictation` (règles et état, domaine), `DictationState` (`Idle` repos, `Starting`, `Preparing`, `Listening`, `Writing`, `WritingBeforeQuit`, `Quitting`, `Quit`), `Dictate` (cas d'usage), `DictationRequests` (demandes : `Request::{Toggle, Start, Stop, OpenSettings, Quit}` ; `DictationRequests::{open_settings, quit}`), `Effect::{OpenSettings, QuitApplication}`, `EndCause` (cause de l'arrêt), `SessionId` | La fonction de l'application, et une session de cette fonction : du démarrage à l'écriture du texte reconnu. L'utilisateur parle, le texte s'écrit dans le champ actif. Ce n'est pas l'écoute seule (voir « Écoute »). Règles : `dictee.une-seule-a-la-fois`, `dictee.tout-arret-ecrit`, `dictee.pas-d-annulation`. |
| Démarrage | `DictationState::Starting`, `STARTING_TIMEOUT` | L'état d'une dictée entre la demande de démarrage (tapotement du raccourci de dictée ou menu de l'icône) et le premier événement du moteur de dictée : le moteur de dictée est lancé, la dictée attend qu'il annonce la préparation de la langue ou le début de l'écoute. Sans événement en 10 s, c'est un arrêt du moteur de dictée. |
| Écoute | `DictationState::Listening` | La période où le micro est ouvert pour une dictée, du début de l'écoute annoncé par le moteur de dictée à l'arrêt. Une dictée a au plus une écoute. |
| Moteur de dictée | `Transcriber` (port), `EngineSession` (un lancement), `EngineEvent::{Preparing, PreparationFailed, NoMicrophone, MicrophoneOpened, Listening, Provisional, Fixed, Level, Failed, Ended}`, `EngineSignal::{Event, Closed}` (sortie du programme fermée), `vox-moteur` (programme Swift) | Ce qui transforme la voix en texte : le moteur de reconnaissance vocale de macOS, sur le Mac, sans connexion, lancé par l'application comme un programme séparé. Il reçoit la langue de dictée et, pour un micro choisi dans les Réglages et branché, l'identifiant du micro à ouvrir ; pour le micro de macOS, il ne reçoit aucun identifiant de micro et ouvre le micro par défaut de macOS. Il envoie des événements : préparation de la langue, échec de la préparation, aucun micro (aucun micro à ouvrir au démarrage), micro ouvert (avec l'identifiant du micro ouvert), début de l'écoute, texte provisoire, texte fixé, niveau du micro, échec, fin. « Échec de la préparation » (téléchargement du modèle impossible) est distinct de « échec » (toute autre panne, y compris la perte du micro pendant l'écoute). C'est le moteur de dictée qui constate qu'aucun micro n'est disponible : l'application ne le cherche pas elle-même. Règle : `dictee.son-reste-sur-le-mac`. |
| Texte provisoire | `provisionalText` | Le texte que le moteur de dictée peut encore corriger. Jamais montré à l'utilisateur. À l'arrêt, il est fixé tel quel. |
| Texte fixé | `fixedText` | Le texte que le moteur de dictée ne corrigera plus. |
| Texte reconnu | `RecognizedText` | Tout le texte d'une dictée au moment de l'arrêt : les textes fixés, dans l'ordre, suivis du texte provisoire fixé tel quel. C'est lui qui est écrit. Ponctuation et majuscules viennent du moteur de dictée. |
| Silence | `Silence`, `SILENCE_TIMEOUT` | Trente secondes sans parole pendant l'écoute : seul un texte provisoire ou fixé qui contient autre chose que des espaces compte comme parole ; un texte fait seulement d'espaces et le niveau du micro ne comptent pas. Règle : `dictee.silence-arrete`. |
| Niveau du micro | `MicLevel` | L'intensité du son capté, de 0 (aucun son) à 1, environ dix fois par seconde, montrée par le panneau d'écoute (élément d'accessibilité « Niveau du micro », dont la valeur est ce nombre). Ne compte jamais comme parole. |
| Langue de dictée | `DictationLanguage`, `dictation_language` | La langue que le moteur de dictée reconnaît : une langue que macOS sait transcrire (identifiant comme `fr-FR`). Par défaut, la première langue préférée du Mac que macOS sait transcrire ; pour une variante que macOS ne sait pas transcrire (par exemple `fr-BE`), la plus proche que macOS sait transcrire dans la même langue (`fr-FR`) ; à défaut, `en-US`. Ce n'est pas la langue de l'interface. Règle : `langue-de-dictee.fixe-pendant-la-dictee`. |
| Préparation de la langue | `DictationState::Preparing` | Le téléchargement par macOS du modèle d'une langue de dictée à son premier usage. Ensuite tout fonctionne hors connexion. Elle échoue seulement quand le moteur de dictée envoie l'événement « échec de la préparation » ; toute autre fin du moteur pendant la préparation (programme terminé, événement « échec ») est un arrêt du moteur de dictée. |

### Écriture

| Mot | Code | Définition |
|---|---|---|
| Écriture | `TextWriter` (port), `write`, `TextToWrite`, `WriteOutcome::{Written, SecureInput, Failed}`, `WRITE_TIMEOUT`, `SwiftTextWriter`, `WriteDone` | L'envoi du texte reconnu, d'un bloc, à la fin de la dictée, vers le champ actif, par une frappe simulée, sans espace au début et suivi d'une seule espace (ajoutée seulement s'il ne finit pas déjà par une espace). Toute suite de blancs qui contient un retour à la ligne ou une tabulation devient une seule espace ; les autres caractères de contrôle sont retirés. Une écriture à la fois ; la frappe de l'utilisateur peut s'intercaler. Une écriture en échec ou sans réponse en 30 s n'est jamais rejouée (message « Le texte n'a pas pu être écrit. »). Le presse-papiers n'est jamais touché. Règles : `ecriture.sans-presse-papiers`, `ecriture.toujours-envoyee`, `ecriture.vers-le-champ-actif-a-l-arret`, `ecriture.refusee-en-saisie-securisee`, `ecriture.rien-si-texte-vide`. |
| Champ actif | — | Le champ de texte qui a le focus dans l'application au premier plan. L'application ne le détecte pas : macOS ne sait pas le dire dans tous les logiciels (essai du 07/12/2026). L'écriture envoie la frappe à l'application au premier plan ; ce qu'elle en fait n'est pas observable par l'application. |
| Application au premier plan | `frontmostApplication` | L'application qui reçoit le clavier. Le panneau d'écoute ne prend pas le focus : pendant une dictée, l'application au premier plan reste celle où l'utilisateur travaille, y compris MALOREAN_VOX quand un champ de ses Réglages a le focus. |
| Saisie sécurisée | `SecureInput::{Active, Inactive, Unreadable}`, `SecureInputState` (port), `SwiftSecureInput` | L'état de macOS pendant la frappe dans un champ de mot de passe : il bloque toute frappe simulée. |

### Raccourci

| Mot | Code | Définition |
|---|---|---|
| Raccourci de dictée | `DictationShortcut` (formes `Tap`, `FunctionKey`, `Combination`), `ShortcutDetector`, `dictation_shortcut`, `DEFAULT_SHORTCUT` | Le geste du clavier qui démarre et arrête la dictée (un seul pour les deux), dans n'importe quelle application. Par défaut « ⌘ droite » tapoté. Trois formes : une touche seule (un modificateur gauche ou droit tapoté seul) ; une touche de fonction (F1 à F12), seule ou avec des modificateurs, quels qu'ils soient ; une combinaison (toute autre touche, hors F13 à F19, ponctuation comprise, avec ⌘ ou ⌃, et d'autres modificateurs au choix : ⌃⇧D, ⌘,, ⌃Retour). Sans ⌘ ni ⌃ (seule, ou avec Maj, Option ou les deux), une lettre ou un chiffre est refusé (« Ce raccourci taperait du texte : ajoutez ⌘ ou ⌃. »), et Échap, Espace, Retour, Tab ou une flèche aussi (« Cette touche ne peut pas servir seule : ajoutez ⌘ ou ⌃. »). Tout autre geste (deux modificateurs tapotés ensemble, Suppr seule, F13 à F19 seules ou avec des modificateurs…) est refusé avec « Ce geste ne peut pas servir de raccourci. ». Après un refus, le contrôle « Raccourci » des Réglages reste en attente d'un geste. Règles : `raccourci.bascule`, `raccourci.une-pression-une-bascule`. |
| Touche seule | `Tap` | Une touche de modificateur (Cmd, Option, Ctrl, Maj), côté gauche ou droit, prise seule comme raccourci de dictée et déclenchée par un tapotement. Deux modificateurs tapotés ensemble ne forment pas une touche seule. Écrite `Cmd droite`, montrée « ⌘ droite ». |
| Tapotement | `TapDetector`, `TAP_LIMIT_MS` | Presser puis relâcher une touche seule en 500 ms au plus, sans aucune autre touche entre les deux. Sinon, c'est le début d'une combinaison ordinaire (Cmd+C…) ou un maintien : rien ne se déclenche. Règle : `tapotement.limite`. |

### Interface

| Mot | Code | Définition |
|---|---|---|
| Icône de la barre des menus | `StatusIcon`, `IconState::{Idle, Dictating}` | La présence de l'application à l'écran : l'application n'a pas de fenêtre principale. Son aspect montre si une dictée est en cours ; sa description d'accessibilité le dit : « MALOREAN_VOX » au repos, « MALOREAN_VOX — dictée en cours » du démarrage à la fin de l'écriture (Mac en `fr-FR`). |
| Menu de l'icône | `StatusMenu`, `StatusMenuEntry::{Item, Separator}`, `status_menu_entries`, `MenuAction::{Start, Stop, OpenSettings, Quit}` (`macos::presentation`) ; identifiants `vox.menu.dicter`, `vox.menu.reglages`, `vox.menu.quitter` | Le menu ouvert par l'icône de la barre des menus : « Démarrer la dictée » (« Arrêter la dictée » pendant une dictée), « Réglages… », « Quitter ». |
| Panneau d'écoute | `ListeningPanel` (fenêtre), `PanelView::{Hidden, Starting, Preparing, Listening, Notice}` (ce qu'il montre), `DictationDisplay` (port de l'affichage de la dictée) | La petite fenêtre flottante montrée pendant une dictée, de niveau flottant (au-dessus des fenêtres ordinaires et des applications en plein écran) : un voyant et le niveau du micro, jamais le texte. Elle montre aussi la préparation de la langue et les messages. Lue par l'accessibilité : fenêtre « Panneau d'écoute », élément « Voyant d'écoute » présent pendant l'écoute, élément « Niveau du micro », élément « Message » dont la valeur est le texte du message (Mac en `fr-FR`). Règle : `panneau-d-ecoute.sans-focus`. |
| Voyant | `ListeningIndicator` | La marque du panneau d'écoute qui dit que le micro est ouvert : présente pendant l'écoute seulement. |
| Message | `Notice::{PreparationFailed, DictationStopped, NoMicrophone}`, `NOTICE_DURATION` | Un texte court pour une erreur ou un refus. Deux endroits : dans le panneau d'écoute, il reste 3 s ; dans les Réglages, il s'affiche sous le contrôle concerné et y reste jusqu'au geste suivant dans ce contrôle ou à la fermeture des Réglages. |
| Réglages | `Settings`, `SettingsStore` (port), `settings.json`, `DictationDisplay::open_settings` | La fenêtre des choix de l'utilisateur : raccourci de dictée, langue de dictée, micro, bips, lancement à l'ouverture de session. Chaque changement s'applique tout de suite, sans bouton « Enregistrer ». Le fichier des réglages garde aussi, sans que l'utilisateur le règle, que l'autorisation accessibilité a déjà été accordée une fois (« déjà autorisé ») : il l'enregistre à chaque lancement où l'autorisation accessibilité est accordée, et dès qu'elle le devient pendant que l'application tourne. |
| Accueil | `Welcome`, `DictationDisplay::open_welcome` | La fenêtre qui guide l'utilisateur pour accorder les autorisations, montrée au lancement tant qu'une autorisation manque, et ouvrable depuis les Réglages. Elle suit l'état des autorisations en interrogeant macOS régulièrement : un accord est montré en 2 s au plus, sans relancer l'application. |
| Autorisation | `Permission`, `PermissionState::{NeverAsked, Refused, Granted}`, `Permissions` (port) | Un accord que macOS demande à l'utilisateur : « micro » (pour entendre) et « accessibilité » (pour l'écriture et le raccourci de dictée dans les autres applications). Trois états : jamais demandée, refusée, accordée ; « non accordée » veut dire jamais demandée ou refusée. Pour l'accessibilité, macOS ne distingue pas jamais demandée et refusée : l'application dit seulement « non accordée ». Règle : `autorisation.requise-pour-dicter`. |
| Nouvelle version | — | Une version de l'application installée à la place d'une autre. Sans signature, elle perd l'autorisation accessibilité alors que son interrupteur reste activé dans les Réglages système : l'application le reconnaît quand elle est « déjà autorisé » et que l'autorisation accessibilité est non accordée au lancement. |
| Micro | `Microphone`, `MicrophoneId`, `MicrophoneChoice::{MacDefault, Chosen}`, `MicrophoneCatalog` (port) | L'appareil qui capte la voix : par défaut le micro de macOS (l'appareil d'entrée par défaut de macOS, ouvert par le moteur de dictée sans identifiant de micro), ou celui choisi dans les Réglages. Un micro choisi débranché est remplacé par le micro de macOS. |
| Bip | `Beeps::{On, Off}` (réglage), `beeps`, `Beep::{Start, End}`, `BeepPlayer` (port) | Un court son au début de l'écoute et à chaque fin de dictée, quelle qu'en soit la cause, sauf l'échec de la préparation de la langue. Désactivés par défaut. |
| Lancement à l'ouverture de session | `LaunchAtLogin` | L'application démarre seule quand l'utilisateur ouvre sa session macOS. |
| Langue de l'interface | `InterfaceLanguage::{German, English, Spanish, French, Italian, BrazilianPortuguese}` (`domain::interface_language`), `InterfaceLanguage::from_preferred_languages`, `InterfaceLanguage::tag`, `preferred_languages` (lecture, `macos::application`) | La langue dans laquelle l'application parle à l'utilisateur : allemand, anglais, espagnol, français, italien ou portugais du Brésil. Celle du Mac, l'anglais sinon. Tout portugais (quelle que soit la région) donne le portugais du Brésil (`pt-BR`). Dans l'identifiant de langue du Mac, les blancs autour sont retirés, `_` vaut `-` et la casse est ignorée. Ce n'est pas la langue de dictée. |
| Quitter | `Request::Quit`, `DictationState::{WritingBeforeQuit, Quitting, Quit}`, `Effect::QuitApplication`, `Dictation::engines_finished`, `DictationDisplay::quit_application` | La fin de l'application demandée par le menu de l'icône. Rien n'est écrit, aucun bip, aucun message. Le moteur de dictée est arrêté, et son programme terminé de force à 2 s s'il ne s'arrête pas. Toute demande ultérieure est ignorée. |

## Relations

| Relation | À la suppression, au déplacement, à la restauration |
|---|---|
| Une dictée a au plus une écoute | Sans objet : rien n'est gardé après la dictée. |
| Une dictée a une langue de dictée, fixée au démarrage | Changer la langue de dictée dans les Réglages pendant une dictée ne touche que les dictées suivantes (règle : `langue-de-dictee.fixe-pendant-la-dictee`). |
| Le raccourci de dictée et le menu de l'icône démarrent et arrêtent la même dictée | Sans objet. |

## Identité

| Concept | Ce qui le rend unique | Comparaison des noms | En cas de doublon |
|---|---|---|---|
| Dictée | Il n'y en a qu'une à la fois ; chaque dictée porte un numéro de session (`SessionId`), donné aussi à son lancement du moteur de dictée | Numéro exact | Une seconde demande de démarrage par le raccourci de dictée arrête la dictée en cours (bascule) ; « Démarrer la dictée » choisi pendant une dictée est ignoré. Un événement du moteur de dictée dont le numéro n'est pas celui de la dictée en cours, ou arrivé après l'arrêt, est ignoré. |
| Langue de dictée | Son identifiant macOS (`fr-FR`) | Identifiant exact | Sans objet. |
| Micro | Son identifiant macOS | Identifiant exact | Sans objet. |

## Ce qui peut entrer dans un conteneur

Sans objet : l'application ne range aucun objet de l'utilisateur.

## Règles

| Identifiant | Règle | Testable | Appliquée où |
|---|---|---|---|
| `dictee.une-seule-a-la-fois` | Il y a au plus une dictée en cours. | Oui | `domain::dictation::Dictation` |
| `dictee.tout-arret-ecrit` | Tout arrêt d'une dictée (raccourci, menu, silence, arrêt du moteur de dictée) écrit le texte reconnu. Seul « Quitter » arrête sans écrire. | Oui | `domain::dictation::Dictation` |
| `dictee.pas-d-annulation` | Une dictée ne s'annule pas : il n'existe aucun geste qui arrête sans écrire. | Oui | `domain::dictation::Dictation` |
| `dictee.silence-arrete` | Après trente secondes de silence, la dictée s'arrête. | Oui | `domain::dictation::Dictation` |
| `dictee.son-reste-sur-le-mac` | Le son est traité sur le Mac, jamais envoyé ni enregistré sur le disque ; rien n'est gardé après l'écriture. | Oui (niveau 3 : relevé des fichiers et des connexions du programme du moteur de dictée) | `vox-moteur` (`crates/infrastructure/swift/vox-moteur.swift`) |
| `ecriture.sans-presse-papiers` | L'écriture ne lit ni ne modifie le presse-papiers. | Oui | `vox-clavier` (`crates/infrastructure/swift/vox-clavier.swift`, `typeText` : frappe par événements clavier, sans presse-papiers) |
| `ecriture.toujours-envoyee` | Le texte reconnu non vide est toujours envoyé à l'application au premier plan, hors saisie sécurisée : l'application ne cherche pas s'il y a un champ actif. | Oui | `application::dictate::Dictate::write`, `vox-clavier` (`typeText` : frappe vers l'application au premier plan) |
| `ecriture.espace-finale` | Tout texte écrit commence sans espace et finit par une seule espace : les espaces du début sont retirées, et une espace est ajoutée seulement s'il ne finit pas déjà par une espace. | Oui | `domain::writing::TextToWrite::from_recognized` |
| `ecriture.vers-le-champ-actif-a-l-arret` | Le texte reconnu va au champ actif au moment de l'arrêt, pas à celui du démarrage. | Oui (niveau 4 : bout en bout) | `application::dictate::Dictate::write` (à l'arrêt), `vox-clavier` (`typeText` : frappe vers l'application au premier plan) |
| `ecriture.refusee-en-saisie-securisee` | En saisie sécurisée, rien n'est écrit. | Oui | `domain::writing::SecureInput::allows_writing`, `application::dictate::Dictate::write`, `infrastructure::keyboard::SwiftSecureInput` (lecture de l'état : illisible, absent ou sans réponse en 1 s → `Unreadable`), `vox-clavier` (`typeText` : garde avant chaque morceau) |
| `ecriture.rien-si-texte-vide` | Un texte reconnu vide n'est pas écrit. | Oui | `domain::writing::TextToWrite::from_recognized` |
| `raccourci.bascule` | Le raccourci de dictée démarre une dictée s'il n'y en a pas, et l'arrête sinon. | Oui | `domain::dictation::Dictation` |
| `raccourci.une-pression-une-bascule` | Une pression ne bascule qu'une fois : la répétition d'une touche maintenue est ignorée. | Oui | `domain::shortcut::ShortcutDetector` |
| `raccourci.pas-celui-de-macos` | Un raccourci de dictée ne peut pas être un raccourci déjà pris par macOS. Un raccourci pris par une autre application est accepté. | Oui | — |
| `tapotement.limite` | Un tapotement dure 500 ms au plus, sans autre touche entre la pression et le relâchement. | Oui | `domain::shortcut::TapDetector` |
| `langue-de-dictee.fixe-pendant-la-dictee` | La langue de dictée d'une dictée ne change pas pendant celle-ci. | Oui | — |
| `panneau-d-ecoute.sans-focus` | Le panneau d'écoute ne prend jamais le focus. | Oui (niveau 4 : bout en bout) | `macos::listening_panel::ListeningPanel` |
| `reglages.illisibles-mis-de-cote` | Un fichier des réglages illisible n'est jamais réécrit : il est mis de côté et les valeurs par défaut s'appliquent. | Oui | — |
| `autorisation.requise-pour-dicter` | Une dictée ne démarre que si les autorisations micro et accessibilité sont accordées. | Oui | `domain::permission::may_dictate`, appelée par `application::dictate::Dictate` |

## États et transitions

| Concept | États | Transitions autorisées |
|---|---|---|
| Dictée | repos (`Idle`), démarrage (`Starting`), préparation de la langue (`Preparing`), écoute (`Listening`), écriture (`Writing`) | repos → démarrage (demande de démarrage, autorisations accordées) ; repos → repos (demande refusée faute d'autorisation : l'accueil s'ouvre, rien d'autre ne change) ; démarrage → préparation de la langue (le moteur de dictée l'annonce ; une seconde annonce ne change rien) ; démarrage → écoute (langue déjà prête) ; démarrage → repos (événement « aucun micro » du moteur de dictée : message « Aucun micro disponible. » ; ou événement « échec de la préparation » : traité comme l'échec de la préparation de la langue, message « Impossible de préparer la langue : vérifiez la connexion. », aucun bip ; ou arrêt du moteur de dictée, y compris 10 s sans événement et programme du moteur de dictée impossible à lancer : message « La dictée s'est arrêtée. » ; rien n'est écrit, bip de fin si les bips sont activés sauf pour l'échec de la préparation) ; démarrage → repos (arrêt demandé : texte reconnu vide, donc rien n'est écrit et l'écriture est sautée, aucun message, bip de fin si les bips sont activés) ; préparation de la langue → écoute ; préparation de la langue → repos (échec de la préparation annoncé par le moteur de dictée : message « Impossible de préparer la langue : vérifiez la connexion. », aucun bip ; ou événement « aucun micro » : message « Aucun micro disponible. », bip de fin si les bips sont activés ; ou arrêt du moteur de dictée, programme terminé ou événement « échec » : message « La dictée s'est arrêtée. », bip de fin si les bips sont activés ; rien n'est écrit) ; préparation de la langue → repos (arrêt demandé : texte reconnu vide, rien n'est écrit, aucun message, bip de fin si les bips sont activés) ; écoute → écriture (arrêt demandé, silence, ou arrêt du moteur de dictée : événement « échec », « fin » sans arrêt demandé, programme terminé, et aussi « échec de la préparation » ou « aucun micro » reçus pendant l'écoute ; bip de fin si les bips sont activés) ; écoute → repos (même arrêt avec un texte reconnu vide : rien n'est écrit) ; écriture → repos (fin de l'écriture ; après un arrêt du moteur de dictée, le message « La dictée s'est arrêtée. » apparaît alors). Tout arrêt envoie l'ordre d'arrêt au moteur de dictée ; son programme est terminé au plus 2 s après, de force s'il le faut. Pendant l'écriture, toute demande (raccourci de dictée, menu de l'icône) est ignorée, sauf deux : « Quitter » est différé jusqu'à la fin de l'écriture ; « Réglages… » est honoré (il ne touche pas la dictée). Fin de l'application : repos → fin demandée (`Quitting`) (« Quitter » ; le panneau est caché s'il montrait un message) ; démarrage, préparation de la langue, écoute → fin demandée (« Quitter » : ordre d'arrêt au moteur de dictée, panneau caché, rien n'est écrit, aucun bip, aucun message) ; écriture → écriture avant de quitter (`WritingBeforeQuit`) (« Quitter ») ; écriture avant de quitter → fin demandée (fin de l'écriture, ou 30 s sans réponse ; aucun message) ; fin demandée → application finie (`Quit`) (plus aucun programme du moteur de dictée ne vit : la fin de l'application est demandée, une seule fois). En écriture avant de quitter, fin demandée et application finie, toute demande et tout signal du moteur de dictée sont ignorés. |
| Autorisation | jamais demandée, refusée, accordée | jamais demandée → accordée ou refusée (réponse à la demande de macOS) ; refusée → accordée, par l'utilisateur dans les Réglages système, vue sans relancer l'application ; accordée → refusée (retrait dans les Réglages système, ou nouvelle version pour l'accessibilité) : hors périmètre pendant que l'application tourne, vu seulement au lancement |

## Comportements par concept

| Concept | Modifications simultanées | Données anciennes ou abîmées | Valeurs par défaut |
|---|---|---|---|
| Réglages | Sans objet : une seule fenêtre de Réglages | Fichier des réglages illisible : les valeurs par défaut sont utilisées et le fichier est mis de côté à côté de lui, sous le nom `reglages.illisible-AAAAMMJJ-HHMMSS` (heure du lancement), jamais réécrit (règle : `reglages.illisibles-mis-de-cote`). | Raccourci « ⌘ droite » tapoté ; langue de dictée : celle du Mac ; micro : celui de macOS ; bips désactivés ; lancement à l'ouverture de session désactivé. Un choix de l'utilisateur n'est jamais remplacé par un défaut. |
| Dictée | Les demandes (raccourci de dictée, menu de l'icône), les événements du moteur de dictée, les délais (silence, 10 s sans événement, message de 3 s) et la fin de l'écriture sont traités un par un, dans l'ordre d'arrivée, par un seul fil : le premier arrêt gagne, les suivants trouvent la dictée en écriture ou au repos (règle `dictee.une-seule-a-la-fois`) | Rien n'est gardé. Ligne du moteur de dictée illisible ou inattendue (ligne vide, type inconnu, champ manquant ou de mauvais type) : ignorée. Niveau du micro hors de 0 à 1 : ramené à la borne la plus proche. | Sans objet |

## Écarts

| Type | Écart | Concept ou règle | Suite |
|---|---|---|---|
| — | Aucun : le logiciel n'existe pas encore. | — | — |

## Mots à ne pas confondre

| Mot | Sens A | Sens B | Comment distinguer |
|---|---|---|---|
| Langue | Langue de dictée (ce que le moteur reconnaît) | Langue de l'interface (ce que l'application affiche) | Toujours écrire le mot complet. |
| Accessibilité | L'autorisation de macOS dont VOX a besoin | La page « Accessibilité » des Réglages système (vision, audition…), qui ne la donne pas | L'autorisation se trouve dans « Confidentialité et sécurité » ; dire « autorisation accessibilité ». |
| Micro | L'appareil | L'autorisation micro | Dire « autorisation micro » pour l'accord de macOS. |
| Message | Message du panneau d'écoute (3 s) | Message des Réglages (sous le contrôle concerné) | Toujours dire où il s'affiche. |
| Démarrage | L'état de la dictée avant le premier événement du moteur de dictée | « Une dictée démarre » (la demande de démarrage acceptée) | Écrire « en démarrage » pour l'état. |
| Dictée | La fonction et la session | L'écoute | L'écoute est seulement la période où le micro est ouvert. |
| Écoute | L'écoute de la dictée (micro ouvert) | L'écoute du clavier (`vox-clavier`, `KeyboardEvents`), qui reconnaît le raccourci de dictée pendant toute la vie de l'application | Toujours écrire « écoute du clavier » pour la seconde. |

## Mots refusés

| Mot refusé | Mot retenu |
|---|---|
| Saisie vocale | Dictée |
| Overlay | Panneau d'écoute |
| Hotkey | Raccourci de dictée |
| Collage | Écriture |

## Traçabilité vers le code

| Concept | Réalisé par | Preuve |
|---|---|---|
| — | Aucun code encore. | — |

## Index des décisions

| Date | Décision | Changement | Statut |
|---|---|---|---|
| 2026-12-07 | Cadrage de la V1 | `archive/2026-12-07-cadrage-v1` | En vigueur |
| 2026-12-07 | Choix techniques de la V1 | `archive/2026-12-07-choix-techniques-v1` | En vigueur |
