// ============================================================
//  discord-thèmes : thèmes intégrés + générateur de CSS
//  Pour ajouter un thème : copie un bloc, change les couleurs.
//  (Tu peux aussi les créer depuis l'app, onglet discord-thèmes.)
//
//  bg1 = cartes/popups, bg2 = chat, bg3 = salons, bg4 = serveurs
//  text / muted = textes, accent / accent2 = couleurs principales
//  Fond optionnel :
//    bgMode: 'gradient' + g1, g2, angle   -> dégradé
//    bgMode: 'image'    + image (data URL) -> image
//    opacity: transparence des panneaux (0.3 à 1) quand il y a un fond
// ============================================================

const themes = [
  {
    id: 'neon-cyber', name: 'Néon Cyber',
    description: 'Noir profond avec des touches cyan et rose fluo.',
    bg1: '#14142b', bg2: '#0d0d1f', bg3: '#090916', bg4: '#05050d',
    text: '#e6f7ff', muted: '#7f8fb8', accent: '#00f0ff', accent2: '#ff2bd6',
    extra: `[class*="channelTextArea"] { box-shadow: 0 0 0 1px #00f0ff55, 0 0 12px #00f0ff22 !important; }`,
  },
  {
    id: 'aurore', name: 'Aurore',
    description: 'Dégradé violet vers turquoise, panneaux translucides.',
    bg1: '#1d1038', bg2: '#150b2b', bg3: '#10081f', bg4: '#0a0514',
    text: '#f3ecff', muted: '#a596d0', accent: '#5ef2d6', accent2: '#b388ff',
    bgMode: 'gradient', g1: '#2a0845', g2: '#0f6e7a', angle: 135, opacity: 0.72,
  },
  {
    id: 'violet-nuit', name: 'Violet Nuit',
    description: 'Un violet profond, doux pour les yeux la nuit.',
    bg1: '#2a2145', bg2: '#201838', bg3: '#181229', bg4: '#110d1f',
    text: '#efe9ff', muted: '#9a8dc4', accent: '#a37bff', accent2: '#d6a8ff',
  },
  {
    id: 'rouge-sang', name: 'Rouge Sang',
    description: 'Sombre et agressif, avec du rouge carmin.',
    bg1: '#2b1215', bg2: '#210d10', bg3: '#180a0c', bg4: '#100608',
    text: '#ffe9ea', muted: '#b88084', accent: '#ff2d3d', accent2: '#ff7a85',
  },
  {
    id: 'ocean', name: 'Océan',
    description: 'Des bleus profonds comme les abysses.',
    bg1: '#0f2a40', bg2: '#0b2033', bg3: '#081726', bg4: '#050f1a',
    text: '#e3f4ff', muted: '#7ea3bf', accent: '#2fb7ff', accent2: '#5af2d0',
  },
  {
    id: 'foret', name: 'Forêt',
    description: 'Vert mousse et ambiance nature.',
    bg1: '#1b2e22', bg2: '#14241a', bg3: '#0f1c14', bg4: '#0a130d',
    text: '#e8f6ec', muted: '#86a893', accent: '#3ddc84', accent2: '#c6f56b',
  },
  {
    id: 'sakura', name: 'Sakura',
    description: 'Rose pastel sur fond sombre, très doux.',
    bg1: '#33202d', bg2: '#2a1a25', bg3: '#21141d', bg4: '#180e15',
    text: '#ffeaf4', muted: '#c196ad', accent: '#ff8fc4', accent2: '#ffc2dd',
  },
  {
    id: 'coucher-soleil', name: 'Coucher de soleil',
    description: 'Orange et violet façon fin de journée.',
    bg1: '#2f1c2e', bg2: '#251524', bg3: '#1c0f1b', bg4: '#130a12',
    text: '#fff0e3', muted: '#c39a94', accent: '#ff8a3d', accent2: '#ff4f81',
  },
  {
    id: 'amoled', name: 'Minuit AMOLED',
    description: 'Noir pur partout, parfait pour les écrans OLED.',
    bg1: '#0c0c0c', bg2: '#000000', bg3: '#000000', bg4: '#000000',
    text: '#f2f2f2', muted: '#808080', accent: '#ffffff', accent2: '#bdbdbd',
  },
  {
    id: 'matrix', name: 'Matrix',
    description: 'Vert terminal sur fond noir, police monospace.',
    bg1: '#07140a', bg2: '#030d05', bg3: '#020803', bg4: '#010401',
    text: '#b6ffc4', muted: '#4f8d5c', accent: '#00ff41', accent2: '#8aff9f',
    extra: `body, button, input, textarea { font-family: "Consolas", "Courier New", monospace !important; }`,
  },
];

// ---- "#rrggbb" -> "r, g, b" ----
function rgb(hex) {
  const h = String(hex || '#000000').replace('#', '');
  const n = parseInt(h.length === 3 ? h.split('').map((c) => c + c).join('') : h, 16) || 0;
  return `${(n >> 16) & 255}, ${(n >> 8) & 255}, ${n & 255}`;
}

// ---- fond (dégradé ou image) sous forme de valeur CSS "background" ----
function bgCss(t) {
  if (t.bgMode === 'gradient') {
    return `linear-gradient(${Number(t.angle ?? 135)}deg, ${t.g1 || '#222'}, ${t.g2 || '#000'})`;
  }
  if (t.bgMode === 'image' && t.image) {
    return `url("${t.image}") center / cover no-repeat`;
  }
  return '';
}

// ---- met !important sur chaque variable pour battre les styles de Discord ----
function important(block) {
  return block.replace(/(--[\w-]+:\s*[^;!]+);/g, '$1 !important;');
}

