// ============================================================
//  bridge : fait le lien entre une fenêtre Discord (webContents)
//  et le système de thèmes.
//  - injecte renderer.js (l'onglet "discord-thèmes")
//  - reçoit les actions de la page (sauver, supprimer, changer de dossier...)
//  - surveille le dossier des thèmes et met la page à jour tout seul
//
//  Pour utiliser ce système avec un autre client Discord plus tard :
//    require('./bridge.js').attach(webContents)
// ============================================================
const fs = require('fs');
const path = require('path');
const store = require('./theme-store.js');
const i18n = require('./i18n.js');

let lang = 'fr'; // langue de Discord, envoyée par la page
const tr = (text, ...values) => i18n.translate(lang, text, ...values);

const ROOT = __dirname;
const restarters = new Map(); // webContents -> fonction qui relance la surveillance du dossier

function builtinThemes() {
  delete require.cache[require.resolve('./themes.js')];
  return require('./themes.js').themes;
}

function init() {
  store.ensureThemesDir();
  store.migrateLegacy();
}

// ---------- injection dans la page ----------
function inject(wc, urlTest) {
  try {
    if (wc.isDestroyed() || !urlTest.test(wc.getURL())) return;

    const themesSrc = fs.readFileSync(path.join(ROOT, 'themes.js'), 'utf8');
    const renderer = fs.readFileSync(path.join(ROOT, 'renderer.js'), 'utf8');
    const i18nSrc = fs.readFileSync(path.join(ROOT, 'i18n.js'), 'utf8');
    const builtin = builtinThemes();
    const user = store.loadUserThemes(builtin.map((t) => t.id));
    const payload = JSON.stringify({
      selected: store.readConfig().selected || null,
      themes: builtin,
      custom: user.themes,
      errors: user.errors,
      dirInfo: store.themesDirInfo(),
      hideTip: !!store.readConfig().hideCursorTip,
      layout: store.readConfig().layout || {},
      lang: store.readConfig().lang || '',
    });

    // themes.js est aussi exécuté dans la page pour fabriquer le CSS en direct
    const code = `
      window.__DT_PAYLOAD__ = ${payload};
      window.__DT_LIB__ = (function () { const module = { exports: {} }; ${themesSrc}\n return module.exports; })();
      window.__DT_I18N__ = (function () { const module = { exports: {} }; ${i18nSrc}\n return module.exports; })();
      ${renderer}
    `;
    wc.executeJavaScript(code).catch((e) => store.log('injection échouée:', e.message));
  } catch (e) {
    store.log('erreur inject:', e.message);
  }
}

// ---------- mise à jour de la liste dans la page ----------
function push(wc) {
  try {
    if (wc.isDestroyed()) return;
    const user = store.loadUserThemes(builtinThemes().map((t) => t.id));
    const data = JSON.stringify({ custom: user.themes, errors: user.errors, dirInfo: store.themesDirInfo() });
    wc.executeJavaScript(`window.__DT_UPDATE__ && window.__DT_UPDATE__(${data});`).catch(() => {});
  } catch (e) {
    store.log('erreur push:', e.message);
  }
}

// le dossier a changé : on relit tout et on surveille le nouveau
function dirChanged(wc) {
  store.ensureThemesDir();
  const restart = restarters.get(wc);
  if (restart) restart();
  push(wc);
}

// ---------- changer le dossier des thèmes ----------
function pickThemesDir(wc) {
  if (process.env.DISCORD_THEMES_DIR) return; // imposé par la variable d'environnement
  const { dialog, BrowserWindow } = require('electron');
  dialog
    .showOpenDialog(BrowserWindow.fromWebContents(wc), {
      title: tr('Choisir le dossier des thèmes'),
      defaultPath: store.getThemesDir(),
      properties: ['openDirectory', 'createDirectory'],
    })
    .then((res) => {
      if (res.canceled || !res.filePaths[0]) return;
      store.updateConfig({ themesDir: res.filePaths[0] });
      dirChanged(wc);
    })
    .catch((e) => store.log('choix du dossier impossible:', e.message));
}

// petit message affiché dans Discord (toast)
function toast(wc, msg) {
  if (wc.isDestroyed()) return;
  wc.executeJavaScript('window.__DT_TOAST__ && window.__DT_TOAST__(' + JSON.stringify(msg) + ');').catch(() => {});
}

// ---------- exporter un thème perso (un seul fichier .json) ----------
function exportThemeFile(wc, id) {
  try {
    const { dialog, BrowserWindow, app } = require('electron');
    const ex = store.exportTheme(id);
    const safe = ex.name.replace(/[^\p{L}\p{N} ._-]/gu, '').trim() || 'theme';
    dialog
      .showSaveDialog(BrowserWindow.fromWebContents(wc), {
        title: tr('Exporter le thème'),
        defaultPath: path.join(app.getPath('documents'), safe + '.json'),
        filters: [{ name: tr('Thème (.json)'), extensions: ['json'] }],
      })
      .then((res) => {
        if (res.canceled || !res.filePath) return;
        fs.writeFileSync(res.filePath, JSON.stringify(ex.data, null, 2));
        toast(wc, tr('Thème exporté : {0}', path.basename(res.filePath)));
      })
      .catch((e) => {
        store.log('export impossible:', e.message);
        toast(wc, tr('Export impossible : {0}', tr(e.message)));
      });
  } catch (e) {
    store.log('export impossible:', e.message);
    toast(wc, tr('Export impossible : {0}', tr(e.message)));
  }
}

