# Relecture des traductions de l'interface

Relecture faite par un agent, en l'absence de relecteurs humains, des catalogues `crates/macos/locales/<langue>/vox.ftl` (allemand, anglais, espagnol, italien, portugais du Brésil) et des textes système `crates/app/lproj/<langue>.lproj/InfoPlist.strings`. Référence : le français.

## Méthode et limites de cette relecture

- Les noms officiels de macOS (Réglages Système, Confidentialité et sécurité, Accessibilité, Micro…) viennent de la connaissance de l'agent, **pas d'une mesure sur un Mac réglé dans chaque langue**. Chaque proposition portant sur un terme macOS porte donc une confiance : « sûr » ou « à confirmer sur un Mac de la langue ».
- Les longueurs sont comptées en caractères sur les catalogues réels (mesurées). Les largeurs en points suivent la formule du dépôt (6,8 pt par caractère en 13 pt, 5,5 pt en 11 pt, pseudo-traduction +30 % arrondie au supérieur).
- Limites de la spécification utilisées pour vérifier chaque proposition :
  - Section « Autorisations » des Réglages : nom de ligne 18 caractères au plus, état 14 au plus, bouton 28 au plus (`reglages.parler-les-autorisations.place`). Ces neuf textes sont **figés par la spécification** : aucune proposition ci-dessous ne les touche.
  - Textes du panneau d'écoute : 80 caractères au plus (104 après +30 %, test existant), deux lignes dans 520 pt.
  - Messages sous un contrôle des Réglages : une ligne dans 472 pt, soit 65 caractères au plus (85 après +30 %, à 5,5 pt = 467 pt). Messages du lancement à l'ouverture de session et de nouvelle version : deux lignes au plus.
  - Libellés de ligne des Réglages (colonne de 180 pt) : 20 caractères au plus. Cases à cocher sur 488 pt : 54 au plus.
  - Phrases d'état de l'Accueil : 118 caractères au plus (pire cas français, trois lignes).
  - Textes figés par la spécification, non touchés : les neuf textes de la section « Autorisations », le titre de l'Accueil et l'entrée « Accueil » du menu, « Start Dictation », « All set: tap Right ⌘ to dictate. », « Tutto pronto: premi brevemente ⌘ destro per dettare. », « ⌘ rechts / derecha / destro / direita », « Dieser Kurzbefehl würde Text eingeben: ⌘ oder ⌃ hinzufügen. ».
- Classement : erreur (faux, ou incohérent avec la langue du système), maladresse (compréhensible mais peu naturel ou incohérent), choix de formulation (amélioration facultative).
- Aucun fichier de code ni de catalogue n'est modifié par ce document. Si une proposition est retenue, un test ancre le texte actuel : `crates/infrastructure/tests/mac/autorisations.rs` ligne 156 (phrase italienne de l'accessibilité).

## Allemand (9 corrections : 1 erreur, 3 maladresses, 5 choix de formulation)

- **Erreur** — `NSMicrophoneUsageDescription` et `NSSpeechRecognitionUsageDescription` : vouvoiement dans les textes système, tutoiement partout ailleurs.
  - Actuel : « MALOREAN_VOX hört das Mikrofon, um zu schreiben, was Sie diktieren. Der Ton bleibt auf Ihrem Mac: … » et « … wandelt Ihre Stimme mit der Spracherkennung Ihres Mac in Text um. … »
  - Proposition : « MALOREAN_VOX verwendet das Mikrofon, um zu schreiben, was du diktierst. Der Ton bleibt auf deinem Mac: Er wird weder gesendet noch aufgezeichnet. » et « MALOREAN_VOX wandelt deine Stimme mit der Spracherkennung deines Mac in Text um. Der Ton bleibt auf deinem Mac: Er wird weder gesendet noch aufgezeichnet. »
  - Raison : l'application dit « du » (« deine Stimme », « Überprüfe ») ; une boîte de dialogue en « Sie » rompt le ton. Au passage, « hört das Mikrofon » est un calque du français : on se sert du micro, on ne l'écoute pas.
  - Longueur : aucune limite dans la spécification (boîte du système) ; 145 et 154 caractères contre 140 et 151 aujourd'hui (mesurés), à peine plus longs.
- **Maladresse** — `panneau-d-ecoute`.
  - Actuel : « Zuhörfeld » ; proposition : « Zuhörfenster ».
  - Raison : « Feld » désigne un champ de saisie, et le catalogue l'emploie ainsi (« Passwortfeld »). Le panneau est une fenêtre.
  - Longueur : 12 caractères, sans limite imposée ; reste distinct de « Zuhöranzeige », « Mikrofonpegel » et « Meldung » (test de noms distincts).
