// ============================================================
//  loader.js  ->  packagé en app.asar
//
//  resources/
//    app.asar             <- ce loader
//    _app.asar            <- l'app.asar d'origine de Discord (renommé)
//    discord-themes.asar  <- le système de thèmes
//
//  1. charge discord-themes.asar (si ça rate, Discord démarre quand même)
//  2. charge _app.asar, c'est-à-dire le vrai Discord
// ============================================================
const path = require('path');
const fs = require('fs');
const Module = require('module');
const { app } = require('electron');

const RESOURCES = path.join(__dirname, '..'); // dossier "resources"
const DISCORD_ASAR = path.join(RESOURCES, '_app.asar');
const THEMES_ASAR = path.join(RESOURCES, 'discord-themes.asar');

function log(...args) {
  try {
    const dir = path.join(process.env.APPDATA || '', 'discord-themes');
    fs.mkdirSync(dir, { recursive: true });
    fs.appendFileSync(path.join(dir, 'loader.log'), `[${new Date().toISOString()}] ${args.join(' ')}\n`);
  } catch (_) {}
}

// 1) les thèmes (jamais bloquant)
try {
  require(THEMES_ASAR).start();
} catch (e) {
  log('discord-themes.asar non chargé :', e && e.stack ? e.stack : e);
}

// 2) le vrai Discord
try {
  const pkg = require(path.join(DISCORD_ASAR, 'package.json'));
  const entry = path.join(DISCORD_ASAR, pkg.main);

  // Discord se comporte comme s'il était lancé depuis son propre app.asar
  require.main.filename = entry;
  if (pkg.name) app.setName(pkg.name);
  app.setAppPath(DISCORD_ASAR);

  Module._load(entry, null, true);
} catch (e) {
  log('ERREUR : impossible de charger _app.asar :', e && e.stack ? e.stack : e);
  throw e;
}
