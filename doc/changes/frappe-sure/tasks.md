# Tâches — frappe-sure

Découpage du plan technique, en sept étapes. Ce passage du développeur couvre les étapes 1 à 3 (domaine, cas d'usage, texte du message) et le report des écarts d'ontologie ; les étapes 4 à 7 sont confiées à des passages suivants.

## Tâches
- [x] Ontologie mise à jour (écarts listés en fin de plan technique : colonne « Code », « Appliquée où », comportements de l'Écriture, états de l'arrêt d'une écriture expirée)
- [x] Spécification mise à jour (faite par la QA avant le développeur ; seules les lignes « Test » / « Couverture » sont régénérées par le contrôle de commit)

### Étape 1 — Domaine : issue « interrompue » et ordre d'arrêt à l'expiration
- [ ] dictee.ecrire-vers-la-destination.message (niveau 1) : rouge → vert → nettoyage
- [ ] dictee.ecrire-vers-la-destination.apres-arret-du-moteur (niveau 1) : rouge → vert → nettoyage
- [ ] dictee.arreter-une-ecriture-expiree.ordre-d-arret (niveau 1, partie domaine) : rouge → vert → nettoyage

### Étape 2 — Cas d'usage : application de l'effet par `Dictate`
- [ ] dictee.arreter-une-ecriture-expiree.ordre-d-arret (niveau 2) : rouge → vert → nettoyage
- [ ] dictee.arreter-une-ecriture-expiree.reponse-avant-expiration (niveau 2, partie cas d'usage) : rouge → vert → nettoyage
- [ ] dictee.ecrire-vers-la-destination.reponse-tardive (niveau 2) : rouge → vert → nettoyage
- [ ] dictee.ecrire-vers-la-destination.message (niveau 2) : rouge → vert → nettoyage
- [ ] dictee.ecrire-vers-la-destination.apres-arret-du-moteur (niveau 2) : rouge → vert → nettoyage
- [ ] dictee.ecrire-vers-la-destination.avant-quitter (niveau 2) : rouge → vert → nettoyage
- [ ] Non-régression : dictee.ecrire.frappe-sans-reponse, dictee.ecrire.echec-de-la-frappe

### Étape 3 — Présentation : texte du message
- [ ] dictee.ecrire-vers-la-destination.six-langues (niveau 2) : rouge → vert → nettoyage
- [ ] dictee.ecrire-vers-la-destination.message-dans-le-panneau (niveau 3) : test écrit, compile, joué par le lanceur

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

| Exigence / critère / règle | État | Prouvé par |
|---|---|---|

## Rapport de cohérence
- Écarts trouvés :
- Décisions à valider :