- **Maladresse** — `message-dictee-arretee`.
  - Actuel : « Das Diktat wurde beendet. » ; proposition : « Das Diktat wurde unterbrochen. »
  - Raison : « beendet » dit qu'une dictée s'est terminée normalement ; le français dit qu'elle s'est arrêtée toute seule. L'italien dit déjà « interrotta ».
  - Longueur : 30 caractères, 80 au plus : respecté.
- **Maladresse** — `message-raccourci-touche-seule`.
  - Actuel : « Diese Taste kann nicht allein dienen: ⌘ oder ⌃ hinzufügen. » ; proposition : « Diese Taste allein reicht nicht: ⌘ oder ⌃ hinzufügen. »
  - Raison : « allein dienen » est un calque de « servir seule », non idiomatique.
  - Longueur : 53 caractères, 65 au plus : respecté. La variante « … allein verwendet werden … » ferait 68 et dépasserait : écartée.
- **Préférence** — `message-preparation-impossible` : seul texte de l'allemand à l'impératif en « du », les autres consignes étant à l'infinitif (« drücken », « deaktivieren »).
  - Actuel : « Die Sprache kann nicht vorbereitet werden: Überprüfe die Verbindung. » ; proposition : « Die Diktiersprache kann nicht vorbereitet werden: Verbindung überprüfen. »
  - Longueur : 72 caractères, 80 au plus : respecté.
- **Préférence** — `reglages-retablir-le-raccourci`.
  - Actuel : « Standardkurzbefehl wiederherstellen » ; proposition : « Standard-Kurzbefehl wiederherstellen ».
  - Raison : le trait d'union rend le mot long lisible ; la forme actuelle reste correcte.
  - Longueur : 36 caractères, au plus le plus long libellé déjà accepté (36, italien) : respecté.
- **Préférence** — `reglages-raccourci-aide`.
  - Actuel : « Klicken oder die Leertaste drücken, dann den neuen Kurzbefehl drücken. » (deux fois « drücken »)
  - Proposition : « Klicke oder drücke die Leertaste und gib dann den neuen Kurzbefehl ein. »
  - Raison : phrase plus fluide ; ne change pas de forme grammaticale à l'intérieur de la phrase. Texte lu par VoiceOver, pas de mise en page.
  - Longueur : 71 caractères contre 70 : aucune limite d'affichage.
- Voir aussi les deux points communs « langue préparée » et « Essai de la dictée » plus bas.

## Anglais (6 corrections : 1 maladresse, 5 choix de formulation)

- **Maladresse** — `reglages-lancer-a-l-ouverture-de-session`, `message-activation-impossible`, `message-desactivation-impossible`.
  - Actuel : « Launch at Login », « Couldn't turn on Launch at Login. », « Couldn't turn off Launch at Login. »
  - Proposition : « Open at login », « Couldn't set the app to open at login. », « Couldn't stop the app from opening at login. »
  - Raison : macOS dit « Open at Login » (menu du Dock, Éléments de connexion) : confiance moyenne, à confirmer sur un Mac anglais. De plus la case est en majuscules de titre (« Launch at Login ») alors que l'autre case de la même fenêtre est en minuscule de phrase (« Beep at start and end of dictation ») : le style des cases à cocher doit être le même. Les messages cessent de répéter le nom de la case.
  - Longueur : 13, 38 et 44 caractères ; messages 65 au plus : respecté ; case 54 au plus : respecté.
- **Préférence** — registre des messages : « Unable to prepare the language: check your connection. » et « The text could not be written. » sont formels, alors que les messages des Réglages emploient les contractions (« Couldn't save settings. », « can't »).
  - Proposition : « Couldn't prepare the language: check your connection. » (53) et « The text couldn't be written. » (29).
  - Longueur : 80 au plus : respecté.
- **Préférence** — `accueil-accessibilite-accordee` et `-non-accordee` : « To type the text and recognize the dictation shortcut in other apps. » est vague.
  - Proposition : « Accessibility: allowed. To type the dictated text and detect the dictation shortcut in other apps. » (98), et « not allowed » dans l'autre.
  - Longueur : 118 au plus : respecté.
- **Préférence** — textes système : « listens to the microphone to type what you dictate » calque le français « écoute le micro ». Proposition : « MALOREAN_VOX uses the microphone to type what you dictate. The sound stays on your Mac: it is neither sent nor recorded. » Pas de limite.
- Voir aussi les deux points communs plus bas.

## Espagnol (6 corrections : 1 maladresse, 5 choix de formulation)

