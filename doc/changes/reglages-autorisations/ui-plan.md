# Plan d'interface — reglages-autorisations

Rédigé par le designer le 08/12/2026, d'après `proposal.md`, `spec-extract.md`, `doc/specs/reglages-autorisations.md`, `technical-plan.md` (dernière section : points soumis au designer), `doc/design/evaluation-reglages-autorisations.md` et `doc/design/maquettes-reglages-autorisations.html` (option A, validée par l'humain le 08/12/2026), le plan d'interface du changement `reglages` (fenêtre existante), celui du changement `accueil` (pastille, phrases, boutons) et celui du changement `icone-et-menu` (menu de l'icône), les catalogues `crates/macos/locales/<langue>/vox.ftl`.

Ce plan précise ce que l'évaluation a validé ; il ne rouvre aucun choix validé. Les écarts à la spécification qu'il introduit sont réunis dans « Écarts à reporter par le QA ». Les valeurs en points sont celles de la spécification (calculées, à confirmer sur le dessin réel au niveau 3).

## Écrans et composants touchés

- Fenêtre « Réglages » : le quatrième groupe « Accueil » (bouton « Ouvrir l'accueil » et sa phrase d'aide) devient le groupe « Autorisations » ; mise en page revue (écarts, zones de message). Taille de la fenêtre inchangée : 560 × 580 pt de contenu.
- Section « Autorisations » : deux lignes (« Accès au micro », « Accessibilité »), chacune avec une pastille, un nom, un état écrit et au plus un bouton ; une zone de message sous la seconde ligne.
- Zones de message de la fenêtre : six zones (quatre sous un contrôle, une sous « Lancer à l'ouverture de session », une sous la ligne « Accessibilité »), nouvelle largeur et nouvelle hauteur.
- Menu de l'icône : une entrée « Accueil » de plus, entre « Réglages… » et le second séparateur.
- Inchangés : l'Accueil (fenêtre, textes, boutons « Ouvrir les réglages… » de l'Accueil), l'icône, le panneau d'écoute, tous les autres contrôles des Réglages (contenu, texte, ordre).

## Patrons et composants réutilisés

- Patron suivi : fenêtre de réglages de macOS 26 pour la fenêtre (groupes arrondis, libellé à gauche, bouton à droite) ; ligne de « Confidentialité et sécurité » de Réglages Système pour une autorisation (état visible là où on la règle, bouton dans la ligne). Loi de Jakob.
- Composants existants repris sans changement de nature :
  - groupe arrondi (`NSBox`, `quaternarySystemFill`, bord `separatorColor`) ;
  - pastille de l'Accueil : symboles `checkmark.circle.fill` en `systemGreen` (accordée) et `exclamationmark.circle.fill` en `systemOrange` (non accordée), 16 × 16 pt, taille explicite ;
  - bouton poussoir standard (comme « Rétablir le raccourci par défaut ») ;
  - séparateur d'un pixel en `separatorColor` (patron de l'Accueil) ;
  - zone de message des Réglages : pictogramme `exclamationmark.triangle.fill` de 12 pt en `systemOrange`, écart de 4 pt, texte de 11 pt en `labelColor`, retour à la ligne par mots ;
  - phrases d'état, « Autoriser le micro » et message de nouvelle version : textes de l'Accueil, au catalogue, sans copie.
- Aucun composant nouveau. Aucun patron nouveau, aucune palette nouvelle, aucun geste nouveau, aucun raccourci clavier nouveau.
- Navigation : l'entrée « Accueil » du menu de l'icône est la décision de navigation déjà prise avec l'humain (proposition, 08/12/2026). Ce plan ne l'étend pas : un seul élément de menu standard, sans équivalent clavier, sans sous-menu.
- Écarts au patron existant, justifiés :
  - zones de message sous toute la largeur du groupe (488 pt) au lieu de la colonne des contrôles (296 pt), une ligne au lieu de deux sous quatre contrôles : supprime 136 pt de vides réservés (évaluation, section 2) ; le message commence au bord gauche du groupe, comme une note sous une ligne dans Réglages Système ;
  - écart de 16 pt entre groupes au lieu de 12 pt, écart de 22 pt dans un groupe au lieu de 46 pt : la proximité est rétablie (22 pt dans un groupe, 32 pt visibles entre groupes) ;
  - boutons de la section plus courts que ceux de l'Accueil pour la même action (« Réglages d'accessibilité… » contre « Ouvrir les réglages d'accessibilité ») : ceux de l'Accueil ne tiennent pas dans la place à +30 % (évaluation, section 5).