// ---- construit le CSS complet d'un thème ----
function buildCss(t) {
  const a = rgb(t.accent);
  const bg = bgCss(t);
  const alpha = bg ? Math.min(1, Math.max(0.2, Number(t.opacity ?? 0.8))) : 1;
  const col = (hex, plus = 0) =>
    alpha < 1 ? `rgba(${rgb(hex)}, ${Math.min(1, alpha + plus)})` : hex;
  const b1 = col(t.bg1, 0.15); // popups un peu plus opaques
  // zoom de l'image de fond (1 = l'image remplit l'écran, 2 = zoom x2...)
  const zoom = Math.min(3, Math.max(0.1, Number(t.zoom) || 1));
  const zoomed = t.bgMode === 'image' && !!bg && zoom !== 1;
  // flou du fond (0 à 40 px) : on agrandit un peu le calque pour que les bords ne soient pas transparents
  const blur = bg ? Math.min(40, Math.max(0, Number(t.blur) || 0)) : 0;
  const layered = zoomed || blur > 0;
  const pad = Math.ceil(blur * 2);
  // police perso : nom d'une police installée sur le PC (caractères sûrs seulement)
  const font = typeof t.font === 'string' && /^[\p{L}\p{N} .\-_]{1,60}$/u.test(t.font.trim()) ? t.font.trim() : '';
  // curseur perso (png en data URL)
  const cursor = /^data:image\/png;base64,[A-Za-z0-9+/=]+$/.test(t.cursor || '') ? t.cursor : '';
  // point de clic du curseur : centre du carré, ou coin haut gauche
  const cursorSize = Math.round(Math.min(120, Math.max(20, Number(t.cursorSize) || 32)));
  const cursorHot = t.cursorHot === 'topleft' ? 0 : Math.round(cursorSize / 2);
  const b2 = col(t.bg2);
  const b3 = col(t.bg3);
  const b4 = col(t.bg4);

  return `
:root, html[class][class], [class*="theme-"][class*="theme-"] {
${important(`
  --background-primary: ${b2};
  --background-secondary: ${b3};
  --background-secondary-alt: ${b3};
  --background-tertiary: ${b4};
  --background-floating: ${b1};
  --background-accent: ${b1};
  --channeltextarea-background: ${b3};
  --chat-background: ${b2};
  --deprecated-store-bg: ${b2};
  --modal-background: ${b2};
  --modal-footer-background: ${b3};

  --background-base-low: ${b2};
  --background-base-lower: ${b3};
  --background-base-lowest: ${b4};
  --background-surface-high: ${b1};
  --background-surface-higher: ${b1};
  --background-surface-highest: ${b1};
  --bg-base-primary: ${b2};
  --bg-base-secondary: ${b3};
  --bg-base-tertiary: ${b4};
  --bg-surface-overlay: ${b1};
  --bg-surface-raised: ${b1};

  --background-modifier-hover: rgba(${a}, 0.08);
  --background-modifier-selected: rgba(${a}, 0.16);
  --background-modifier-active: rgba(${a}, 0.22);
  --background-modifier-accent: rgba(${a}, 0.14);

  --brand-experiment: ${t.accent};
  --brand-experiment-360: ${t.accent};
  --brand-experiment-500: ${t.accent};
  --brand-experiment-560: ${t.accent2 || t.accent};
  --brand-500: ${t.accent};
  --brand-360: ${t.accent};
  --brand-530: ${t.accent2 || t.accent};
  --brand-560: ${t.accent2 || t.accent};
  --text-link: ${t.accent};
  --text-brand: ${t.accent};
  --focus-primary: ${t.accent};

  --text-normal: ${t.text};
  --text-default: ${t.text};
  --header-primary: ${t.text};
  --header-secondary: ${t.muted};
  --text-muted: ${t.muted};
  --text-secondary: ${t.muted};
  --interactive-normal: ${t.muted};
  --interactive-hover: ${t.text};
  --interactive-active: ${t.text};
  --interactive-muted: ${t.muted};
  --channels-default: ${t.muted};
`)}
}
${bg ? (layered
  ? `html { background: ${t.bg2} !important; }
body { background: transparent !important; }
body::before { content: ""; position: fixed; inset: -${pad}px; z-index: -1; pointer-events: none; background: ${bg};${zoomed ? ` transform: scale(${zoom});` : ''}${blur ? ` filter: blur(${blur}px);` : ''} }`
  : `html, body { background: ${bg} fixed !important; }`) + `
#app-mount { background: transparent !important; }` : ''}

::selection { background: rgba(${a}, 0.4); }
${font ? `:root { --font-primary: "${font}", "gg sans", sans-serif !important; --font-display: "${font}", "gg sans", sans-serif !important; --font-headline: "${font}", "gg sans", sans-serif !important; }
body, button, input, select, textarea { font-family: var(--font-primary) !important; }` : ''}
${cursor ? `/* Ctrl+Maj+K ajoute [data-dt-cursor-off] sur <html> : ce curseur est alors coupé */
html:not([data-dt-cursor-off]), html:not([data-dt-cursor-off]) body,
html:not([data-dt-cursor-off]) :is(a, button, input, textarea, select, label, summary, [role="button"], [role="tab"], [role="menuitem"], [role="option"], [role="switch"], [role="slider"], [class*="clickable"], [class*="interactive"], [class*="Clickable"], [class*="Interactive"]) {
  cursor: url("${cursor}") ${cursorHot} ${cursorHot}, auto !important;
}` : ''}
${t.extra || ''}
`;
}

module.exports = { themes, buildCss, bgCss, rgb };
