// ============================================================
//  discord-player-themes : app Electron indépendante
//  Ouvre Discord (version web) dans sa propre fenêtre et y
//  injecte l'onglet "discord-thèmes". Ton Discord installé
//  n'est jamais modifié.
//  Toute la logique des thèmes est dans bridge.js / theme-store.js.
// ============================================================
const { app, BrowserWindow, shell } = require('electron');
const bridge = require('./bridge.js');
const path = require('path');
const soundboard = require('./soundboard/host.js');

function createWindow() {
  const win = new BrowserWindow({
    width: 1280,
    height: 800,
    minWidth: 940,
    minHeight: 500,
    backgroundColor: '#1e1f22',
    title: 'Discord Thèmes',
    autoHideMenuBar: true,
    webPreferences: {
      partition: 'persist:discord', // reste connecté d'un lancement à l'autre
      contextIsolation: true,
      nodeIntegration: false,
      sandbox: true,
      preload: path.join(__dirname, 'preload-discord.js'), // mixeur micro + soundboard
      backgroundThrottling: false,
    },
  });

  // user-agent de navigateur classique (sans le mot "Electron")
  const ua = win.webContents.getUserAgent().replace(/\s*(Electron|discord-player-themes)\/\S+/g, '');
  win.webContents.setUserAgent(ua);

  // le système de thèmes s'accroche à la fenêtre
  bridge.attach(win.webContents);

  // soundboard : Ctrl + Maj + B, ou discord-thèmes > Soundboard
  soundboard.attach(win);

  // les liens externes s'ouvrent dans ton navigateur
  win.webContents.setWindowOpenHandler(({ url }) => {
    if (/^https?:\/\//.test(url)) shell.openExternal(url);
    return { action: 'deny' };
  });

  win.loadURL('https://discord.com/app');
}

app.whenReady().then(() => {
  bridge.init();
  soundboard.register();
  createWindow();
  app.on('activate', () => {
    if (BrowserWindow.getAllWindows().length === 0) createWindow();
  });
});

app.on('window-all-closed', () => {
  if (process.platform !== 'darwin') app.quit();
});
