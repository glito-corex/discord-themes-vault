# discord-player-themes

App Electron indépendante : elle ouvre Discord (version web) dans sa propre fenêtre
et ajoute un onglet "discord-thèmes" entre "Permissions de messagerie" et
"Notifications". Ton Discord installé n'est pas modifié.

## Lancer
Double-clique sur `start.bat` (la première fois, il installe Electron tout seul).

## Ajouter tes propres thèmes (fichiers JSON)
Dépose un fichier `.json` dans le dossier `themes`. Il apparaît tout seul dans
discord-thèmes > Mes thèmes (bouton "Recharger" si besoin). Si tu modifies le fichier
du thème actif, le changement se voit tout de suite.
Regarde `themes/_exemple.json` : copie-le et retire le `_` du nom.

- Les thèmes que tu crées dans l'app sont aussi enregistrés là (un `.json` par thème,
  plus l'image de fond à côté si tu en as mis une).
- Les fichiers qui commencent par `_` sont ignorés.
- Un fichier invalide est ignoré, et l'app affiche pourquoi.
- Les thèmes intégrés restent dans `themes.js`.

### Champs d'un thème
`name`, `description`, `bg1` `bg2` `bg3` `bg4` (fonds), `text`, `muted`, `accent`, `accent2`
(couleurs en `#rrggbb`), `bgMode` (`none`, `gradient` ou `image`), `g1` `g2` `angle`
(dégradé), `image` (nom d'un fichier image du dossier), `opacity` (0.2 à 1),
`extra` (CSS en plus), `cssFile` (un fichier `.css` du dossier).

## Changer le dossier des thèmes
Le plus simple : dans discord-thèmes > Mes thèmes, clique sur **Changer le dossier**
et choisis le dossier. Les thèmes sont relus tout de suite. **Dossier par défaut**
revient au dossier `themes` du projet. Les anciens fichiers restent où ils sont :
copie-les dans le nouveau dossier si tu veux les garder.

À la main, par ordre de priorité :
1. variable d'environnement `DISCORD_THEMES_DIR` (dans ce cas, le bouton est désactivé)
2. `"themesDir": "D:\\mes-themes"` dans `config.json`
3. sinon le dossier `themes` du projet

## Organisation du code (pour réutiliser avec un autre client Discord)
- `main.js`        : la fenêtre Electron
- `bridge.js`      : accroche le système à une fenêtre (`attach(webContents)`)
- `theme-store.js` : lit / écrit les thèmes et la config (sans Electron)
- `renderer.js`    : l'onglet et le panneau injectés dans Discord
- `themes.js`      : thèmes intégrés + générateur de CSS
- `config.json`    : thème choisi (+ `themesDir` si tu le définis)
- `debug.log`      : erreurs éventuelles
