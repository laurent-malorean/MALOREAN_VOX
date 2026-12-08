# Sécurité — MALOREAN_VOX

État : écrite le 07/12/2026 avec le squelette. Règles de la boîte à outils : `doc/toolbox/developer/security/code-security.md`.

## Données sensibles et où elles vivent

- **Son du micro** : lu par le moteur de dictée de macOS, sur le Mac seulement ; jamais écrit sur disque ni envoyé (`dictee.son-reste-sur-le-mac`). Aucun accès réseau dans le code : `std::net` est refusé hors de l'infrastructure par `scripts/controle-graphe.sh`, et l'infrastructure n'en a pas l'usage.
- **Texte reconnu** : passe en mémoire du moteur à l'application, puis est tapé dans le champ actif ; jamais écrit sur disque, jamais dans le presse-papiers (`ecriture.sans-presse-papiers`), jamais dans un journal.
- **Frappes du clavier** : le programme `vox-clavier` écoute tout le clavier en écoute seule. Il ne transmet que les touches et modificateurs utiles à la reconnaissance du raccourci ; l'application n'en garde que l'état du tapotement en cours, jamais l'historique.
- **Saisie sécurisée** (mot de passe) : l'application refuse d'écrire (`ecriture.refusee-en-saisie-securisee`) ; macOS n'y transmet aucune frappe à l'écoute.
- **Réglages** : un fichier JSON local (bips, raccourci de dictée, micro, langue de dictée, et si l'autorisation accessibilité a déjà été accordée). Le lancement à l'ouverture de session n'y est pas : il est tenu par macOS (`SMAppService`). Aucune donnée personnelle.
- **Journaux** : aucun texte reconnu ni frappe dans les journaux.

## Acteurs et droits

- **Utilisateur du Mac** : accorde à l'application l'accès au micro, la reconnaissance vocale et l'accessibilité (écoute du clavier et frappe simulée). Les programmes Swift lancés par l'application héritent de ces droits ; ils n'en demandent aucun autre.
- **Application** : pas de droit d'administrateur, pas de réseau, pas d'écriture hors de son dossier de réglages.
- **Agents de développement** : lecture et écriture limitées au dossier du projet (`CLAUDE.md`), jamais de secret affiché ni commité.

## Frontières de confiance

- Messages des programmes Swift : une ligne JSON par message, lue par l'adaptateur Rust. Une ligne illisible ou trop longue est ignorée sans arrêter l'écoute ; la lecture d'une ligne est bornée en mémoire.
- Fichier des réglages : illisible, il est mis de côté sans être réécrit (`reglages.illisibles-mis-de-cote`).

- Commandes reçues par `vox-clavier` : un numéro d'écriture n'est accepté que s'il est un entier d'au moins 1 (ni décimal, ni booléen, ni chaîne) et plus grand que tous ceux déjà reçus par ce lancement ; un numéro déjà reçu n'est jamais exécuté une seconde fois. Un ordre d'arrêt illisible ou d'un numéro inconnu est ignoré (`ecriture.jamais-apres-expiration`).

## Actions irréversibles

- Écrire le texte dans l'application au premier plan : sans annulation (décision « Cadrage de la V1 »). Le texte n'est écrit que dans le champ actif, jamais en saisie sécurisée.
- Avant chaque morceau, `vox-clavier` relit, dans l'ordre : l'ordre d'arrêt, la saisie sécurisée, puis l'application au premier plan, identifiée par son processus (`ecriture.jamais-hors-de-la-destination`). Limite de macOS : la relecture et la frappe ne sont pas atomiques ; un morceau déjà posté peut arriver dans l'application qui vient de passer au premier plan.

## Coutures de test du programme livré

`vox-clavier` accepte deux arguments réservés aux tests de niveau 3, présents dans le programme livré (l'application ne les passe jamais) :
- `--test-frontmost-from <k>:other|unreadable` : à partir de la lecture `k` d'une écriture, l'application au premier plan lue est « un autre processus » ou « illisible » ;
- `--test-secure-input-from <k>:active|unreadable` : à partir de la lecture `k`, la saisie sécurisée lue est active ou illisible.

Elles ne peuvent que restreindre la frappe : « un autre processus » n'est jamais la destination, « illisible » arrête ou refuse l'écriture, et la saisie sécurisée forcée s'ajoute à la lecture réelle (active si l'une des deux l'est). Aucune lecture forcée ne permet une frappe que la lecture réelle refuserait. Une valeur mal formée fait quitter le programme (code 2) avant toute écoute (`crates/infrastructure/tests/clavier/coutures.rs`). Quelqu'un qui peut lancer `vox-clavier` avec ses propres arguments peut déjà lancer un programme qui frappe sans aucune garde : ces arguments n'ouvrent aucun droit.

Le paquet d'essai des tests du niveau 4 (`scripts/construire-app.sh --essais`, identifiant à part) contient deux moteurs d'essai absents du paquet livré (preuve : `scripts/tests/test-construire-app.sh`) : `vox-moteur-echec` et `vox-moteur-fixe`. Ce dernier fixe le texte de la variable `MALOREAN_VOX_ESSAI_MESSAGE_FIXE`, donnée par le test ; il n'ouvre ni micro ni fichier.

## Secrets

- Jeton GitHub du projet : `_SECRET/` (ignoré par Git), jamais affiché ni copié.
- Contrôle : `scripts/ci.sh` refuse un dossier privé suivi par Git (`_SECRET`, `CLAUDE.local.md`) et lance le détecteur de secrets `gitleaks` (`scripts/secrets.sh`), toujours avec `--redact` (la sortie montre fichier, règle et ligne, jamais le secret).
  - En local (hook de commit) : le contenu indexé, documentation comprise.
  - Sur GitHub Actions, où rien n'est indexé : les commits poussés. Push : `avant..après` ; nouvelle branche ou ancien état inconnu : les commits absents de la branche par défaut, à défaut tout l'historique ; pull request : `base..tête`. Le workflow récupère tout l'historique (un dépôt superficiel est refusé) et passe les SHA par des variables `VOX_GH_*`, qui doivent être des SHA de 40 caractères hexadécimaux. Un push n'est jamais annulé par un push suivant (groupe de concurrence propre à son commit).
  - Trois issues : propre, fuite (code dédié 2 de gitleaks), analyse impossible (outil absent, dépôt ou plage invalide, événement inconnu), qui est un échec. Les contrôles de git précèdent gitleaks, car celui-ci sort en 0 sur une plage invalide ou un dossier hors dépôt.
  - Preuves : `scripts/tests/test-secrets.sh` joue la vraie fonction dans des dépôts jetables, avec un jeton fabriqué à l'exécution.

## Risques acceptés

- **Application non signée** : décision « Cadrage de la V1 ». macOS demande d'accepter l'application au premier lancement, et une nouvelle version demande de réautoriser l'accessibilité (`accueil.nouvelle-version`).
- **Lanceur de tests** (Mac de développement seulement) : application locale autorisée une fois pour l'accessibilité, qui lance la commande reçue. Tout programme qui peut écrire dans le dossier du projet peut donc agir avec ce droit. Limité au Mac de développement, jamais livré ; retirer son autorisation dans Réglages Système l'annule. Accepté par l'agent le 07/12/2026, droit donné par l'utilisateur.
