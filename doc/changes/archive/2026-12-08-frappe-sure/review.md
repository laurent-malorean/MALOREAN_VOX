# Revue — frappe-sure

<!-- Le juge ajoute un passage à la fin à chaque évaluation. Le dernier verdict compte.
     La ligne « Verdict » contient exactement « Accepté » ou « À reprendre ».
     La ligne « Révision » cite le commit jugé (git rev-parse HEAD) : aucun fichier hors
     de doc/ ne doit changer après lui, sinon un nouveau passage est requis. -->

## Passage 1
Verdict : À reprendre
Révision : 2edb417eaaf832d7dc9d0cf20f8aed44404868ec

### Points
- [bloquant] `doc/changes/frappe-sure/tasks.md`, « Bilan » — Le contrôle `release` refuse la livraison avec 37 erreurs. 35 d'entre elles viennent de critères des exigences touchées (`dictee.ecrire.*` et `dictee.refuser-en-saisie-securisee.*`) qui manquent au bilan, par exemple `dictee.ecrire.caracteres`, `dictee.ecrire.presse-papiers-intact`, `dictee.refuser-en-saisie-securisee.mot-de-passe` et `.etat-illisible`. Le bilan ne cite que les critères nouveaux et une partie des non-régressions. — Attendu : chaque critère des quatre exigences touchées figure au bilan, avec son état et son test, puis `python3 tools/toolbox-checks/toolbox_checks.py release doc/changes/frappe-sure` passe sans erreur, hormis l'absence de verdict.
- [bloquant] `doc/changes/frappe-sure/proposal.md`, « Décision » ; `doc/ontology/ontology.md`, règles `ecriture.jamais-apres-expiration` et `ecriture.jamais-hors-de-la-destination` — Les deux nouvelles règles critiques sont appliquées hors du périmètre muté de la CI, qui ne couvre que `domain` et `application`. L'une passe par `crates/infrastructure/src/keyboard/link.rs` (barrière `WriteGate`, fin forcée), les deux passent par `vox-clavier.swift` (registre des commandes, relecture de la destination). La proposition ne le décide nulle part. Le plan technique ne fait que le signaler comme risque. Les changements `ecriture` et `dictee` ont été arrêtés pour le même manque, puis acceptés grâce à une décision écrite. — Attendu : une décision dans la proposition, sous la délégation de l'humain du 07/12/2026, qui désigne la preuve de chaque partie. Pour le Swift, ce sont les niveaux 3 et 4. Pour `link.rs`, la décision le met dans le périmètre muté ou dit pourquoi il reste dehors. Elle cite la mesure du juge ci-dessous et n'affaiblit aucun contrôle.
- [bloquant] `crates/infrastructure/src/keyboard/link.rs:351` (`KeyboardLink::end_unconfirmed`) — Un mutant survit sur la règle critique `ecriture.jamais-apres-expiration` : la garde `attached.generation == generation` remplacée par `true`. Aucun test ne vérifie que la fin forcée ne termine jamais un autre lancement que celui de l'écriture expirée. Si ce cas est impossible (`attach` rouvre toujours la barrière), la garde est une branche morte et ne peut être prouvée qu'en la retirant. — Attendu : soit un test qui fait échouer ce mutant, soit la garde retirée ou rendue sans ambiguïté, avec une note au bilan qui prouve l'impossibilité du cas.
- [mineur] `crates/infrastructure/src/keyboard/reader.rs:59` (`next_line` → `Some(None)`) — Ce mutant fait tourner la lecture sans fin, et il n'est détecté que par le délai dépassé (20 s). La stratégie de test ne compte pas un délai dépassé comme une détection. — Attendu : le noter au bilan comme survivant hors règle critique, ou ajouter un test borné qui le tue.
- [mineur] `doc/changes/frappe-sure/tasks.md`, ligne « dictee.arreter-une-ecriture-expiree.reponse-ancienne-ignoree » — La spécification place ce critère au niveau 2 « lien du clavier et cas d'usage ». Seul le lien le prouve, et le bilan l'écrit en doute. — Attendu : un test au niveau du cas d'usage, ou une note dans la spécification qui ramène le critère au lien seul, avec son motif.
- [mineur] `doc/changes/frappe-sure/tasks.md`, « Couverture et mutation » et « Rapport de cohérence » — Deux puces sont collées (« rien à muter.- Barrière »). Le point « [à suivre] La branche n'a pas encore les derniers commits de `main` » est périmé : `main` est fusionnée en `2edb417`. — Attendu : séparer les puces et marquer ce point comme résolu.
- [mineur] `doc/changes/frappe-sure/tasks.md`, « Preuve du rouge » — `dictee.ecrire-vers-la-destination.avant-quitter` et le cas à 31 s de `.reponse-tardive` n'ont jamais été vus rouges. Le bilan le justifie (leur contenu est vrai dans l'ancien comportement), donc ce n'est pas bloquant. Ils ne prouvent qu'une non-régression. — Attendu : rien de plus que la mention actuelle ; à garder en tête si on les cite comme preuve d'une règle.

