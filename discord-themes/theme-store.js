// ============================================================
//  theme-store : où sont rangés les thèmes
//  (aucune dépendance à Electron : réutilisable avec n'importe
//   quel client Discord plus tard)
//
//  Dossier des thèmes, par ordre de priorité :
//    1. variable d'environnement DISCORD_THEMES_DIR
//    2. "themesDir" dans config.json
//    3. le dossier "themes" à côté de ce fichier
//
//  Un thème = un fichier .json dans ce dossier.
//  Les fichiers qui commencent par "_" sont ignorés.
// ============================================================
const fs = require('fs');
const path = require('path');

const os = require('os');

// ROOT = l'intérieur de discord-themes.asar (lecture seule).
// DATA = dossier d'écriture : config, thèmes perso, logs  ->  %APPDATA%\discord-themes
const ROOT = __dirname;
const DATA =
  process.env.DISCORD_THEMES_HOME ||
  path.join(process.env.APPDATA || path.join(os.homedir(), 'AppData', 'Roaming'), 'discord-themes');
try {
  fs.mkdirSync(DATA, { recursive: true });
} catch (_) {}
const CONFIG_PATH = path.join(DATA, 'config.json');
const LOG_PATH = path.join(DATA, 'debug.log');

const COLOR_KEYS = ['bg1', 'bg2', 'bg3', 'bg4', 'text', 'muted', 'accent', 'accent2'];
const DEFAULTS = {
  bg1: '#2b2d31', bg2: '#1e1f22', bg3: '#17181a', bg4: '#0f1011',
  text: '#f2f3f5', muted: '#949ba4', accent: '#5865f2', accent2: '#8ea1ff',
  g1: '#2a0845', g2: '#0f4c75',
};
const MIME = {
  '.png': 'image/png', '.jpg': 'image/jpeg', '.jpeg': 'image/jpeg',
  '.webp': 'image/webp', '.gif': 'image/gif', '.bmp': 'image/bmp',
};
const MAX_IMAGE_BYTES = 15 * 1024 * 1024;

function log(...args) {
  try {
    fs.appendFileSync(LOG_PATH, `[${new Date().toISOString()}] ${args.join(' ')}\n`);
  } catch (_) {}
}

// ---------- config.json ----------
function readConfig() {
  try {
    const c = JSON.parse(fs.readFileSync(CONFIG_PATH, 'utf8'));
    return c && typeof c === 'object' ? c : {};
  } catch (_) {
    return {};
  }
}

function updateConfig(patch) {
  try {
    fs.writeFileSync(CONFIG_PATH, JSON.stringify({ ...readConfig(), ...patch }, null, 2));
  } catch (e) {
    log('écriture config impossible:', e.message);
  }
}

// ---------- dossier des thèmes ----------
function getThemesDir() {
  const dir = process.env.DISCORD_THEMES_DIR || readConfig().themesDir || path.join(DATA, 'themes');
  return path.resolve(DATA, dir);
}

// infos affichées dans le panneau : dossier actuel, par défaut ?, imposé par la variable d'environnement ?
function themesDirInfo() {
  const locked = !!process.env.DISCORD_THEMES_DIR;
  return { dir: getThemesDir(), isDefault: !locked && !readConfig().themesDir, locked };
}

function ensureThemesDir() {
  const dir = getThemesDir();
  try {
    fs.mkdirSync(dir, { recursive: true });
  } catch (e) {
    log('dossier des thèmes impossible à créer:', e.message);
  }
  return dir;
}