- Fondations (tokens sémantiques, jamais de couleur brute) : `windowBackgroundColor`, `quaternarySystemFill`, `separatorColor`, `labelColor` (tout texte, y compris les noms, les états et les messages), `systemGreen` et `systemOrange` (pastilles et pictogramme de message seulement), `keyboardFocusIndicatorColor` (anneau de focus standard). Police système : 13 pt (noms, boutons), 11 pt (états, messages). Clair, sombre, contraste augmenté et transparence réduite suivent le système. Aucun texte en orange ni en vert.

## Fenêtre « Réglages » : mise en page

### Contenu et ordre

Quatre groupes arrondis, de haut en bas, sans titre de groupe : « Raccourci », « Langue et micro », « Sons et démarrage », « Autorisations ». La section « Autorisations » est toujours le dernier groupe.

### Taille et place

- Fenêtre : 560 × 580 pt de contenu (608 pt avec la barre de titre), taille fixe, identique dans tous les états et dans les six langues, texte réel ou allongé de 30 %. Elle tient sur le plus petit écran visé (616 pt de zone utile). Largeur : une seule, fixe ; aucun cas de largeur minimale ou maximale à traiter.
- Grille horizontale inchangée : marges de 20 pt, groupes de 520 pt, largeur utile 488 pt, colonne des libellés 180 pt, colonne des contrôles 296 pt.
- Hauteurs verticales (constantes dérivées l'une de l'autre, assertion de compilation : total 579 pt dans 580 pt) :
  - marge haute 20, « Raccourci » 86, écart 16, « Langue et micro » 172, écart 16, « Sons et démarrage » 116, écart 16, « Autorisations » 117, marge basse 20 : 579 pt, 1 pt de réserve.
  - Dans un groupe : contrôle de 24 pt, 2 pt, zone de message de 16 pt, 4 pt, contrôle suivant : pas de 46 pt, écart de 22 pt entre bords.
  - « Rétablir le raccourci par défaut » : à 22 pt sous le bord bas du contrôle « Raccourci », aligné à droite sur le bord droit du contenu du groupe.
  - Écart visible entre groupes : 8 + 16 + 8 = 32 pt, strictement supérieur à l'écart de 22 pt dans un groupe (loi de proximité).
- Zones de message (six, toujours réservées, jamais déplacées) :
  - sous « Raccourci », « Langue de dictée », « Micro » et la case des bips : 488 pt de large, 16 pt de haut (une ligne) ; bord gauche = bord gauche du contenu du groupe (non celui de la colonne des contrôles) ; le retrait de 22 pt sous les cases disparaît ;
  - sous « Lancer à l'ouverture de session » et sous la ligne « Accessibilité » : 488 pt de large, 30 pt de haut (deux lignes).
  - Texte : 472 pt utiles (488 moins le pictogramme de 12 pt et son écart de 4 pt). Pire cas à une ligne : l'allemand « Dieser Kurzbefehl würde Text eingeben: ⌘ oder ⌃ hinzufügen. » (60 caractères, 78 avec +30 %, environ 430 pt, marge de 42 pt) ; « Impossible d'enregistrer les réglages. » en allemand (49, 64 avec +30 %, environ 352 pt). Sous « Lancer à l'ouverture de session », le pire cas français (65, 85 avec +30 %, environ 467 pt, plus 16 pt de pictogramme) frôle une ligne : deux lignes réservées, sans estimation optimiste.
  - Le message de la zone d'une ligne n'est jamais tronqué ; s'il dépassait, le test de niveau 3 `reglages.mettre-en-page.message-sur-une-ligne` le fait échouer (la solution est alors de raccourcir le texte, jamais de réduire la police ni de tronquer).
- Un message qui apparaît ou disparaît ne déplace aucun élément et ne change pas la taille de la fenêtre (`reglages.mettre-en-page.message-ne-deplace-rien`).
- Vide réservé restant : 30 pt sous la ligne « Accessibilité » quand le message de nouvelle version est absent (cas courant). C'est le seul vide du groupe ; il est assumé, car un message qui apparaît ne doit rien déplacer (5 % de la hauteur de la fenêtre).
- Marges basses des groupes : les hauteurs de la spécification laissent des marges basses de 4 à 8 pt selon le groupe (valeurs calculées). Elles sont à mesurer au niveau 3 ; si une asymétrie visible apparaît, le développeur la signale au designer avant de changer une hauteur : aucun point de plus n'est disponible (réserve de 1 pt).

### États de la fenêtre

