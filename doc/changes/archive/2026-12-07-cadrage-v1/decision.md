# Cadrage de la V1 (07/12/2026)

MALOREAN_VOX : application de dictée pour macOS. On parle dans le micro, le texte s'écrit dans l'application au premier plan.

Aucun code tant que la V1 n'est pas définie sans incertitude.

## Décidé

- **Moteur de transcription** : celui de macOS (reconnaissance vocale intégrée, hors ligne), repris de MALOREAN_NOTES. Conséquence : macOS 26 minimum, aucun modèle à télécharger ni à gérer par l'application.
- **Insertion du texte** : tout le texte d'un bloc, à la fin de la dictée, écrit directement dans le champ actif de l'application au premier plan. Le presse-papiers n'est jamais utilisé.
- **Interface** : icône dans la barre des menus, panneau flottant pendant l'écoute (sans prendre le focus), écran de réglages. Pas d'historique des dictées.
- **Cible de l'écriture** : le champ actif au moment de l'arrêt (même si l'utilisateur a changé d'application pendant la dictée). Le texte est toujours envoyé, même sans champ actif détecté (modifié après l'essai du 07/12). Champ de mot de passe : rien n'est écrit, un message l'indique.
- **Raccourci par défaut** : « ⌘ droite » tapoté. **Bips** désactivés par défaut.
- **Menu de l'icône** : « Démarrer / Arrêter la dictée », « Réglages… », « Quitter ».
- **Panneau pendant l'écoute** : un voyant et le niveau du micro, sans le texte en cours.
- **Silence** : après 30 s de silence, la dictée s'arrête et le texte est écrit, comme dans MALOREAN_NOTES.
- **Réglages** : raccourci, langue de dictée, micro, bips, lancement à l'ouverture de session.
- **Premier lancement** : un écran d'accueil guide l'utilisateur pour accorder les autorisations micro et accessibilité.
- **Langues de l'interface** : six, comme MALOREAN_NOTES (allemand, anglais, espagnol, français, italien, portugais du Brésil).
- **Hors V1** : retouche du texte par une IA, vocabulaire personnalisé, plusieurs langues dans une même dictée.
- **Distribution** : aucune signature, ni Apple ni certificat local (refusé le 07/12/2026, sujet clos). Pas de notarisation. Installation locale.
- **Raccourci** : en bascule (un appui démarre la dictée, un nouvel appui l'arrête et écrit le texte). Pas d'annulation par Échap. Se règle comme dans MALOREAN_NOTES : une combinaison de touches, une touche F1 à F12, ou un modificateur seul tapoté (par exemple « ⌘ droite »).
- **Technologie de l'interface** : native (fenêtres macOS pilotées depuis Rust par `objc2`), sans Tauri ni page web. Le code non sécurisé (`unsafe`) qu'elle impose reste isolé dans une seule partie du code, avec une exception écrite et motivée.
- **Licence** : la même que MALOREAN_NOTES, GNU AGPL-3.0 ou version ultérieure.

## Sources d'inspiration

- MALOREAN_NOTES : moteur de dictée, règles (arrêt après 30 s de silence, raccourci réglable, bips), mesures de latence.
- MALOREAN_DEVELOPER_TOOLBOX : socle de pratiques (spécifications, circuit de changement, contrôles).
- Handy (handy.computer, licence MIT) : parcours utilisateur, insertion par presse-papiers et Cmd+V, panneau flottant. Ni son nom, ni son logo, ni son icône ne sont repris.

## Nouvelle version et autorisation accessibilité (07/12/2026, validé)

- Sans signature, chaque nouvelle version de VOX perd l'autorisation accessibilité, alors que son interrupteur reste activé dans les Réglages système.
- Au lancement, VOX voit qu'il n'est pas autorisé et ouvre l'accueil, qui dit : « Nouvelle version : désactivez puis réactivez MALOREAN_VOX dans Accessibilité. »
- Non prouvé (essai abandonné pour ne pas solliciter l'utilisateur) : se vérifie à la première nouvelle version installée.