// ---------- importer un ou plusieurs thèmes ----------
function importThemeFiles(wc) {
  const { dialog, BrowserWindow } = require('electron');
  dialog
    .showOpenDialog(BrowserWindow.fromWebContents(wc), {
      title: tr('Importer un thème'),
      properties: ['openFile', 'multiSelections'],
      filters: [{ name: tr('Thème (.json)'), extensions: ['json'] }],
    })
    .then((res) => {
      if (res.canceled || !res.filePaths.length) return;
      let ok = 0;
      const bad = [];
      res.filePaths.forEach((f) => {
        try {
          if (fs.statSync(f).size > 60 * 1024 * 1024) throw new Error('fichier trop lourd');
          store.importTheme(JSON.parse(fs.readFileSync(f, 'utf8').replace(/^\uFEFF/, '')));
          ok++;
        } catch (e) {
          bad.push(path.basename(f) + ' (' + tr(e.message) + ')');
          store.log('import impossible:', f, '-', e.message);
        }
      });
      push(wc);
      toast(wc, (ok ? tr('{0} thème(s) importé(s). ', ok) : '') + (bad.length ? tr('Échec : {0}', bad.join(', ')) : ''));
    })
    .catch((e) => store.log('import impossible:', e.message));
}

// ---------- messages envoyés par la page (via console.log) ----------
function handleMessage(wc, message) {
  const [, tag, value] = /^__DT_([A-Z_]+)__(?::([\s\S]*))?$/.exec(message) || [];
  if (!tag) return;
  try {
    if (tag === 'LANG_CHOICE') {
      const code = value.trim();
      store.updateConfig({ lang: i18n.LANGS.includes(code) ? code : undefined });
    } else if (tag === 'LANG') {
      lang = i18n.pickLang(value);
    } else if (tag === 'SAVE') {
      store.updateConfig({ selected: value.trim() === 'none' ? null : value.trim() });
    } else if (tag === 'SAVE_THEME') {
      store.saveUserTheme(JSON.parse(value));
      push(wc);
    } else if (tag === 'DELETE_THEME') {
      store.deleteUserTheme(value.trim());
      push(wc);
    } else if (tag === 'SAVE_LAYOUT') {
      // on ne garde que les valeurs connues
      const raw = JSON.parse(value);
      const allowed = { servers: ['right'], members: ['left'], input: ['top'], userPanel: ['top'] };
      const clean = {};
      Object.keys(allowed).forEach((k) => { if (allowed[k].includes(raw[k])) clean[k] = raw[k]; });
      store.updateConfig({ layout: clean });
    } else if (tag === 'EXPORT_THEME') {
      exportThemeFile(wc, value.trim());
    } else if (tag === 'IMPORT_THEME') {
      importThemeFiles(wc);
    } else if (tag === 'DUMP') {
      store.log('DIAGNOSTIC positionnement:\n' + String(value).slice(0, 20000));
    } else if (tag === 'HIDE_TIP') {
      store.updateConfig({ hideCursorTip: true });
    } else if (tag === 'RELOAD') {
      push(wc);
    } else if (tag === 'OPEN_DIR') {
      require('electron').shell.openPath(store.ensureThemesDir());
    } else if (tag === 'PICK_DIR') {
      pickThemesDir(wc);
    } else if (tag === 'RESET_DIR') {
      store.updateConfig({ themesDir: undefined });
      dirChanged(wc);
    }
  } catch (e) {
    store.log('action', tag, 'échouée:', e.message);
  }
}

// ---------- surveillance du dossier ----------
function watchThemesDir(wc) {
  let watcher = null;
  let timer = null;

  const stop = () => {
    try {
      if (watcher) watcher.close();
    } catch (_) {}
    watcher = null;
  };
  const start = () => {
    stop();
    try {
      watcher = fs.watch(store.ensureThemesDir(), { persistent: false }, () => {
        clearTimeout(timer);
        timer = setTimeout(() => push(wc), 400);
      });
    } catch (e) {
      store.log('surveillance du dossier impossible:', e.message);
    }
  };

  restarters.set(wc, start);
  start();
  wc.once('destroyed', () => {
    clearTimeout(timer);
    stop();
    restarters.delete(wc);
  });
}

function attach(wc, options = {}) {
  const urlTest = options.urlPattern || /discord(app)?\.com/;

  wc.on('console-message', (...args) => {
    const message = typeof args[0]?.message === 'string' ? args[0].message : args[2];
    if (typeof message === 'string' && message.startsWith('__DT_')) handleMessage(wc, message);
  });
  wc.on('did-finish-load', () => inject(wc, urlTest));
  watchThemesDir(wc);
}

module.exports = { init, attach };
