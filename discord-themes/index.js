// ============================================================
//  discord-themes.asar : point d'entrée
//  Appelé par le loader (app.asar) dans le processus principal
//  du Discord officiel. Il accroche le système de thèmes à
//  chaque fenêtre Discord qui s'ouvre.
// ============================================================
const { app } = require('electron');
const bridge = require('./bridge.js');
const store = require('./theme-store.js');

let started = false;

function start() {
  if (started) return;
  started = true;

  try {
    bridge.init();
  } catch (e) {
    store.log('init échoué:', e.message);
  }

  // chaque fenêtre (principale, pop-out...) : on n'injecte que si l'URL est discord.com
  app.on('browser-window-created', (_event, win) => {
    try {
      bridge.attach(win.webContents, { urlPattern: /^https:\/\/([\w-]+\.)?discord(app)?\.com\// });
    } catch (e) {
      store.log('attach échoué:', e.message);
    }
  });

  store.log('discord-themes chargé');
}

module.exports = { start };