- Ouverture : la fenêtre se montre aussitôt avec la dernière section d'autorisations connue (jamais de ligne vide ni de flash sans contenu), puis l'état est relu une fois auprès de macOS ; si l'état a changé depuis, la section se corrige sur place sans bouger quoi que ce soit d'autre ; un état changé pendant que les Réglages étaient fermés peut être annoncé à VoiceOver à ce premier relevé (hypothèse acceptée, une seule annonce).
- Réouverture : champ d'essai vidé, attente d'un geste annulée, messages transitoires retirés, comme aujourd'hui. Le message de nouvelle version n'est pas un message transitoire : il suit l'état des autorisations, il n'est pas retiré par la remise à zéro.
- Aucun focus à l'ouverture ; aucun bouton par défaut (Retour n'actionne rien dans la section).
- Chargement : aucun indicateur ; la section montre un état connu dès l'ouverture. Désactivé : aucun contrôle n'est désactivé, ni pendant une dictée. Erreur : voir « Section Autorisations ».
- Une mise à jour de la section ne passe jamais la fenêtre devant, n'active pas l'application et ne déplace pas le focus, sauf la règle du focus ci-dessous.

## Pour chaque composant

### Section « Autorisations »

- Contenu attendu : deux lignes, toujours dans cet ordre (« Accès au micro », « Accessibilité »). Chaque ligne : pastille, nom (une ligne de 13 à 18 caractères), état (une ligne de 8 à 14 caractères), et au plus un bouton (une ligne, 18 à 28 caractères). Message de nouvelle version sous la seconde ligne (une à deux lignes de 11 pt, 64 à 83 caractères selon la langue).
- Taille et place :
  - groupe de 520 × 117 pt ; deux lignes de 40 pt séparées d'un trait d'un pixel (de la marge interne gauche à la marge interne droite) ; puis 2 pt, zone de message de 30 pt, 4 pt (40 + 1 + 40 + 2 + 30 + 4 = 117) ;
  - pastille : 16 pt, au bord gauche du contenu du groupe, centrée verticalement dans sa ligne ;
  - nom (13 pt) et état (11 pt, dessous, même bord gauche) : bloc de 35 pt centré verticalement ; colonne de 164 pt ; bord gauche du nom à 20 pt du bord gauche de la pastille (écart visible de 4 pt entre le dessin de la pastille et le texte ; voir point ouvert 5) ;
  - bouton : poussoir standard, 24 pt de haut au moins, largeur de son libellé, centré verticalement dans la ligne, aligné à droite sur le même bord que « Rétablir le raccourci par défaut » (loi de continuité : même place pour les deux boutons de la fenêtre).
