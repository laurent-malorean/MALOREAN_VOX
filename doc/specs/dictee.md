# Dictée — spécification de la V1

État : **validée par l'utilisateur le 07/12/2026**.

## 1. En une phrase

On tapote « ⌘ droite », on parle, on tapote de nouveau : le texte dicté s'écrit dans le champ actif de l'application au premier plan.

## 2. L'application

- Application macOS native, sans fenêtre principale : elle vit dans la barre des menus.
- macOS 26 minimum (moteur de reconnaissance vocale de macOS).
- Interface en six langues : allemand, anglais, espagnol, français, italien, portugais du Brésil. Elle suit la langue du Mac, l'anglais sinon.

## 3. Premier lancement : l'accueil

- Un écran d'accueil guide l'utilisateur pour accorder les deux autorisations :
  - le **micro**, pour entendre ;
  - l'**accessibilité**, pour écrire dans les autres applications.
- Pour chaque autorisation : son état (accordée ou non), à quoi elle sert, un bouton qui la demande ou ouvre la bonne page des Réglages système.
- L'écran se met à jour seul quand une autorisation est accordée. Quand les deux le sont, il le dit et rappelle le raccourci.
- L'accueil revient au lancement tant qu'une autorisation manque ; on peut aussi le rouvrir depuis les Réglages.

## 4. L'icône de la barre des menus

- Son aspect montre l'état : au repos, ou en écoute.
- Son menu : « Démarrer la dictée » (ou « Arrêter la dictée » pendant l'écoute), « Réglages… », « Quitter ».

## 5. Dicter

- **Démarrer** : tapoter le raccourci, ou choisir « Démarrer la dictée » dans le menu.
- **Pendant l'écoute** : un panneau flottant montre un voyant et le niveau du micro. Il ne prend jamais le focus : l'application au premier plan le reste. Le texte en cours n'est pas montré.
- **Arrêter** : tapoter de nouveau le raccourci, ou choisir « Arrêter la dictée ». Le texte reconnu est alors écrit d'un bloc.
- **Arrêt par silence** : après 30 s sans parole, la dictée s'arrête et le texte est écrit, comme pour un arrêt normal.
- Il n'y a pas d'annulation : tout arrêt écrit le texte.
- Ponctuation et majuscules viennent du moteur. Pas de commandes vocales.
- Une seule dictée à la fois.

## 6. Où le texte s'écrit

- Dans le **champ actif au moment de l'arrêt**, même si l'utilisateur a changé d'application pendant la dictée.
- Le texte s'écrit à la position du curseur, comme une frappe. S'il y a une sélection, il la remplace.
- Le presse-papiers n'est jamais utilisé.
- Le texte est toujours envoyé, même si macOS ne signale aucun champ actif (macOS ne détecte pas les champs de certaines applications, comme Google Docs dans Firefox). Sans champ actif, il peut ne rien se passer, ou déclencher les raccourcis à une touche de l'application au premier plan.
- Champ de mot de passe (saisie sécurisée de macOS) : rien n'est écrit, un message l'indique.
- Rien n'a été reconnu : rien n'est écrit.

## 7. Le raccourci

- En bascule : un tapotement démarre, le suivant arrête.
- Par défaut : « ⌘ droite » tapoté (pressé puis relâché sans autre touche entre les deux).
- Se règle comme dans MALOREAN_NOTES : une combinaison de touches, une touche F1 à F12, ou un modificateur seul tapoté.
- Il fonctionne quelle que soit l'application au premier plan.

## 8. Réglages

- Raccourci.
- Langue de dictée : par défaut la langue du Mac ; la liste propose les langues que macOS sait transcrire.
- Micro : par défaut le micro de macOS.
- Bips de début et de fin : désactivés par défaut.
- Lancement à l'ouverture de session.
- Chaque changement s'applique tout de suite, sans bouton « Enregistrer ».

## 9. Langue de dictée

- Au premier usage d'une langue, macOS peut devoir télécharger son modèle. Le panneau montre alors « Préparation de la langue… » jusqu'à la fin ; en cas d'échec (pas de réseau), un message le dit. Ensuite tout fonctionne hors connexion.
- On ne change pas de langue pendant une dictée.

## 10. Erreurs

- Les messages s'affichent quelques secondes dans le panneau flottant.
- Autorisation micro ou accessibilité manquante au moment de dicter : message, et l'accueil s'ouvre.
- Aucun micro disponible : « Aucun micro disponible. »
- Le moteur s'arrête de lui-même : le texte déjà reconnu est écrit, puis un message dit que la dictée s'est arrêtée.
- Aucune erreur n'est silencieuse.

## 11. Vie privée

- Le son est traité sur le Mac, sans connexion, jamais envoyé ni enregistré sur le disque.
- Aucun historique : rien n'est gardé après l'écriture.

## 12. Hors V1

- Retouche du texte par une IA.
- Vocabulaire personnalisé.
- Plusieurs langues dans une même dictée.
- Historique des dictées.
- Mode « maintenir pour parler ».
- Signature Apple et notarisation.
