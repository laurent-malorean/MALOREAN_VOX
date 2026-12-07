# Tâches — ecriture

Une tâche par critère de `spec-extract.md`, rangée par étape du découpage de `technical-plan.md`. Un critère joué à plusieurs niveaux n'est coché qu'une fois toutes ses parties faites ; la partie faite est dite entre parenthèses.

## Tâches
- [x] Ontologie mise à jour (noms de code reportés par la session principale avant le développement)
- [ ] Spécification mise à jour

### Étape 1 — domaine : texte à écrire (`TextToWrite`, `SecureInput`, `WriteOutcome`)
- [x] dictee.ecrire.sans-espace-au-debut — texte à écrire (niveau 1) : rouge → vert → nettoyage
- [x] dictee.ecrire.espace-finale-deja-la — texte à écrire (niveau 1) : rouge → vert → nettoyage
- [x] dictee.ecrire.retour-a-la-ligne — texte à écrire (niveau 1) : rouge → vert → nettoyage
- [x] dictee.ecrire.retours-a-la-ligne-groupes — texte à écrire (niveau 1) : rouge → vert → nettoyage
- [x] dictee.ecrire.retour-a-la-ligne-aux-bords — texte à écrire (niveau 1) : rouge → vert → nettoyage
- [x] dictee.ecrire.retour-a-la-ligne-a-la-jonction — texte reconnu puis texte à écrire (niveau 1) : rouge → vert → nettoyage
- [x] dictee.ecrire.caracteres-de-controle — texte à écrire (niveau 1) : rouge → vert → nettoyage
- [x] dictee.rien-si-vide.aucune-parole — texte à écrire (niveau 1) : rouge → vert → nettoyage
- [x] dictee.rien-si-vide.seulement-des-espaces — texte à écrire (niveau 1) : rouge → vert → nettoyage
- [x] dictee.rien-si-vide.seulement-des-retours-a-la-ligne — texte à écrire (niveau 1) : rouge → vert → nettoyage
- [x] dictee.rien-si-vide.espaces-insecables — texte à écrire (niveau 1) : rouge → vert → nettoyage
- [x] dictee.rien-si-vide.seulement-des-caracteres-de-controle — texte à écrire (niveau 1) : rouge → vert → nettoyage
- [x] Règle `ecriture.refusee-en-saisie-securisee` — décision `SecureInput::allows_writing` (niveau 1)
- [x] Propriétés `proptest` du texte à écrire (règles `ecriture.espace-finale`, `ecriture.rien-si-texte-vide`)
- [x] Mutation de `crates/domain/src/writing.rs` : 18 détectés sur 18 viables

### Étape 2 — domaine : machine d'états
- [ ] dictee.ecrire.espace-finale : rouge → vert → nettoyage (niveaux 2 et 3)
- [ ] dictee.rien-si-vide.aucune-parole, .seulement-des-espaces, .espaces-insecables, .seulement-des-caracteres-de-controle — arrêt de la dictée sans `Write` ni message (`Dictation::stop` branché sur `TextToWrite::from_recognized`)

### Étape 3 — cas d'usage (niveau 2)
- [ ] Parties de niveau 2 (faux écrivain) de : dictee.ecrire.sans-espace-au-debut, .espace-finale-deja-la, .retour-a-la-ligne, .retours-a-la-ligne-groupes, .retour-a-la-ligne-aux-bords, .retour-a-la-ligne-a-la-jonction, .caracteres-de-controle ; dictee.rien-si-vide.seulement-des-retours-a-la-ligne
- [ ] dictee.ecrire.echec-de-la-frappe : rouge → vert → nettoyage
- [ ] dictee.ecrire.echec-de-la-frappe-apres-arret-du-moteur : rouge → vert → nettoyage
- [ ] dictee.ecrire.frappe-sans-reponse : rouge → vert → nettoyage
- [ ] dictee.ecrire.une-seule-frappe-par-dictee : rouge → vert → nettoyage
- [ ] dictee.rien-si-vide.ecrivain-jamais-appele : rouge → vert → nettoyage
- [ ] dictee.refuser-en-saisie-securisee.mot-de-passe : rouge → vert → nettoyage (niveaux 2 et 3)
- [ ] dictee.refuser-en-saisie-securisee.levee-avant-l-arret : rouge → vert → nettoyage
- [ ] dictee.refuser-en-saisie-securisee.texte-vide : rouge → vert → nettoyage
- [ ] dictee.refuser-en-saisie-securisee.activee-pendant-l-ecoute : rouge → vert → nettoyage
- [ ] dictee.refuser-en-saisie-securisee.message-trois-secondes : rouge → vert → nettoyage
- [ ] dictee.refuser-en-saisie-securisee.apres-arret-du-moteur : rouge → vert → nettoyage
- [ ] dictee.refuser-en-saisie-securisee.etat-illisible : rouge → vert → nettoyage

### Étape 4 — contrat et adaptateurs sans Mac
- (appuis des critères de l'étape 6 ; aucun critère propre)

### Étape 5 — mesure préalable (niveau 3)
- [ ] dictee.refuser-en-saisie-securisee.etat-lu : rouge → vert → nettoyage

### Étape 6 — frappe réelle (niveau 3)
- [ ] Partie de niveau 3 de dictee.ecrire.retour-a-la-ligne
- [ ] dictee.ecrire.caracteres : rouge → vert → nettoyage
- [ ] dictee.ecrire.presse-papiers-intact : rouge → vert → nettoyage
- [ ] dictee.ecrire.presse-papiers-temoin : rouge → vert → nettoyage
- [ ] dictee.ecrire.sans-champ-qui-a-le-focus : rouge → vert → nettoyage
- [ ] dictee.ecrire.selection-remplacee : rouge → vert → nettoyage
- [ ] dictee.ecrire.long : rouge → vert → nettoyage
- [ ] dictee.ecrire.frappe-pendant-l-ecriture : rouge → vert → nettoyage
- [ ] dictee.ecrire.graphemes-composes : rouge → vert → nettoyage
- [ ] dictee.ecrire.emoji-a-cheval : rouge → vert → nettoyage
- [ ] dictee.ecrire.disposition-du-clavier : rouge → vert → nettoyage
- [ ] dictee.ecrire.touche-de-modification-tenue : rouge → vert → nettoyage
- [ ] dictee.ecrire.presse-papiers-riche : rouge → vert → nettoyage
- [ ] dictee.ecrire.presse-papiers-vide : rouge → vert → nettoyage
- [ ] dictee.ecrire.programme-du-clavier-absent : rouge → vert → nettoyage
- [ ] dictee.refuser-en-saisie-securisee.champ-reste-vide : rouge → vert → nettoyage
- [ ] dictee.refuser-en-saisie-securisee.tenue-par-une-autre-application : rouge → vert → nettoyage

### Étape 7 — intégration (niveau 4)
- [ ] dictee.ecrire.autre-application : rouge → vert → nettoyage
- [ ] dictee.ecrire.reglages-de-vox : rouge → vert → nettoyage (risque ouvert : les Réglages n'existent pas encore)
- [ ] dictee.ecrire.rien-garde : rouge → vert → nettoyage

### Fin
- [ ] Suite complète, couverture, mutation au-dessus des seuils

## Bilan

| Exigence / critère / règle | État | Prouvé par |
|---|---|---|

## Rapport de cohérence
- Écarts trouvés : aucun pour l'instant
- Décisions à valider : aucune pour l'instant