- États (la présence du bouton fait partie de l'état) :
  - Tout accordé : deux pastilles vertes, « Accordée », aucun bouton, zone de message vide.
  - Micro jamais demandé : pastille orange, « Non accordée », bouton « Autoriser le micro ».
  - Micro refusé : pastille orange, « Non accordée », bouton « Réglages du micro… ». Même bouton (même place, même identifiant) que « Autoriser le micro » dont le titre change ; le focus éventuel reste sur lui, avec la notification d'accessibilité « titre changé » (règle de l'Accueil).
  - Accessibilité non accordée : pastille orange, « Non accordée », bouton « Réglages d'accessibilité… ».
  - Nouvelle version : état précédent, plus le message de l'Accueil dans la zone de message de la section, tant que l'accessibilité n'est pas accordée.
  - Les deux manquantes : les deux boutons, un par ligne.
  - Après un clic sur « Autoriser le micro » sans réponse : rien ne change (ligne et bouton inchangés), le bouton n'est pas désactivé.
  - Page des Réglages système refusée par macOS : aucun message, aucun changement (règle de l'Accueil).
  - Vide, chargement, désactivé, erreur : sans objet.
- Clavier et accessibilité :
  - Ordre de tabulation et de lecture : contrôles des Réglages (de « Raccourci » à « Lancer à l'ouverture de session »), puis bouton de la ligne micro, puis bouton de la ligne accessibilité, chacun seulement s'il est visible. Tout accordé : Tab ne s'arrête sur aucun élément de la section.
  - Une phrase par ligne, élément texte dont la valeur est la phrase de l'Accueil (« Micro : non accordée. Pour entendre votre voix. », « Accessibilité : accordée. Pour écrire le texte… »). Le nom visible, l'état visible, la pastille, le trait et le cadre du groupe sont cachés à l'accessibilité (la phrase dit tout une fois). Le nom visible « Accès au micro » n'est pas un nom accessible : un seul élément de la fenêtre se nomme « Micro » (le menu local).
  - Noms accessibles des boutons : leur libellé visible, uniques dans la fenêtre (« Autoriser le micro », « Réglages du micro… », « Réglages d'accessibilité… », et dans les six langues voir « Textes »). Aucun ne coïncide avec un autre contrôle de la fenêtre.
  - Identifiants : `vox.reglages.autorisation-micro`, `vox.reglages.autorisation-micro.bouton`, `vox.reglages.autorisation-accessibilite`, `vox.reglages.autorisation-accessibilite.bouton`, `vox.reglages.autorisation-accessibilite.message`.
  - Bouton masqué : hors de l'arbre d'accessibilité et hors de la boucle de tabulation.
  - Atteignable au clavier : comme « Rétablir le raccourci par défaut » et les boutons de l'Accueil, les boutons suivent le réglage « Navigation au clavier » de macOS pour Tab ; le critère de niveau 3 `reglages.agir-sur-une-autorisation.au-clavier` doit donc se jouer comme ceux de l'Accueil, sans dépendre de ce réglage du Mac de test. VoiceOver atteint les boutons dans tous les cas.
  - Focus visible : anneau de focus standard. Focus après mise à jour : jamais sur un bouton retiré ; il passe au bouton de l'autre ligne s'il est visible, sinon à la fenêtre (même règle que `accueil.guider.focus-apres-mise-a-jour`).
  - Annonce VoiceOver : au changement d'état d'une ligne, la phrase de la ligne, une seule fois même si l'Accueil et les Réglages sont visibles ; aucune à l'ouverture, ni fenêtre fermée. Le message de nouvelle version, état durable, n'est pas annoncé à son apparition ni à son retrait (la phrase de la ligne « Accessibilité » le couvre).
  - Cibles : boutons de 24 pt de haut au moins, mesurés sur le dessin réel (sinon `controlSize` grand) ; lignes de 40 pt. Écran non tactile : les 44 × 44 pt du tactile ne s'appliquent pas.
- Textes : voir « Textes ». Tiennent avec +30 % (calculs ci-dessous).
- Pire cas de largeur (texte allongé de 30 %, arrondi à l'entier supérieur ; 6,8 pt par caractère en 13 pt, 5,5 pt en 11 pt) :
  - nom : colonne de 164 pt ; au plus 18 caractères avant allongement (24 après, 163 pt) : « Acceso a micrófono » et « Acesso a microfone » (18) tiennent avec 1 pt de réserve, valeur calculée à confirmer par la mesure réelle ;
  - état : 14 caractères au plus (« Non consentita »), 19 avec +30 %, environ 105 pt dans 164 pt ;
  - bouton : zone disponible de 292 pt à droite du nom (valeur de la spécification) ; le plus long libellé (it « Impostazioni accessibilità… », 27 caractères, 36 avec +30 %) fait environ 245 pt + 24 pt de marges = 269 pt : réserve de 23 pt ; il ne recouvre ni le nom ni la pastille ;
  - message de nouvelle version : 472 pt utiles, deux lignes (944 pt) ; le plus long (allemand, 83 caractères, 108 avec +30 %, environ 594 pt) tient sur deux lignes avec une réserve confortable, jamais tronqué.
- Actions asynchrones :
  - Double clic sur un bouton : second clic sur le même bouton à moins d'1 s ignoré ; « Autoriser le micro » ne fait rien tant que macOS n'a pas répondu ; une demande de page des Réglages système par clic retenu. Règles de l'Accueil, garde partagée : un clic dans l'Accueil puis un dans les Réglages à moins d'1 s ne font qu'une demande, voulu.
  - Chargement d'une réponse : la ligne reste « Non accordée » jusqu'à la réponse ; aucun indicateur ; le bouton reste cliquable (le cas d'usage ignore).
  - Réponse tardive de macOS après fermeture des Réglages : rien ne s'ouvre ni ne s'affiche ; l'état est relu à la réouverture.
  - Changement de sélection : sans objet (aucune liste, aucune sélection).
  - Clic sur un bouton retiré entre-temps : ignoré, sans message.
  - Réglages et Accueil ouverts ensemble : les deux montrent le même état au même moment.
  - Pendant une dictée : la section reste active, la dictée n'est ni arrêtée ni touchée.
- Règles appliquées : Jakob et consistance externe (patron de Confidentialité et sécurité, termes de macOS, mêmes pastilles et mêmes mots que l'Accueil) ; Hick (aucun choix de plus quand tout est accordé, un geste quand il manque quelque chose) ; proximité (état et bouton dans la ligne de l'autorisation, message sous la ligne concernée) ; continuité (bouton à droite, sur le même bord que « Rétablir ») ; Fitts (cibles de 24 pt au moins) ; contraste et couleur (état porté par la forme de la pastille, le mot et la présence du bouton, jamais par la couleur seule).

### Pastille d'état

- Contenu attendu : coche verte (accordée) ou point d'exclamation orange (non accordée). Aucun texte.
- Taille et place : 16 × 16 pt, bord gauche du contenu du groupe, centrée dans la ligne de 40 pt.
- États : accordée, non accordée.
- Clavier et accessibilité : cachée à l'accessibilité ; la phrase de la ligne porte l'état. L'information n'est jamais portée par la couleur seule : forme, mot « Accordée » / « Non accordée » (dans la langue de l'interface) et bouton. Vert et orange système sont probablement sous 3:1 sur le fond du groupe en apparence claire (point déjà relevé dans l'Accueil) ; la forme et le texte portent l'état, la pastille est redondante (WCAG 1.4.11 : information non portée par ce seul graphique). Mesure au test final.

### Nom et état de la ligne

- Contenu attendu : nom d'une ligne (« Accès au micro », « Accessibilité »), état d'une ligne (« Accordée », « Non accordée ») ; voir « Textes ».
- Taille et place : nom 13 pt `labelColor`, état 11 pt `labelColor`, colonne de 164 pt, une ligne chacun, jamais tronqués ; centrés verticalement avec la pastille.
- États : deux (accordée, non accordée).
- Clavier et accessibilité : textes statiques cachés à l'accessibilité (la phrase de la ligne les remplace) ; hors de la boucle de tabulation.

### Zone de message de la section

- Contenu attendu : le message de nouvelle version (« Nouvelle version : désactivez puis réactivez MALOREAN_VOX dans Accessibilité. »), une à deux lignes, ou vide.
- Taille et place : 488 pt × 30 pt, sous la ligne « Accessibilité », bord gauche du contenu du groupe ; pictogramme d'avertissement de 12 pt en `systemOrange`, texte 11 pt `labelColor`.
- États : vide (réservée, rien de dessiné, absente de l'arbre d'accessibilité) ; rempli. Retiré dès que l'accessibilité est accordée.
- Clavier et accessibilité : texte statique, valeur = le message, lu juste après la phrase de la ligne « Accessibilité » et avant le bouton de cette ligne ; pictogramme caché. Identifiant `vox.reglages.autorisation-accessibilite.message`. Hors de la boucle de tabulation.

### Les cinq autres zones de message

- Contenu, couleurs, états et identifiants inchangés (plan d'interface du changement `reglages`) ; seules changent la largeur (488 pt), la place (bord gauche du groupe) et la hauteur (16 pt sauf « Lancer à l'ouverture de session » : 30 pt), détaillées plus haut.
- Un message d'échec s'affiche sous le contrôle dont le changement a échoué, jamais ailleurs.

### Bouton « Rétablir le raccourci par défaut »

- Contenu, taille et état inchangés ; remonté à 22 pt sous le contrôle « Raccourci » (au lieu de 44 pt), toujours aligné à droite.

### Entrée « Accueil » du menu de l'icône

- Contenu attendu : un titre d'une ligne, un mot (9 à 11 caractères). Texte identique, dans chaque langue, au titre de la fenêtre de l'Accueil.
- Taille et place : élément de menu standard, entre « Réglages… » et le second séparateur ; largeur automatique du menu (le plus long libellé du menu reste « Interrompi dettatura » ou « Démarrer la dictée »). Ordre : dictée, séparateur, « Réglages… », « Accueil », séparateur, « Quitter ».
- Points de suspension : aucun. « Accueil » montre une fenêtre d'information et ne demande rien de plus (décision de la session principale) ; « Réglages… » en garde.
- États : toujours actif, y compris pendant une dictée, sans autorisation et après « Quitter » (le domaine ignore ce qui n'a plus de sens). Aucun chargement, aucune erreur. Le menu ne lit jamais l'état de l'Accueil : un choix quand l'Accueil est déjà ouvert le ramène devant.
- Clavier et accessibilité : aucun équivalent clavier (`menu.proposer.ordre`). Navigation standard de `NSMenu` (flèches, Retour ou Espace, Échap, premières lettres). Nom accessible = le titre, unique dans le menu dans les six langues (vérifié sur la table ci-dessous). Identifiant `vox.menu.accueil`. Rôle élément de menu. Le choix de « Accueil » met MALOREAN_VOX et la fenêtre « Accueil » au premier plan (`menu.proposer.accueil-deja-ouvert`), comme toute ouverture de l'Accueil aujourd'hui ; il ne change ni les Réglages ouverts ni aucun réglage.
- Asynchrone : deux choix rapprochés (100 ms) donnent une seule fenêtre ; un choix après « Quitter » est ignoré (critères `menu.proposer.accueil-*`).
- Règles appliquées : Jakob (menu d'état standard), Hick (un élément, pas de sous-menu), consistance (même mot que le titre de la fenêtre qu'il ouvre).

## Textes

Catalogue Fluent de chaque langue (`crates/macos/locales/<langue>/vox.ftl`), source unique ; aucun texte en dur, aucune phrase construite par concaténation ; textes non vides, sans espace au début ni à la fin ; points de suspension en un seul caractère `…` ; chaque nom de ligne 18 caractères au plus, chaque état 14 au plus, chaque bouton 28 au plus (limites de la spécification, respectées ci-dessous). Registre : celui des catalogues de l'Accueil (même vocabulaire que ses phrases d'état et ses boutons).

Règles de décision appliquées :
- Le bouton court est le bouton de l'Accueil sans son verbe d'ouverture, suivi de `…`, sauf si le résultat dépasse 28 caractères.
- Un nom ou un état s'accorde avec ce qu'il qualifie, comme dans les phrases de l'Accueil.
- Une forme qui dépasse une limite de la spécification n'est pas retenue, même plus idiomatique.

Table finale (clé, id Fluent, texte par langue) :

- `SettingsMicrophoneAccess` (`reglages-acces-micro`) :
  - fr « Accès au micro » ; de « Mikrofonzugriff » ; en « Microphone Access » ; es « Acceso a micrófono » ; it « Accesso microfono » ; pt-BR « Acesso a microfone ».
- `SettingsAccessibility` (`reglages-accessibilite`) :
  - fr « Accessibilité » ; de « Bedienungshilfen » ; en « Accessibility » ; es « Accesibilidad » ; it « Accessibilità » ; pt-BR « Acessibilidade ».
- `SettingsStateGranted` (`reglages-etat-accordee`, état de la ligne micro) :
  - fr « Accordée » ; de « Erlaubt » ; en « Allowed » ; es « Permitido » ; it « Consentito » ; pt-BR « Permitido ».
- `SettingsStateNotGranted` (`reglages-etat-non-accordee`, état de la ligne micro) :
  - fr « Non accordée » ; de « Nicht erlaubt » ; en « Not allowed » ; es « No permitido » ; it « Non consentito » ; pt-BR « Não permitido ».
- `SettingsAccessibilityStateGranted` (`reglages-accessibilite-etat-accordee`, clé nouvelle, état de la ligne accessibilité) :
  - fr « Accordée » ; de « Erlaubt » ; en « Allowed » ; es « Permitida » ; it « Consentita » ; pt-BR « Permitida ».
- `SettingsAccessibilityStateNotGranted` (`reglages-accessibilite-etat-non-accordee`, clé nouvelle) :
  - fr « Non accordée » ; de « Nicht erlaubt » ; en « Not allowed » ; es « No permitida » ; it « Non consentita » ; pt-BR « Não permitida ».
- `SettingsMicrophoneSettings` (`reglages-reglages-du-micro`) :
  - fr « Réglages du micro… » ; de « Mikrofoneinstellungen… » ; en « Microphone Settings… » ; es « Ajustes del micrófono… » ; it « Impostazioni microfono… » ; pt-BR « Ajustes do microfone… ».
- `SettingsAccessibilitySettings` (`reglages-reglages-d-accessibilite`) :
  - fr « Réglages d'accessibilité… » ; de « Bedienungshilfen öffnen… » ; en « Accessibility Settings… » ; es « Ajustes de accesibilidad… » ; it « Impostazioni accessibilità… » ; pt-BR « Ajustes de acessibilidade… ».
- `MenuWelcome` (`menu-accueil`, égal à `accueil-titre-fenetre` dans chaque langue) :
  - fr « Accueil » ; de « Willkommen » ; en « Welcome » ; es « Bienvenida » ; it « Benvenuto » ; pt-BR « Boas-vindas ».
- Réutilisés tels quels : `accueil-autoriser-le-micro` (bouton de la ligne micro, jamais demandée), `accueil-nouvelle-version`, les quatre phrases d'état `accueil-micro-*` et `accueil-accessibilite-*` (noms accessibles des lignes).
- Retirés : `reglages-ouvrir-l-accueil` et `reglages-ouvrir-l-accueil-aide` dans les six langues.
- Compte : `TextKey::ALL` passe de 57 à 64 (−2, +6 de l'architecte, +1 menu, +2 états propres à la ligne accessibilité) au lieu de 62.

Décisions sur les points soumis par l'architecte :
- Allemand, bouton accessibilité : « Bedienungshilfen öffnen… » (24 caractères) confirmé. La forme alignée « Bedienungshilfen-Einstellungen… » compte 31 caractères (> 28) ; « Einstellungen Bedienungshilfen… » aussi ; « Bedienungshilfen… » seul répéterait le nom de la ligne sans dire ce que fait le bouton. Le verbe « öffnen » est celui du bouton de l'Accueil (« Bedienungshilfen-Einstellungen öffnen ») : le registre est gardé, le verbe aussi. À +30 % : 32 caractères, environ 218 pt + 24 pt de marges = 242 pt dans 292 pt.
- Allemand, bouton micro : « Mikrofoneinstellungen… » (22 caractères), écriture en un mot de l'Accueil (« Mikrofoneinstellungen öffnen »), non « Mikrofon-Einstellungen… » de la spécification : une même langue n'écrit pas le même mot de deux façons dans la même application. À +30 % : 29 caractères, environ 197 pt + 24 pt = 221 pt.
- Allemand, asymétrie entre les deux boutons (l'un sans verbe, l'autre avec « öffnen ») : acceptée, imposée par la limite de 28 ; les deux se lisent comme des actions et leurs noms sont distincts.
- Italien, bouton accessibilité : « Impostazioni accessibilità… » (27 caractères) confirmé. La spécification le donne déjà sans « di » (« Impostazioni di accessibilità… » compte 30 caractères) : pas d'écart avec la spécification.
- Espagnol, italien, portugais, accord de genre : les noms de ligne sont masculins (« acceso », « accesso » ; « Accesibilidad », « Accessibilità » et « Acessibilidade » sont féminins). Les phrases de l'Accueil accordent déjà « permitido / consentito / permitido » pour le micro et « permitida / consentita / permitida » pour l'accessibilité. Un état « Permitido » sous « Accesibilidad » serait faux et contredirait, dans la même fenêtre, la phrase lue pour la même ligne. Décision : deux clés d'état propres à la ligne accessibilité (table ci-dessus), identiques à celles du micro en français, allemand et anglais, accordées en espagnol, italien et portugais. Le français garde « Accordée » partout (accord avec « autorisation » sous-entendu, comme dans l'Accueil). Longueurs : « Non consentita » (14) est la plus longue, dans la limite de 14. C'est un écart à la spécification (voir ci-dessous).
- Portugais du Brésil, nom de la ligne micro : « Acesso a microfone » (18 caractères, dans la limite de 18) au lieu de « Acesso microfone », qui n'est pas du portugais. « Acesso ao microfone » (19) dépasse la limite et n'est pas retenu ; « Acesso a microfone » suit la même construction sans article que l'espagnol « Acceso a micrófono », dans la même limite. À +30 % : 24 caractères, environ 163 pt dans 164 pt (la réserve est de 1 pt : à confirmer par la mesure réelle ; si elle échoue, le repli est « Uso do microfone », 16 caractères, à décider alors avec le designer).
- Italien, nom de la ligne micro : « Accesso microfono » conservé (17 caractères) : « Accesso al microfono » (21) dépasse la limite ; la forme sans article est un libellé acceptable en italien dans une ligne de réglages.
- Menu de l'icône : « Accueil » sans points de suspension dans les six langues, texte égal au titre de la fenêtre de l'Accueil de la langue ; un contrôle du catalogue peut vérifier l'égalité `menu-accueil` = `accueil-titre-fenetre`.

Noms accessibles uniques (vérifié sur ces textes dans les six langues) : dans la fenêtre « Réglages », « Autoriser le micro » / « Réglages du micro… » / « Réglages d'accessibilité… » et leurs équivalents ne coïncident entre eux ni avec un autre contrôle (« Micro » : menu local ; « Rétablir le raccourci par défaut » ; etc.). Dans le menu : « Démarrer la dictée » (ou « Arrêter… »), « Réglages… », « Accueil », « Quitter » (équivalents), distincts dans chaque langue.

## Actions asynchrones (récapitulatif)

- Ouverture des Réglages : fenêtre montrée aussitôt, état relu une fois ; correction silencieuse et sans saut.
- Double clic, second clic, réponse sans fin, réponse tardive, clic sur un bouton retiré, ouverture refusée : voir « Section Autorisations ».
- Mise à jour d'état pendant que d'autres fenêtres sont devant : aucune fenêtre ne passe devant, aucune prise de focus ; l'annonce VoiceOver n'est faite que si la fenêtre est visible et une seule fois.
- Menu : voir « Entrée Accueil du menu de l'icône ».
- Aucun changement de taille entre états : fenêtre à taille fixe (pas d'onglets) calculée sur le plus haut des états et sur la langue la plus longue à +30 % ; seule la zone de message de la section est réservée pour l'état le plus chargé.

## Règles appliquées

- Loi de Jakob et consistance externe : Réglages Système (état et action dans la ligne d'une autorisation), pastilles et mots de l'Accueil, termes de macOS dans chaque langue, points de suspension d'Apple (un seul caractère `…` pour un bouton qui ouvre autre chose ; « Autoriser le micro » sans, car il demande sur place).
- Loi de Hick : aucun contrôle de plus quand tout est accordé ; un seul bouton par ligne.
- Proximité et espace blanc : 22 pt dans un groupe, 32 pt visibles entre groupes, « Rétablir » près de son contrôle, message sous le contrôle concerné.
- Continuité : un bord gauche commun (messages au bord du groupe), un bord droit commun pour les boutons (« Rétablir », boutons de la section).
- Hiérarchie typographique : 13 pt pour noms et boutons, 11 pt pour états et messages.
- Contraste et théorie des couleurs : jetons sémantiques, texte en `labelColor` partout (au moins 4,5:1 en clair et en sombre), vert et orange réservés aux pastilles et au pictogramme, information jamais portée par la couleur seule.
- Loi de Fitts : cibles d'au moins 24 pt.
- Architecture de l'interface : taille fixe calculée sur le pire cas, zones réservées qui ne déplacent rien, noms accessibles uniques, identifiants stables, textes au catalogue sans concaténation, l'interface ne porte aucune règle (elle montre la vue qu'on lui donne et poste les clics).
- Règles critiques du projet : non touchées (`panneau-d-ecoute.sans-focus` : aucune mise à jour ne prend le focus ni ne passe une fenêtre devant).

## Écarts à reporter par le QA (spécification `reglages-autorisations.md`)

- `reglages.parler-les-autorisations.textes-dans-les-six-langues` :
  - allemand, bouton de la page du micro : « Mikrofoneinstellungen… » au lieu de « Mikrofon-Einstellungen… » ;
  - portugais du Brésil, nom de la ligne micro : « Acesso a microfone » au lieu de « Acesso microfone » ;
  - ajout de deux textes (l'état accordé et l'état non accordé de la ligne accessibilité) : espagnol « Permitida » / « No permitida » ; italien « Consentita » / « Non consentita » ; portugais du Brésil « Permitida » / « Não permitida » ; identiques à ceux du micro en français, allemand et anglais. Le critère passe de sept à neuf textes par langue ; `reglages.parler-les-autorisations.place` couvre les deux textes de plus (14 caractères au plus) ; `reglages.montrer-les-autorisations.*` qui nomme l'état « Accordée » ou « Non accordée » pour la ligne accessibilité reste exact en français.
- `reglages.parler-les-autorisations.textes-dans-les-six-langues` et `.place` : aucun autre écart ; l'italien et l'allemand de l'accessibilité sont déjà ceux de la spécification.
- Constats sans écart : toutes les valeurs de mise en page (86, 172, 116, 117 ; 22 et 32 pt ; zones de 16 et 30 pt ; 520 × 117 ; 40 pt par ligne ; 292 pt pour un bouton) sont reprises telles quelles.

## Points ouverts

1. Mesure réelle : toutes les valeurs en points sont calculées. La réserve de 1 pt (579 pt dans 580 pt) et celle de 1 pt du nom de 18 caractères à +30 % (163 pt dans 164 pt) sont les plus étroites : si le niveau 3 les contredit, le développeur le signale au designer avant de changer une valeur.
2. Contraste des pastilles (vert et orange sur le fond du groupe) probablement sous 3:1 : état porté par la forme, le mot et le bouton ; mesure au test final.
3. Traductions : toutes à faire relire par une personne de chaque langue (en particulier « Bedienungshilfen öffnen… », « Acesso a microfone », « Accesso microfono », les états accordés en genre).
4. Orange pour « jamais demandée » : conservé comme dans l'Accueil (évaluation de l'Accueil, finition F2).
5. Écart entre la pastille et le nom : la spécification fixe le nom « à 20 pt de la pastille » et une zone de bouton de 292 pt, ce qui n'est cohérent qu'avec 20 pt mesurés du bord gauche de la pastille à celui du nom (écart visible de 4 pt, serré). Un écart visible de 12 pt (comme dans l'Accueil) donnerait une zone de bouton de 284 pt, avec une réserve de 15 pt pour le plus long bouton à +30 % : réalisable, mais il demande de reformuler `reglages.mettre-en-page.section-autorisations` ; à décider avec l'humain après la mesure réelle, non fait ici.
6. Marges basses des groupes (4 à 8 pt selon les hauteurs calculées) : voir « Fenêtre : mise en page ».
7. Zone de message de nouvelle version : 30 pt vides dans le cas courant, assumés.
8. Appui sur Tab : les boutons de la section suivent le réglage « Navigation au clavier » de macOS comme ceux de l'Accueil ; le critère `reglages.agir-sur-une-autorisation.au-clavier` doit s'écrire sans en dépendre.
