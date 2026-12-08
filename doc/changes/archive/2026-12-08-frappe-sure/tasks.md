# Tâches — frappe-sure

Découpage du plan technique, en sept étapes. Premier passage du développeur : étapes 1 à 3 (domaine, cas d'usage, texte du message) et report des écarts d'ontologie. Deuxième passage : étapes 4 et 5 (contrat, lecture des réponses, lien du clavier). Troisième passage : étape 6 (`vox-clavier`). Quatrième passage : étape 7 (bout en bout, mesures, documentation, fin de fonction).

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

### Étape 4 — Contrat et lecture des réponses
- [x] dictee.arreter-une-ecriture-expiree.reponse-illisible (niveau 2, avec l'étape 5) : rouge → vert → nettoyage

### Étape 5 — Lien du clavier : barrière, retenue, fin forcée
- [x] dictee.arreter-une-ecriture-expiree.nouvelle-ecriture-attend (niveau 2) : rouge → vert → nettoyage
- [x] dictee.arreter-une-ecriture-expiree.programme-muet (niveau 2) : rouge → vert → nettoyage
- [x] dictee.arreter-une-ecriture-expiree.reponse-ancienne-ignoree (niveau 2) : rouge → vert → nettoyage
- [x] dictee.arreter-une-ecriture-expiree.confirmation-en-double (niveau 2) : rouge → vert → nettoyage
- [x] dictee.arreter-une-ecriture-expiree.reponse-avant-expiration (niveau 2, partie lien) : non-régression (vert dès l'écriture)
- [x] dictee.arreter-une-ecriture-expiree.relance-epuisee (niveau 2) : rouge → vert → nettoyage
- [x] dictee.arreter-une-ecriture-expiree.deja-finie (niveau 2, partie lien) : rouge → vert → nettoyage

### Étape 6 — `vox-clavier` : registre des commandes, destination, gardes, coutures de test (troisième passage)
- [x] dictee.arreter-une-ecriture-expiree.pas-commencee (niveau 3)
- [x] dictee.arreter-une-ecriture-expiree.en-cours (niveau 3)
- [x] dictee.arreter-une-ecriture-expiree.deja-finie (niveau 3)
- [x] dictee.arreter-une-ecriture-expiree.numero-deja-recu (niveau 3)
- [x] dictee.arreter-une-ecriture-expiree.ordre-d-arret-illisible (niveau 3)
- [x] dictee.arreter-une-ecriture-expiree.numero-apres-relance (niveau 3)
- [x] dictee.arreter-une-ecriture-expiree.fermeture-de-l-application (niveau 3)
- [x] dictee.arreter-une-ecriture-expiree.ecoute-intacte (niveau 3)
- [x] dictee.ecrire-vers-la-destination.sans-changement (niveau 3)
- [x] dictee.ecrire-vers-la-destination.illisible-au-debut (niveau 3)
- [x] dictee.ecrire-vers-la-destination.illisible-pendant-l-ecriture (niveau 3)
- [x] dictee.ecrire-vers-la-destination.changement-avant-le-premier-morceau (niveau 3)
- [x] dictee.ecrire-vers-la-destination.limite-d-un-morceau (niveau 3)
- [x] dictee.ecrire-vers-la-destination.interruption-sans-emoji-coupe (niveau 3)
- [x] dictee.ecrire-vers-la-destination.meme-nom-autre-processus (niveau 3)
- [x] dictee.ecrire-vers-la-destination.destination-fermee (niveau 3)
- [x] dictee.ecrire-vers-la-destination.nouvelle-destination-a-chaque-ecriture (niveau 3)
- [x] dictee.ecrire-vers-la-destination.changement-de-champ (niveau 3)
- [x] dictee.refuser-en-saisie-securisee.apparue-pendant-la-frappe (niveau 3)
- [x] dictee.refuser-en-saisie-securisee.illisible-pendant-la-frappe (niveau 3)
- [x] dictee.refuser-en-saisie-securisee.avant-le-changement-d-application (niveau 3)
- [x] dictee.ecrire.programme-du-clavier-termine-pendant-la-frappe (niveau 3)
- [x] Non-régression : critères de niveau 3 de dictee.ecrire (frappe par morceaux, presse-papiers, émoji à cheval, disposition du clavier)

### Étape 7 — Bout en bout et mesures (quatrième passage)
- [x] dictee.ecrire-vers-la-destination.changement-d-application (niveau 4)
- [x] dictee.ecrire-vers-la-destination.pas-de-reprise (niveau 4)
- [x] dictee.ecrire-vers-la-destination.panneau-sans-fausse-interruption (niveau 4)
- [x] Non-régression : dictee.ecrire.autre-application (niveau 4)
- [x] Quantités reçues par B et A2 copiées dans `test-plan.md`
- [x] `doc/architecture.md` et `doc/security.md` mis à jour

- [x] Suite complète, couverture, mutation au-dessus des seuils

### Reprise après le juge (passage 1)
- [x] Bilan complété : chaque critère des exigences touchées (`dictee.ecrire`, `dictee.refuser-en-saisie-securisee`), avec son test et son état
- [x] Décision écrite dans la proposition : preuve des règles critiques hors du périmètre muté
- [x] Garde morte de la fin forcée retirée (`link.rs`), preuve de l'impossibilité au bilan
- [x] Lecture des lignes bornée dans le temps (`reader.rs`) : le mutant tué seulement par délai dépassé l'est par un vrai test
- [x] dictee.arreter-une-ecriture-expiree.reponse-ancienne-ignoree (niveau 2, partie cas d'usage)
- [x] Mutation ciblée de `link.rs`, `reader.rs`, `swift_text_writer.rs` : 0 survivant

## Bilan

Passage du développeur sur les étapes 1 à 3 (commit `7f97d02`), puis sur les étapes 4 et 5 (commit `ab88edb`), puis sur l'étape 6 (tests `686f880`, code `664af92`), puis sur l'étape 7 (tests `149bd83` ; aucun code de production : le comportement est celui de l'étape 6).

| Exigence / critère / règle | État | Prouvé par |
|---|---|---|
| dictee.ecrire-vers-la-destination.message | ✅ fait | domaine `crates/domain/tests/ecriture/resultat.rs` (`an_interrupted_writing_shows_its_message_for_three_seconds_then_a_new_dictation_writes_only_its_text`) ; cas d'usage `crates/application/tests/dicter/interrompue.rs` (`an_interrupted_writing_is_tried_once_shows_its_message_for_three_seconds_and_a_new_dictation_writes_its_own_text`) |
| dictee.ecrire-vers-la-destination.apres-arret-du-moteur | ✅ fait | domaine `resultat.rs` (`an_interrupted_writing_replaces_the_message_of_the_engine_stop`) ; cas d'usage `interrompue.rs` (`an_interrupted_writing_after_the_engine_stop_shows_only_its_own_message`) |
| dictee.ecrire-vers-la-destination.reponse-tardive | ✅ fait | `interrompue.rs` (réponse à 29,9 s ; réponse à 31 s ignorée) |
| dictee.ecrire-vers-la-destination.avant-quitter | ✅ fait | `interrompue.rs` (`an_interrupted_writing_before_quit_is_tried_once_then_the_application_quits_once_without_message`) |
| dictee.ecrire-vers-la-destination.six-langues | ✅ fait | `crates/macos/tests/presentation/textes.rs` (`the_interrupted_writing_message_is_that_of_the_specification_in_the_six_languages`) |
| dictee.ecrire-vers-la-destination.message-dans-le-panneau | ✅ fait (niveau 3, joué sur le Mac de développement, hors lanceur) | `crates/macos/tests/appkit/niveau3.rs` (`the_interrupted_writing_message_fits_whole_in_the_panel_and_the_screen_in_every_language`) |
| dictee.arreter-une-ecriture-expiree.ordre-d-arret | ✅ fait | domaine `resultat.rs` (`the_stop_order_of_an_expired_writing_is_given_once_at_thirty_seconds_and_not_before`) ; cas d'usage `crates/application/tests/dicter/expiree.rs` (faux écrivain qui relève l'heure : `[30000]`, rien à 29,9 s, une seule fois, confirmation sans effet) |
| dictee.arreter-une-ecriture-expiree.reponse-avant-expiration | ✅ fait | domaine `resultat.rs` et cas d'usage `expiree.rs` (quatre réponses à 29,9 s, aucun ordre d'arrêt jusqu'à 40 s, écriture suivante aussitôt remise) ; lien `crates/infrastructure/tests/clavier/arret.rs` (`a_writing_that_answered_before_thirty_seconds_gets_no_stop_order_and_the_next_one_leaves_at_once` : quatre réponses, aucun ordre `stop`, « Merci. » part aussitôt) |
| dictee.ecrire.caracteres (non-régression) | ✅ inchangé, vert | crates/infrastructure/tests/mac/ecriture.rs (niveau 3) ; verts par le lanceur au passage de fin de fonction du 08/12/2026 (137 sur 137) |
| dictee.ecrire.presse-papiers-intact (non-régression) | ✅ inchangé, vert | crates/infrastructure/tests/mac/ecriture.rs (niveau 3) ; verts par le lanceur au passage de fin de fonction du 08/12/2026 (137 sur 137) |
| dictee.ecrire.presse-papiers-temoin (non-régression) | ✅ inchangé, vert | crates/infrastructure/tests/mac/ecriture.rs (niveau 3) ; verts par le lanceur au passage de fin de fonction du 08/12/2026 (137 sur 137) |
| dictee.ecrire.sans-champ-qui-a-le-focus (non-régression) | ✅ inchangé, vert | crates/infrastructure/tests/mac/ecriture.rs (niveau 3) ; verts par le lanceur au passage de fin de fonction du 08/12/2026 (137 sur 137) |
| dictee.ecrire.espace-finale (non-régression) | ✅ inchangé, vert | crates/application/tests/dicter/ecrire.rs, crates/domain/tests/ecriture/arret.rs, crates/infrastructure/tests/mac/ecriture.rs (niveaux 2 et 3) ; niveaux 1 et 2 verts à la barrière ; verts par le lanceur au passage de fin de fonction du 08/12/2026 (137 sur 137) |
| dictee.ecrire.sans-espace-au-debut (non-régression) | ✅ inchangé, vert | crates/application/tests/dicter/ecrire.rs, crates/domain/tests/ecriture/texte_a_ecrire.rs (niveaux 1 et 2) ; niveaux 1 et 2 verts à la barrière |
| dictee.ecrire.espace-finale-deja-la (non-régression) | ✅ inchangé, vert | crates/application/tests/dicter/ecrire.rs, crates/domain/tests/ecriture/texte_a_ecrire.rs (niveaux 1 et 2) ; niveaux 1 et 2 verts à la barrière |
| dictee.ecrire.selection-remplacee (non-régression) | ✅ inchangé, vert | crates/infrastructure/tests/mac/ecriture.rs (niveau 3) ; verts par le lanceur au passage de fin de fonction du 08/12/2026 (137 sur 137) |
| dictee.ecrire.long (non-régression) | ✅ inchangé, vert | crates/infrastructure/tests/mac/ecriture.rs (niveau 3) ; verts par le lanceur au passage de fin de fonction du 08/12/2026 (137 sur 137) |
| dictee.ecrire.frappe-pendant-l-ecriture (non-régression) | ✅ inchangé, vert | crates/infrastructure/tests/mac/ecriture.rs (niveau 3) ; verts par le lanceur au passage de fin de fonction du 08/12/2026 (137 sur 137) |
| dictee.ecrire.rien-garde (non-régression) | ✅ inchangé, vert | crates/infrastructure/tests/mac/bout_en_bout.rs (niveau 3) ; verts par le lanceur au passage de fin de fonction du 08/12/2026 (137 sur 137) |
| dictee.ecrire.retour-a-la-ligne (non-régression) | ✅ inchangé, vert | crates/application/tests/dicter/ecrire.rs, crates/domain/tests/ecriture/texte_a_ecrire.rs, crates/infrastructure/tests/mac/ecriture.rs (niveaux 1, 2 et 3) ; niveaux 1 et 2 verts à la barrière ; verts par le lanceur au passage de fin de fonction du 08/12/2026 (137 sur 137) |
| dictee.ecrire.retours-a-la-ligne-groupes (non-régression) | ✅ inchangé, vert | crates/application/tests/dicter/ecrire.rs, crates/domain/tests/ecriture/texte_a_ecrire.rs (niveaux 1 et 2) ; niveaux 1 et 2 verts à la barrière |
| dictee.ecrire.retour-a-la-ligne-aux-bords (non-régression) | ✅ inchangé, vert | crates/application/tests/dicter/ecrire.rs, crates/domain/tests/ecriture/texte_a_ecrire.rs (niveaux 1 et 2) ; niveaux 1 et 2 verts à la barrière |
| dictee.ecrire.retour-a-la-ligne-a-la-jonction (non-régression) | ✅ inchangé, vert | crates/application/tests/dicter/ecrire.rs, crates/domain/tests/ecriture/texte_a_ecrire.rs (niveaux 1 et 2) ; niveaux 1 et 2 verts à la barrière |
| dictee.ecrire.caracteres-de-controle (non-régression) | ✅ inchangé, vert | crates/application/tests/dicter/ecrire.rs, crates/domain/tests/ecriture/texte_a_ecrire.rs (niveaux 1 et 2) ; niveaux 1 et 2 verts à la barrière |
| dictee.ecrire.graphemes-composes (non-régression) | ✅ inchangé, vert | crates/infrastructure/tests/mac/ecriture.rs (niveau 3) ; verts par le lanceur au passage de fin de fonction du 08/12/2026 (137 sur 137) |
| dictee.ecrire.emoji-a-cheval (non-régression) | ✅ inchangé, vert | crates/infrastructure/tests/mac/ecriture.rs (niveau 3) ; verts par le lanceur au passage de fin de fonction du 08/12/2026 (137 sur 137) |
| dictee.ecrire.disposition-du-clavier (non-régression) | ✅ inchangé, vert | crates/infrastructure/tests/mac/ecriture.rs (niveau 3) ; verts par le lanceur au passage de fin de fonction du 08/12/2026 (137 sur 137) |
| dictee.ecrire.touche-de-modification-tenue (non-régression) | ✅ inchangé, vert | crates/infrastructure/tests/mac/ecriture.rs (niveau 3) ; verts par le lanceur au passage de fin de fonction du 08/12/2026 (137 sur 137) |
| dictee.ecrire.presse-papiers-riche (non-régression) | ✅ inchangé, vert | crates/infrastructure/tests/mac/ecriture.rs (niveau 3) ; verts par le lanceur au passage de fin de fonction du 08/12/2026 (137 sur 137) |
| dictee.ecrire.presse-papiers-vide (non-régression) | ✅ inchangé, vert | crates/infrastructure/tests/mac/ecriture.rs (niveau 3) ; verts par le lanceur au passage de fin de fonction du 08/12/2026 (137 sur 137) |
| dictee.ecrire.echec-de-la-frappe-apres-arret-du-moteur (non-régression) | ✅ inchangé, vert | crates/application/tests/dicter/ecrire.rs, crates/domain/tests/ecriture/resultat.rs (niveau 2) ; niveaux 1 et 2 verts à la barrière |
| dictee.ecrire.programme-du-clavier-absent (non-régression) | ✅ inchangé, vert | crates/infrastructure/tests/mac/ecriture.rs (niveau 3) ; verts par le lanceur au passage de fin de fonction du 08/12/2026 (137 sur 137) |
| dictee.ecrire.une-seule-frappe-par-dictee (non-régression) | ✅ inchangé, vert | crates/application/tests/dicter/ecrire.rs (niveau 2) ; niveaux 1 et 2 verts à la barrière |
| dictee.refuser-en-saisie-securisee.mot-de-passe (non-régression) | ✅ inchangé, vert | crates/application/tests/dicter/saisie_securisee.rs, crates/domain/tests/ecriture/resultat.rs, crates/infrastructure/tests/mac/ecriture.rs (niveaux 2 et 3) ; niveaux 1 et 2 verts à la barrière ; verts par le lanceur au passage de fin de fonction du 08/12/2026 (137 sur 137) |
| dictee.refuser-en-saisie-securisee.levee-avant-l-arret (non-régression) | ✅ inchangé, vert | crates/application/tests/dicter/saisie_securisee.rs (niveau 2) ; niveaux 1 et 2 verts à la barrière |
| dictee.refuser-en-saisie-securisee.texte-vide (non-régression) | ✅ inchangé, vert | crates/application/tests/dicter/saisie_securisee.rs (niveau 2) ; niveaux 1 et 2 verts à la barrière |
| dictee.refuser-en-saisie-securisee.activee-pendant-la-fin-de-l-ecoute (non-régression) | ✅ inchangé, vert | crates/application/tests/dicter/fin_de_l_ecoute.rs (niveau 2) ; niveaux 1 et 2 verts à la barrière |
| dictee.refuser-en-saisie-securisee.activee-pendant-l-ecoute (non-régression) | ✅ inchangé, vert | crates/application/tests/dicter/saisie_securisee.rs (niveau 2) ; niveaux 1 et 2 verts à la barrière |
| dictee.refuser-en-saisie-securisee.etat-lu (non-régression) | ✅ inchangé, vert | crates/infrastructure/tests/mac/ecriture.rs (niveau 3) ; verts par le lanceur au passage de fin de fonction du 08/12/2026 (137 sur 137) |
| dictee.refuser-en-saisie-securisee.champ-reste-vide (non-régression) | ✅ inchangé, vert | crates/infrastructure/tests/mac/ecriture.rs (niveau 3) ; verts par le lanceur au passage de fin de fonction du 08/12/2026 (137 sur 137) |
| dictee.refuser-en-saisie-securisee.tenue-par-une-autre-application (non-régression) | ✅ inchangé, vert | crates/infrastructure/tests/mac/ecriture.rs (niveau 3) ; verts par le lanceur au passage de fin de fonction du 08/12/2026 (137 sur 137) |
| dictee.refuser-en-saisie-securisee.message-trois-secondes (non-régression) | ✅ inchangé, vert | crates/application/tests/dicter/saisie_securisee.rs (niveau 2) ; niveaux 1 et 2 verts à la barrière |
| dictee.refuser-en-saisie-securisee.apres-arret-du-moteur (non-régression) | ✅ inchangé, vert | crates/application/tests/dicter/saisie_securisee.rs, crates/domain/tests/ecriture/resultat.rs (niveau 2) ; niveaux 1 et 2 verts à la barrière |
| dictee.refuser-en-saisie-securisee.etat-illisible (non-régression) | ✅ inchangé, vert | crates/application/tests/dicter/saisie_securisee.rs (niveau 2) ; niveaux 1 et 2 verts à la barrière |
| dictee.ecrire.frappe-sans-reponse (non-régression) | ✅ fait | `crates/application/tests/dicter/ecrire.rs` inchangé et vert ; domaine `resultat.rs` adapté : l'ordre d'arrêt précède le message |
| dictee.ecrire.echec-de-la-frappe (non-régression) | ✅ fait | `ecrire.rs` et `resultat.rs`, inchangés et verts |
| règle dictee.une-seule-a-la-fois, dictee.tout-arret-ecrit (propriétés) | ✅ fait | `crates/domain/tests/dictee/proprietes.rs` : l'issue « interrompue » ajoutée aux entrées ; l'ordre d'arrêt n'est émis que depuis une écriture en attente, qui n'est plus attendue ensuite |
| dictee.arreter-une-ecriture-expiree.reponse-illisible | ✅ fait | contrat `crates/infrastructure/tests/clavier/contrat_frappe.rs` (`a_stopped_reply_without_a_whole_positive_number_is_illegible`, réponse `typed` à numéro décimal ajoutée) ; lecture `crates/infrastructure/tests/clavier/lignes.rs` (`illegible_answers_about_a_writing_are_ignored_and_its_right_end_still_counts` : ligne illisible, sans numéro, numéro jamais envoyé, texte, négatif, décimal, pour `typed` et `stopped` ; aucun ordre d'arrêt, aucun événement ; la bonne fin ensuite rend « écrit ») |
| dictee.arreter-une-ecriture-expiree.nouvelle-ecriture-attend | ✅ fait | `arret.rs` (`a_new_writing_waits_for_the_confirmation_of_the_stop_then_leaves_once_with_a_greater_number`, `writings_held_during_the_stop_leave_in_their_order_of_arrival`, `the_end_of_an_older_launch_does_not_open_the_gate`) ; `lignes.rs` (`a_stopped_reply_confirms_the_stop_and_lets_the_waiting_writing_go` : la ligne `stopped` lue va au lien) |
| dictee.arreter-une-ecriture-expiree.programme-muet | ✅ fait | `arret.rs` (`a_silent_program_is_ended_at_two_seconds_and_the_waiting_writing_goes_only_to_the_next_launch` : `NotYet` à 1,9 s, fin forcée à 2 s une seule fois, « Merci. » au lancement suivant seulement) ; `crates/infrastructure/tests/clavier/ecrivain.rs` (`a_silent_program_is_ended_two_seconds_after_the_stop_order_and_the_waiting_writing_goes_to_the_next_launch` : faux programme `/bin/sh` sourd à la fin de son entrée, minuteur de 2 s sur l'horloge de test, signal `Stopped` qui déclenche la relance de l'écoute du clavier, puis « Merci. » écrit par le nouveau lancement, « Bonjour. » jamais renvoyé) |
| dictee.arreter-une-ecriture-expiree.reponse-ancienne-ignoree | ✅ fait (lien et cas d'usage) | lien : `arret.rs` (`a_reply_about_the_expired_writing_leaves_the_next_writing_going`, `a_reply_or_the_end_of_the_ended_launch_leaves_the_writing_of_the_next_launch_going`) ; cas d'usage : `crates/application/tests/dicter/expiree.rs` (`a_reply_about_the_expired_writing_leaves_the_writing_of_the_next_dictation_going` : « Bonjour. » arrêtée à 30 s, « Merci. » en cours ; une fin de « Bonjour. » rendue malgré l'ordre d'arrêt (écrite, saisie sécurisée, échec, interrompue) laisse la dictée en écriture, sans message, sans changer l'échéance ; la fin de « Merci. » finit ensuite la dictée sans message). Commit du test `27a213b` |
| dictee.arreter-une-ecriture-expiree.confirmation-en-double | ✅ fait | `arret.rs` (`of_two_answers_about_the_expired_writing_only_the_first_counts` : trois cas, « Merci. » une seule fois, aucun message, aucune fin forcée, l'écriture suivante part aussitôt) |
| dictee.arreter-une-ecriture-expiree.relance-epuisee | ✅ fait (partie lien) | `arret.rs` (`without_a_new_launch_the_waiting_writing_never_leaves_even_after_a_late_confirmation`, `a_waiting_writing_that_expires_is_dropped_and_never_sent`) ; « aucune relance demandée après trois » : chemin existant, `crates/application/tests/surveiller/main.rs` (`a_keyboard_listening_that_stops_at_once_is_restarted_three_times_one_second_apart`) ; retour au repos à 30 s avec « Le texte n'a pas pu être écrit. » : `dictee.ecrire.frappe-sans-reponse` (cas d'usage) |
| dictee.arreter-une-ecriture-expiree.deja-finie | ✅ fait | lien : `arret.rs` (`the_end_of_the_expired_writing_received_after_its_stop_order_is_its_confirmation`, `a_writing_that_answered_before_thirty_seconds_gets_no_stop_order_and_the_next_one_leaves_at_once`) ; `ecrivain.rs` ; programme réel (niveau 3) : `crates/infrastructure/tests/mac/ecriture_arretee.rs` (`a_stop_order_for_a_finished_writing_types_nothing_and_gets_no_reply` : aucune réponse en 2 s, rien de frappé en plus) |
| règle ecriture.jamais-apres-expiration | ✅ fait (lien et programme) | `arret.rs` (lien) ; registre de `vox-clavier` : `ecriture_arretee.rs` (`pas-commencee`, `en-cours`, `numero-deja-recu`) |
| Contrat `stop` / `stopped` / `interrupted` | ✅ fait | `contrat_frappe.rs` (`the_stop_order_carries_only_the_number_of_the_writing`, `the_stopped_reply_gives_the_number_of_the_stopped_writing`, issue `interrupted` dans les deux sens) |
| dictee.arreter-une-ecriture-expiree.pas-commencee | ✅ fait | `ecriture_arretee.rs` (`a_writing_stopped_before_it_began_is_never_typed` : réponse `stopped` n° 2 puis `typed` n° 1 « written », aucune autre réponse en 1 s, « Merci. » jamais reçu) |
| dictee.arreter-une-ecriture-expiree.en-cours | ✅ fait | `ecriture_arretee.rs` (`a_writing_stopped_while_typing_stops_before_its_next_chunk` : `stopped` n° 1, début strict du texte, inchangé entre 1 s et 3 s) |
| dictee.arreter-une-ecriture-expiree.numero-deja-recu | ✅ fait | `ecriture_arretee.rs` (`a_number_already_received_is_never_typed` : n° 3, 3, 3, 2 puis témoin n° 4 ; seule réponse : n° 4 ; reçu « Bonjour. Fin. ») |
| dictee.arreter-une-ecriture-expiree.ordre-d-arret-illisible | ✅ fait | `ecriture_arretee.rs` (`illegible_stop_orders_do_not_stop_the_writing` : sans numéro, texte, -1, 1.5, 1.0, `true`, 99 ; 2 000 caractères écrits, puis n° 2 écrit) |
| dictee.arreter-une-ecriture-expiree.numero-apres-relance | ✅ fait | `ecriture_arretee.rs` (`the_numbers_start_again_with_each_launch`) |
| dictee.arreter-une-ecriture-expiree.fermeture-de-l-application | ✅ fait | `ecriture_arretee.rs` (`closing_the_input_ends_the_program_and_the_typing_at_once` : fin en moins de 2 s, début strict inchangé entre 1 s et 3 s) |
| dictee.arreter-une-ecriture-expiree.ecoute-intacte | ✅ fait | `ecriture_arretee.rs` (`a_confirmed_stop_keeps_the_program_and_its_listening` : par le vrai écrivain `SwiftTextWriter::stop_expired`, « Merci. » écrit moins de 2 s après l'ordre, même identifiant de processus, tapotement de ⌘ droite reconnu une fois) |
| dictee.ecrire-vers-la-destination.sans-changement | ✅ fait | `crates/infrastructure/tests/mac/destination.rs` (`a_writing_without_any_change_of_application_reaches_the_target_whole_without_message` ; durée relevée dans `tmp/mesures/frappe-sure-durees.txt` : 1 095 à 1 383 ms de l'arrêt au repos pour 2 000 caractères) |
| dictee.ecrire-vers-la-destination.illisible-au-debut | ✅ fait | `destination.rs` (couture `0:unreadable` : rien reçu, message « Le texte n'a pas pu être écrit. ») |
| dictee.ecrire-vers-la-destination.illisible-pendant-l-ecriture | ✅ fait | `destination.rs` (couture `3:unreadable` : 40 caractères exactement, message « Écriture interrompue ») |
| dictee.ecrire-vers-la-destination.changement-avant-le-premier-morceau | ✅ fait | `destination.rs` (couture `1:other` : rien reçu, « Écriture interrompue » et non l'échec) |
| dictee.ecrire-vers-la-destination.limite-d-un-morceau | ✅ fait | `destination.rs` (couture `2:unreadable` : 19 caractères + espace sans message ; 20 caractères exactement avec message) |
| dictee.ecrire-vers-la-destination.interruption-sans-emoji-coupe | ✅ fait | `destination.rs` (`an_interruption_at_every_chunk_never_cuts_an_emoji` : pour chaque k, début exact du texte écrit, sans U+FFFD, un morceau de 1 à 20 unités de plus à chaque k, message jusqu'au dernier morceau, texte entier sans message ensuite) |
| dictee.ecrire-vers-la-destination.meme-nom-autre-processus | ✅ fait | `destination.rs` (`another_process_of_the_same_application_stops_the_writing` : deux instances de la cible ; quantités relevées : A2 0 caractère, A1 39 et 78 caractères, sur deux passages verts) |
| dictee.ecrire-vers-la-destination.destination-fermee | ✅ fait | `destination.rs` (`a_destination_closed_during_the_writing_stops_it_and_the_next_writing_reaches_b_whole` ; quantités relevées pour B : 0 et 20 caractères sur deux passages verts ; programme non relancé, écriture suivante reçue en entier par B) |
| dictee.ecrire-vers-la-destination.nouvelle-destination-a-chaque-ecriture | ✅ fait | `destination.rs` (`each_writing_reads_its_own_destination` : moteur qui fixe « Bonjour. » puis le texte long) |
| dictee.ecrire-vers-la-destination.changement-de-champ | ✅ fait | `destination.rs` (`a_change_of_field_in_the_same_application_does_not_stop_the_writing` : nouvelle forme « deux-textes » de la cible, Tab pendant la frappe, les deux champs non vides, bout à bout égaux au texte) |
| dictee.refuser-en-saisie-securisee.apparue-pendant-la-frappe | ✅ fait | `destination.rs` (couture `--test-secure-input-from 3:active`) |
| dictee.refuser-en-saisie-securisee.illisible-pendant-la-frappe | ✅ fait | `destination.rs` (couture `3:unreadable`) |
| dictee.refuser-en-saisie-securisee.avant-le-changement-d-application | ✅ fait | `destination.rs` (deux coutures à partir du morceau 3 : message de la saisie sécurisée) |
| dictee.ecrire.programme-du-clavier-termine-pendant-la-frappe | ✅ fait | `ecriture_arretee.rs` (`a_typing_program_killed_while_typing_never_types_the_rest` : dictée assemblée, `kill -9` après le premier morceau, message d'échec avant 30 s, relance, texte inchangé 2 s après, nouvelle dictée qui démarre) |
| Coutures de test de `vox-clavier` (contrat du plan) | ✅ fait | `crates/infrastructure/tests/clavier/coutures.rs` (niveau 2 : valeurs bien formées lues, mal formées : code 2 sans rien écrire) ; `doc/security.md`, « Coutures de test du programme livré » |
| Non-régression : critères de niveau 3 de `dictee.ecrire` | ✅ fait | `crates/infrastructure/tests/mac/ecriture.rs` vert par le lanceur (`disposition-du-clavier` vert au second passage, voir les écarts) |
| dictee.ecrire-vers-la-destination.changement-d-application | ✅ fait | `crates/infrastructure/tests/mac/bout_en_bout.rs` (`another_application_in_front_during_the_writing_stops_it_with_the_interrupted_writing_message` : application d'essai, moteur d'essai `vox-moteur-fixe` qui fixe le texte de 2 000 caractères, arrêt par le raccourci simulé, B mise au premier plan dès la première touche tapée ; message « Écriture interrompue : l'application a changé. », A puis B : un début strict du texte ; quantité reçue par B relevée : 0 et 0 caractère) |
| dictee.ecrire-vers-la-destination.pas-de-reprise | ✅ fait | `bout_en_bout.rs` (`an_interrupted_writing_never_resumes_when_its_destination_comes_back_in_front` : B relevée 1 s après le message, A remise au premier plan, aucune touche tapée vue par un observateur du clavier pendant 2 s, A et B inchangées) |
| dictee.ecrire-vers-la-destination.panneau-sans-fausse-interruption | ✅ fait | `bout_en_bout.rs` (`the_listening_panel_never_takes_the_destination_nor_interrupts_the_writing` : panneau visible, A au premier plan pendant l'écoute, pendant et après l'écriture ; A reçoit les 2 000 caractères et l'espace ; aucun message) |
| règle ecriture.jamais-hors-de-la-destination, panneau-d-ecoute.sans-focus (niveau 4) | ✅ fait | les trois tests ci-dessus |
| dictee.ecrire.autre-application (non-régression) | ✅ vert au passage de fin de fonction ; instable, hors de ce changement | `bout_en_bout.rs` inchangé. Rejoué : rouge 2 fois sur 3 sur `main` et 3 fois sur 4 sur cette branche, même lanceur, même test (voir les écarts) |
| Coutures de test du niveau 4 | ✅ fait | moteur d'essai `tools/pilote/vox-moteur-fixe.sh`, dans le paquet d'essai seulement (`scripts/construire-app.sh --essais`) ; `scripts/tests/test-construire-app.sh` : présent dans le paquet d'essai, absent du paquet livré et après reconstruction |

### Reprise après le juge (passage 1)

Tests commités seuls d'abord (`27a213b`), puis le remaniement du lien (`ed23022`).
- Complétude : chaque critère des exigences touchées `dictee.ecrire` et `dictee.refuser-en-saisie-securisee` figure au tableau ci-dessus, avec son test ; ceux que ce changement ne touche pas sont marqués « non-régression ». Le contrôle de livraison (sans `--archive`) ne refuse plus que l'absence du verdict « Accepté ».
- Garde de la fin forcée (`KeyboardLink::end_unconfirmed`, mutant « garde toujours vraie » survivant) : retirée, car morte. Preuve : la barrière ne passe à `Stopping { generation }` que dans `stop_expired`, et seulement quand le lancement attaché est `generation` ; `attach` (seul endroit qui attache un lancement) rouvre toujours la barrière ; `detach`, `fail_generation` et la fin forcée ne font que détacher. Tant que la barrière est `Stopping`, le lancement attaché est donc celui de l'écriture expirée, ou aucun : le cas « autre lancement attaché » ne peut pas se produire. Comportement inchangé : sans lancement attaché, la fin forcée rend toujours « déjà réglé ». Suite de `infrastructure` verte (246 tests).
- Mutant de `reader.rs` (`next_line` → `Some(None)`, lecture sans fin) : deux tests bornés ajoutés à `crates/infrastructure/tests/clavier/lignes.rs` (`the_wait_for_ready_ends_at_the_end_of_the_lines_after_an_illegible_line`, `the_reading_of_signals_ends_at_the_end_of_the_lines_after_an_illegible_line` : la lecture finit en moins de 2 s). Vus échouer avec ce mutant appliqué à la main : `left: Err(Timeout)  right: Ok(false)` et `left: Err(Timeout)  right: Ok(Stopped)`. Cause du « délai dépassé » du juge : un test borné existant (`ecrivain.rs`, `a_program_that_ends_with_a_pending_writing_fails_it_and_the_next_ones`) échouait déjà, mais nextest attendait ensuite la fin des tests qui lisent sans borne. La mutation ciblée est donc lancée avec `--max-fail=1:immediate` (le premier test rouge arrête la passe) : le mutant y est tué par un vrai test rouge.
- `reponse-ancienne-ignoree`, partie cas d'usage : test ajouté (`expiree.rs`). Vert dès l'écriture : la dictée n'accepte que la fin de la dictée en cours (numéro de session), comportement déjà en place. Vu échouer en neutralisant cette garde dans le domaine (`if true || current == session`) : `Written : la dictée reste en écriture  left: Idle  right: Dictating`.
- Mutation ciblée du lien du clavier (décision de la proposition), après reprise : `TMPDIR=<dépôt principal>/tmp/mutants-copie cargo mutants --package infrastructure --file crates/infrastructure/src/keyboard/link.rs --file crates/infrastructure/src/keyboard/reader.rs --file crates/infrastructure/src/keyboard/swift_text_writer.rs --no-shuffle --cap-lints true --test-tool nextest --cargo-test-arg=--max-fail=1:immediate` : 61 mutants, 48 détectés, 13 non viables, 0 survivant, 0 délai dépassé (100 %).
- Mutation du code métier : aucun fichier du domaine ni des cas d'usage modifié par la reprise (tests seulement), rien à muter.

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

Étapes 4 et 5 (commit `ab88edb`, même contrainte : le test et le code dans le même commit, rouge vu avant hors commit) :
- Contrat (`reponse-illisible`, `ordre-d-arret`, `deja-finie`, issue `interrupted`) : `error[E0599]: no variant named `Stop` found for enum `KeyCommand`` ; idem `KeyMessage::Stopped` et `TypedOutcome::Interrupted`.
- Lien, avec `stop_expired`, `stopped` et `end_unconfirmed` ajoutés vides (rendant « rien », « déjà réglé ») : onze tests de `arret.rs` rouges, dont `nouvelle-ecriture-attend`, `programme-muet`, `reponse-ancienne-ignoree`, `confirmation-en-double`, `relance-epuisee`, `deja-finie` : `assertion left == right failed  left: Nothing  right: Sent` (l'ordre d'arrêt ne partait pas) ; l'ordre refusé par le tuyau : `« Merci. » attend toujours`.
- Lecture de la réponse `stopped` (`nouvelle-ecriture-attend`, `lignes.rs`) : `une ligne envoyée` (la confirmation lue n'ouvrait pas la barrière).
- Fin forcée par l'écrivain (`programme-muet`, `ecrivain.rs`), minuteur en place mais fin forcée sans effet : `left: []  right: [Stopped]` (le programme muet n'était jamais terminé). Vu aussi en remettant la fin forcée vide après le vert.
- Verts dès l'écriture, non-régression attendue : `reponse-avant-expiration` (partie lien), `reponse-illisible` côté lecture (les lignes illisibles étaient déjà ignorées ; seule la forme `stopped` est nouvelle, prouvée par le contrat), et `stopping_a_writing_that_already_answered_sends_nothing_and_ends_nothing`.

Étape 6 (tests seuls commités d'abord : `686f880` ; code : `664af92`). Rouge vu par le lanceur de tests, avec l'ancien `vox-clavier` (journal `tmp/rouge-etape6.log`) :
- Coutures (`illisible-au-debut`, `illisible-pendant-l-ecriture`, `changement-avant-le-premier-morceau`, `limite-d-un-morceau`, `interruption-sans-emoji-coupe`, `apparue-pendant-la-frappe`, `illisible-pendant-la-frappe`, `avant-le-changement-d-application`) : `écoute du clavier démarrée: Timeout` (l'ancien programme refuse l'argument inconnu, code 2).
- `pas-commencee` : `arrêt de la deuxième confirmé` (première réponse `typed` n° 1, aucune `stopped`) ; `en-cours` : `arrêt confirmé` (réponse `typed` « written » : la frappe ne s'arrêtait pas) ; `numero-deja-recu` : `aucune réponse pour 3, 3 et 2` (réponse `typed` n° 3 rejouée) ; `ecoute-intacte` : `plus court que le texte entier` (texte écrit en entier malgré l'ordre).
- `meme-nom-autre-processus` : A2 avait reçu 1 884 caractères, aucun message (`left: []`) ; `destination-fermee` : B avait reçu 449 caractères, aucun message.
- Coutures, niveau 2 (`coutures.rs`), vues échouer avec l'ancien programme remis en place hors commit : `arguments ["--test-frontmost-from", "0:other", "secure-input"] : ExitStatus(unix_wait_status(512))`. Ce test de niveau 2 est dans le commit du code : rouge, il aurait fait échouer la barrière.
- Verts dès l'écriture, l'ancien programme tenant déjà ces comportements : `deja-finie` (l'ordre inconnu était ignoré), `ordre-d-arret-illisible` (tout ordre était ignoré), `numero-apres-relance`, `fermeture-de-l-application` (fin immédiate déjà en place), `nouvelle-destination-a-chaque-ecriture` (aucune destination gardée), `programme-du-clavier-termine-pendant-la-frappe` (chemin d'échec existant). Ils protègent maintenant le registre et la destination.
- `sans-changement` et `changement-de-champ` ont échoué au premier passage rouge pour une autre raison (perte du premier plan, voir les écarts), pas comme preuve du rouge : ils n'avaient rien à prouver en rouge (une écriture normale passait déjà).

Étape 7 (tests commités seuls : `149bd83` ; aucun code de production ensuite, le comportement venant de l'étape 6). Rouge vu par le lanceur de tests, avec un `vox-clavier` altéré hors commit puis remis (journaux `tmp/rouge-etape7a.log`, `tmp/rouge-etape7b.log`) :
- Relecture de la destination neutralisée (garde toujours vraie) : `changement-d-application` : `message montré` (aucun message : A puis B avaient reçu tout le texte) ; `pas-de-reprise` : `écriture interrompue` (aucune interruption, donc aucun message).
- Fausse interruption forcée à partir du troisième morceau : `panneau-sans-fausse-interruption` : `A reçoit le texte entier  left: "Déjà là, « œuvre » été ça 😀 — à bientôt"` (40 caractères au lieu de 2 000). Un premier essai avait échoué pour une mauvaise raison (`une touche vue: Timeout` : l'observateur du clavier, lancé après le tapotement, ratait une frappe courte) : l'observateur est maintenant lancé avant le tapotement et ignore les touches du test (modificateurs, F19 du relevé).
- Vert ensuite avec le vrai programme (`tmp/vert-etape7.log`), puis dans le passage complet de fin de fonction.

## Couverture et mutation
- Étape 7, passage de fin de fonction `scripts/ci.sh --fonction` (08/12/2026, code de sortie 0) : niveaux 1 et 2 : 1 242 tests verts ; code métier lignes 99,6 % (1878/1886), branches 98,8 % (247/250) ; reste lignes 96,6 % (3597/3722), branches 85,5 % (277/324), sans recul ; niveaux 3 et 4 par le lanceur : 137 tests, 137 verts, en un seul passage, dont `dictee.ecrire.autre-application` et le test des Réglages restés rouges au passage précédent. Mutation : aucun fichier du code métier touché par l'étape 7 (tests, script de construction, moteur d'essai), rien à muter.
- Étapes 1 à 3, barrière `scripts/ci.sh` verte : code métier lignes 99,6 % (1878/1886), branches 98,4 % (246/250) ; reste lignes 96,5 % (3437/3563), branches 84,9 % (248/292) (seuils 90 % et 80 %).
- Mutation du diff du code métier (`cargo mutants --in-diff`, domaine et cas d'usage, mêmes options que `scripts/ci.sh --livraison`) : 4 mutants, 3 détectés, 1 non viable, 0 survivant (100 %).
- Étape 6 : barrière verte (commit `664af92`) ; code métier lignes 99,6 % (1878/1886), branches 98,4 % (246/250) ; reste lignes 96,6 % (3597/3722), branches 85,5 % (277/324), sans recul. Le code Swift n'est pas mesuré par la couverture Rust ni par la mutation : aucun fichier du code métier touché, rien à muter.
- Étapes 4 et 5 : barrière verte ; code métier lignes 99,6 % (1878/1886), branches 98,8 % (247/250) ; reste lignes 96,6 % (3597/3722), branches 85,5 % (277/324), sans recul. Deux branches impossibles retirées du lien au nettoyage (écriture retenue introuvable, ligne `stop` trop longue). Mutation : rien à muter, aucun fichier du code métier touché (seul l'adaptateur `crates/infrastructure` change ; la mutation du projet ne porte que sur le domaine et les cas d'usage).

## Rapport de cohérence
- Écarts trouvés :
  - [défaut, corrigé] Le contrôle « deux lignes au plus » du niveau 3 du panneau (`assert_fits`, `crates/macos/tests/appkit/niveau3.rs`) mesurait le texte avec la limite de deux lignes du champ : la cellule coupe à deux lignes, donc aucun texte trop long n'était jamais vu. Mesure faite sans la limite, puis limite remise. Même cause dans `needed_height` de `crates/macos/tests/appkit/reglages.rs` (zones de message des Réglages, test de la barrière) : avant correction, des textes quatre fois plus longs passaient ; après, `ShortcutTypesText sous Shortcut en de : 56 pt` échoue comme attendu, et les vrais textes restent verts. Corrigé de la même façon (commit séparé). Capitalisation : niveau « test de régression vu échouer », non gardé comme test à part (le contrôle corrigé est lui-même le test) ; cause générale à remonter : mesurer un `NSTextField` à nombre de lignes limité par `cellSizeForBounds` ne voit jamais un dépassement.
  - [résolu] `SwiftTextWriter::stop_expired` était sans effet après les étapes 1 à 3 : il envoie maintenant l'ordre d'arrêt et lance le minuteur de 2 s (étapes 4 et 5).
  - [évolution voulue, temporaire] `vox-clavier.swift` n'est pas touché par les étapes 4 et 5 : il ignore encore la commande `stop` (ligne de type inconnu) et ne rend jamais `stopped` ni `interrupted`. En usage réel, un ordre d'arrêt reste donc sans confirmation, sauf fin de l'écriture : le lien termine le programme à 2 s puis l'écoute du clavier le relance (coupure d'environ 1 s du raccourci). Le registre des commandes et l'en-tête qui recopie le contrat sont à l'étape 6.
  - [écart au plan, mineur] `KeyboardLink::end_unconfirmed` rend trois valeurs, pas deux : `Ended::NotYet` s'ajoute à `Killed` et `AlreadySettled`, pour prouver « pas à 1,9 s » (critère `programme-muet`). Un arrêt dont le lancement a déjà été détaché rend `AlreadySettled` (rien à terminer) et retient les écritures jusqu'au lancement suivant.
  - [écart au plan, mineur] L'écriture visée par l'ordre d'arrêt est suivie par le lien (dernière écriture remise : retenue ou envoyée). Une écriture envoyée dont le lancement n'est plus attaché est oubliée sans ordre `stop` (`StopOrder::Nothing`) ; son ancien lancement est arrêté par le chemin existant de `SwiftKeyboard::start`.
  - [résolu] La partie « cas d'usage » de `reponse-ancienne-ignoree` a maintenant son test (`expiree.rs`, reprise après le juge) : le cas d'usage reste en écriture même si l'écrivain rendait, contre son contrat, la fin de l'écriture expirée.
  - [évolution voulue] Ontologie : écarts listés par le plan technique reportés (colonne « Code », « Appliquée où », ligne « Écriture » des comportements, états de l'arrêt d'une écriture expirée), à la demande de la session principale.
  - [doute] Le critère `message-dans-le-panneau` est joué hors du lanceur de tests (harnais AppKit `--ignored`), sur le Mac de développement : il ne demande aucune autorisation ; à rejouer par `scripts/ci.sh --fonction`.
  - [résolu] `vox-clavier.swift` rend maintenant `stopped` et `interrupted`, et son en-tête recopie le contrat (commandes `stop`, numéros, ordre des gardes, coutures).
  - [environnement] Tests des niveaux 3 et 4 joués par le lanceur pendant que le Mac était utilisé (l'application MALOREAN_VOX installée et MALOREAN Notes en cours d'usage). Passage complet : 134 tests, 122 verts, 12 rouges, tous par perte du premier plan (« l'application attendue au premier plan l'a quitté », relevé jamais reçu), par des frappes étrangères (deux espaces reçues par la cible), ou par des fichiers d'autres programmes dans le dossier temporaire de l'utilisateur (test réseau et fichiers du moteur). Relancés seuls : 10 sur 12 verts. Restent rouges deux tests de niveau 4 hors de ce passage, liés au moteur de dictée et pas à la frappe : `dictee.ecrire.autre-application` (texte reconnu « Bonjour Oui » au lieu de « Bonjour » ; la destination est juste : B reçoit, A rien) et un test des Réglages (« parole entendue, puis silence (entendue : false) »). À rejouer à l'étape 7, Mac au repos.
  - [écart au plan, mineur] Les tests de l'étape 6 sont dans deux nouveaux fichiers, `tests/mac/destination.rs` et `tests/mac/ecriture_arretee.rs`, et non dans `tests/mac/ecriture.rs` (déjà long de 500 lignes). Appuis de test ajoutés : `RawTypist` (commandes brutes), `Assembled::start_with` (coutures), `engine_fixing_in_turn`, forme « deux-textes » de la cible, ligne « terminer-cible » du simulateur, `record_measure` (mesures dans `tmp/mesures/`, comme le niveau 4 ; l'impression est refusée par les lints).
  - [écart au plan, mineur] Les quantités reçues par B et A2 sont écrites dans `tmp/mesures/frappe-sure-quantites.txt`, pas dans la sortie du lanceur. Leur copie dans `test-plan.md` reste à l'étape 7.
  - [doute] `numero-deja-recu` prouve l'absence de réponse par un témoin (écriture n° 4 « Fin. » envoyée après) : seule sa réponse arrive, donc les trois autres n'en ont eu aucune.
  - [hors de ce changement, instable] `dictee.ecrire.autre-application` (`the_text_is_written_in_the_target_in_front_at_the_stop_and_never_in_the_first_one`) : le moteur de dictée de macOS reconnaît parfois « Oui » en plus de « Bonjour » (« Bonjour Oui », une fois « Oui Bonjour ») sur un fichier `say` qui ne dit que « Bonjour », suivi de silence numérique : aucun micro n'est ouvert en mode fichier, ce n'est donc pas une voix captée. La destination est toujours juste (B reçoit, A rien). Rejoué seul par le même lanceur : sur `main` (`c832553`, dossier de travail détaché `worktrees/main-verif`, application d'essai reconstruite), rouge 2 fois sur 3 par le mot ajouté (un passage de plus, perdu par le premier plan, non compté) ; sur cette branche, rouge 3 fois sur 4 par le mot ajouté ; vert dans le passage complet de fin de fonction. Le moteur n'est pas touché par ce changement : défaut d'un critère du moteur (texte exact attendu d'un moteur qui ajoute parfois un mot sur le silence), à traiter par un changement à part.
  - [environnement, résolu] `reglages.recevoir-la-dictee.controle-raccourci-en-attente` (« parole entendue, puis silence (entendue : false) ») : vert 2 fois sur 2 seul sur `main` et sur cette branche, et dans le passage complet. Un passage seul sur `main` avait échoué une fois autrement (« contrôle « Raccourci » en attente d'un geste »), Mac en usage.
  - [écart au plan, mineur] Le texte de 2 000 caractères ne peut pas être dit par `say` puis reconnu exactement : le niveau 4 l'obtient d'un moteur d'essai, `vox-moteur-fixe`, ajouté au paquet d'essai seulement, comme `vox-moteur-echec` (aucun changement de l'application : la couture `MALOREAN_VOX_MOTEUR` existait). `assert_strict_beginning` de `destination.rs` est partagé avec le niveau 4.
  - [doute] `pas-de-reprise` lit A seulement après son retour au premier plan (le relevé d'une cible passe par une touche reçue par l'application au premier plan). L'absence de reprise entre le relevé de B et le relevé de A est prouvée par l'observateur du clavier, qui ne voit aucune touche tapée de ce moment jusqu'à 2 s après le retour de A.
  - [résolu] La branche contient les derniers commits de `main` (réglages, mutation) : fusion `2edb417`.
- Décisions à valider : aucune nouvelle. Point ouvert du plan (relances épuisées) tranché par la session principale : on garde le critère, sans prévenance de l'écoute du clavier.
