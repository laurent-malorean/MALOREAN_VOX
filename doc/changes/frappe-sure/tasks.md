# Tâches — frappe-sure

Découpage du plan technique, en sept étapes. Ce passage du développeur couvre les étapes 1 à 3 (domaine, cas d'usage, texte du message) et le report des écarts d'ontologie ; les étapes 4 à 7 sont confiées à des passages suivants.

## Tâches
- [x] Ontologie mise à jour (écarts listés en fin de plan technique : colonne « Code », « Appliquée où », comportements de l'Écriture, états de l'arrêt d'une écriture expirée)
- [x] Spécification mise à jour (faite par la QA avant le développeur ; seules les lignes « Test » / « Couverture » sont régénérées par le contrôle de commit)

### Étape 1 — Domaine : issue « interrompue » et ordre d'arrêt à l'expiration
- [x] dictee.ecrire-vers-la-destination.message (niveau 1) : rouge → vert → nettoyage
- [x] dictee.ecrire-vers-la-destination.apres-arret-du-moteur (niveau 1) : rouge → vert → nettoyage
- [x] dictee.arreter-une-ecriture-expiree.ordre-d-arret (niveau 1, partie domaine) : rouge → vert → nettoyage

### Étape 2 — Cas d'usage : application de l'effet par `Dictate`
- [x] dictee.arreter-une-ecriture-expiree.ordre-d-arret (niveau 2) : rouge → vert → nettoyage
- [x] dictee.arreter-une-ecriture-expiree.reponse-avant-expiration (niveau 2, partie cas d'usage) : rouge → vert → nettoyage
- [x] dictee.ecrire-vers-la-destination.reponse-tardive (niveau 2) : rouge → vert → nettoyage
- [x] dictee.ecrire-vers-la-destination.message (niveau 2) : rouge → vert → nettoyage
- [x] dictee.ecrire-vers-la-destination.apres-arret-du-moteur (niveau 2) : rouge → vert → nettoyage
- [x] dictee.ecrire-vers-la-destination.avant-quitter (niveau 2) : rouge → vert → nettoyage
- [x] Non-régression : dictee.ecrire.frappe-sans-reponse, dictee.ecrire.echec-de-la-frappe

### Étape 3 — Présentation : texte du message
- [x] dictee.ecrire-vers-la-destination.six-langues (niveau 2) : rouge → vert → nettoyage
- [x] dictee.ecrire-vers-la-destination.message-dans-le-panneau (niveau 3) : test écrit, joué sur le Mac de développement (harnais AppKit, `--ignored`)

### Étape 4 — Contrat et lecture des réponses (passage suivant)
- [ ] dictee.arreter-une-ecriture-expiree.reponse-illisible (niveau 2, avec l'étape 5)

### Étape 5 — Lien du clavier : barrière, retenue, fin forcée (passage suivant)
- [ ] dictee.arreter-une-ecriture-expiree.nouvelle-ecriture-attend (niveau 2)
- [ ] dictee.arreter-une-ecriture-expiree.programme-muet (niveau 2)
- [ ] dictee.arreter-une-ecriture-expiree.reponse-ancienne-ignoree (niveau 2)
- [ ] dictee.arreter-une-ecriture-expiree.confirmation-en-double (niveau 2)
- [ ] dictee.arreter-une-ecriture-expiree.reponse-avant-expiration (niveau 2, partie lien)
- [ ] dictee.arreter-une-ecriture-expiree.relance-epuisee (niveau 2)
- [ ] dictee.arreter-une-ecriture-expiree.deja-finie (niveau 2, partie lien)

### Étape 6 — `vox-clavier` : registre des commandes, destination, gardes, coutures de test (passage suivant)
- [ ] dictee.arreter-une-ecriture-expiree.pas-commencee (niveau 3)
- [ ] dictee.arreter-une-ecriture-expiree.en-cours (niveau 3)
- [ ] dictee.arreter-une-ecriture-expiree.deja-finie (niveau 3)
- [ ] dictee.arreter-une-ecriture-expiree.numero-deja-recu (niveau 3)
- [ ] dictee.arreter-une-ecriture-expiree.ordre-d-arret-illisible (niveau 3)
- [ ] dictee.arreter-une-ecriture-expiree.numero-apres-relance (niveau 3)
- [ ] dictee.arreter-une-ecriture-expiree.fermeture-de-l-application (niveau 3)
- [ ] dictee.arreter-une-ecriture-expiree.ecoute-intacte (niveau 3)
- [ ] dictee.ecrire-vers-la-destination.sans-changement (niveau 3)
- [ ] dictee.ecrire-vers-la-destination.illisible-au-debut (niveau 3)
- [ ] dictee.ecrire-vers-la-destination.illisible-pendant-l-ecriture (niveau 3)
- [ ] dictee.ecrire-vers-la-destination.changement-avant-le-premier-morceau (niveau 3)
- [ ] dictee.ecrire-vers-la-destination.limite-d-un-morceau (niveau 3)
- [ ] dictee.ecrire-vers-la-destination.interruption-sans-emoji-coupe (niveau 3)
- [ ] dictee.ecrire-vers-la-destination.meme-nom-autre-processus (niveau 3)
- [ ] dictee.ecrire-vers-la-destination.destination-fermee (niveau 3)
- [ ] dictee.ecrire-vers-la-destination.nouvelle-destination-a-chaque-ecriture (niveau 3)
- [ ] dictee.ecrire-vers-la-destination.changement-de-champ (niveau 3)
- [ ] dictee.refuser-en-saisie-securisee.apparue-pendant-la-frappe (niveau 3)
- [ ] dictee.refuser-en-saisie-securisee.illisible-pendant-la-frappe (niveau 3)
- [ ] dictee.refuser-en-saisie-securisee.avant-le-changement-d-application (niveau 3)
- [ ] dictee.ecrire.programme-du-clavier-termine-pendant-la-frappe (niveau 3)
- [ ] Non-régression : critères de niveau 3 de dictee.ecrire (frappe par morceaux, presse-papiers, émoji à cheval, disposition du clavier)

### Étape 7 — Bout en bout et mesures (passage suivant)
- [ ] dictee.ecrire-vers-la-destination.changement-d-application (niveau 4)
- [ ] dictee.ecrire-vers-la-destination.pas-de-reprise (niveau 4)
- [ ] dictee.ecrire-vers-la-destination.panneau-sans-fausse-interruption (niveau 4)
- [ ] Non-régression : dictee.ecrire.autre-application (niveau 4)
- [ ] Quantités reçues par B et A2 copiées dans `test-plan.md`
- [ ] `doc/architecture.md` et `doc/security.md` mis à jour

- [ ] Suite complète, couverture, mutation au-dessus des seuils

## Bilan

Passage du développeur sur les étapes 1 à 3 (commit `7f97d02`). Les étapes 4 à 7 restent à faire.

| Exigence / critère / règle | État | Prouvé par |
|---|---|---|
| dictee.ecrire-vers-la-destination.message | ✅ fait | domaine `crates/domain/tests/ecriture/resultat.rs` (`an_interrupted_writing_shows_its_message_for_three_seconds_then_a_new_dictation_writes_only_its_text`) ; cas d'usage `crates/application/tests/dicter/interrompue.rs` (`an_interrupted_writing_is_tried_once_shows_its_message_for_three_seconds_and_a_new_dictation_writes_its_own_text`) |
| dictee.ecrire-vers-la-destination.apres-arret-du-moteur | ✅ fait | domaine `resultat.rs` (`an_interrupted_writing_replaces_the_message_of_the_engine_stop`) ; cas d'usage `interrompue.rs` (`an_interrupted_writing_after_the_engine_stop_shows_only_its_own_message`) |
| dictee.ecrire-vers-la-destination.reponse-tardive | ✅ fait | `interrompue.rs` (réponse à 29,9 s ; réponse à 31 s ignorée) |
| dictee.ecrire-vers-la-destination.avant-quitter | ✅ fait | `interrompue.rs` (`an_interrupted_writing_before_quit_is_tried_once_then_the_application_quits_once_without_message`) |
| dictee.ecrire-vers-la-destination.six-langues | ✅ fait | `crates/macos/tests/presentation/textes.rs` (`the_interrupted_writing_message_is_that_of_the_specification_in_the_six_languages`) |
| dictee.ecrire-vers-la-destination.message-dans-le-panneau | ✅ fait (niveau 3, joué sur le Mac de développement, hors lanceur) | `crates/macos/tests/appkit/niveau3.rs` (`the_interrupted_writing_message_fits_whole_in_the_panel_and_the_screen_in_every_language`) |
| dictee.arreter-une-ecriture-expiree.ordre-d-arret | ✅ fait | domaine `resultat.rs` (`the_stop_order_of_an_expired_writing_is_given_once_at_thirty_seconds_and_not_before`) ; cas d'usage `crates/application/tests/dicter/expiree.rs` (faux écrivain qui relève l'heure : `[30000]`, rien à 29,9 s, une seule fois, confirmation sans effet) |
| dictee.arreter-une-ecriture-expiree.reponse-avant-expiration | ⚠ partie cas d'usage faite ; partie lien à l'étape 5 | domaine `resultat.rs` et cas d'usage `expiree.rs` (quatre réponses à 29,9 s, aucun ordre d'arrêt jusqu'à 40 s, écriture suivante aussitôt remise) |
| dictee.ecrire.frappe-sans-reponse (non-régression) | ✅ fait | `crates/application/tests/dicter/ecrire.rs` inchangé et vert ; domaine `resultat.rs` adapté : l'ordre d'arrêt précède le message |
| dictee.ecrire.echec-de-la-frappe (non-régression) | ✅ fait | `ecrire.rs` et `resultat.rs`, inchangés et verts |
| règle dictee.une-seule-a-la-fois, dictee.tout-arret-ecrit (propriétés) | ✅ fait | `crates/domain/tests/dictee/proprietes.rs` : l'issue « interrompue » ajoutée aux entrées ; l'ordre d'arrêt n'est émis que depuis une écriture en attente, qui n'est plus attendue ensuite |
| Tous les autres critères de `dictee.arreter-une-ecriture-expiree`, `dictee.ecrire-vers-la-destination` (niveaux 3 et 4), `dictee.refuser-en-saisie-securisee.*-pendant-la-frappe`, `.avant-le-changement-d-application`, `dictee.ecrire.programme-du-clavier-termine-pendant-la-frappe` | ❌ non fait | étapes 4 à 7, passages suivants |

## Preuve du rouge (par critère)

Le contrôle de commit (`scripts/ci.sh`, hook git) joue les tests : un test rouge ne peut pas être commité sans contourner un contrôle. Comme pour les changements précédents, tests et code sont dans le même commit (`7f97d02`) ; l'avertissement « test apparu dans le même commit que du code » n'est pas levé. Le rouge a été vu avant le code, hors commit :
- Domaine : `WriteOutcome::Interrupted`, `Notice::WriteInterrupted`, `Effect::StopExpiredWrite` et `STOP_CONFIRM_TIMEOUT` ajoutés d'abord seuls, l'issue « interrompue » rendant encore le message d'échec, sans ordre d'arrêt. Échecs vus :
  - `message` : `left: [Show(Notice(WriteFailed)), Icon(Idle)]  right: [Show(Notice(WriteInterrupted)), Icon(Idle)]` ;
  - `apres-arret-du-moteur` : même écart ;
  - `ordre-d-arret` : `left: [Show(Notice(WriteFailed)), Icon(Idle)]  right: [StopExpiredWrite, Show(Notice(WriteFailed)), Icon(Idle)]` ; idem pour le test adapté de `frappe-sans-reponse` et, dans `quitter.rs`, l'écriture avant « Quitter » sans réponse : `left: []  right: [StopExpiredWrite]`.
  - `reponse-avant-expiration` passait déjà (aucun ordre d'arrêt n'existait) : non-régression.
- Cas d'usage : `Effect::StopExpiredWrite` d'abord ignoré par `Dictate::apply`, puis le message de l'issue « interrompue » neutralisé dans le domaine. Échecs vus : `ordre-d-arret` : `left: []  right: [30000]` ; `message`, `reponse-tardive` (29,9 s), `apres-arret-du-moteur` : `left: Notice(WriteFailed)  right: Notice(WriteInterrupted)`. Passaient aussi avec l'ancien comportement (leur contenu est vrai dans les deux) : `avant-quitter` (« Quitter » ne dépend pas de l'issue), `reponse-tardive` (31 s), `reponse-avant-expiration`.
- Présentation : `TextKey::WriteInterrupted` ajouté sans traduction : `texte « message-ecriture-interrompue » absent du catalogue fr` (et les cinq autres langues).
- Niveau 3 : le test passait même avec un texte de 300 caractères (défaut du contrôle partagé `assert_fits`, voir les écarts). Après correction, texte de 300 caractères : `de message de l'écriture interrompue : 80 pt de texte pour 36 pt de place (plus de deux lignes)` ; vert avec les six vrais textes, et les autres tests du niveau 3 du panneau restent verts.

## Couverture et mutation
- Barrière `scripts/ci.sh` verte : code métier lignes 99,6 % (1878/1886), branches 98,4 % (246/250) ; reste lignes 96,5 % (3437/3563), branches 84,9 % (248/292) (seuils 90 % et 80 %).
- Mutation du diff du code métier (`cargo mutants --in-diff`, domaine et cas d'usage, mêmes options que `scripts/ci.sh --livraison`) : 4 mutants, 3 détectés, 1 non viable, 0 survivant (100 %).

## Rapport de cohérence
- Écarts trouvés :
  - [défaut, corrigé] Le contrôle « deux lignes au plus » du niveau 3 du panneau (`assert_fits`, `crates/macos/tests/appkit/niveau3.rs`) mesurait le texte avec la limite de deux lignes du champ : la cellule coupe à deux lignes, donc aucun texte trop long n'était jamais vu. Mesure faite sans la limite, puis limite remise. Même cause dans `needed_height` de `crates/macos/tests/appkit/reglages.rs` (zones de message des Réglages, test de la barrière) : avant correction, des textes quatre fois plus longs passaient ; après, `ShortcutTypesText sous Shortcut en de : 56 pt` échoue comme attendu, et les vrais textes restent verts. Corrigé de la même façon (commit séparé). Capitalisation : niveau « test de régression vu échouer », non gardé comme test à part (le contrôle corrigé est lui-même le test) ; cause générale à remonter : mesurer un `NSTextField` à nombre de lignes limité par `cellSizeForBounds` ne voit jamais un dépassement.
  - [évolution voulue, temporaire] `SwiftTextWriter::stop_expired` est sans effet tant que les étapes 4 et 5 ne sont pas faites : le comportement réel reste celui d'avant le changement (la frappe expirée continue). Aucun critère des étapes 4 à 7 n'est commencé.
  - [évolution voulue] Ontologie : écarts listés par le plan technique reportés (colonne « Code », « Appliquée où », ligne « Écriture » des comportements, états de l'arrêt d'une écriture expirée), à la demande de la session principale.
  - [doute] Le critère `message-dans-le-panneau` est joué hors du lanceur de tests (harnais AppKit `--ignored`), sur le Mac de développement : il ne demande aucune autorisation ; à rejouer par `scripts/ci.sh --fonction`.
- Décisions à valider : aucune nouvelle. Point ouvert du plan (relances épuisées) tranché par la session principale : on garde le critère, sans prévenance de l'écoute du clavier.
