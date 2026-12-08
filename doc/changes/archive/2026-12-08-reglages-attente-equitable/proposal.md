# Changement — reglages-attente-equitable

## Demande
Bug vu pendant la livraison (`scripts/ci.sh --livraison`, phase de couverture : toute la suite en parallèle sous instrumentation) : le test de la rafale d'enregistrements (huit fils, vingt-cinq enregistrements chacun, critère `reglages.appliquer.enregistrements-simultanes`) échoue une fois sur trois, « une écriture a échoué ».

Cause (prouvée par un test rouge déterministe, voir `tasks.md`) : le verrou du dossier des réglages, ajouté le 08/12/2026, se prenait par essais répétés sans ordre, 200 essais espacés de 5 ms. Entre fils d'un même processus, cette attente n'est pas équitable : sous charge, un fil perd 200 fois de suite contre les autres et son enregistrement échoue après 1 s, alors qu'aucune autre instance ne tient le verrou.

## Exigences touchées
- `reglages.appliquer`

## Confrontation
- Concepts et règles touchés : Réglages (concurrence entre instances, verrou du dossier des réglages).
- Contradictions : le critère `reglages.appliquer.enregistrements-simultanes` (chaque enregistrement réussit) et le délai de 1 s de `reglages.appliquer.verrou-non-obtenu` (écrit pour une autre instance) se contredisaient dès que les opérations d'une même instance s'attendaient plus de 1 s en tout.
- Classement : erreur corrigée (défaut d'intégration du verrou), qui révèle un critère manquant : l'attente entre opérations d'une même instance.

## Décision
- Avant le verrou entre processus (`flock`, inchangé), chaque opération prend son tour sur le dossier des réglages dans le processus : une file par dossier (reconnu par son appareil et son numéro), servie dans l'ordre d'arrivée. Le délai de 1 s ne compte plus que l'attente d'une autre instance.
- L'attente d'un tour reste bornée, par ses progrès : elle échoue avec l'erreur existante, sans rien modifier, si un même tour est gardé 2 s sans être rendu (1 s d'attente d'une autre instance, plus 1 s pour l'opération elle-même). Le temps est compté en tranches de 10 ms pleines, sans lire l'horloge (lint du projet) ; un réveil sans changement ne compte pas, donc l'attente n'est jamais plus courte que 2 s.
- Une opération appelée dans le fil d'une opération qui tient le tour (cas des tests qui simulent une seconde instance au pire moment) attend ce tour, qui ne peut pas avancer, et échoue après 2 s : même issue qu'avant (après 1 s).
- Alternatives écartées : allonger le nombre d'essais (repousse le défaut, contredit le délai de 1 s spécifié) ; `File::lock` bloquant (attente sans durée maximale) ; un verrou unique pour tous les dossiers (un test bloqué sur un dossier ferait échouer les autres) ; un `Mutex` simple (ni ordre d'arrivée, ni attente bornée).
- Décision prise par l'agent (droits donnés par l'humain le 07/12/2026), dont la borne de 2 s, écrite en hypothèse dans la spécification.
- Conséquences : les opérations d'une même instance ne se font plus échouer entre elles ; à surveiller : une opération bloquée plus de 2 s dans l'instance fait échouer celles qui attendent (l'erreur existante, aucune perte).
- Remplace : aucune

## Impacts
- Ontologie : Réglages, comportement de la concurrence précisé ; écart « défaut » ajouté, marqué corrigé.
- Spécification : critère `reglages.appliquer.attente-dans-l-application` ajouté.
- Autres endroits qui supposaient l'ancienne règle : le commentaire du module du fichier des réglages ; aucun autre verrou par essais répétés dans le code (recherche de `try_lock` : un seul usage). `doc/architecture.md` ne décrit pas la politique de concurrence des réglages : inchangé.
- Dépendances ajoutées : aucune

## Hors périmètre
- L'équité entre instances différentes (processus) : le verrou entre processus reste pris par essais répétés, 1 s au plus, comme spécifié.
- Imposer une seule instance de l'application.