### Vérifications faites par le juge
- Barrière et état : `git status` propre. La branche contient `main` (`c832553`, ancêtre de `2edb417`). L'extraction `toolbox_checks.py extract` est OK.
- Couverture mesurée par le juge (`cargo llvm-cov nextest --branch`, mêmes options que `scripts/ci.sh`), 1 269 tests verts :
  - branche : code métier lignes 99,6 % (1878/1886), branches 98,8 % (247/250) ; reste lignes 96,6 % (3708/3838), branches 85,2 % (305/358) ;
  - `main` (`c832553`, mesurée dans un dossier de travail détaché, retiré ensuite) : code métier 99,6 % (1875/1883), branches 98,8 % (247/250) ; reste lignes 96,5 % (3546/3676), branches 84,7 % (276/326) ;
  - aucun recul ; seuils tenus.
  - `link.rs` : lignes 99,5 %, branches 45/50. `reader.rs` et `swift_text_writer.rs` : 100 %.
- Mutation mesurée par le juge, hors du périmètre de la CI, sur `link.rs`, `swift_text_writer.rs` et `reader.rs` (`cargo mutants --package infrastructure`, `--cap-lints true --test-tool nextest`). Sur 64 mutants : 49 détectés, 13 non viables, 1 survivant, 1 délai dépassé, soit 96 % (49/51). La passe de référence est verte.
- Code métier : les seuls ajouts sont `Effect::StopExpiredWrite`, `WriteOutcome::Interrupted`, `Notice::WriteInterrupted` et `STOP_CONFIRM_TIMEOUT`. Le bilan donne 0 survivant pour la mutation du diff. Le juge ne l'a pas rejouée.
- `vox-clavier.swift` :
  - registre `CommandLedger` : chaque vérification et son action se font sous un seul verrou, et la réponse est écrite sous ce verrou. Une commande arrêtée en file répond `stopped`, puis `begin` refuse de la lancer. La commande en cours répond une seule fois, par `finish` ;
  - verrous : aucun verrou n'est tenu pendant `DispatchQueue.main.sync` ni pendant la frappe d'un morceau. L'ordre des verrous (registre puis sortie) est unique, donc pas d'interblocage avec l'écoute du fil principal ;
  - gardes avant chaque morceau, dans cet ordre : arrêt, saisie sécurisée, premier plan, ce qui est conforme au plan. Au début : saisie sécurisée puis destination ;
  - coutures `--test-*` : elles ne peuvent que restreindre (« autre » n'est jamais la destination, la saisie sécurisée forcée renvoie toujours un refus). La production lance seulement `tag_arguments()`. Les numéros booléens et décimaux sont refusés.
- `WriteGate` : trois états explicites, et toutes les transitions se font sous le verrou unique. Les rappels `done` et la fin forcée sont appelés hors du verrou. Une écriture expirée n'est jamais retenue ni renvoyée. Une confirmation tardive après la fin forcée est ignorée (test `programme-muet`).
- Moteur d'essai `vox-moteur-fixe` : il n'est copié que par `--essais`. `scripts/tests/test-construire-app.sh` vérifie qu'il est absent du paquet livré et absent après reconstruction.
- Une seule autorité par règle : l'expiration n'est décidée que par `Dictation::tick`. Le message de l'écriture interrompue n'est décidé que par `Dictation::after_writing`. La présentation ne fait que traduire.
- Avertissements « rouge non prouvé » lus un par un. Pour ce changement, chaque rouge est décrit au bilan avec son message d'échec (étapes 1 à 7), ou le test est déclaré vert dès l'écriture, avec son motif. Les autres avertissements portent sur des critères de changements antérieurs.

## Passage 2
Verdict : Accepté
Révision : 79754732e0725ae7eb77f623d39e9926a3cb3908

### Points
- [mineur] `crates/application/tests/dicter/fakes.rs:365` — Le commentaire « Répond `outcome` aux écritures en cours. » de `FakeWriter::answer` se trouve maintenant au-dessus de `answer_oldest`, qui porte ainsi deux descriptions, tandis que `answer` n'en a plus. — Attendu : remettre ce commentaire au-dessus de `answer`, au prochain passage dans ce fichier.

### Points du passage 1
- Bilan incomplet : résolu. Chaque critère de `dictee.ecrire` et de `dictee.refuser-en-saisie-securisee` figure au bilan. Une fois ce verdict écrit, `toolbox_checks.py release doc/changes/frappe-sure` ne rend plus d'erreur (voir ci-dessous).
- Règles critiques hors du périmètre muté : résolu. La décision est écrite dans la proposition, sous la délégation de l'humain du 07/12/2026. Elle désigne une preuve pour chaque partie : la mutation du code métier pour le moment de l'expiration ; les tests de niveau 2 et une mutation ciblée pour le lien ; les niveaux 3 et 4 pour le programme Swift. Le périmètre muté de la CI ne change pas, et aucun contrôle n'est affaibli.
- Garde survivante de la fin forcée : résolu. J'ai vérifié que la garde était bien morte :
  - la barrière ne passe à l'état d'arrêt (`Stopping`) que dans `stop_expired`, et seulement pour le lancement attaché ;
  - `attach` est le seul endroit qui attache un lancement, et il rouvre toujours la barrière ;
  - `detach`, `fail_generation` et la fin forcée ne font que détacher, et rien d'autre n'écrit `input` ;
  - pendant l'arrêt, le lancement attaché est donc celui de l'écriture expirée, ou aucun. Le comportement ne change pas ; le commentaire à cet endroit (`link.rs`) donne la preuve.
- Mutant de lecture sans fin dans `reader.rs` : résolu (voir la mutation ci-dessous).
- Réponse ancienne ignorée au niveau du cas d'usage : résolu. Le test de `expiree.rs` joue les quatre issues et vérifie que la dictée reste en écriture, sans message, avec la même échéance. Il vérifie ensuite que la fin de « Merci. » finit bien la dictée. Il est vert dès l'écriture, et le bilan note le rouge vu en neutralisant la garde de session dans le domaine.
- Puces collées et mention périmée du bilan : résolu.

### Vérifications faites par le juge
- Barrière et état :
  - `git status` est propre ;
  - la branche contient `main` (`c832553`) ;
  - les tests ont été commités seuls (`27a213b`) avant le remaniement du lien (`ed23022`).
- Mutation ciblée rejouée par le juge **sans** `--max-fail`, avec `TMPDIR` dans `tmp/` du dépôt principal, sur `link.rs`, `reader.rs` et `swift_text_writer.rs` :
  - 61 mutants : 47 détectés, 13 non viables, 0 survivant, 1 délai dépassé ;
  - le délai dépassé est `next_line` → `Some(None)`. Son journal montre de vrais échecs de tests bornés (`ecrivain.rs`, échecs à 2 s), puis le dépassement du délai : nextest attend des tests qui lisent sans fin. C'est donc une détection réelle, pas un test instable ;
  - `--max-fail=1:immediate` ne fait qu'arrêter la suite au premier échec : un mutant que tous les tests laissent passer ne peut pas être compté détecté. Son seul risque serait un test instable qui échoue, or la passe de référence est verte, et la passe complète du juge donne le même résultat que celle du développeur (48 détectés sur 61, dont ce délai) ;
  - aucun survivant sur une règle critique.
- Couverture rejouée par le juge, 1 272 tests verts : code métier lignes 99,6 % (1878/1886), branches 98,8 % (247/250) ; reste lignes 96,6 % (3707/3837), branches 85,5 % (306/358). Sur `main`, au passage 1 : 99,6 % et 98,8 % ; 96,5 % et 84,7 %. Aucun recul.
- Code métier : aucun fichier du domaine ni des cas d'usage n'a changé depuis le passage 1 (tests seulement). La mutation du code métier n'est pas à rejouer.

## Passage 3
Verdict : Accepté
Révision : 1e537c30f5c4867a465d2cbc8d8c74689da9155d

### Points
- Aucun.

### Vérifications faites par le juge
- `git diff af4c896..1e537c3` ne touche qu'un fichier, `crates/application/tests/dicter/fakes.rs`. Il remet le commentaire de `FakeWriter::answer` sur sa fonction : le point mineur du passage 2 est résolu.
- Aucun code de production ni aucun test ne change de comportement. Les mesures du passage 2 restent valables : couverture et mutation ne sont pas rejouées.
- `git status` est propre, et la branche contient toujours `main` (`c832553`).
