# Plan de test — frappe-sure

Aucune vérification manuelle : ce projet n'en admet pas (`CLAUDE.md`, `doc/tests/strategie.md`). Chaque critère de `doc/specs/dictee.md` (exigences `dictee.ecrire-vers-la-destination`, `dictee.arreter-une-ecriture-expiree`, et les critères ajoutés à `dictee.ecrire` et `dictee.refuser-en-saisie-securisee`) a son niveau de test automatique. Les critères qui exigent deux vraies applications et le clavier réel sont au niveau 3 (ou 4), sur le Mac de développement, par le lanceur de tests.

## Jeux de données
- Textes reconnus de test, tous produits par le test, jamais d'enregistrement d'une personne : « Bonjour. », « Merci. », « Salut. » ; 19 puis 20 caractères du plan de base (limite d'un morceau de 20 unités UTF-16 avec l'espace finale) ; 100 caractères du plan de base (5 morceaux) ; 2 000 caractères avec accents, guillemets et émoji (texte de l'essai du 07/12/2026) ; 5 motifs « 19 a + 😀 » et le même texte décalé d'un « a » (émoji à toutes les positions de découpage). Voix de test, quand un fichier audio est nécessaire : `say`.
- Deux applications cibles de test (A et B), chacune avec un champ de texte qui relève ses frappes ; une seconde instance de A (même nom, même identifiant, autre processus) ; une application cible à deux champs ; une application cible à champ de mot de passe.
- Coutures de lecture du programme qui frappe, remplacées par le test : lecture de l'application au premier plan (rend A, B, ou « illisible », à partir d'un numéro de lecture donné) et lecture de la saisie sécurisée (active, inactive, illisible, à partir d'un numéro de morceau donné). Le niveau 3 compte les lectures : début d'écriture, avant chaque morceau.
- Faux écrivain (muet, qui rend écrit, saisie sécurisée, échec, interrompue à une heure donnée) et faux programme qui frappe (muet, qui rend fin, confirmation, doublons, lignes illisibles, numéros inconnus) ; horloge de test (29,9 s, 30 s, 31 s, 2 s après l'ordre d'arrêt) ; compteur de relances (3 déjà faites dans la minute).
- Commandes brutes au programme qui frappe réel : ordres d'arrêt sans numéro, avec numéro texte, négatif, décimal, numéro jamais reçu ; écritures de numéros 3, 3, 3 puis 2 ; écriture n° 1 après un lancement qui a exécuté le n° 5.
- Messages dans les six langues (allemand, anglais, espagnol, français, italien, portugais du Brésil).

## Mesures à rapporter (niveau 3, sans seuil inventé)
Le test de niveau 3 qui change d'application pendant la frappe mesure et rapporte, à chaque lancement, la quantité de texte arrivée dans la nouvelle application (nombre de caractères reçus par B, zéro ou plus), avec la quantité reçue par A et le point de changement. Il l'écrit dans la sortie du lanceur de tests ; la valeur est copiée ici au passage final. Aucun seuil : c'est la limite de macOS (voir « Limites de macOS » dans `doc/specs/dictee.md`). Critères concernés : `dictee.ecrire-vers-la-destination.changement-d-application`, `.meme-nom-autre-processus`, `.destination-fermee`.
Valeurs relevées par le lanceur de tests sur le Mac de développement, le 08/12/2026 (fichier `tmp/mesures/frappe-sure-quantites.txt` du dossier de travail, passages verts seulement ; les deux passages rouges de l'étape 6, avec l'ancien programme qui frappe, en sont exclus) :
- Quantité reçue par B (changement d'application, niveau 4) : 0 caractère sur 2 passages ; A avait reçu 59 puis 78 caractères.
- Quantité reçue par A2 (même nom, autre processus, niveau 3) : 0 caractère sur 3 passages ; A1 avait reçu 78, 39 et 39 caractères.
- Quantité reçue par B (destination fermée, niveau 3) : 3, 20, 0 et 0 caractères sur 4 passages ; jamais la suite du texte.
- Durée d'une écriture de 2 000 caractères sans changement (niveau 3, `sans-changement`), de l'arrêt au repos : 1 095, 1 315, 1 350, 1 351 et 1 383 ms sur 5 passages.

## Fonctions transversales
Concepts touchés : Écriture, Destination, Écriture interrompue, Arrêt d'une écriture expirée, Numéro d'écriture. Aucun n'est un objet de données de l'utilisateur : rien n'est créé, gardé, supprimé ni exporté.
- Créer : une écriture est créée par l'arrêt d'une dictée (`dictee.ecrire.*`, `dictee.ecrire-vers-la-destination.nouvelle-destination-a-chaque-ecriture`). Une destination est créée à chaque écriture, jamais gardée.
- Lire : la destination et la saisie sécurisée sont lues au début de l'écriture et avant chaque morceau (`changement-avant-le-premier-morceau`, `limite-d-un-morceau`, `illisible-au-debut`, `illisible-pendant-l-ecriture`, `refuser-en-saisie-securisee.*-pendant-la-frappe`).
- Modifier : non applicable (une écriture ne se modifie pas ; un texte déjà frappé n'est jamais corrigé, hors périmètre).
- Supprimer / restaurer : non applicable (rien n'est gardé ; la destination fermée est couverte par `destination-fermee`).
- Rechercher, référencer, exporter, importer : non applicable (aucune donnée gardée ; le numéro d'écriture n'est jamais enregistré).
- Ouvrir depuis une autre vue : non applicable (aucune vue nouvelle).
- Droits : lire l'application au premier plan n'exige aucune autorisation de plus ; la frappe exige déjà l'accessibilité (`dictee.refuser-sans-autorisation`). Aucun droit nouveau, aucun refus nouveau.
- Modification externe : l'utilisateur change d'application, de champ, ferme l'application cible, ou une autre application prend le premier plan pendant la frappe (`changement-d-application`, `changement-de-champ`, `meme-nom-autre-processus`, `destination-fermee`, `pas-de-reprise`).
- Panne au milieu : programme qui frappe terminé en pleine frappe (`dictee.ecrire.programme-du-clavier-termine-pendant-la-frappe`), fermeture de l'application (`fermeture-de-l-application`), muet (`programme-muet`, `relance-epuisee`).
- Appels simultanés et réponses tardives : `reponse-tardive`, `reponse-ancienne-ignoree`, `confirmation-en-double`, `reponse-avant-expiration`, `nouvelle-ecriture-attend`.
- Action rejouée : `numero-deja-recu`, `numero-apres-relance`, `pas-de-reprise`, `echec-de-la-frappe` (jamais rejouée).
- Données abîmées : `reponse-illisible`, `ordre-d-arret-illisible`.
- Ancien format : non applicable (le protocole du programme qui frappe est un contrat interne livré avec l'application, jamais enregistré ; aucun ancien programme ne peut rester).
- Interface : un seul texte nouveau dans le patron existant du panneau d'écoute, mesuré par `message-dans-le-panneau` (cadres lus par l'accessibilité, six langues, 520 points au plus). Aucune largeur de navigateur : application native macOS.
- Règles critiques : `ecriture.jamais-hors-de-la-destination` (niveaux 3 et 4 : `changement-d-application`, `panneau-sans-fausse-interruption`, et les critères de niveau 3 de l'exigence), `ecriture.jamais-apres-expiration` (niveau 2 : lien du clavier ; niveau 3 : programme réel), `ecriture.refusee-en-saisie-securisee` (chemin `vox-clavier` avant chaque morceau : `apparue-pendant-la-frappe`, `illisible-pendant-la-frappe`, `avant-le-changement-d-application`), `ecriture.sans-presse-papiers` (inchangée : `dictee.ecrire.presse-papiers-*` rejoués à la frappe par morceaux), `panneau-d-ecoute.sans-focus` (`panneau-sans-fausse-interruption`).

## Vérifications manuelles
Aucune. Les mesures ci-dessus sont rapportées par les tests de niveau 3, pas faites à la main.
