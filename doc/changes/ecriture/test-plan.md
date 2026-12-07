# Plan de test — ecriture

Les critères vivent dans `doc/specs/dictee.md`, exigences `dictee.ecrire`, `dictee.rien-si-vide` et `dictee.refuser-en-saisie-securisee` ; ce plan ne les recopie pas. Les choix tranchés par le QA (retour à la ligne, caractères de contrôle, blancs, échec de la frappe, lecture de la saisie sécurisée) sont dans la section « Choix validés » de la même spécification.

## Jeux de données
- Textes reconnus (niveaux 1 et 2, faux écrivain) :
  - blancs seuls : vide, trois espaces, deux retours à la ligne + tabulation + espace, espace insécable (U+00A0) + espace fine insécable (U+202F), caractères de contrôle seuls (U+0000, U+001B) ;
  - retours à la ligne : LF, LF LF, CR LF, CR seul, U+2028, U+2029, espace + LF + espace, tabulation ; au début, à la fin, à la jonction d'un texte fixé et du texte provisoire ;
  - deux espaces sans retour à la ligne (« a  b »), qui restent telles quelles ;
  - caractères de contrôle au milieu : U+0000, U+001B, U+007F.
- Textes reconnus (niveau 3, application cible) :
  - « Déjà là : « œuvre » — ok 😀 » ;
  - graphèmes composés : « café » avec accent combinant (U+0065 U+0301), « 👩‍💻 » (trois points de code joints), « 👍🏽 », « 🇫🇷 », espace fine insécable avant « : » ;
  - 2 000 caractères précomposés (texte de l'essai du 07/12/2026, 2 067 unités UTF-16) ;
  - émoji à cheval : motifs « 19 a + 😀 » sur 2 000 caractères, puis le même texte décalé d'un « a » ;
  - « azerty qwerty AZ 1234 @#&§ ;:!? » pour les dispositions « Français », « ABC » et « Dvorak » (disposition d'origine remise à la fin du test, même en cas d'échec) ;
  - « Ligne un. » + LF + « Ligne deux. » vers un champ de plusieurs lignes qui compte les frappes de la touche Entrée.
- Presse-papiers : texte témoin « témoin VOX 42 — œ 😀 » ; « avant » ; vide ; image PNG + texte riche (RTF) ; compteur de changements relevé avant et après chaque écriture. Le presse-papiers d'origine du Mac de test est sauvé avant et remis après.
- Application cible de test (niveau 3) : un champ ordinaire d'une ligne, un champ de plusieurs lignes, un champ de mot de passe ; relevé des frappes reçues par la fenêtre, des raccourcis déclenchés et des frappes de la touche Entrée ; une version sans aucun champ qui a le focus.
- Saisie sécurisée : champ de mot de passe de l'application cible ; programme d'aide du test qui active la saisie sécurisée sans être au premier plan, et la relâche à la fin (même en cas d'échec) ; faux état de la saisie sécurisée (niveau 2) : active, inactive, active puis levée, inactive puis activée, illisible.
- Échecs de l'écriture : faux écrivain qui échoue, faux écrivain muet (horloge de test : 29,9 s, 30 s, réponse tardive à 31 s) ; programme du clavier terminé de force pendant l'écoute (niveau 3).
- Touches de modification tenues par un événement simulé pendant l'écriture : ⌘, Maj, Option (relâchées à la fin du test, même en cas d'échec).
- Voix : fichier audio produit par `say` pour `dictee.ecrire.rien-garde` ; jamais d'enregistrement d'une personne.

## Mesure préalable (niveau 3, avant d'écrire le critère du bip en saisie sécurisée)
Décision du changement : le premier test de niveau 3 sur la saisie sécurisée relève ce que voit l'écoute du clavier quand un champ de mot de passe a le focus (le tapotement simulé du raccourci de dictée est-il vu ou non). Les critères de cette fonction arrêtent la dictée par le menu de l'icône, qui ne dépend pas de ce résultat. Le résultat mesuré est noté dans `tasks.md` ; si le raccourci n'est pas vu, `dictee.biper.saisie-securisee` (exigence de la dictée, hors de ce changement) et `raccourci.partout` sont à ajuster par un changement dédié.

## Fonctions transversales
Concept touché : Écriture (et Champ actif, Saisie sécurisée, Texte reconnu).
- Créer : écrire le texte reconnu, `dictee.ecrire.*` ; rien si vide, `dictee.rien-si-vide.*`.
- Lire : non applicable, l'application ne lit jamais le champ actif (ontologie, « Champ actif ») ; seul l'état de la saisie sécurisée est lu, `dictee.refuser-en-saisie-securisee.etat-lu`, `dictee.refuser-en-saisie-securisee.etat-illisible`.
- Modifier : remplacement de la sélection, `dictee.ecrire.selection-remplacee`.
- Supprimer : non applicable, pas d'annulation d'une écriture (décision « Cadrage de la V1 »).
- Restaurer : non applicable, rien n'est gardé après l'écriture (`dictee.ecrire.rien-garde`).
- Rechercher : non applicable, aucune liste d'écritures.
- Ouvrir depuis une autre vue : écriture vers toute application au premier plan, `dictee.ecrire.autre-application`, `dictee.ecrire.sans-champ-qui-a-le-focus`.
- Référencer : non applicable, rien ne désigne une écriture.
- Exporter : la frappe elle-même ; fidélité des caractères, `dictee.ecrire.caracteres`, `dictee.ecrire.graphemes-composes`, `dictee.ecrire.emoji-a-cheval`, `dictee.ecrire.long`, `dictee.ecrire.disposition-du-clavier`, `dictee.ecrire.touche-de-modification-tenue`, `dictee.ecrire.retour-a-la-ligne` ; presse-papiers jamais touché, `dictee.ecrire.presse-papiers-*`.
- Importer : texte reconnu reçu de la dictée, données imparfaites : `dictee.ecrire.retours-a-la-ligne-groupes`, `dictee.ecrire.retour-a-la-ligne-aux-bords`, `dictee.ecrire.retour-a-la-ligne-a-la-jonction`, `dictee.ecrire.caracteres-de-controle`, `dictee.rien-si-vide.*`.
- Droits : saisie sécurisée, `dictee.refuser-en-saisie-securisee.*` (chaque refus vérifie que rien n'est écrit) ; autorisation accessibilité retirée pendant que l'application tourne : hors périmètre (ontologie, « Autorisation »).
- Modification externe : frappe de l'utilisateur pendant l'écriture, `dictee.ecrire.frappe-pendant-l-ecriture` ; programme du clavier arrêté, `dictee.ecrire.programme-du-clavier-absent` ; échec ou absence de réponse de la frappe, `dictee.ecrire.echec-de-la-frappe`, `dictee.ecrire.frappe-sans-reponse` ; saisie sécurisée activée par une autre application, `dictee.refuser-en-saisie-securisee.tenue-par-une-autre-application`.

## Vérifications manuelles
Aucune par l'humain : la stratégie de test exclut toute vérification manuelle. Ce changement ne modifie pas l'interface : il ajoute un message au panneau d'écoute, « Le texte n'a pas pu être écrit. », mesuré avec les autres messages.
- [ ] Passe finale : le message « Le texte n'a pas pu être écrit. » est mesuré par l'accessibilité sur l'application construite, dans les six langues de l'interface, sur l'écran le plus petit du Mac de test : cadre du panneau d'écoute entièrement dans l'écran, message ni tronqué ni recouvert.
  - Passe finale du 07/12/2026 : mesure non jouée, au test de l'application finie (autorisation Accessibilité). Vérifié sans autorisation : le message existe dans les six langues de l'interface (de : « Der Text konnte nicht geschrieben werden. », en : « The text could not be written. », es : « No se ha podido escribir el texto. », fr : « Le texte n'a pas pu être écrit. », it : « Non è stato possibile scrivere il testo. », pt-BR : « Não foi possível escrever o texto. »).
- [ ] Passe finale : les tests des niveaux 3 et 4 de ce changement ont tourné par le lanceur de tests autorisé (`scripts/ci.sh --fonction`), leur résultat est relevé ici, et la mesure préalable de la saisie sécurisée est notée dans `tasks.md`.
  - Passe finale du 07/12/2026 : non jouée, au test de l'application finie (le lanceur de tests n'a pas encore les autorisations Accessibilité et Micro) ; la mesure préalable de la saisie sécurisée reste à relever.
- [ ] Passe finale : après les tests de niveau 3, le Mac de test a retrouvé sa disposition du clavier, son presse-papiers, aucune touche de modification tenue et aucune saisie sécurisée active.
  - Passe finale du 07/12/2026 : non jouée, au test de l'application finie (suit les tests de niveau 3, non joués).
