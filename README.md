<p align="center"><img src="crates/app/icone.png" alt="Icône de MALOREAN_VOX" width="160"></p>

# MALOREAN_VOX

Dictée vocale pour macOS : on tapote un raccourci, on parle, on retapote, et le texte reconnu s'écrit dans le champ actif de l'application au premier plan.

Le son ne quitte jamais le Mac : la reconnaissance vocale est celle de macOS, exécutée sur le Mac. Rien n'est envoyé, rien n'est enregistré.

[English summary below](#english)

## Ce que fait l'application

- Un tapotement sur **⌘ droite** (le raccourci par défaut) démarre la dictée, depuis n'importe quelle application.
- Pendant l'écoute, un petit panneau montre le niveau du micro. Il ne prend jamais le focus : le champ où vous écrivez reste actif.
- Un second tapotement arrête la dictée : le texte reconnu s'écrit d'un bloc, à la position du curseur, sans passer par le presse-papiers.
- La dictée s'arrête aussi toute seule après 30 secondes de silence ; le texte reconnu est alors écrit.
- Dans un champ de mot de passe (saisie sécurisée), rien n'est écrit et un message le dit.
- Une seule dictée à la fois. Il n'y a pas d'annulation : tout arrêt écrit le texte reconnu.
- L'application vit dans la barre des menus (pas d'icône dans le Dock).

## Aperçu

Captures de l'apparence claire ou sombre selon celle de votre navigateur ; elles sont produites par `scripts/captures.sh` à partir des vraies fenêtres de l'application.

<p>
<picture><source media="(prefers-color-scheme: dark)" srcset="doc/images/reglages-fr-sombre.png"><img src="doc/images/reglages-fr.png" alt="Réglages de MALOREAN_VOX : raccourci, langue de dictée, micro, bips, lancement à l'ouverture de session, autorisations accordées" width="360"></picture>
<picture><source media="(prefers-color-scheme: dark)" srcset="doc/images/reglages-autorisation-manquante-fr-sombre.png"><img src="doc/images/reglages-autorisation-manquante-fr.png" alt="Réglages de MALOREAN_VOX avec l'accessibilité non accordée et son bouton « Réglages d'accessibilité… »" width="360"></picture>
</p>

<p>
<picture><source media="(prefers-color-scheme: dark)" srcset="doc/images/accueil-premier-lancement-fr-sombre.png"><img src="doc/images/accueil-premier-lancement-fr.png" alt="Accueil au premier lancement : micro et accessibilité non accordés, avec leurs boutons" width="360"></picture>
<picture><source media="(prefers-color-scheme: dark)" srcset="doc/images/accueil-tout-est-pret-fr-sombre.png"><img src="doc/images/accueil-tout-est-pret-fr.png" alt="Accueil quand tout est accordé : « Tout est prêt : tapotez ⌘ droite pour dicter. »" width="360"></picture>
</p>

Le panneau d'écoute, pendant la dictée (voyant rouge et niveau du micro) :

<p><picture><source media="(prefers-color-scheme: dark)" srcset="doc/images/panneau-ecoute-fr-sombre.png"><img src="doc/images/panneau-ecoute-fr.png" alt="Panneau d'écoute : voyant rouge et niveau du micro" width="168"></picture></p>

Les Réglages en anglais :

<p><picture><source media="(prefers-color-scheme: dark)" srcset="doc/images/reglages-en-sombre.png"><img src="doc/images/reglages-en.png" alt="MALOREAN_VOX Settings in English" width="360"></picture></p>

L'icône de la barre des menus et son menu ne sont pas dans ces captures : ils sont dessinés par le système, hors de la fenêtre de l'application.

## Prérequis

- macOS 26 ou plus récent (la reconnaissance utilise SpeechAnalyzer).
- Mac Apple silicon pour l'application publiée dans les « Releases » (elle est construite sur un Mac Apple silicon). Sur un Mac Intel, construisez l'application depuis les sources (voir plus bas) : le script compile pour l'architecture de la machine qui construit.

## Installation

