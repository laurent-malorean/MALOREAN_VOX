# Plan de test — reglages

## Jeux de données
- Fichiers des réglages (dossier temporaire propre à chaque test, jamais le vrai dossier de l'utilisateur) :
  - absent, dossier absent ;
  - lisible complet (bips activés, `en-US`, « F5 », `micro-usb-1`, lancement activé) ;
  - lisible partiel : bips seuls ; bips + langue `en-us` (casse différente) ; bips + raccourci « Maj+A » ; bips + raccourci « ⌘Espace » ; bips = `"oui"` ; champ inconnu `"theme": "sombre"` ; langue `it-IT` que le faux catalogue ne sait pas transcrire ;
  - illisibles : 0 octet ; `{pas du json` ; `{"beeps": tru` ; `[]`, `null`, `42`, `"bips"` ; octets `FF FE 00 7B` ; 2 Mo ;
  - mis de côté déjà présent : `reglages.illisible-20261207-140305` ;
  - droits : fichier et dossier en lecture seule ; fichier sans droit de lecture ; dossier en lecture seule avec un fichier illisible.
- Horloge de test : 07/12/2026 14:03:05 et 08/12/2026 09:15:00.
- Faux catalogue des langues de dictée : `fr-FR`, `de-DE`, `en-US` (et dans l'ordre `fr-FR`, `en-US`, `de-DE`) ; vide ; avec et sans `it-IT`. Langues préférées du Mac : `fr-FR` ; `fr-BE` ; « breton » puis `de-DE` ; « breton » seul.
- Faux catalogue des micros : vide ; « Micro USB » (`micro-usb-1`) et « Casque Bluetooth » (`casque-bt-1`) ; deux « Micro USB » (`micro-usb-1`, `micro-usb-2`) ; « Micro de Léa 🎙 » (`micro-lea`) ; nom de 80 caractères.
- Faux catalogue des raccourcis de macOS : « ⌘Espace » actif ; « ⌘Espace » inactif ; catalogue en échec.
- Faux service de lancement : qui accepte ; qui refuse l'inscription ; qui refuse le retrait ; qui répond après 5 s ; qui dit l'application non inscrite.
- Gestes simulés : Ctrl+Maj+D (modificateurs pressés à 80 ms d'écart), F5, Maj+F5, ⌥F5, ⇧⌥F5, ⌘F5, ⌘,, ⌃Retour, ⌃Suppr, ⌥ gauche tapoté et maintenu 800 ms, ⌘ gauche, Maj+A, A, Option+E, 1, 5 du pavé numérique, « é » (AZERTY), Échap, Maj+Espace, Retour, Option+Tab, flèche haut, Option+flèche gauche, virgule, Suppr, F13, ⌘F19, ⌘ gauche et ⇧ gauche tapotés ensemble, verrouillage des majuscules actif.
- Voix : « Bonjour. » produit par `say`, suivi de 30 s de silence pour les critères arrêtés par le silence.

## Fonctions transversales
Concepts touchés : Réglages, Fichier des réglages, Raccourci de dictée, Langue de dictée, Micro, Lancement à l'ouverture de session.
- Créer : premier enregistrement du fichier des réglages (`reglages.appliquer.premier-enregistrement`) ; inscription au lancement à l'ouverture de session (`reglages.lancer-a-l-ouverture-de-session.activer`).
- Lire : valeurs par défaut, fichier lisible, partiel, illisible, droit de lecture refusé (`reglages.appliquer.valeurs-par-defaut`, `reglages.lire-un-fichier-illisible.*`).
- Modifier : chaque réglage (`reglages.appliquer.*`, `raccourci.choisir.*`, `reglages.choisir-*`), pendant une dictée (`raccourci.choisir.pendant-la-dictee`, `reglages.choisir-la-langue-de-dictee.pendant-la-dictee`, `reglages.choisir-le-micro.change-pendant-la-dictee`, `reglages.appliquer.bips-pendant-la-dictee`), enregistrement impossible (`reglages.appliquer.fichier-verrouille`), arrêt brutal (`reglages.appliquer.enregistrement-entier`), changements rapprochés (`reglages.appliquer.changements-rapproches`).
- Supprimer : retrait de l'inscription au lancement (`reglages.lancer-a-l-ouverture-de-session.desactiver`, `.echec-de-la-desactivation`). Aucun réglage ne se supprime : non applicable au-delà.
- Restaurer : « Rétablir le raccourci par défaut » (`raccourci.retablir.*`) ; micro rebranché (`reglages.choisir-le-micro.rebranche`) ; langue de nouveau transcrite (`reglages.choisir-la-langue-de-dictee.choix-plus-transcrit-garde`). Le fichier mis de côté n'est jamais restauré par l'application : non applicable (l'utilisateur le garde pour lui).
- Rechercher : non applicable (une page de sept contrôles, aucune recherche).
- Ouvrir depuis une autre vue : « Réglages… » du menu de l'icône (`reglages.ouvrir-une-seule-fenetre.*`) ; « Ouvrir l'accueil » depuis les Réglages (`reglages.rouvrir-l-accueil.*`).
- Référencer : la langue de dictée et le micro choisis sont transmis au moteur de dictée (`reglages.choisir-la-langue-de-dictee.transmise-au-moteur`, `reglages.choisir-le-micro.choisi-branche`) ; le raccourci choisi est celui de l'écoute du clavier (`raccourci.choisir.s-applique-tout-de-suite`).
- Exporter : non applicable (aucun export dans la V1).
- Importer : le fichier des réglages lu au lancement est le seul chemin d'entrée ; toutes ses formes sont couvertes par `reglages.lire-un-fichier-illisible.*`, `reglages.appliquer.champ-inconnu-garde`, `raccourci.refuser-un-raccourci-de-macos.dans-le-fichier`, `reglages.choisir-la-langue-de-dictee.identifiant-casse-differente`.
- Droits : pas de droits d'utilisateur dans l'application ; droits du système de fichiers couverts par `reglages.appliquer.fichier-verrouille`, `reglages.lire-un-fichier-illisible.mise-de-cote-impossible`, `.lecture-refusee` ; refus de macOS pour le lancement par `reglages.lancer-a-l-ouverture-de-session.echec`, `.echec-de-la-desactivation`.
- Modification externe : fichier des réglages modifié par un autre programme (`reglages.appliquer.modification-externe`, `.modification-externe-puis-changement`) ; inscription retirée dans les Réglages système (`reglages.lancer-a-l-ouverture-de-session.etat-reel`) ; micro débranché ou branché (`reglages.choisir-le-micro.*`) ; raccourci de macOS désactivé (`raccourci.refuser-un-raccourci-de-macos.desactive-dans-macos`).

## Vérifications manuelles
- [ ] Interface touchée : rendu mesuré de la fenêtre des Réglages (taille fixe 560 × 460 pt, seule largeur supportée), sur l'application construite, dans les six langues de l'interface et en pseudo-traduction +30 %, avec le contenu le plus long attendu : nom de langue de dictée le plus long que macOS propose sur le Mac de test, micro au nom de 80 caractères, micro choisi débranché (« … (débranché) »), chacun des quatre messages du raccourci, message « Impossible d'activer le lancement à l'ouverture de session. », message « Impossible d'enregistrer les réglages. ». Mesurer par l'accessibilité (cadres des éléments) : aucun élément hors de la fenêtre, aucun contrôle essentiel tronqué ou recouvert, aucun libellé réduit à moins de 3 caractères, la fenêtre ne change pas de taille à l'apparition d'un message.
- [ ] Lancement à l'ouverture de session réel : cocher la case, fermer puis rouvrir la session macOS : l'application démarre ; décocher, rouvrir la session : elle ne démarre pas. (Le niveau 2 n'utilise qu'un faux service de lancement ; ouvrir une session ne s'automatise pas.)
- [ ] Micro réellement branché puis débranché pendant une dictée (casque USB ou Bluetooth) : la dictée s'arrête, le texte reconnu est écrit, la suivante utilise le micro de macOS, les Réglages montrent « (débranché) ». (Aucun second micro n'est requis par les tests automatiques.)
- [ ] VoiceOver dans les Réglages : ordre de lecture et de tabulation du plan de design, message du raccourci annoncé à son apparition.