// ---------- outils ----------
function normHex(v, fallback) {
  if (typeof v !== 'string') return fallback;
  let s = v.trim().toLowerCase();
  if (s[0] !== '#') s = '#' + s;
  if (/^#[0-9a-f]{3}$/.test(s)) s = '#' + s[1] + s[1] + s[2] + s[2] + s[3] + s[3];
  return /^#[0-9a-f]{6}$/.test(s) ? s : fallback;
}

function slug(s) {
  return (
    String(s || '')
      .normalize('NFD')
      .replace(/[\u0300-\u036f]/g, '')
      .toLowerCase()
      .replace(/[^a-z0-9]+/g, '-')
      .replace(/^-+|-+$/g, '')
      .slice(0, 40) || 'theme'
  );
}

function builtinIds() {
  return require('./themes.js').themes.map((t) => t.id);
}

function readJsonSafe(file) {
  try {
    return JSON.parse(fs.readFileSync(file, 'utf8').replace(/^\uFEFF/, ''));
  } catch (_) {
    return null;
  }
}

function fileToDataUrl(file) {
  const mime = MIME[path.extname(file).toLowerCase()];
  if (!mime) throw new Error('format d’image non géré (png, jpg, webp, gif)');
  const stat = fs.statSync(file);
  if (stat.size > MAX_IMAGE_BYTES) throw new Error('image trop lourde (max 15 Mo)');
  return `data:${mime};base64,${fs.readFileSync(file).toString('base64')}`;
}

// curseur perso : petite image png (data URL) stockée directement dans le .json
function validCursor(v) {
  return typeof v === 'string' && /^data:image\/png;base64,[A-Za-z0-9+/=]+$/.test(v) && v.length < 250000 ? v : '';
}

// police : nom d'une police installée (lettres, chiffres, espaces, . - _ ; 60 caractères max)
function validFont(v) {
  const s = typeof v === 'string' ? v.trim() : '';
  return /^[\p{L}\p{N} .\-_]{1,60}$/u.test(s) ? s : '';
}

function pickColors(raw) {
  const c = {};
  COLOR_KEYS.forEach((k) => { c[k] = normHex(raw[k], DEFAULTS[k]); });
  if (!normHex(raw.accent2, null)) c.accent2 = c.accent;
  return c;
}

// ---------- un fichier JSON -> un thème propre ----------
function normalizeTheme(raw, id, dir) {
  const t = {
    id,
    name: String(raw.name || id).slice(0, 60),
    description: String(raw.description || 'Thème personnalisé').slice(0, 140),
    ...pickColors(raw),
  };

  // le mode de fond peut être déduit si tu ne l'écris pas
  let mode = raw.bgMode;
  if (!['none', 'gradient', 'image'].includes(mode)) {
    mode = raw.image ? 'image' : raw.g1 && raw.g2 ? 'gradient' : 'none';
  }
  t.bgMode = mode;
  t.g1 = normHex(raw.g1, DEFAULTS.g1);
  t.g2 = normHex(raw.g2, DEFAULTS.g2);
  t.angle = Number.isFinite(Number(raw.angle)) ? Number(raw.angle) : 135;
  t.opacity = Math.min(1, Math.max(0.2, Number.isFinite(Number(raw.opacity)) ? Number(raw.opacity) : 0.8));
  t.zoom = Math.min(3, Math.max(0.1, Number.isFinite(Number(raw.zoom)) ? Number(raw.zoom) : 1));
  t.blur = Math.min(40, Math.max(0, Number.isFinite(Number(raw.blur)) ? Number(raw.blur) : 0));
  t.cursor = validCursor(raw.cursor);
  t.cursorSrc = validCursor(raw.cursorSrc);
  t.cursorSize = Math.round(Math.min(120, Math.max(20, Number.isFinite(Number(raw.cursorSize)) ? Number(raw.cursorSize) : 32)));
  t.cursorHot = raw.cursorHot === 'topleft' ? 'topleft' : 'center';
  t.font = validFont(raw.font);

  if (mode === 'image' && typeof raw.image === 'string' && raw.image) {
    t.image = raw.image.startsWith('data:image/') ? raw.image : fileToDataUrl(path.resolve(dir, raw.image));
  } else {
    t.image = '';
  }

  t.extra = typeof raw.extra === 'string' ? raw.extra : '';
  if (typeof raw.cssFile === 'string' && raw.cssFile) {
    const cssPath = path.resolve(dir, raw.cssFile);
    if (path.extname(cssPath).toLowerCase() !== '.css') throw new Error('cssFile doit être un fichier .css');
    t.extra += '\n' + fs.readFileSync(cssPath, 'utf8');
  }
  return t;
}

// ---------- lire tous les thèmes du dossier ----------
function loadUserThemes(reserved = builtinIds()) {
  const dir = ensureThemesDir();
  const themes = [];
  const errors = [];
  const used = new Set(reserved);

  let files = [];
  try {
    files = fs.readdirSync(dir);
  } catch (_) {}

  files
    .filter((f) => f.toLowerCase().endsWith('.json') && !f.startsWith('_'))
    .sort()
    .forEach((f) => {
      try {
        const raw = JSON.parse(fs.readFileSync(path.join(dir, f), 'utf8').replace(/^\uFEFF/, ''));
        if (!raw || typeof raw !== 'object' || Array.isArray(raw)) throw new Error('le fichier doit contenir un objet JSON { ... }');
        let id = slug(raw.id || path.basename(f, '.json'));
        while (used.has(id)) id = 'user-' + id;
        used.add(id);
        const t = normalizeTheme(raw, id, dir);
        t.file = f;
        themes.push(t);
      } catch (e) {
        errors.push({ file: f, message: e.message });
        log('thème ignoré', f, '-', e.message);
      }
    });

  return { themes, errors };
}

// ---------- enregistrer un thème créé dans l'interface ----------
function saveUserTheme(input) {
  const dir = ensureThemesDir();
  const reserved = builtinIds();
  const existing = loadUserThemes(reserved).themes;

  let id = slug(input.id || input.name);
  const found = existing.find((t) => t.id === id);
  if (!found) {
    const taken = new Set([...reserved, ...existing.map((t) => t.id)]);
    const base = id;
    let n = 2;
    while (taken.has(id)) id = base + '-' + n++;
  }

  let file = found ? found.file : null;
  if (!file) {
    file = id + '.json';
    let n = 2;
    while (fs.existsSync(path.join(dir, file))) file = id + '-' + n++ + '.json';
  }
  const stem = path.basename(file, '.json');
  const target = path.join(dir, file);
  const out = { ...(readJsonSafe(target) || {}) }; // on garde les champs que tu as ajoutés à la main

  out.name = String(input.name || 'Sans nom').slice(0, 60);
  out.description = String(input.description || 'Thème personnalisé').slice(0, 140);
  Object.assign(out, pickColors(input));
  out.bgMode = ['none', 'gradient', 'image'].includes(input.bgMode) ? input.bgMode : 'none';
  out.g1 = normHex(input.g1, DEFAULTS.g1);
  out.g2 = normHex(input.g2, DEFAULTS.g2);
  out.angle = Number.isFinite(Number(input.angle)) ? Number(input.angle) : 135;
  out.opacity = Math.round(Math.min(1, Math.max(0.2, Number(input.opacity) || 0.8)) * 100) / 100;
  out.zoom = Math.round(Math.min(3, Math.max(0.1, Number(input.zoom) || 1)) * 100) / 100;
  out.blur = Math.round(Math.min(40, Math.max(0, Number(input.blur) || 0)));
  const fnt = validFont(input.font);
  if (fnt) out.font = fnt;
  else delete out.font;
  const cur = validCursor(input.cursor);
  if (cur) {
    out.cursor = cur;
    const src = validCursor(input.cursorSrc);
    if (src) out.cursorSrc = src;
    else delete out.cursorSrc;
    out.cursorSize = Math.round(Math.min(120, Math.max(20, Number(input.cursorSize) || 32)));
    out.cursorHot = input.cursorHot === 'topleft' ? 'topleft' : 'center';
  } else {
    delete out.cursor;
    delete out.cursorSrc;
    delete out.cursorSize;
    delete out.cursorHot;
  }

  // l'image est rangée à côté du .json, le .json garde juste son nom
  const m = typeof input.image === 'string' ? /^data:image\/(png|jpeg|webp|gif);base64,(.+)$/.exec(input.image) : null;
  if (m) {
    const imgName = stem + '.' + (m[1] === 'jpeg' ? 'jpg' : m[1]);
    fs.writeFileSync(path.join(dir, imgName), Buffer.from(m[2], 'base64'));
    out.image = imgName;
  }

  if (!out.cssFile) {
    if (input.extra) out.extra = String(input.extra);
    else delete out.extra;
  }
  if (stem !== id) out.id = id;
  else delete out.id;

  fs.writeFileSync(target, JSON.stringify(out, null, 2));
  return id;
}

// ---------- supprimer un thème ----------
function deleteUserTheme(id) {
  const dir = getThemesDir();
  const found = loadUserThemes().themes.find((t) => t.id === id);
  if (!found) return false;
  const target = path.join(dir, found.file);
  const raw = readJsonSafe(target) || {};
  fs.unlinkSync(target);

  // on supprime l'image seulement si c'est celle que l'app a rangée pour ce thème
  const stem = path.basename(found.file, '.json');
  if (typeof raw.image === 'string' && raw.image === path.basename(raw.image) && path.parse(raw.image).name === stem) {
    try {
      fs.unlinkSync(path.join(dir, raw.image));
    } catch (_) {}
  }
  return true;
}

// ---------- export / import d'un thème perso ----------
// export : un seul fichier .json autonome (l'image et le css sont mis dedans)
function exportTheme(id) {
  const dir = getThemesDir();
  const found = loadUserThemes().themes.find((t) => t.id === id);
  if (!found) throw new Error('thème introuvable');
  const out = { ...(readJsonSafe(path.join(dir, found.file)) || {}) };
  delete out.id;
  if (typeof out.image === 'string' && !/^(data|https?):/i.test(out.image)) {
    const p = path.isAbsolute(out.image) ? out.image : path.join(dir, out.image);
    try {
      out.image = fileToDataUrl(p);
    } catch (e) {
      log('export : image ignorée -', e.message);
      delete out.image;
    }
  }
  if (out.cssFile) {
    try {
      out.extra = fs.readFileSync(path.isAbsolute(out.cssFile) ? out.cssFile : path.join(dir, out.cssFile), 'utf8');
    } catch (_) {}
    delete out.cssFile;
  }
  return { name: String(out.name || found.name || 'theme'), data: out };
}

// import : ne remplace jamais un thème existant, un nom déjà pris devient "Nom (2)"
function importTheme(obj) {
  if (!obj || typeof obj !== 'object' || Array.isArray(obj)) throw new Error('fichier invalide');
  if (!obj.name && !COLOR_KEYS.some((k) => k in obj)) throw new Error('ce fichier n’est pas un thème');
  const reserved = builtinIds();
  const taken = new Set([...reserved, ...loadUserThemes(reserved).themes.map((t) => t.id)]);
  const baseName = String(obj.name || 'Thème importé').slice(0, 50);
  let name = baseName;
  let n = 2;
  while (taken.has(slug(name))) name = baseName + ' (' + n++ + ')';
  return saveUserTheme({ ...obj, id: undefined, name });
}

// ---------- anciens thèmes perso (stockés avant dans config.json) ----------
function migrateLegacy() {
  const cfg = readConfig();
  if (!('custom' in cfg)) return;
  const patch = { custom: undefined };
  if (Array.isArray(cfg.custom)) {
    cfg.custom.forEach((t) => {
      try {
        const id = saveUserTheme({ ...t, id: undefined });
        if (cfg.selected === t.id) patch.selected = id;
      } catch (e) {
        log('migration impossible pour', t && t.name, '-', e.message);
      }
    });
  }
  updateConfig(patch);
}

// ---------- première utilisation : on copie la config et les thèmes fournis dans l'asar ----------
let seeded = false;
function seedOnce() {
  if (seeded) return;
  seeded = true;
  try {
    const seedCfg = path.join(ROOT, 'seed-config.json');
    if (!fs.existsSync(CONFIG_PATH) && fs.existsSync(seedCfg)) {
      fs.writeFileSync(CONFIG_PATH, fs.readFileSync(seedCfg));
    }
    const def = path.join(DATA, 'themes');
    const seedDir = path.join(ROOT, 'themes');
    if (!fs.existsSync(def) && fs.existsSync(seedDir)) {
      fs.mkdirSync(def, { recursive: true });
      fs.readdirSync(seedDir).forEach((f) => {
        fs.writeFileSync(path.join(def, f), fs.readFileSync(path.join(seedDir, f)));
      });
    }
  } catch (e) {
    log('copie initiale impossible:', e.message);
  }
}
seedOnce();

module.exports = {
  ROOT, DATA, log, readConfig, updateConfig, getThemesDir, themesDirInfo, ensureThemesDir,
  loadUserThemes, saveUserTheme, deleteUserTheme, exportTheme, importTheme, migrateLegacy, builtinIds,
};