1. Ouvrez la page [Releases](https://github.com/laurent-malorean/MALOREAN_VOX/releases) du dépôt et téléchargez `MALOREAN_VOX-<version>.dmg` (image disque) ou `MALOREAN_VOX-<version>.zip` (archive).
2. Ouvrez l'image disque, ou décompressez l'archive.
3. Glissez `MALOREAN_VOX.app` dans le dossier Applications (dans l'image disque : sur le raccourci « Applications » affiché à côté).

Les deux contiennent aussi `LISEZMOI.txt`, le mode d'installation en français et en anglais.

### Première ouverture : application non signée

MALOREAN_VOX n'est pas signée avec un compte développeur Apple : c'est un choix assumé du projet. macOS 26 bloque donc la première ouverture. Pour l'autoriser :

1. Ouvrez MALOREAN_VOX une première fois (double-clic dans Applications). macOS affiche un message de blocage : fermez-le.
2. Ouvrez Réglages Système › Confidentialité et sécurité, et descendez jusqu'à la section Sécurité.
3. Cliquez sur « Ouvrir quand même » pour MALOREAN_VOX, puis confirmez.

Alternative, dans le Terminal :

```sh
xattr -dr com.apple.quarantine /Applications/MALOREAN_VOX.app
```

### Autorisations

L'application a besoin de deux autorisations, que l'Accueil (la fenêtre qui s'ouvre au lancement tant qu'il en manque une) vous guide pour accorder :

- **Micro** : pour écouter ce que vous dictez. L'Accueil déclenche la demande de macOS.
- **Accessibilité** : pour reconnaître le raccourci dans toutes les applications et écrire le texte dans le champ actif. L'Accueil ouvre la page Confidentialité et sécurité › Accessibilité des Réglages système.

Quand les deux sont accordées, l'Accueil affiche « Tout est prêt : tapotez ⌘ droite pour dicter. ».

**Après une nouvelle version**, l'autorisation d'accessibilité est à réaccorder : si elle avait déjà été accordée et ne l'est plus au lancement, l'Accueil s'ouvre avec « Nouvelle version : désactivez puis réactivez MALOREAN_VOX dans Accessibilité. ». Désactivez puis réactivez l'application dans cette liste.

## Utilisation

- **Raccourci** : tapotez ⌘ droite pour démarrer, tapotez à nouveau pour arrêter.
- **Menu de l'icône** (barre des menus) :
  - « Démarrer la dictée » (« Arrêter la dictée » pendant une dictée) ;
  - « Réglages… » ;
  - « Accueil » ;
  - « Quitter ».
- **Réglages** : chaque changement s'applique et se garde tout de suite, sans bouton « Enregistrer ».
  - Raccourci de dictée : pressez le geste voulu dans le contrôle « Raccourci » (une touche seule tapotée, une touche de fonction ou une combinaison ; les touches de texte et les raccourcis de macOS sont refusés).
  - Langue de dictée : les langues que macOS sait transcrire, celle du Mac par défaut.
  - Micro : les micros branchés, celui de macOS par défaut.
  - Bips : un bip au début de l'écoute et un à chaque fin de dictée (désactivés par défaut).
  - Lancement à l'ouverture de session.
  - Autorisations : l'état du micro et de l'accessibilité, avec de quoi les accorder sur place.
- **Langues de l'interface** : allemand, anglais, espagnol, français, italien et portugais du Brésil ; la langue du Mac si elle en fait partie, l'anglais sinon.

## Construire depuis les sources

Prérequis : Rust (via [rustup](https://rustup.rs)), Xcode avec ses outils Swift (les programmes `vox-moteur` et `vox-clavier` sont écrits en Swift), et `jq`.

```sh
scripts/construire-app.sh
```

Le script construit en mode release et assemble `target/app/MALOREAN_VOX.app` (binaire Rust, programmes Swift, `Info.plist`, textes des six langues), avec une signature locale seulement (aucune identité de développeur). Un paquet déjà présent est remplacé ; en cas d'échec, aucun paquet n'est laissé.

Pour produire les fichiers publiés dans les « Releases » :

```sh
scripts/empaqueter.sh
```

Le script construit l'application, puis écrit dans `target/livraison` l'image disque `MALOREAN_VOX-<version>.dmg` et l'archive `MALOREAN_VOX-<version>.zip`. Chacune contient l'application et `LISEZMOI.txt` ; l'image disque montre aussi un raccourci vers Applications.

## Façon dont le projet est fait

- Développement piloté par les tests (TDD) : chaque critère d'acceptation des spécifications est prouvé par un test écrit avant le code.
- Chaque changement est mené par une équipe d'agents (QA, architecte, designer, développeur, juge), avec les contrôles de `scripts/ci.sh`.
- Toute la documentation est dans [`doc/`](doc/) : spécifications (`doc/specs/`), ontologie, architecture, stratégie de test, sécurité, décisions et changements.

## Licence

AGPL-3.0-or-later, voir le fichier [LICENSE](LICENSE). Le moteur de dictée est repris de [MALOREAN_NOTES](https://github.com/laurent-malorean/MALOREAN_NOTES), sous la même licence.

---

## English

MALOREAN_VOX is voice dictation for macOS. Tap a shortcut (right ⌘ by default), speak, tap again: the recognised text is written into the active field of the frontmost app. Speech recognition is done by macOS, on the Mac: the audio never leaves it.

- **Requirements**: macOS 26 or later (SpeechAnalyzer). The app published in Releases is built for Apple silicon Macs; on an Intel Mac, build from source (the build script compiles for the building machine's architecture).
- **Install**: download `MALOREAN_VOX-<version>.dmg` (disk image) or `MALOREAN_VOX-<version>.zip` from [Releases](https://github.com/laurent-malorean/MALOREAN_VOX/releases), open or unzip it, drag `MALOREAN_VOX.app` into Applications. Both include `LISEZMOI.txt`, the install guide in French and English.
- **First open (the app is not signed, by project choice)**: macOS 26 blocks it. Open it once (a blocking message appears), then go to System Settings › Privacy & Security › Security section › "Open Anyway" for MALOREAN_VOX, and confirm. Terminal alternative: `xattr -dr com.apple.quarantine /Applications/MALOREAN_VOX.app`.
- **Permissions**: microphone and accessibility, guided by the Welcome window. After a new version, the accessibility permission must be granted again: if it was granted before and is missing at launch, the Welcome window says so; turn MALOREAN_VOX off and on again in Accessibility.
- **Use**: tap the shortcut to start, tap again to stop; the text is written in one block at the cursor, never through the clipboard. Dictation also stops after 30 seconds of silence. Nothing is written in password fields. The menu bar icon offers Start/Stop dictation, Settings…, Welcome and Quit. Settings cover the shortcut, dictation language, microphone, beeps, launch at login and permissions.
- **Interface languages**: German, English, Spanish, French, Italian, Brazilian Portuguese.
- **Build**: `scripts/construire-app.sh` (needs Rust, Xcode / Swift and `jq`) produces `target/app/MALOREAN_VOX.app`; `scripts/empaqueter.sh` builds it and writes the release files (`.dmg` and `.zip`, each with `LISEZMOI.txt`) into `target/livraison`.
- **How it is made**: test-driven development, a team of agents, documentation in [`doc/`](doc/).
- **License**: AGPL-3.0-or-later. The dictation engine comes from [MALOREAN_NOTES](https://github.com/laurent-malorean/MALOREAN_NOTES), same license.

### Screenshots

The real app windows, light or dark to match your browser; produced by `scripts/captures.sh`.

<p>
<picture><source media="(prefers-color-scheme: dark)" srcset="doc/images/reglages-en-sombre.png"><img src="doc/images/reglages-en.png" alt="MALOREAN_VOX Settings: shortcut, dictation language, microphone, beeps, launch at login, permissions" width="340"></picture>
<picture><source media="(prefers-color-scheme: dark)" srcset="doc/images/accueil-tout-est-pret-fr-sombre.png"><img src="doc/images/accueil-tout-est-pret-fr.png" alt="Welcome window when everything is granted (French interface)" width="340"></picture>
<picture><source media="(prefers-color-scheme: dark)" srcset="doc/images/panneau-ecoute-fr-sombre.png"><img src="doc/images/panneau-ecoute-fr.png" alt="Listening panel: red indicator and microphone level" width="160"></picture>
</p>
