# MALOREAN_VOX

## Périmètre de lecture et d'écriture (règle absolue)

- **Interdit de lire ou d'écrire en dehors du dossier du projet MALOREAN_VOX**, pour l'agent principal comme pour tout sous-agent : ni le dossier personnel, ni les autres projets du Mac, ni leurs copies locales, ni le dossier temporaire du système (fichiers temporaires dans `tmp/` du projet).
- **Chemins relatifs uniquement**, à partir de la racine du projet (exemple : `tmp/ref/MALOREAN_NOTES`, jamais un chemin absolu).
- Les projets de référence (MALOREAN_NOTES, MALOREAN_DEVELOPER_TOOLBOX) se lisent uniquement depuis GitHub, clonés dans `tmp/ref/` (ignoré par Git), jamais depuis leur copie locale.