- **Maladresse** — `touche-suppr` (touche d'effacement arrière ⌫).
  - Actuel : « Eliminar » ; proposition : « Borrar ».
  - Raison : « Eliminar » n'est pas le nom de la touche ; les claviers Mac espagnols l'impriment « borrar ». À confirmer sur un Mac espagnol (visionneuse de clavier).
  - Longueur : 6 caractères ; la limite de largeur de la touche n'est pas fixée par la spécification, mais le libellé est plus court : respecté.
- **Préférence** — `accueil-titre`.
  - Actuel : « Bienvenido a MALOREAN_VOX » ; proposition : « Te damos la bienvenida a MALOREAN_VOX ».
  - Raison : évite le masculin générique ; Apple emploie cette tournure. Le titre de fenêtre « Bienvenida » (figé) reste cohérent.
  - Longueur : 37 caractères, sans limite imposée (colonne de 448 pt, une ligne).
- **Préférence** — `reglages-raccourci-aide`.
  - Actuel : « Haz clic o pulsa Espacio y luego pulsa el nuevo atajo. » ; proposition : « Haz clic o pulsa la barra espaciadora y luego pulsa el nuevo atajo. »
  - Raison : nom usuel de la touche. Texte lu par VoiceOver : 67 caractères, pas de mise en page.
- **Préférence** — textes système : « escucha el micrófono » → « usa el micrófono ». Proposition : « MALOREAN_VOX usa el micrófono para escribir lo que dictas. El sonido se queda en tu Mac: no se envía ni se graba. » Pas de limite.
- Voir aussi les deux points communs et la décision sur la variante d'espagnol plus bas.

## Italien (4 corrections : 1 erreur, 3 choix de formulation)

- **Erreur (terminologie, confiance moyenne : à confirmer sur un Mac italien)** — « abbreviazione » pour « raccourci ».
  - Textes concernés : `reglages-raccourci`, `reglages-raccourci-aide`, `reglages-raccourci-en-attente`, `reglages-retablir-le-raccourci`, `message-raccourci-texte`, `message-raccourci-hors-des-formes`, `message-raccourci-de-macos`, `accueil-accessibilite-accordee` et `-non-accordee`.
  - Actuel : « Abbreviazione », « Fai clic o premi Spazio, poi premi la nuova abbreviazione. », « Premi un'abbreviazione… », « Ripristina abbreviazione predefinita », « Questa abbreviazione scriverebbe testo: aggiungi ⌘ o ⌃. », « Questo gesto non può essere un'abbreviazione. », « Questa abbreviazione è già usata da macOS. », « … riconoscere l'abbreviazione di dettatura nelle altre app. »
  - Proposition : « Scorciatoia », « Fai clic o premi la barra spaziatrice, poi premi la nuova scorciatoia. », « Premi una scorciatoia… », « Ripristina scorciatoia predefinita », « Questa scorciatoia scriverebbe testo: aggiungi ⌘ o ⌃. », « Questo gesto non può essere una scorciatoia. », « Questa scorciatoia è già usata da macOS. », « … riconoscere la scorciatoia di dettatura nelle altre app. »
  - Raison : les « scorciatoie da tastiera » sont le terme de macOS en italien ; « abbreviazione » est une abréviation de texte (sens proche de la substitution de texte) et fait croire à un raccourci de texte. Le plan d'interface du changement `reglages` a retenu « Abbreviazione » comme terme macOS sans le vérifier.
  - Longueurs : 11, 70, 22, 34, 53, 44, 40 et 107 caractères ; libellé de ligne 20 au plus, messages 65 au plus, phrase d'état 118 au plus, bouton 36 au plus : tout respecté.
  - Effet : le test qui fixe la phrase d'accessibilité italienne (`crates/infrastructure/tests/mac/autorisations.rs`) est à mettre à jour avec le catalogue. Le critère `interface.parler-la-langue-du-mac.accueil-en-italien` ne cite pas ce mot.
- **Préférence** — textes système : « ascolta il microfono » → « usa il microfono ». Proposition : « MALOREAN_VOX usa il microfono per scrivere ciò che detti. Il suono resta sul tuo Mac: non viene né inviato né registrato. » Pas de limite.
- Voir aussi les deux points communs plus bas.

## Portugais du Brésil (6 corrections : 3 maladresses, 3 choix de formulation)

- **Maladresse** — « iniciar sessão » est du portugais du Portugal ; le Brésil dit « login ».
  - Textes : `reglages-lancer-a-l-ouverture-de-session`, `message-activation-impossible`, `message-desactivation-impossible`.
  - Actuel : « Abrir ao iniciar sessão », « Não foi possível ativar a abertura ao iniciar sessão. », « Não foi possível desativar a abertura ao iniciar sessão. »
  - Proposition : « Abrir no login », « Não foi possível ativar a abertura no login. », « Não foi possível desativar a abertura no login. »
  - Raison : macOS en portugais du Brésil dit « Abrir no login » et « Itens de login » (confiance moyenne, à confirmer sur un Mac brésilien).
  - Longueur : 14, 44 et 47 caractères : respecté (case 54, messages 65 au plus).
- **Maladresse** — `touche-suppr`.
  - Actuel : « Apagar » ; proposition : « Delete ».
  - Raison : « Apagar » n'est pas le nom de la touche ; macOS et les claviers Mac brésiliens disent « Delete » (« Command + Delete »). Confiance moyenne.
  - Longueur : 6 caractères : respecté.
- **Maladresse** — textes système : « ouve o microfone » → « usa o microfone ». Proposition : « MALOREAN_VOX usa o microfone para escrever o que você dita. O som fica no seu Mac: não é enviado nem gravado. » Pas de limite.
- **Préférence** — `message-dictee-arretee` : « O ditado parou. » est familier ; proposition : « O ditado foi interrompido. » (26 ; limite 80 : respecté).
- Voir aussi les deux points communs plus bas.

## Points communs aux cinq langues

- **Préférence (5 textes)** — `preparation-de-la-langue` : « la langue » seule laisse croire à la langue de l'interface ; il s'agit de la langue de dictée.
  - Allemand : « Sprache wird vorbereitet… » → « Diktiersprache wird vorbereitet… » (32).
  - Anglais : « Preparing the language… » → « Preparing the dictation language… » (33).
  - Espagnol : « Preparando el idioma… » → « Preparando el idioma del dictado… » (33).
  - Italien : « Preparazione della lingua… » → « Preparazione della lingua di dettatura… » (39).
  - Portugais du Brésil : « Preparando o idioma… » → « Preparando o idioma do ditado… » (30).
  - Longueur : 80 au plus dans le panneau d'écoute : respecté. Le français dit la même chose (« Préparation de la langue… ») : à décider avec lui.
- **Préférence (5 textes)** — `reglages-essai-de-la-dictee` : le français est un nom (un champ de saisie) ; les cinq traductions sont des verbes à l'impératif, qui se lisent comme un bouton à la lecture par VoiceOver.
  - Allemand : « Diktat testen » → « Diktat-Test » (11). Anglais : « Try Dictation » → « Dictation Test » (14). Espagnol : « Probar el dictado » → « Prueba de dictado » (17). Italien : « Prova la dettatura » → « Prova di dettatura » (18). Portugais du Brésil : « Testar o ditado » → « Teste de ditado » (15).
  - Longueur : libellé de ligne 20 au plus : respecté.
- **Décision à écrire (pas un texte)** — l'espagnol est unique (`es`) mais écrit avec les termes d'Espagne (« Ajustes », « pulsa », « pitidos », « se ha detenido », « añade »). macOS en espagnol latino-américain dit « Configuración del Sistema » et « presiona ». Les deux variantes ne peuvent pas être fusionnées sans choix ; la spécification (`interface.parler-la-langue-du-mac`) ne tranche pas. À consigner comme hypothèse.

## Constats sans correction possible (limite de longueur de la spécification)

- Allemand : « Mikrofoneinstellungen… » (23) et « Bedienungshilfen öffnen… » (24) n'ont pas la même forme. Une forme parallèle (« Bedienungshilfen-Einstellungen… ») fait 31 caractères, au-dessus des 28 permis : texte conservé. Côté Accueil, « Mikrofoneinstellungen öffnen » (sans trait d'union) et « Bedienungshilfen-Einstellungen öffnen » (avec) sont tous deux corrects.
- Espagnol « Acceso a micrófono » et portugais « Acesso a microfone » : l'article manque (« Acceso al micrófono » : 19 ; « Acesso ao microfone » : 19). Le nom de ligne est limité à 18 : forme sans article conservée, correcte comme libellé de ligne.
- Italien « Impostazioni accessibilità… » (27) alors que l'Accueil dit « Apri impostazioni di accessibilità » (avec « di ») : « Impostazioni di accessibilità… » ferait 30 caractères, au-dessus de 28. Écart assumé.
- Allemand « Rückschritt », « Return » : noms de touches non vérifiés sur un Mac allemand ; aucune alternative proposée faute de certitude.

## Cohérence Accueil, Réglages, menu

- Vérifié identique entre les trois endroits dans les six langues : « Accueil » du menu = titre de la fenêtre ; « Autoriser le micro » ; message de nouvelle version ; phrases d'état de l'Accueil = phrases lues dans les Réglages ; nom de l'autorisation (Micro, Accessibilité) ; états « accordée » (Allowed, Erlaubt, Permitido/a, Consentito/a).
- Seul écart relevé : la tournure du bouton qui ouvre la page des Réglages Système (courte dans les Réglages, complète dans l'Accueil), voulu par la spécification et rappelé ci-dessus pour l'allemand et l'italien.
- Les noms de menu (« Start Dictation », « Diktat starten », « Iniciar dictado », « Avvia dettatura », « Iniciar ditado ») suivent la formulation des menus de dictée d'Apple ; rien à corriger.
