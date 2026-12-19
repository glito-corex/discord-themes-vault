# Installer discord-thèmes dans le Discord officiel

Fichiers prêts (dans ce dossier) :
- `app.asar`            -> le loader (charge Discord + les thèmes)
- `discord-themes.asar` -> le système de thèmes
- `_app.asar`           -> à créer : c'est l'app.asar d'origine de Discord, renommé

## Étapes
1. Ferme complètement Discord (clic droit sur l'icône près de l'horloge > Quitter).
2. Va dans `%LOCALAPPDATA%\Discord\app-<version>\resources\`
   (prends le dossier `app-...` avec le numéro le plus élevé).
3. Renomme `app.asar` en `_app.asar`   (ne le supprime pas, c'est le vrai Discord).
4. Copie ici `app.asar` et `discord-themes.asar` de ce dossier.
5. Relance Discord : Paramètres > onglet **discord-thèmes**.

## Désinstaller
Supprime `app.asar` et `discord-themes.asar`, puis renomme `_app.asar` en `app.asar`.

## À savoir
- Quand Discord se met à jour, il crée un nouveau dossier `app-<version>` : refais les étapes 3 et 4 dedans.
- Tes thèmes et ta config sont dans `%APPDATA%\discord-themes\` (themes\, config.json, debug.log, loader.log). Ils survivent aux mises à jour.
- Si Discord ne démarre pas : regarde `%APPDATA%\discord-themes\loader.log`, ou remets l'état d'origine (voir Désinstaller).
- Modifier le client Discord est contraire à leurs conditions d'utilisation : à tes risques.

## Reconstruire les .asar
```
npx @electron/asar pack loader app.asar
npx @electron/asar pack discord-themes discord-themes.asar
```
Dossiers sources : `loader\` et `discord-themes\`. `source-original\` = copie du projet de départ (non modifié).
