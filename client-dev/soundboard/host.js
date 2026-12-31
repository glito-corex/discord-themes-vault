// ============================================================
//  Soundboard Vault dans le client : sa fenêtre, sa bibliothèque,
//  et l'envoi des sons lus vers la page Discord (preload-discord.js).
// ============================================================
const { app, BrowserWindow, dialog, ipcMain, shell } = require('electron');
const fs = require('node:fs');
const path = require('node:path');
const crypto = require('node:crypto');
const { pathToFileURL } = require('node:url');
const store = require('../theme-store.js');

const MAX_SOUND_BYTES = 50 * 1024 * 1024;
const libraryFile = () => path.join(app.isPackaged ? app.getPath('userData') : __dirname, 'library.json');
let library = [];
let win = null; // fenêtre soundboard
let discord = null; // webContents de Discord
let order = 0;

const LANGUAGES = ['en', 'fr', 'es', 'it'];
const readLocale = (lang) => JSON.parse(fs.readFileSync(path.join(__dirname, 'locales', lang + '.json'), 'utf8'));
const settingsFile = () => path.join(app.getPath('userData'), 'soundboard-settings.json');
let i18n = { lang: 'en', strings: {} };

function loadLocale() {
  let choice = 'auto';
  try {
    const { language } = JSON.parse(fs.readFileSync(settingsFile(), 'utf8'));
    if (LANGUAGES.includes(language)) choice = language;
  } catch (_) {}
  const system = (app.getPreferredSystemLanguages()[0] || app.getLocale()).slice(0, 2).toLowerCase();
  const lang = choice !== 'auto' ? choice : LANGUAGES.includes(system) ? system : 'en';
  i18n = { lang, choice, strings: { ...readLocale('en'), ...readLocale(lang) } };
}

function load() {
  try {
    library = JSON.parse(fs.readFileSync(libraryFile(), 'utf8'));
  } catch (e) {
    if (e.code !== 'ENOENT') fs.renameSync(libraryFile(), libraryFile() + '.invalide-' + Date.now());
  }
}
const save = () => fs.writeFileSync(libraryFile(), JSON.stringify(library, null, 2));

const listing = () => library.filter((s) => fs.existsSync(s.path)).map((s) => ({
  id: s.id,
  category: s.category || 'Imported',
  name: path.parse(s.path).name,
  url: pathToFileURL(s.path).href,
  size: (fs.statSync(s.path).size / 1048576).toFixed(1) + 'MB',
}));

// exécute une commande du mixeur dans la page Discord
function page(expression) {
  if (!discord || discord.isDestroyed()) return Promise.resolve(null);
  return discord.executeJavaScript('window.__SB__ ? window.__SB__.' + expression + ' : null');
}

// ordres envoyés par live.js : { type: 'play' | 'stop' | 'gain', id, at, gain }
async function live(cmd) {
  const gain = Math.min(1, Math.max(0, Number(cmd.gain) || 0));
  if (cmd.type === 'gain') return page('setGain(' + gain + ')');
  const mine = ++order;
  if (cmd.type !== 'play') return page('stop()');
  const sound = library.find((s) => s.id === cmd.id);
  if (!sound) return null;
  try {
    const at = Number(cmd.at) || 0;
    const known = await page('has(' + JSON.stringify(sound.id) + ')');
    if (known === null) return null;
    let data = null;
    if (!known) {
      if ((await fs.promises.stat(sound.path)).size > MAX_SOUND_BYTES) return { error: 'fichier trop lourd (50 Mo max)' };
      data = (await fs.promises.readFile(sound.path)).toString('base64');
    }
    if (mine !== order) return null; // un autre ordre est arrivé entre-temps
    return await page('play(' + [sound.id, at, gain, data].map((v) => JSON.stringify(v)).join(',') + ')');
  } catch (e) {
    store.log('soundboard:', sound.path, '-', e.message);
    return { error: 'son impossible à envoyer dans le micro' };
  }
}

function register() {
  // seuls les messages de la fenêtre soundboard sont acceptés
  const mine = (event) => !!win && !win.isDestroyed() && event.sender === win.webContents;
  const on = (channel, fn) => ipcMain.on(channel, (event, ...args) => { if (mine(event)) fn(event, ...args); });
  const handle = (channel, fn) => ipcMain.handle(channel, (event, ...args) => (mine(event) ? fn(...args) : null));
  const LINKS = {
    kofi: 'https://ko-fi.com/glitocorex',
    github: 'https://github.com/glito-corex/discord-themes-vault',
    mail: 'mailto:corexinstitut@outlook.fr',
  };

  on('i18n', (event) => { event.returnValue = i18n; });
  on('link', (_, key) => { if (Object.hasOwn(LINKS, key)) shell.openExternal(LINKS[key]); });
  on('language', (event, language) => {
    fs.writeFileSync(settingsFile(), JSON.stringify({ language }));
    loadLocale();
    event.sender.reload();
  });
  on('window', (_, action) => {
    if (action === 'minimize') win.minimize();
    else if (action === 'maximize') win.isMaximized() ? win.unmaximize() : win.maximize();
    else if (action === 'close') win.close();
  });
  handle('sb:live', live);
  handle('library:list', listing);
  handle('library:import', async () => {
    const { filePaths } = await dialog.showOpenDialog(win, {
      properties: ['openFile', 'multiSelections'],
      filters: [{ name: i18n.strings.fileFilter, extensions: ['*'] }],
    });
    for (const file of filePaths)
      if (!library.some((s) => s.path === file)) library.unshift({ id: crypto.randomUUID(), path: file });
    save();
    return listing();
  });
  handle('library:category', (id, category) => {
    const sound = library.find((s) => s.id === id);
    if (sound) { sound.category = category; save(); }
    return listing();
  });
  handle('library:remove', (id) => {
    library = library.filter((s) => s.id !== id);
    save();
    return listing();
  });
}

function open() {
  if (win && !win.isDestroyed()) {
    if (win.isMinimized()) win.restore();
    win.focus();
    return win;
  }
  load();
  loadLocale();
  win = new BrowserWindow({
    width: 1100,
    height: 720,
    minWidth: 960,
    minHeight: 620,
    backgroundColor: '#111114',
    frame: false,
    title: 'Soundboard Vault',
    webPreferences: { preload: path.join(__dirname, 'preload.js'), backgroundThrottling: false },
  });
  win.removeMenu();
  win.on('closed', () => {
    win = null;
    order++;
    page('stop()').catch(() => {});
  });
  win.loadFile(path.join(__dirname, 'index.html'));
  return win;
}

// branche la soundboard sur la fenêtre Discord
function attach(discordWindow) {
  discord = discordWindow.webContents;
  discord.on('before-input-event', (event, input) => {
    if (input.type === 'keyDown' && input.control && input.shift && !input.alt && input.code === 'KeyB') {
      event.preventDefault();
      open();
    }
  });
  discord.on('console-message', (...args) => {
    const message = typeof args[0]?.message === 'string' ? args[0].message : args[2];
    if (message === '__SB_OPEN__') open();
  });
  discordWindow.on('closed', () => {
    discord = null;
    if (win && !win.isDestroyed()) win.close();
  });
}

module.exports = { register, attach, open };
