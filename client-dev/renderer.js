// ============================================================
//  discord-thèmes : interface injectée dans la page Discord
//  - onglet "discord-thèmes" entre "Permissions de messagerie"
//    et "Notifications"
//  - à droite : galerie de thèmes + créateur de thèmes perso
//    (couleurs, dégradés, image de fond, aperçu en direct)
// ============================================================
(() => {
  const P = window.__DT_PAYLOAD__;
  const LIB = window.__DT_LIB__;
  if (!P || !LIB) return;
  if (window.__DT_LOADED__) return;
  window.__DT_LOADED__ = true;

  const LABEL = 'discord-thèmes';
  // langue réglée dans Discord (sinon celle du système), relue à chaque affichage
  const I18N = window.__DT_I18N__;
  let langChoice = I18N.LANGS.includes(P.lang) ? P.lang : ''; // '' = automatique
  let langOpen = false;
  const getLang = () => langChoice || I18N.pickLang(document.documentElement.lang || navigator.language);
  const tr = (text, ...values) => I18N.translate(getLang(), text, ...values);
  // texte de l'onglet "Notifications" de Discord selon sa langue (sert à placer notre menu)
  const ANCHORS = [
    'Notifications', 'Notificaciones', 'Benachrichtigungen', 'Notifiche', 'Notificações',
    'Уведомления', 'Сповіщення', 'Известия', 'Powiadomienia', 'Bildirimler', 'Meldingen', 'Notifikationer', 'Varsler', 'Aviseringar', 'Ilmoitukset',
    'Oznámení', 'Értesítések', 'Notificări', 'Obavijesti', 'Pranešimai', 'Ειδοποιήσεις', 'Thông báo', 'Notifikasi',
    'सूचनाएं', 'सूचनाएँ', 'การแจ้งเตือน', '通知', '알림',
  ];
  const ICON =
    '<svg viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path d="M12 2C6.49 2 2 6.49 2 12s4.49 10 10 10c1.38 0 2.5-1.12 2.5-2.5 0-.61-.23-1.2-.64-1.67-.08-.1-.13-.21-.13-.33 0-.28.22-.5.5-.5H16c3.31 0 6-2.69 6-6 0-4.96-4.49-9-10-9zm-5.5 9C5.67 11 5 10.33 5 9.5S5.67 8 6.5 8 8 8.67 8 9.5 7.33 11 6.5 11zm3-4C8.67 7 8 6.33 8 5.5S8.67 4 9.5 4s1.5.67 1.5 1.5S10.33 7 9.5 7zm5 0c-.83 0-1.5-.67-1.5-1.5S13.67 4 14.5 4s1.5.67 1.5 1.5S15.33 7 14.5 7zm3 4c-.83 0-1.5-.67-1.5-1.5S16.67 8 17.5 8s1.5.67 1.5 1.5-.67 1.5-1.5 1.5z"/></svg>';

  const DEFAULT_DRAFT = {
    name: 'Mon thème',
    bg1: '#2b2d31', bg2: '#1e1f22', bg3: '#17181a', bg4: '#0f1011',
    text: '#f2f3f5', muted: '#949ba4', accent: '#5865f2', accent2: '#8ea1ff',
    bgMode: 'none', g1: '#2a0845', g2: '#0f4c75', angle: 135, image: '', opacity: 0.8, zoom: 1, blur: 0, cursor: '', cursorSrc: '', cursorSize: 32, cursorHot: 'center', font: '',
  };

  // polices proposées (installées sur la plupart des PC Windows) ; on peut aussi taper n'importe quel autre nom
  const FONTS = [
    'Segoe UI', 'Arial', 'Verdana', 'Tahoma', 'Trebuchet MS', 'Calibri', 'Candara', 'Corbel', 'Franklin Gothic Medium',
    'Georgia', 'Times New Roman', 'Cambria', 'Palatino Linotype', 'Book Antiqua',
    'Consolas', 'Courier New', 'Lucida Console', 'Comic Sans MS', 'Impact', 'Ink Free', 'Segoe Print', 'Segoe Script',
  ];

  // palettes rapides (un clic = toutes les couleurs d'un coup)
  const PALETTES = [
    { n: 'Minuit', bg1: '#1a1b3a', bg2: '#12122b', bg3: '#0d0d20', bg4: '#080814', text: '#eceeff', muted: '#8a8fc0', accent: '#6c7bff', accent2: '#a9b4ff' },
    { n: 'Néon', bg1: '#14142b', bg2: '#0d0d1f', bg3: '#090916', bg4: '#05050d', text: '#e6f7ff', muted: '#7f8fb8', accent: '#00f0ff', accent2: '#ff2bd6' },
    { n: 'Rose', bg1: '#33202d', bg2: '#2a1a25', bg3: '#21141d', bg4: '#180e15', text: '#ffeaf4', muted: '#c196ad', accent: '#ff8fc4', accent2: '#ffc2dd' },
    { n: 'Océan', bg1: '#0f2a40', bg2: '#0b2033', bg3: '#081726', bg4: '#050f1a', text: '#e3f4ff', muted: '#7ea3bf', accent: '#2fb7ff', accent2: '#5af2d0' },
    { n: 'Forêt', bg1: '#1b2e22', bg2: '#14241a', bg3: '#0f1c14', bg4: '#0a130d', text: '#e8f6ec', muted: '#86a893', accent: '#3ddc84', accent2: '#c6f56b' },
    { n: 'Sunset', bg1: '#2f1c2e', bg2: '#251524', bg3: '#1c0f1b', bg4: '#130a12', text: '#fff0e3', muted: '#c39a94', accent: '#ff8a3d', accent2: '#ff4f81' },
    { n: 'Braise', bg1: '#2b1215', bg2: '#210d10', bg3: '#180a0c', bg4: '#100608', text: '#ffe9ea', muted: '#b88084', accent: '#ff2d3d', accent2: '#ff7a85' },
    { n: 'Mono', bg1: '#1c1c1c', bg2: '#121212', bg3: '#0a0a0a', bg4: '#000000', text: '#f2f2f2', muted: '#808080', accent: '#ffffff', accent2: '#bdbdbd' },
  ];

  const GRADS = [
    ['#2a0845', '#0f6e7a'], ['#ff512f', '#dd2476'], ['#1e3c72', '#2a5298'], ['#134e5e', '#71b280'],
    ['#41295a', '#2f0743'], ['#f7971e', '#ffd200'], ['#0f0c29', '#302b63'], ['#ee9ca7', '#ffdde1'],
  ];

  let selected = P.selected;
  let custom = Array.isArray(P.custom) ? P.custom : [];
  let errors = Array.isArray(P.errors) ? P.errors : [];
  let dirInfo = P.dirInfo || { dir: '', isDefault: true, locked: false };
  let hideTip = !!P.hideTip;
  let view = 'themes'; // page affichée dans le panneau : 'themes' ou 'layout' (positionnement)
  let layout = P.layout && typeof P.layout === 'object' ? { ...P.layout } : {};
  if (layout.userPanel === 'servers') delete layout.userPanel; // ancienne position retirée : retour en bas
  let modal = null;
  let panel = null;
  let draft = null; // thème en cours d'édition (null = on voit la galerie)
  let mockUpdate = null;

  // ---------- application d'un thème ----------
  function applyThemeObj(t) {
    const old = document.getElementById('dt-theme-style');
    if (old) old.remove();
    if (!t) return;
    const style = document.createElement('style');
    style.id = 'dt-theme-style';
    style.textContent = LIB.buildCss(t);
    document.head.appendChild(style);
  }

  function applyTheme(id, save = true) {
    const t = [...P.themes, ...custom].find((x) => x.id === id) || null;
    applyThemeObj(t);
    selected = t ? t.id : null;
    if (save) console.log('__DT_SAVE__:' + (selected || 'none'));
  }

  // les thèmes perso sont des fichiers .json dans le dossier des thèmes :
  // on prévient l'app (elle écrit / supprime les fichiers) via la console
  function slug(s) {
    return (
      String(s || '').normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase()
        .replace(/[^a-z0-9]+/g, '-').replace(/^-+|-+$/g, '').slice(0, 40) || 'theme'
    );
  }
  function uniqueId(name) {
    const taken = new Set([...P.themes, ...custom].map((t) => t.id));
    const base = slug(name);
    let id = base;
    let n = 2;
    while (taken.has(id)) id = base + '-' + n++;
    return id;
  }
  function sendSaveTheme(t) {
    console.log('__DT_SAVE_THEME__:' + JSON.stringify(t));
  }
  function sendDeleteTheme(id) {
    console.log('__DT_DELETE_THEME__:' + id);
  }

  // ---------- petits outils DOM ----------
  function el(tag, cls, text) {
    const e = document.createElement(tag);
    if (cls) e.className = cls;
    if (text != null) e.textContent = text;
    return e;
  }
  function box(tag, cls, bg) {
    const e = el(tag, cls);
    e.style.background = bg;
    return e;
  }
  function setLabel(root, text) {
    const w = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
    let n;
    while ((n = w.nextNode())) {
      if (n.nodeValue.trim()) {
        n.nodeValue = text;
        return;
      }
    }
  }
  function button(text, cls, onClick) {
    const b = el('button', cls, text);
    b.type = 'button';
    b.addEventListener('click', onClick);
    return b;
  }

  // ---------- fenêtre de confirmation personnalisée ----------
  function closeModal() {
    if (modal) modal.remove();
    modal = null;
  }

  // buttons : [{ label, kind: 'primary' | 'danger' | 'ghost', onClick }]
  // check (optionnel) : texte d'une case à cocher ; onClick reçoit alors true/false
  function showModal({ title, text, buttons, check }) {
    closeModal();
    const layer = el('div');
    layer.id = 'dt-modal';
    const card = el('div', 'dt-md-card');
    card.append(el('h3', 'dt-md-title', title), el('p', 'dt-md-text', text));
    let box = null;
    if (check) {
      const lab = el('label', 'dt-md-check');
      box = el('input');
      box.type = 'checkbox';
      lab.append(box, check);
      card.appendChild(lab);
    }
    const row = el('div', 'dt-md-btns');
    buttons.forEach((b) => {
      row.appendChild(button(b.label, 'dt-mb dt-' + (b.kind || 'ghost'), () => {
        const checked = !!(box && box.checked);
        closeModal();
        if (b.onClick) b.onClick(checked);
      }));
    });
    card.appendChild(row);
    layer.appendChild(card);
    layer.addEventListener('mousedown', (e) => { if (e.target === layer) closeModal(); });
    document.body.appendChild(layer);
    modal = layer;
    const focus = row.querySelector('.dt-primary, .dt-danger') || row.firstChild;
    if (focus) focus.focus();
  }

  // Échap ferme la fenêtre de confirmation (sans fermer les paramètres de Discord)
  window.addEventListener(
    'keydown',
    (e) => {
      if (modal && e.key === 'Escape') {
        e.preventDefault();
        e.stopPropagation();
        closeModal();
      }
    },
    true
  );

  // ---------- style de notre interface ----------
  const ui = document.createElement('style');
  ui.id = 'dt-ui-style';
  ui.textContent = `
    /* --- fenêtre de confirmation --- */
    #dt-modal {
      position: fixed; inset: 0; z-index: 2147483000; display: flex; align-items: center; justify-content: center;
      background: rgba(0, 0, 0, .6); -webkit-backdrop-filter: blur(6px); backdrop-filter: blur(6px);
      font-family: var(--font-primary, "gg sans", sans-serif); animation: dt-fade .15s ease;
    }
    #dt-modal * { box-sizing: border-box; }
    #dt-modal .dt-md-card {
      width: min(440px, 90vw); padding: 26px 26px 22px; border-radius: 18px; animation: dt-pop .18s ease;
      background: var(--background-floating, #1e1f22); color: var(--text-normal, #dbdee1);
      border: 1px solid rgba(255, 255, 255, .1); box-shadow: 0 24px 60px rgba(0, 0, 0, .55);
    }
    #dt-modal .dt-md-title { margin: 0 0 8px; font-size: 20px; font-weight: 700; color: var(--header-primary, #fff); }
    #dt-modal .dt-md-text { margin: 0 0 22px; font-size: 14px; line-height: 1.45; color: var(--text-muted, #b5bac1); }
    #dt-modal .dt-md-check { display: flex; align-items: center; gap: 8px; margin: -8px 0 18px; font-size: 13px; cursor: pointer; color: var(--text-normal, #dbdee1); }
    #dt-modal .dt-md-check input { width: 16px; height: 16px; accent-color: var(--brand-500, #5865f2); cursor: pointer; }
    #dt-toast {
      position: fixed; left: 50%; bottom: 40px; transform: translateX(-50%); z-index: 2147483001; padding: 10px 18px;
      border-radius: 10px; font: 600 14px var(--font-primary, "gg sans", sans-serif); color: #fff;
      background: rgba(20, 20, 24, .92); border: 1px solid rgba(255, 255, 255, .15); box-shadow: 0 10px 30px rgba(0, 0, 0, .5);
      pointer-events: none; animation: dt-fade .15s ease;
    }
    #dt-modal .dt-md-btns { display: flex; flex-wrap: wrap; justify-content: flex-end; gap: 10px; }
    #dt-modal .dt-mb {
      font: inherit; font-size: 14px; font-weight: 600; padding: 9px 18px; border-radius: 10px; cursor: pointer;
      border: 1px solid transparent; transition: filter .12s ease, transform .12s ease;
    }
    #dt-modal .dt-mb:hover { filter: brightness(1.12); transform: translateY(-1px); }
    #dt-modal .dt-mb:focus-visible { outline: 2px solid var(--brand-500, #5865f2); outline-offset: 2px; }
    #dt-modal .dt-primary { background: var(--brand-500, #5865f2); color: #fff; }
    #dt-modal .dt-danger { background: #ed4245; color: #fff; }
    #dt-modal .dt-ghost {
      background: transparent; color: var(--text-normal, #dbdee1); border-color: rgba(255, 255, 255, .2);
    }
    @keyframes dt-fade { from { opacity: 0; } }
    @keyframes dt-pop { from { opacity: 0; transform: scale(.94) translateY(6px); } }

    /* --- barres de défilement personnalisées (toute l'app) --- */
    ::-webkit-scrollbar, [class]::-webkit-scrollbar { width: 12px !important; height: 12px !important; }
    ::-webkit-scrollbar-track, [class]::-webkit-scrollbar-track {
      background: transparent !important; border: 0 !important; margin: 4px 0;
    }
    ::-webkit-scrollbar-thumb, [class]::-webkit-scrollbar-thumb {
      background: linear-gradient(180deg, var(--brand-500, #5865f2), var(--brand-530, #8ea1ff)) !important;
      border-radius: 10px !important; border: 3px solid transparent !important;
      background-clip: padding-box !important; min-height: 44px; opacity: .75;
    }
    ::-webkit-scrollbar-thumb:hover, [class]::-webkit-scrollbar-thumb:hover { filter: brightness(1.25); }
    ::-webkit-scrollbar-corner, [class]::-webkit-scrollbar-corner { background: transparent !important; }

    /* --- onglet --- */
    body.dt-open [role="tab"][aria-selected="true"]:not(#dt-tab) {
      background: transparent !important;
      color: var(--interactive-normal, #b5bac1) !important;
    }
    #dt-tab.dt-active {
      background: var(--background-modifier-selected, rgba(255,255,255,.12)) !important;
      color: var(--interactive-active, #fff) !important;
    }
    #dt-tab svg { width: 20px; height: 20px; }

    /* --- sous-onglets (Thèmes / Positionnement) --- */
    .dt-subtab { display: none; }
    body.dt-open .dt-subtab {
      display: block; margin: 0 8px 0 30px; padding: 7px 12px; font-size: 14px; font-weight: 500; cursor: pointer;
      color: var(--interactive-normal, #b5bac1); border-left: 2px solid var(--background-modifier-accent, rgba(255,255,255,.15));
    }
    body.dt-open .dt-subtab:hover { color: var(--interactive-hover, #fff); }
    body.dt-open .dt-subtab.dt-on { color: var(--interactive-active, #fff); border-left-color: var(--interactive-active, #fff); }

    /* on cache l'ancienne page (Infos du compte...) mais on garde la transparence */
    .dt-region > *:not(#dt-panel) { visibility: hidden !important; }

    /* --- panneau --- */
    #dt-panel {
      position: absolute; inset: 0; z-index: 50; overflow-y: auto; box-sizing: border-box;
      display: flex; flex-direction: column; padding: 0 48px;
      background: var(--background-base-low, var(--background-primary, #313338));
      -webkit-backdrop-filter: blur(14px) saturate(1.15); backdrop-filter: blur(14px) saturate(1.15);
      color: var(--text-normal, #dbdee1);
      font-family: var(--font-primary, "gg sans", sans-serif);
    }
    #dt-panel * { box-sizing: border-box; }
    #dt-panel .dt-head {
      position: sticky; top: 0; z-index: 4; display: flex; align-items: center;
      justify-content: space-between; padding: 20px 0 12px; flex: none;
      background: var(--background-base-low, var(--background-primary, #313338));
    }
    #dt-panel .dt-body { flex: 1 0 auto; padding-bottom: 28px; }
    #dt-panel .dt-title { margin: 0; font-size: 20px; font-weight: 700; color: var(--header-primary, #fff); }
    #dt-panel .dt-h3 { margin: 28px 0 12px; font-size: 13px; font-weight: 700; letter-spacing: .05em;
      text-transform: uppercase; color: var(--header-secondary, #b5bac1); display: flex; align-items: center; gap: 12px; }
    #dt-panel .dt-close {
      border: 0; background: transparent; cursor: pointer; font-size: 28px; line-height: 1;
      color: var(--interactive-normal, #b5bac1); padding: 0 6px; border-radius: 6px;
    }
    #dt-panel .dt-close:hover { color: var(--interactive-hover, #fff); }
    #dt-panel .dt-sub { margin: 0 0 8px; color: var(--text-muted, #949ba4); font-size: 14px; }

    /* signature en bas au centre */
    #dt-panel .dt-foot {
      position: sticky; bottom: 0; z-index: 4; flex: none; text-align: center; pointer-events: none;
      padding: 14px 0 12px;
      background: linear-gradient(to top, var(--background-base-low, rgba(0,0,0,.4)) 35%, transparent);
    }
    #dt-panel .dt-sign {
      display: inline-block; font-size: 20px; letter-spacing: .04em; font-style: italic;
      font-family: "Segoe Script", "Ink Free", "Brush Script MT", "Lucida Handwriting", cursive;
      background: linear-gradient(90deg, var(--brand-500, #5865f2), var(--brand-530, #ff7ad9), #fff, var(--brand-500, #5865f2));
      background-size: 250% 100%; -webkit-background-clip: text; background-clip: text;
      -webkit-text-fill-color: transparent; color: transparent;
      filter: drop-shadow(0 0 8px var(--brand-500, #5865f2));
      animation: dt-shine 6s linear infinite;
    }
    @keyframes dt-shine { to { background-position: -250% 0; } }

    /* --- galerie --- */
    #dt-panel .dt-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(220px, 1fr)); gap: 16px; }
    #dt-panel .dt-card {
      text-align: left; cursor: pointer; padding: 10px; border-radius: 14px;
      border: 2px solid transparent; color: inherit; font: inherit;
      background: var(--background-base-lower, var(--background-secondary, #2b2d31));
      transition: transform .12s ease, border-color .12s ease;
    }
    #dt-panel .dt-card:hover { transform: translateY(-2px); border-color: var(--background-modifier-accent, rgba(255,255,255,.2)); }
    #dt-panel .dt-card.dt-on { border-color: var(--brand-500, #5865f2); }
    #dt-panel .dt-prev { position: relative; display: flex; height: 100px; border-radius: 9px; overflow: hidden; margin-bottom: 10px; }
    #dt-panel .dt-p-servers { width: 14%; }
    #dt-panel .dt-p-channels { width: 28%; }
    #dt-panel .dt-p-chat { flex: 1; padding: 10px 8px; display: flex; flex-direction: column; gap: 7px; }
    #dt-panel .dt-p-chat i { display: block; height: 8px; border-radius: 4px; }
    #dt-panel .dt-ibtn {
      position: absolute; top: 6px; width: 26px; height: 26px; border-radius: 8px; border: 0; cursor: pointer;
      background: rgba(0,0,0,.55); color: #fff; font-size: 13px; line-height: 26px; padding: 0;
      -webkit-backdrop-filter: blur(4px); backdrop-filter: blur(4px);
    }
    #dt-panel .dt-ibtn:hover { background: rgba(0,0,0,.8); }
    #dt-panel .dt-name { font-weight: 600; font-size: 15px; color: var(--header-primary, #fff); }
    #dt-panel .dt-desc { font-size: 12.5px; color: var(--text-muted, #949ba4); margin: 3px 0 10px; min-height: 32px; }
    #dt-panel .dt-row { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
    #dt-panel .dt-badge {
      display: inline-block; font-size: 12px; font-weight: 600; padding: 4px 10px; border-radius: 999px;
      background: var(--background-modifier-hover, rgba(255,255,255,.08));
    }
    #dt-panel .dt-card.dt-on .dt-badge { background: var(--brand-500, #5865f2); color: #fff; }
    #dt-panel .dt-mini {
      font: inherit; font-size: 12px; padding: 3px 9px; border-radius: 6px; cursor: pointer;
      border: 1px solid var(--background-modifier-accent, rgba(255,255,255,.2));
      background: transparent; color: var(--text-normal, #dbdee1);
    }
    #dt-panel .dt-mini:hover { background: var(--background-modifier-hover, rgba(255,255,255,.08)); }
    #dt-panel .dt-btn {
      font: inherit; font-weight: 600; padding: 9px 18px; border-radius: 10px; cursor: pointer; border: 0;
      background: var(--brand-500, #5865f2); color: #fff; transition: filter .12s ease, transform .12s ease;
    }
    #dt-panel .dt-btn:hover { filter: brightness(1.12); transform: translateY(-1px); }
    #dt-panel .dt-btn.dt-ghost {
      background: transparent; color: var(--text-normal, #dbdee1);
      border: 1px solid var(--background-modifier-accent, rgba(255,255,255,.2));
    }
    #dt-panel .dt-empty { color: var(--text-muted, #949ba4); font-size: 14px; padding: 8px 0; }
    #dt-panel .dt-tools { margin: -2px 0 14px; }
    #dt-panel .dt-path {
      font-family: Consolas, monospace; font-size: 12px; color: var(--text-muted, #949ba4);
      word-break: break-all; margin-right: 4px;
    }
    #dt-panel .dt-warn {
      margin: 0 0 8px; padding: 8px 12px; border-radius: 10px; font-size: 12.5px;
      background: rgba(255, 170, 0, .12); color: #ffc457; border: 1px solid rgba(255, 170, 0, .3);
    }

    /* --- éditeur --- */
    #dt-panel .dt-editor { display: grid; grid-template-columns: minmax(0, 1fr) 340px; gap: 28px; align-items: start; }
    @media (max-width: 1000px) { #dt-panel .dt-editor { grid-template-columns: 1fr; } }
    #dt-panel .dt-sec {
      background: var(--background-base-lower, rgba(0,0,0,.2)); border: 1px solid var(--background-modifier-accent, rgba(255,255,255,.1));
      border-radius: 16px; padding: 18px 20px; margin-bottom: 16px;
    }
    #dt-panel .dt-sec h4 {
      margin: 0 0 14px; font-size: 12px; letter-spacing: .07em; text-transform: uppercase;
      color: var(--header-secondary, #b5bac1); font-weight: 700;
    }
    #dt-panel .dt-sub2 { margin: 16px 0 8px; font-size: 12px; font-weight: 600; color: var(--text-muted, #949ba4); }
    #dt-panel .dt-input {
      width: 100%; font: inherit; padding: 10px 12px; border-radius: 10px; outline: none;
      color: var(--text-normal, #dbdee1); background: var(--background-base-lowest, rgba(0,0,0,.3));
      border: 1px solid var(--background-modifier-accent, rgba(255,255,255,.15));
    }
    #dt-panel .dt-input:focus { border-color: var(--brand-500, #5865f2); }
    #dt-panel .dt-fontbox { position: relative; }
    #dt-panel .dt-fontbox .dt-input { padding-right: 42px; }
    #dt-panel .dt-fontcaret {
      position: absolute; right: 4px; top: 4px; width: 32px; height: 32px; border: 0; border-radius: 8px; cursor: pointer;
      background: transparent; color: var(--text-muted, #949ba4); font-size: 16px;
    }
    #dt-panel .dt-fontcaret:hover { background: var(--background-modifier-hover, rgba(255,255,255,.08)); color: var(--text-normal, #dbdee1); }
    #dt-panel .dt-fontlist {
      position: absolute; left: 0; right: 0; top: calc(100% + 6px); z-index: 20; max-height: 260px; overflow-y: auto; padding: 6px;
      border-radius: 12px; background: #1e1f22 !important; border: 1px solid #3f4147; opacity: 1 !important;
      box-shadow: 0 14px 36px rgba(0,0,0,.6);
    }
    /* couleurs fixes (pas de variables Discord) : le volet reste lisible même avec un thème translucide */
    #dt-panel .dt-fontitem { padding: 8px 12px; border-radius: 8px; cursor: pointer; font-size: 15px; color: #dbdee1 !important; background: transparent; }
    #dt-panel .dt-fontitem:hover { background: #35373c; }
    #dt-panel .dt-fontitem.dt-on { background: #5865f2; color: #fff !important; }
    #dt-panel .dt-palettes { display: flex; flex-wrap: wrap; gap: 10px; }
    #dt-panel .dt-pal {
      cursor: pointer; display: flex; align-items: center; gap: 8px; padding: 6px 12px 6px 8px; border-radius: 999px;
      border: 1px solid var(--background-modifier-accent, rgba(255,255,255,.15)); background: transparent;
      color: inherit; font: inherit; font-size: 12.5px;
    }
    #dt-panel .dt-pal:hover { background: var(--background-modifier-hover, rgba(255,255,255,.08)); }
    #dt-panel .dt-dots { display: flex; }
    #dt-panel .dt-dots i { width: 16px; height: 16px; border-radius: 50%; margin-left: -5px; border: 2px solid rgba(255,255,255,.18); }
    #dt-panel .dt-dots i:first-child { margin-left: 0; }
    #dt-panel .dt-sw-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(200px, 1fr)); gap: 10px; }
    #dt-panel .dt-sw {
      display: flex; align-items: center; gap: 12px; padding: 8px 10px; border-radius: 12px;
      background: var(--background-base-lowest, rgba(0,0,0,.25)); border: 1px solid var(--background-modifier-accent, rgba(255,255,255,.1));
    }
    #dt-panel .dt-dot {
      position: relative; width: 40px; height: 40px; border-radius: 11px; flex: none; cursor: pointer;
      box-shadow: inset 0 0 0 1px rgba(255,255,255,.2), 0 3px 8px rgba(0,0,0,.35);
      transition: transform .12s ease;
    }
    #dt-panel .dt-dot:hover { transform: scale(1.08); }
    #dt-panel .dt-dot input { position: absolute; inset: 0; width: 100%; height: 100%; opacity: 0; cursor: pointer; border: 0; padding: 0; }
    #dt-panel .dt-sw-l { display: block; font-size: 12px; color: var(--header-secondary, #b5bac1); margin-bottom: 2px; }
    #dt-panel .dt-hex {
      width: 86px; font-size: 13px; font-family: Consolas, monospace; padding: 3px 6px; border-radius: 6px;
      border: 1px solid transparent; background: transparent; color: var(--text-normal, #dbdee1); text-transform: uppercase;
    }
    #dt-panel .dt-hex:hover, #dt-panel .dt-hex:focus {
      outline: none; border-color: var(--background-modifier-accent, rgba(255,255,255,.2)); background: var(--background-base-low, rgba(0,0,0,.2));
    }
    #dt-panel .dt-seg { display: flex; gap: 4px; padding: 4px; border-radius: 12px; width: max-content; max-width: 100%;
      background: var(--background-base-lowest, rgba(0,0,0,.3)); }
    #dt-panel .dt-seg button {
      font: inherit; font-size: 13px; padding: 7px 18px; border-radius: 9px; border: 0; cursor: pointer;
      background: transparent; color: var(--text-muted, #949ba4);
    }
    #dt-panel .dt-seg button.dt-on { background: var(--brand-500, #5865f2); color: #fff; font-weight: 600; }
    #dt-panel .dt-grads { display: flex; flex-wrap: wrap; gap: 8px; }
    #dt-panel .dt-grad { width: 58px; height: 34px; border-radius: 9px; border: 2px solid transparent; cursor: pointer; padding: 0; }
    #dt-panel .dt-grad:hover { border-color: rgba(255,255,255,.55); }
    #dt-panel .dt-range { display: flex; align-items: center; gap: 12px; }
    #dt-panel .dt-range input { flex: 1; accent-color: var(--brand-500, #5865f2); }
    #dt-panel .dt-range b { min-width: 48px; text-align: right; font-weight: 600; color: var(--header-primary, #fff); }
    #dt-panel .dt-hint { margin: 6px 0 0; font-size: 12px; color: var(--text-muted, #949ba4); }
    #dt-panel .dt-drop {
      display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 8px; padding: 18px;
      border-radius: 14px; border: 2px dashed var(--background-modifier-accent, rgba(255,255,255,.25));
      color: var(--text-muted, #949ba4); cursor: pointer; text-align: center; font-size: 13px;
    }
    #dt-panel .dt-drop:hover, #dt-panel .dt-drop.dt-over {
      border-color: var(--brand-500, #5865f2); color: var(--text-normal, #dbdee1); background: var(--background-modifier-hover, rgba(255,255,255,.06));
    }
    #dt-panel .dt-drop .dt-big { font-size: 26px; }
    #dt-panel .dt-thumb { width: 100%; height: 120px; border-radius: 10px; background-size: cover; background-position: center; }

    /* aperçu en direct */
    #dt-panel .dt-side { position: sticky; top: 76px; }
    #dt-panel .dt-live-t { margin: 0 0 10px; font-size: 12px; letter-spacing: .07em; text-transform: uppercase;
      font-weight: 700; color: var(--header-secondary, #b5bac1); }
    #dt-panel .dt-mock {
      height: 270px; border-radius: 14px; overflow: hidden; display: flex; font-size: 11px;
      border: 1px solid rgba(255,255,255,.14); box-shadow: 0 14px 34px rgba(0,0,0,.4);
    }
    #dt-panel .dt-mock { position: relative; }
    #dt-panel .dt-m-bg { position: absolute; inset: 0; pointer-events: none; transform-origin: center; }
    #dt-panel .dt-m-srv, #dt-panel .dt-m-ch, #dt-panel .dt-m-chat { position: relative; }
    #dt-panel .dt-m-srv { width: 46px; padding: 12px 0; display: flex; flex-direction: column; align-items: center; gap: 9px; flex: none; }
    #dt-panel .dt-m-srv i { width: 28px; height: 28px; border-radius: 50%; display: block; }
    #dt-panel .dt-m-ch { width: 34%; padding: 12px 8px; display: flex; flex-direction: column; gap: 5px; flex: none; }
    #dt-panel .dt-m-ch .dt-m-t { font-weight: 700; margin-bottom: 6px; }
    #dt-panel .dt-m-ch .dt-m-c { padding: 4px 7px; border-radius: 6px; }
    #dt-panel .dt-m-chat { flex: 1; min-width: 0; display: flex; flex-direction: column; padding: 12px 10px; gap: 12px; }
    #dt-panel .dt-m-msg { display: flex; gap: 8px; align-items: flex-start; }
    #dt-panel .dt-m-av { width: 26px; height: 26px; border-radius: 50%; flex: none; }
    #dt-panel .dt-m-btn { display: inline-block; padding: 3px 10px; border-radius: 6px; font-weight: 600; margin-top: 5px; color: #fff; }
    #dt-panel .dt-m-bar { margin-top: auto; border-radius: 8px; padding: 8px 10px; }
    #dt-ctx {
      position: fixed; z-index: 2147483002; min-width: 190px; padding: 6px; border-radius: 10px;
      background: #111214; border: 1px solid #3f4147; box-shadow: 0 12px 32px rgba(0,0,0,.6);
    }
    #dt-ctx .dt-ctx-item { padding: 8px 12px; border-radius: 6px; cursor: pointer; font: 500 14px "gg sans", "Segoe UI", sans-serif; color: #dbdee1; }
    #dt-ctx .dt-ctx-item:hover { background: #5865f2; color: #fff; }
    #dt-panel .dt-actions { display: flex; flex-direction: column; gap: 10px; margin-top: 16px; }
    #dt-panel .dt-actions .dt-btn { width: 100%; }
  `;
  document.head.appendChild(ui);

  // ---------- petit menu clic droit ----------
  let ctx = null;
  function closeCtx() {
    if (ctx) ctx.remove();
    ctx = null;
    document.removeEventListener('mousedown', ctxOutside, true);
    document.removeEventListener('keydown', ctxKey, true);
    window.removeEventListener('blur', closeCtx);
  }
  function ctxOutside(e) {
    if (ctx && !ctx.contains(e.target)) closeCtx();
  }
  function ctxKey(e) {
    if (e.key === 'Escape') closeCtx();
  }
  // items : [[texte, action], ...] ; le menu s'ouvre là où le clic droit a été fait
  function showCtx(e, items) {
    closeCtx();
    ctx = el('div');
    ctx.id = 'dt-ctx';
    items.forEach(([label, fn]) => {
      const it = el('div', 'dt-ctx-item', label);
      it.addEventListener('click', () => { closeCtx(); fn(); });
      ctx.appendChild(it);
    });
    document.body.appendChild(ctx);
    const r = ctx.getBoundingClientRect();
    ctx.style.left = Math.max(4, Math.min(e.clientX, window.innerWidth - r.width - 4)) + 'px';
    ctx.style.top = Math.max(4, Math.min(e.clientY, window.innerHeight - r.height - 4)) + 'px';
    document.addEventListener('mousedown', ctxOutside, true);
    document.addEventListener('keydown', ctxKey, true);
    window.addEventListener('blur', closeCtx);
  }

  // ---------- galerie ----------
  function buildCard(t, isCustom) {
    const on = t.id === selected;
    const card = el('div', 'dt-card' + (on ? ' dt-on' : ''));
    card.setAttribute('role', 'button');
    card.tabIndex = 0;

    const hasBg = !!LIB.bgCss(t);
    const prev = el('div', 'dt-prev');
    prev.style.background = LIB.bgCss(t) || t.bg2;
    const servers = box('div', 'dt-p-servers', t.bg4);
    const channels = box('div', 'dt-p-channels', t.bg3);
    if (hasBg) { servers.style.opacity = '0.85'; channels.style.opacity = '0.85'; }
    prev.append(servers, channels);
    const chat = el('div', 'dt-p-chat');
    [[t.bg1, '70%'], [t.accent, '45%'], [t.bg1, '60%'], [t.accent2 || t.accent, '30%']].forEach(([c, w]) => {
      const l = box('i', '', c);
      l.style.width = w;
      chat.appendChild(l);
    });
    prev.appendChild(chat);

    if (isCustom) {
      const edit = button('✎', 'dt-ibtn', (e) => { e.stopPropagation(); startEdit(t); });
      edit.title = tr('Modifier');
      edit.style.right = '38px';
      const del = button('✕', 'dt-ibtn', (e) => {
        e.stopPropagation();
        showModal({
          title: tr('Supprimer ce thème ?'),
          text: tr('« {0} » sera supprimé pour de bon, avec son fichier dans le dossier des thèmes.', t.name),
          buttons: [
            {
              label: tr('Supprimer'),
              kind: 'danger',
              onClick: () => {
                custom = custom.filter((x) => x.id !== t.id);
                if (selected === t.id) applyTheme(null);
                sendDeleteTheme(t.id);
                rerender();
              },
            },
            { label: tr('Annuler'), kind: 'ghost' },
          ],
        });
      });
      del.title = tr('Supprimer');
      del.style.right = '6px';
      prev.append(edit, del);
    }

    card.append(prev, el('div', 'dt-name', isCustom ? t.name : tr(t.name)), el('div', 'dt-desc', tr(t.description || 'Thème personnalisé')));

    // clic droit sur un thème perso : petit menu (exporter)
    if (isCustom) {
      card.addEventListener('contextmenu', (e) => {
        e.preventDefault();
        e.stopPropagation();
        showCtx(e, [[tr('Exporter le thème'), () => console.log('__DT_EXPORT_THEME__:' + t.id)]]);
      });
    }

    const row = el('div', 'dt-row');
    row.appendChild(el('span', 'dt-badge', on ? tr('Actif ✓') : tr('Appliquer')));
    if (!isCustom) {
      row.appendChild(button(tr('Personnaliser'), 'dt-mini', (e) => {
        e.stopPropagation();
        startEdit({ ...t, id: undefined, file: undefined, name: tr(t.name) + ' (' + tr('copie') + ')', description: 'Thème personnalisé' });
      }));
    }
    card.appendChild(row);
    card.addEventListener('click', () => { applyTheme(t.id); rerender(); });
    return card;
  }

  function renderGallery(body) {
    body.appendChild(el('p', 'dt-sub', tr('Choisis un thème : il s’applique tout de suite et reste activé au prochain démarrage.')));

    const h = el('div', 'dt-h3');
    const hBtns = el('div', 'dt-row');
    hBtns.append(
      button(tr('Importer un thème'), 'dt-btn dt-ghost', () => console.log('__DT_IMPORT_THEME__')),
      button(tr('+ Créer un thème'), 'dt-btn', () => startEdit(null))
    );
    h.append(tr('Mes thèmes'), hBtns);
    body.appendChild(h);

    // où sont rangés les thèmes perso
    const tools = el('div', 'dt-row dt-tools');
    tools.appendChild(el('span', 'dt-path', tr('Dossier des thèmes : {0}', dirInfo.dir || '—')));
    tools.appendChild(button(tr('Ouvrir le dossier'), 'dt-mini', () => console.log('__DT_OPEN_DIR__')));
    if (dirInfo.locked) {
      tools.appendChild(el('span', 'dt-path', tr('(imposé par la variable DISCORD_THEMES_DIR)')));
    } else {
      tools.appendChild(button(tr('Changer le dossier'), 'dt-mini', () => console.log('__DT_PICK_DIR__')));
      if (!dirInfo.isDefault) {
        tools.appendChild(button(tr('Dossier par défaut'), 'dt-mini', () => console.log('__DT_RESET_DIR__')));
      }
    }
    tools.appendChild(button(tr('Recharger'), 'dt-mini', () => console.log('__DT_RELOAD__')));
    body.appendChild(tools);
    errors.forEach((er) => {
      body.appendChild(el('div', 'dt-warn', tr('⚠ {0} ignoré : {1}', er.file, tr(er.message))));
    });

    if (custom.length) {
      const g = el('div', 'dt-grid');
      custom.forEach((t) => g.appendChild(buildCard(t, true)));
      body.appendChild(g);
    } else {
      body.appendChild(el('div', 'dt-empty', tr('Aucun thème perso pour l’instant. Crée-en un avec le bouton ci-dessus, ou dépose un fichier .json dans le dossier.')));
    }

    body.appendChild(el('div', 'dt-h3', tr('Thèmes intégrés')));
    const g2 = el('div', 'dt-grid');
    P.themes.forEach((t) => g2.appendChild(buildCard(t, false)));
    body.appendChild(g2);

    const row = el('div', 'dt-row');
    row.style.marginTop = '24px';
    row.appendChild(button(tr('Revenir au thème Discord par défaut'), 'dt-btn dt-ghost', () => { applyTheme(null); rerender(); }));
    body.appendChild(row);
  }

  // ---------- éditeur de thème perso ----------
  function applyLive() {
    applyThemeObj({ ...draft, id: 'draft' });
    if (mockUpdate) mockUpdate();
  }

  function startEdit(t) {
    draft = t
      ? { ...DEFAULT_DRAFT, ...t }
      : { ...DEFAULT_DRAFT, name: tr('Mon thème {0}', custom.length + 1) };
    applyLive();
    rerender();
  }

  function cancelEdit() {
    draft = null;
    mockUpdate = null;
    applyTheme(selected, false);
    rerender();
  }

  // demande quoi faire du thème en cours d'édition ; `after` s'exécute une fois le choix fait
  function askLeaveEditor(after) {
    showModal({
      title: tr('Quitter l’éditeur ?'),
      text: tr('Tu as un thème en cours d’édition (« {0} »). Veux-tu l’enregistrer avant de quitter ?', (draft && draft.name) || tr('Sans nom')),
      buttons: [
        { label: tr('Enregistrer'), kind: 'primary', onClick: () => { saveDraft(); if (after) after(); } },
        { label: tr('Ne pas enregistrer'), kind: 'danger', onClick: () => { cancelEdit(); if (after) after(); } },
        { label: tr('Annuler'), kind: 'ghost' },
      ],
    });
  }

  function saveDraft() {
    const t = { ...draft };
    t.name = (t.name || '').trim() || tr('Sans nom');
    t.description = t.description || 'Thème personnalisé';
    if (t.bgMode === 'image' && !t.image) t.bgMode = 'none';
    if (!t.id) t.id = uniqueId(t.name);
    const i = custom.findIndex((x) => x.id === t.id);
    if (i >= 0) custom[i] = t; else custom.push(t);
    sendSaveTheme(t);
    draft = null;
    mockUpdate = null;
    applyTheme(t.id);
    rerender();
    showTip();
  }

  // petit conseil affiché après chaque enregistrement (sauf si la case a été cochée)
  function showTip() {
    if (hideTip) return;
    showModal({
      title: tr('Astuce'),
      text: tr('Si un clic ne marche plus du tout (un bouton qui ne répond pas, par exemple), appuie sur Ctrl + Maj + K : ça remet le curseur d’origine de Discord. Refais le même raccourci pour réactiver ton curseur perso.'),
      check: tr('Ne plus afficher ce conseil'),
      buttons: [
        {
          label: tr('OK'),
          kind: 'primary',
          onClick: (checked) => {
            if (checked) {
              hideTip = true;
              console.log('__DT_HIDE_TIP__');
            }
          },
        },
      ],
    });
  }

  // raccourci de secours : Ctrl + Maj + K coupe / remet notre curseur perso
  function toast(text) {
    const old = document.getElementById('dt-toast');
    if (old) old.remove();
    const t = el('div', '', text);
    t.id = 'dt-toast';
    document.body.appendChild(t);
    setTimeout(() => t.remove(), 2200);
  }
  window.addEventListener(
    'keydown',
    (e) => {
      if (!(e.ctrlKey && e.shiftKey && !e.altKey)) return;
      // Ctrl + Maj + L : diagnostic de la page (à faire dans un salon, pas dans les paramètres)
      if (e.code === 'KeyL') {
        e.preventDefault();
        e.stopPropagation();
        dumpLayout();
        toast(tr('Diagnostic enregistré dans debug.log'));
        return;
      }
      if (e.code !== 'KeyK') return;
      e.preventDefault();
      e.stopPropagation();
      toggleCursor();
    },
    true
  );

  // coupe / remet le curseur perso (raccourci clavier + bouton de l'éditeur)
  function cursorIsOff() {
    return document.documentElement.hasAttribute('data-dt-cursor-off');
  }
  function toggleCursor() {
    const root = document.documentElement;
    if (cursorIsOff()) {
      root.removeAttribute('data-dt-cursor-off');
      toast(tr('Curseur perso réactivé'));
    } else {
      root.setAttribute('data-dt-cursor-off', '');
      toast(tr('Curseur d’origine de Discord rétabli'));
    }
  }

  function loadImageFile(file, done) {
    const reader = new FileReader();
    reader.onload = () => {
      const img = new Image();
      img.onload = () => {
        const max = 1600;
        const s = Math.min(1, max / Math.max(img.width, img.height));
        const c = document.createElement('canvas');
        c.width = Math.round(img.width * s);
        c.height = Math.round(img.height * s);
        c.getContext('2d').drawImage(img, 0, 0, c.width, c.height);
        done(c.toDataURL('image/jpeg', 0.82));
      };
      img.src = reader.result;
    };
    reader.readAsDataURL(file);
  }

  // curseur : l'image choisie est gardée en png 128 px max (source), puis le curseur final
  // est fabriqué en carré size x size (png transparent) selon la taille et le point de clic choisis
  function loadCursorFile(file, done) {
    const reader = new FileReader();
    reader.onload = () => {
      const img = new Image();
      img.onload = () => {
        const s = Math.min(1, 128 / Math.max(img.width, img.height));
        const c = document.createElement('canvas');
        c.width = Math.max(1, Math.round(img.width * s));
        c.height = Math.max(1, Math.round(img.height * s));
        c.getContext('2d').drawImage(img, 0, 0, c.width, c.height);
        done(c.toDataURL('image/png'));
      };
      img.src = reader.result;
    };
    reader.readAsDataURL(file);
  }

  // hot = 'center' : l'image est centrée, le clic est au milieu ; 'topleft' : image collée en haut à gauche
  function makeCursor(src, size, hot, done) {
    const img = new Image();
    img.onload = () => {
      const c = document.createElement('canvas');
      c.width = size;
      c.height = size;
      const s = Math.min(size / img.width, size / img.height);
      const w = Math.max(1, Math.round(img.width * s));
      const h = Math.max(1, Math.round(img.height * s));
      const x = hot === 'topleft' ? 0 : Math.round((size - w) / 2);
      const y = hot === 'topleft' ? 0 : Math.round((size - h) / 2);
      c.getContext('2d').drawImage(img, x, y, w, h);
      done(c.toDataURL('image/png'));
    };
    img.src = src;
  }

  function rebuildCursor(done) {
    const src = draft.cursorSrc || draft.cursor;
    if (!src) return;
    makeCursor(src, Number(draft.cursorSize) || 32, draft.cursorHot || 'center', (data) => {
      draft.cursor = data;
      applyLive();
      if (done) done();
    });
  }

  // une pastille de couleur + code hexadécimal modifiable
  function swatch(key, label) {
    const wrap = el('div', 'dt-sw');
    const dot = el('label', 'dt-dot');
    dot.style.background = draft[key];
    const picker = el('input');
    picker.type = 'color';
    picker.value = draft[key];
    dot.appendChild(picker);

    const info = el('div');
    info.appendChild(el('span', 'dt-sw-l', label));
    const hex = el('input', 'dt-hex');
    hex.type = 'text';
    hex.maxLength = 7;
    hex.value = draft[key];
    info.appendChild(hex);

    const set = (v) => {
      draft[key] = v;
      dot.style.background = v;
      picker.value = v;
      hex.value = v;
      applyLive();
    };
    picker.addEventListener('input', () => set(picker.value));
    hex.addEventListener('change', () => {
      let v = hex.value.trim();
      if (v[0] !== '#') v = '#' + v;
      if (/^#[0-9a-fA-F]{6}$/.test(v)) set(v.toLowerCase());
      else hex.value = draft[key];
    });

    wrap.append(dot, info);
    return wrap;
  }

  function swatchGrid(items) {
    const g = el('div', 'dt-sw-grid');
    items.forEach(([k, l]) => g.appendChild(swatch(k, l)));
    return g;
  }

  function section(title) {
    const s = el('div', 'dt-sec');
    s.appendChild(el('h4', '', title));
    return s;
  }

  function rangeRow(min, max, step, value, fmt, onInput) {
    const r = el('div', 'dt-range');
    const i = el('input');
    i.type = 'range';
    i.min = min; i.max = max; i.step = step; i.value = value;
    const b = el('b', '', fmt(value));
    i.addEventListener('input', () => { b.textContent = fmt(Number(i.value)); onInput(Number(i.value)); });
    r.append(i, b);
    return r;
  }

  // aperçu : un mini Discord qui suit les réglages en direct
  function buildMock() {
    const root = el('div', 'dt-mock');
    const bgLayer = el('div', 'dt-m-bg');
    const srv = el('div', 'dt-m-srv');
    const dots = [el('i'), el('i'), el('i'), el('i')];
    dots.forEach((d) => srv.appendChild(d));

    const ch = el('div', 'dt-m-ch');
    const title = el('div', 'dt-m-t', tr('Mon serveur'));
    const c1 = el('div', 'dt-m-c', tr('# général'));
    const c2 = el('div', 'dt-m-c', tr('# musique'));
    const c3 = el('div', 'dt-m-c', tr('# jeux'));
    ch.append(title, c1, c2, c3);

    const chat = el('div', 'dt-m-chat');
    const msg = (name, text) => {
      const m = el('div', 'dt-m-msg');
      const av = el('div', 'dt-m-av');
      const col = el('div');
      const n = el('b', '', name);
      const tx = el('div', '', text);
      col.append(n, tx);
      m.append(av, col);
      return { m, av, n, tx, col };
    };
    const m1 = msg('Corex', tr('Salut ! Il te plaît ce thème ?'));
    const m2 = msg(tr('Toi'), tr('Franchement il est stylé.'));
    const react = el('span', 'dt-m-btn', tr('Réagir'));
    m2.col.appendChild(react);
    const bar = el('div', 'dt-m-bar', tr('Envoyer un message…'));
    chat.append(m1.m, m2.m, bar);
    root.append(bgLayer, srv, ch, chat);

    mockUpdate = () => {
      const t = draft;
      const bg = LIB.bgCss(t);
      const a = bg ? Math.min(1, Math.max(0.2, Number(t.opacity ?? 0.8))) : 1;
      const col = (h, p = 0) => (a < 1 ? 'rgba(' + LIB.rgb(h) + ', ' + Math.min(1, a + p) + ')' : h);
      root.style.background = t.bg2;
      bgLayer.style.background = bg;
      bgLayer.style.transform = t.bgMode === 'image' && bg ? 'scale(' + (Math.min(3, Math.max(0.1, Number(t.zoom) || 1))) + ')' : '';
      root.style.fontFamily = /^[\p{L}\p{N} .\-_]{1,60}$/u.test(String(t.font || '').trim()) ? '"' + String(t.font).trim() + '", sans-serif' : '';
      bgLayer.style.filter = bg && Number(t.blur) > 0 ? 'blur(' + Math.round(Number(t.blur) * 0.4) + 'px)' : '';
      srv.style.background = col(t.bg4);
      ch.style.background = col(t.bg3);
      chat.style.background = col(t.bg2);
      dots.forEach((d, i) => { d.style.background = i === 0 ? t.accent : t.bg1; });
      title.style.color = t.text;
      [c1, c2, c3].forEach((c, i) => {
        c.style.color = i === 0 ? t.text : t.muted;
        c.style.background = i === 0 ? 'rgba(' + LIB.rgb(t.accent) + ', 0.18)' : 'transparent';
      });
      m1.av.style.background = t.accent2 || t.accent;
      m2.av.style.background = t.bg1;
      m1.n.style.color = t.accent;
      m2.n.style.color = t.accent2 || t.accent;
      m1.tx.style.color = t.text;
      m2.tx.style.color = t.muted;
      react.style.background = t.accent;
      bar.style.background = col(t.bg1, 0.1);
      bar.style.color = t.muted;
    };
    mockUpdate();
    return root;
  }

  function renderEditor(body) {
    body.appendChild(el('div', 'dt-h3', draft.id ? tr('Modifier le thème') : tr('Nouveau thème')));

    const wrap = el('div', 'dt-editor');
    const left = el('div');
    const side = el('div', 'dt-side');

    // nom
    const sName = section(tr('Nom du thème'));
    const name = el('input', 'dt-input');
    name.type = 'text';
    name.maxLength = 40;
    name.value = draft.name;
    name.addEventListener('input', () => { draft.name = name.value; });
    sName.appendChild(name);
    left.appendChild(sName);

    // palettes rapides
    const sPal = section(tr('Palettes rapides'));
    const pals = el('div', 'dt-palettes');
    PALETTES.forEach((p) => {
      const b = el('button', 'dt-pal');
      b.type = 'button';
      const dots = el('span', 'dt-dots');
      [p.bg2, p.bg1, p.accent, p.accent2].forEach((c) => dots.appendChild(box('i', '', c)));
      b.append(dots, tr(p.n));
      b.addEventListener('click', () => {
        const { n, ...colors } = p;
        Object.assign(draft, colors);
        applyLive();
        rerender();
      });
      pals.appendChild(b);
    });
    sPal.appendChild(pals);
    left.appendChild(sPal);

    // couleurs
    const sCol = section(tr('Couleurs'));
    sCol.appendChild(el('div', 'dt-sub2', tr('Fonds')));
    sCol.appendChild(swatchGrid([['bg2', tr('Fond du chat')], ['bg3', tr('Fond des salons')], ['bg4', tr('Barre des serveurs')], ['bg1', tr('Cartes et pop-ups')]]));
    sCol.appendChild(el('div', 'dt-sub2', tr('Textes')));
    sCol.appendChild(swatchGrid([['text', tr('Texte')], ['muted', tr('Texte discret')]]));
    sCol.appendChild(el('div', 'dt-sub2', tr('Accents')));
    sCol.appendChild(swatchGrid([['accent', tr('Couleur principale')], ['accent2', tr('Couleur secondaire')]]));
    left.appendChild(sCol);

    // fond de l'application
    const sBg = section(tr('Fond de l’application'));
    const seg = el('div', 'dt-seg');
    [['none', tr('Aucun')], ['gradient', tr('Dégradé')], ['image', tr('Image')]].forEach(([v, l]) => {
      const b = el('button', draft.bgMode === v ? 'dt-on' : '', l);
      b.type = 'button';
      b.addEventListener('click', () => { draft.bgMode = v; applyLive(); rerender(); });
      seg.appendChild(b);
    });
    sBg.appendChild(seg);

    if (draft.bgMode === 'gradient') {
      sBg.appendChild(el('div', 'dt-sub2', tr('Dégradés prêts à l’emploi')));
      const gr = el('div', 'dt-grads');
      GRADS.forEach(([a, b]) => {
        const g = el('button', 'dt-grad');
        g.type = 'button';
        g.style.background = 'linear-gradient(135deg, ' + a + ', ' + b + ')';
        g.addEventListener('click', () => { draft.g1 = a; draft.g2 = b; applyLive(); rerender(); });
        gr.appendChild(g);
      });
      sBg.appendChild(gr);
      sBg.appendChild(el('div', 'dt-sub2', tr('Ou choisis tes couleurs')));
      sBg.appendChild(swatchGrid([['g1', tr('Couleur de départ')], ['g2', tr('Couleur d’arrivée')]]));
      sBg.appendChild(el('div', 'dt-sub2', tr('Angle')));
      sBg.appendChild(rangeRow(0, 360, 5, draft.angle, (v) => v + '°', (v) => { draft.angle = v; applyLive(); }));
    }

    if (draft.bgMode === 'image') {
      sBg.appendChild(el('div', 'dt-sub2', tr('Image (depuis ton PC)')));
      const drop = el('label', 'dt-drop');
      const input = el('input');
      input.type = 'file';
      input.accept = 'image/*';
      input.hidden = true;
      const take = (file) => {
        if (!file || !file.type.startsWith('image/')) return;
        loadImageFile(file, (data) => { draft.image = data; applyLive(); rerender(); });
      };
      input.addEventListener('change', () => take(input.files[0]));
      if (draft.image) {
        const th = el('div', 'dt-thumb');
        th.style.backgroundImage = 'url("' + draft.image + '")';
        drop.append(th, tr('Clique ou glisse une autre image pour changer'));
      } else {
        drop.append(el('div', 'dt-big', '🖼️'), tr('Clique ici ou glisse une image'));
      }
      drop.appendChild(input);
      drop.addEventListener('dragover', (e) => { e.preventDefault(); drop.classList.add('dt-over'); });
      drop.addEventListener('dragleave', () => drop.classList.remove('dt-over'));
      drop.addEventListener('drop', (e) => {
        e.preventDefault();
        drop.classList.remove('dt-over');
        take(e.dataTransfer.files[0]);
      });
      sBg.appendChild(drop);

      sBg.appendChild(el('div', 'dt-sub2', tr('Zoom de l’image')));
      sBg.appendChild(rangeRow(10, 300, 5, Math.round((Number(draft.zoom) || 1) * 100), (v) => v + ' %', (v) => { draft.zoom = v / 100; applyLive(); }));
      sBg.appendChild(el('p', 'dt-hint', tr('100 % = l’image remplit l’écran. Moins = image réduite, plus = image agrandie.')));
    }

    if (draft.bgMode !== 'none') {
      sBg.appendChild(el('div', 'dt-sub2', tr('Opacité des panneaux')));
      sBg.appendChild(rangeRow(20, 100, 5, Math.round(draft.opacity * 100), (v) => v + ' %', (v) => { draft.opacity = v / 100; applyLive(); }));
      sBg.appendChild(el('p', 'dt-hint', tr('Plus c’est bas, plus on voit le fond à travers les panneaux.')));
      sBg.appendChild(el('div', 'dt-sub2', tr('Intensité du flou')));
      sBg.appendChild(rangeRow(0, 40, 1, Number(draft.blur) || 0, (v) => v + ' px', (v) => { draft.blur = v; applyLive(); }));
      sBg.appendChild(el('p', 'dt-hint', tr('Règle précisément la force du flou du fond (0 = net).')));
    }
    left.appendChild(sBg);

    // police des textes
    const sFont = section(tr('Police des textes'));
    // volet personnalisé : la liste montre toujours toutes les polices (pas de filtre), même si un nom est déjà écrit
    const fontBox = el('div', 'dt-fontbox');
    const fontInput = el('input', 'dt-input');
    fontInput.type = 'text';
    fontInput.placeholder = tr('Police par défaut de Discord');
    fontInput.value = draft.font || '';
    const fontCaret = button('▾', 'dt-fontcaret', () => { if (fontList.hidden) openFonts(); else closeFonts(); });
    const fontList = el('div', 'dt-fontlist');
    fontList.hidden = true;
    const fontItems = [['', tr('Police par défaut de Discord')], ...FONTS.map((f) => [f, f])].map(([v, l]) => {
      const it = el('div', 'dt-fontitem', l);
      if (v) it.style.fontFamily = '"' + v + '", sans-serif';
      it.addEventListener('mousedown', (e) => e.preventDefault());
      it.addEventListener('click', () => {
        fontInput.value = v;
        draft.font = v;
        applyLive();
        markFonts();
        closeFonts();
      });
      it.dataset.v = v;
      fontList.appendChild(it);
      return it;
    });
    function markFonts() {
      const cur = (draft.font || '').trim();
      fontItems.forEach((it) => it.classList.toggle('dt-on', it.dataset.v === cur));
    }
    function fontsOutside(e) {
      if (!fontBox.contains(e.target)) closeFonts();
    }
    function closeFonts() {
      fontList.hidden = true;
      document.removeEventListener('mousedown', fontsOutside, true);
    }
    function openFonts() {
      markFonts();
      fontList.hidden = false;
      document.addEventListener('mousedown', fontsOutside, true);
    }
    fontInput.addEventListener('focus', openFonts);
    fontInput.addEventListener('click', openFonts);
    fontInput.addEventListener('input', () => { draft.font = fontInput.value.trim(); markFonts(); applyLive(); });
    fontBox.append(fontInput, fontCaret, fontList);
    sFont.appendChild(fontBox);
    sFont.appendChild(el('p', 'dt-hint', tr('Choisis dans la liste ou tape le nom d’une police installée sur ton PC. Vide = police de Discord.')));
    left.appendChild(sFont);

    // curseur personnalisé
    const sCur = section(tr('Curseur personnalisé'));
    const curRow = el('div', 'dt-row');
    const curInput = el('input');
    curInput.type = 'file';
    curInput.accept = 'image/*';
    curInput.hidden = true;
    curInput.addEventListener('change', () => {
      const f = curInput.files[0];
      if (f && f.type.startsWith('image/')) loadCursorFile(f, (src) => { draft.cursorSrc = src; rebuildCursor(rerender); });
    });
    if (draft.cursor) {
      const prev = el('div', 'dt-thumb');
      prev.style.cssText = 'width:48px;height:48px;background:center / contain no-repeat url("' + draft.cursor + '");';
      curRow.appendChild(prev);
    }
    curRow.appendChild(button(draft.cursor ? tr('Changer le curseur') : tr('Choisir une image'), 'dt-btn', () => curInput.click()));
    if (draft.cursor) {
      curRow.appendChild(button(tr('Retirer'), 'dt-btn dt-ghost', () => { draft.cursor = ''; draft.cursorSrc = ''; applyLive(); rerender(); }));
    }
    curRow.appendChild(curInput);
    sCur.appendChild(curRow);
    if (draft.cursor) {
      sCur.appendChild(el('div', 'dt-sub2', tr('Taille du curseur')));
      sCur.appendChild(rangeRow(20, 120, 1, Number(draft.cursorSize) || 32, (v) => v + ' px', (v) => { draft.cursorSize = v; rebuildCursor(); }));
      sCur.appendChild(el('div', 'dt-sub2', tr('Point de clic')));
      const hotSeg = el('div', 'dt-seg');
      [['center', tr('Centre')], ['topleft', tr('Haut gauche')]].forEach(([v, l]) => {
        const b = el('button', (draft.cursorHot || 'center') === v ? 'dt-on' : '', l);
        b.type = 'button';
        b.addEventListener('click', () => { draft.cursorHot = v; rebuildCursor(rerender); });
        hotSeg.appendChild(b);
      });
      sCur.appendChild(hotSeg);

      // bouton de secours : même effet que Ctrl + Maj + K
      sCur.appendChild(el('div', 'dt-sub2', tr('Si les clics ne marchent plus')));
      const offBtn = button(cursorIsOff() ? tr('Réactiver mon curseur perso') : tr('Remettre le curseur de Discord'), 'dt-btn', () => {
        toggleCursor();
        offBtn.textContent = cursorIsOff() ? tr('Réactiver mon curseur perso') : tr('Remettre le curseur de Discord');
      });
      sCur.appendChild(offBtn);
      sCur.appendChild(el('p', 'dt-hint', tr('Raccourci clavier : Ctrl + Maj + K (même effet, dans les deux sens).')));
    }
    sCur.appendChild(el('p', 'dt-hint', tr('Taille de 20 à 120 px. Le « point de clic » est l’endroit exact du curseur qui clique : Centre pour un rond ou un carré, Haut gauche pour une flèche.')));
    left.appendChild(sCur);

    // colonne de droite : aperçu + boutons
    side.appendChild(el('div', 'dt-live-t', tr('Aperçu en direct')));
    side.appendChild(buildMock());
    const actions = el('div', 'dt-actions');
    actions.appendChild(button(tr('Enregistrer le thème'), 'dt-btn', saveDraft));
    actions.appendChild(button(tr('Annuler'), 'dt-btn dt-ghost', () => askLeaveEditor()));
    side.appendChild(actions);

    wrap.append(left, side);
    body.appendChild(wrap);
  }

  // ---------- positionnement (déplacer des éléments de Discord) ----------
  // réglage global (pas lié à un thème), gardé dans config.json
  const LAYOUT_OPTS = [
    { key: 'servers', title: 'Liste des serveurs', hint: 'La barre des icônes de serveurs.', def: 'left', choices: [['left', 'Gauche'], ['right', 'Droite']] },
    { key: 'members', title: 'Liste des membres', hint: 'La colonne des membres d’un salon.', def: 'right', choices: [['right', 'Droite'], ['left', 'Gauche']] },
    { key: 'input', title: 'Barre de saisie', hint: 'La zone où tu écris tes messages.', def: 'bottom', choices: [['bottom', 'Bas'], ['top', 'Haut']] },
    { key: 'userPanel', title: 'Panneau utilisateur', hint: 'Le bloc avec ton pseudo, le micro et le casque.', def: 'bottom', choices: [['bottom', 'Bas'], ['top', 'Haut']] },
  ];

  // Discord place tout dans une grille (base_) : serveurs | salons | page.
  // Pour mettre les serveurs à droite on sort la barre de la grille (position fixe) et on réserve 72 px à droite.
  let sideW = null; // largeur de la colonne des salons, lue avant de modifier la grille
  function tagBase() {
    const nav = document.querySelector('nav[class*="guilds_"]');
    if (!nav) return false;
    let p = nav.parentElement;
    while (p && p !== document.body) {
      const cs = getComputedStyle(p);
      if (cs.display === 'grid' && cs.gridTemplateAreas !== 'none') break;
      p = p.parentElement;
    }
    if (!p || p === document.body) return false;
    let changed = false;
    if (!p.hasAttribute('data-dt-base')) { p.setAttribute('data-dt-base', ''); changed = true; }
    const cols = getComputedStyle(p).gridTemplateColumns.split(' ');
    if (cols.length === 3 && cols[0] !== '0px' && cols[1] !== sideW) { sideW = cols[1]; changed = true; }
    return changed;
  }

  function buildLayoutCss(l) {
    const o = [];
    const right = l.servers === 'right';
    const navBottom = l.userPanel === 'servers' ? 190 : 0; // place laissée en bas de la barre des serveurs pour le panneau utilisateur
    if (right) {
      o.push('[data-dt-base] { grid-template-columns: [start] 0px [guildsEnd] ' + (sideW || '303px') + ' [channelsEnd] minmax(0, 1fr) [end] !important; padding-right: 72px !important; box-sizing: border-box !important; }');
      o.push('nav[class*="guilds_"] { position: fixed !important; right: 0 !important; top: 32px !important; height: calc(100% - ' + (32 + navBottom) + 'px) !important; z-index: 5 !important; }');
    } else if (navBottom) {
      o.push('nav[class*="guilds_"] { margin-bottom: ' + navBottom + 'px !important; }');
    }
    if (l.members === 'left') o.push('[class*="membersWrap_"], aside[class*="aside_"] { order: -1 !important; }');
    if (l.input === 'top') o.push('[class*="chatContent_"] > form, [class*="chatContent_"] > [class*="form_"] { order: -1 !important; margin-top: 0 !important; }');
    if (l.userPanel === 'top' || l.userPanel === 'servers') {
      // Discord laisse ~50 px vides en bas de la liste pour le panneau utilisateur : on la rend à la liste
      o.push('[class*="sidebarList_"] > nav { height: 100% !important; }');
      o.push('[class*="sidebarList_"] [class*="scroller_"] { flex: 1 1 auto !important; height: auto !important; min-height: 0 !important; margin-bottom: 0 !important; max-height: none !important; }');
    }
    if (l.userPanel === 'top') {
      // colonne 2 (salons) de la grille de la barre latérale : sinon il tombe dans la colonne des serveurs (0 px si serveurs à droite)
      o.push('[class*="sidebar_"] [class*="panels_"] { position: static !important; order: -1 !important; grid-column: 2 / 3 !important; grid-row: 1 !important; width: auto !important; }');
    }
    if (l.userPanel === 'servers') {
      // en bas de la barre des serveurs, en colonne : avatar, micro, casque, paramètres
      const side = right ? 'right: 0 !important; left: auto !important;' : 'left: 0 !important; right: auto !important;';
      o.push('[class*="sidebar_"] [class*="panels_"] { position: fixed !important; bottom: 0 !important; ' + side + ' width: 72px !important; height: auto !important; z-index: 6 !important; background: transparent !important; }');
      o.push('[class*="panels_"] > [class*="container_"] { flex-direction: column !important; align-items: center !important; width: 100% !important; height: auto !important; padding: 8px 0 !important; gap: 6px !important; }');
      o.push('[class*="panels_"] [class*="buttons_"] { flex-direction: column !important; align-items: center !important; width: auto !important; height: auto !important; gap: 4px !important; }');
      o.push('[class*="panels_"] [class*="accountPopoutButtonWrapper_"] { width: auto !important; }');
      // micro / casque = bouton 32 px + flèche 16 px (49 px au total, donc décalés) : on garde le bouton à 32 px
      // pour qu'il soit aligné avec l'avatar et les paramètres, et la petite flèche passe à droite en superposition
      o.push('[class*="panels_"] [class*="audioButtonParent_"] { width: 32px !important; position: relative !important; }');
      o.push('[class*="panels_"] [class*="audioButtonParent_"] > [class*="buttonChevron_"] { position: absolute !important; left: 100% !important; top: 0 !important; width: 16px !important; }');
      o.push('[class*="panels_"] [class*="nameTag_"], [class*="panels_"] [class*="noFillPlaceholder_"] { display: none !important; }');
    }
    return o.join('\n');
  }

  function applyLayout() {
    const old = document.getElementById('dt-layout-style');
    if (old) old.remove();
    const css = buildLayoutCss(layout);
    if (!css) return;
    const s = document.createElement('style');
    s.id = 'dt-layout-style';
    s.textContent = css;
    document.head.appendChild(s);
  }

  function saveLayout() {
    applyLayout();
    console.log('__DT_SAVE_LAYOUT__:' + JSON.stringify(layout));
  }

  function renderLayout(body) {
    body.appendChild(el('p', 'dt-sub', tr('Déplace certains éléments de Discord. Réglage global : il vaut pour tous les thèmes.')));
    LAYOUT_OPTS.forEach((o) => {
      const s = section(tr(o.title));
      const seg = el('div', 'dt-seg');
      const cur = layout[o.key] || o.def;
      o.choices.forEach(([v, l]) => {
        const b = el('button', cur === v ? 'dt-on' : '', tr(l));
        b.type = 'button';
        b.addEventListener('click', () => {
          if (v === o.def) delete layout[o.key]; else layout[o.key] = v;
          saveLayout();
          rerender();
        });
        seg.appendChild(b);
      });
      s.appendChild(seg);
      s.appendChild(el('p', 'dt-hint', tr(o.hint)));
      body.appendChild(s);
    });
    const row = el('div', 'dt-row');
    row.appendChild(button(tr('Tout remettre par défaut'), 'dt-btn dt-ghost', () => { layout = {}; saveLayout(); rerender(); }));
    row.appendChild(button(tr('Envoyer un diagnostic'), 'dt-btn dt-ghost', () => { dumpLayout(); toast(tr('Diagnostic enregistré dans debug.log')); }));
    body.appendChild(row);
    body.appendChild(el('p', 'dt-hint', tr('Selon la version de Discord, certains éléments peuvent ne pas bouger. Si l’affichage se casse, remets tout par défaut.')));
  }

  // diagnostic : écrit dans debug.log la structure de la page (classes, display, position...)
  // pour adapter les règles de positionnement à ta version de Discord
  function dumpLayout() {
    const short = (e) => {
      if (!e || !e.tagName) return '-';
      const cs = getComputedStyle(e);
      const cls = (e.getAttribute('class') || '').split(/\s+/).map((c) => c.replace(/[_-][A-Za-z0-9]{5,7}$/, '_*')).join('.');
      return e.tagName.toLowerCase() + '.' + cls.slice(0, 90) +
        ' [disp=' + cs.display + ' pos=' + cs.position + ' dir=' + cs.flexDirection + ' mt=' + cs.marginTop +
        ' order=' + cs.order + ' gridArea=' + cs.gridArea +
        (cs.gridTemplateAreas !== 'none' ? ' areas=' + cs.gridTemplateAreas : '') +
        (cs.display.includes('grid') ? ' cols=' + cs.gridTemplateColumns + ' rows=' + cs.gridTemplateRows : '') +
        ' w=' + Math.round(e.getBoundingClientRect().width) + ' h=' + Math.round(e.getBoundingClientRect().height) + ']';
    };
    const lines = [];
    const sels = [
      ['serveurs', 'nav[class*="guilds"], [class*="guilds_"]'],
      ['membres', '[class*="membersWrap"], [class*="members_"]'],
      ['chatContent', '[class*="chatContent"]'],
      ['chat', '[class*="chat_"]'],
      ['page', '[class*="page_"]'],
      ['zone de saisie', '[class*="channelTextArea"]'],
      ['messages', '[class*="messagesWrapper"]'],
      ['formulaire', 'form'],
      ['panneau user', '[class*="panels_"]'],
      ['titre salon', '[class*="title_"]'],
    ];
    sels.forEach(([name, sel]) => {
      const e = document.querySelector(sel);
      lines.push('== ' + name + ' (' + sel + ') : ' + (e ? 'trouvé' : 'INTROUVABLE'));
      if (!e) return;
      lines.push('  lui : ' + short(e));
      let p = e.parentElement;
      for (let i = 0; i < 4 && p && p !== document.body; i++, p = p.parentElement) {
        lines.push('  parent' + (i + 1) + ' : ' + short(p));
        if (i === 0) [...p.children].slice(0, 8).forEach((k) => lines.push('    frère : ' + short(k)));
      }
    });
    // contenu complet du panneau utilisateur (pour le déplacer / le mettre en colonne)
    const pan = document.querySelector('[class*="panels_"]');
    lines.push('== contenu du panneau utilisateur');
    const walk = (e, d) => {
      if (d > 6) return;
      const lab = e.getAttribute && (e.getAttribute('aria-label') || '');
      lines.push('  '.repeat(d + 1) + short(e) + (lab ? ' aria="' + lab + '"' : ''));
      [...e.children].slice(0, 8).forEach((k) => walk(k, d + 1));
    };
    if (pan) walk(pan, 0);
    // contenu de la colonne des salons / messages privés (pour la hauteur qui se coupe)
    const sbl = document.querySelector('[class*="sidebarList_"]');
    lines.push('== contenu de la colonne des salons');
    const walk2 = (e, d) => {
      if (d > 4) return;
      lines.push('  '.repeat(d + 1) + short(e) + ' pad=' + getComputedStyle(e).padding + ' maxh=' + getComputedStyle(e).maxHeight + ' bg=' + getComputedStyle(e).backgroundColor);
      [...e.children].slice(0, 6).forEach((k) => walk2(k, d + 1));
    };
    if (sbl) walk2(sbl, 0);
    console.log('__DT_DUMP__:' + lines.join('\n'));
  }

  // ---------- infos (projet, développeur, contact) ----------
  const GITHUB_URL = 'https://github.com/glito-corex/discord-themes-vault';
  const MAIL = 'CorexInstitut@outlook.fr';
  const TIKTOK_URL = 'https://www.tiktok.com/@benjamin_burban';
  let contactOpen = false;

  // les liens sont ouverts par l'app (main.js) dans le navigateur / la messagerie du PC
  function openLink(url) {
    window.open(url, '_blank');
  }

  // logos GitHub / Gmail / TikTok : bibliothèque Simple Icons ; enveloppe et copie : icônes simples
  const LOGOS = {
    github: 'M12 .297c-6.63 0-12 5.373-12 12 0 5.303 3.438 9.8 8.205 11.385.6.113.82-.258.82-.577 0-.285-.01-1.04-.015-2.04-3.338.724-4.042-1.61-4.042-1.61C4.422 18.07 3.633 17.7 3.633 17.7c-1.087-.744.084-.729.084-.729 1.205.084 1.838 1.236 1.838 1.236 1.07 1.835 2.809 1.305 3.495.998.108-.776.417-1.305.76-1.605-2.665-.3-5.466-1.332-5.466-5.93 0-1.31.465-2.38 1.235-3.22-.135-.303-.54-1.523.105-3.176 0 0 1.005-.322 3.3 1.23.96-.267 1.98-.399 3-.405 1.02.006 2.04.138 3 .405 2.28-1.552 3.285-1.23 3.285-1.23.645 1.653.24 2.873.12 3.176.765.84 1.23 1.91 1.23 3.22 0 4.61-2.805 5.625-5.475 5.92.42.36.81 1.096.81 2.22 0 1.606-.015 2.896-.015 3.286 0 .315.21.69.825.57C20.565 22.092 24 17.592 24 12.297c0-6.627-5.373-12-12-12',
    gmail: 'M24 5.457v13.909c0 .904-.732 1.636-1.636 1.636h-3.819V11.73L12 16.64l-6.545-4.91v9.273H1.636A1.636 1.636 0 0 1 0 19.366V5.457c0-2.023 2.309-3.178 3.927-1.964L5.455 4.64 12 9.548l6.545-4.91 1.528-1.145C21.69 2.28 24 3.434 24 5.457z',
    tiktok: 'M12.525.02c1.31-.02 2.61-.01 3.91-.02.08 1.53.63 3.09 1.75 4.17 1.12 1.11 2.7 1.62 4.24 1.79v4.03c-1.44-.05-2.89-.35-4.2-.97-.57-.26-1.1-.59-1.62-.93-.01 2.92.01 5.84-.02 8.75-.08 1.4-.54 2.79-1.35 3.94-1.31 1.92-3.58 3.17-5.91 3.21-1.43.08-2.86-.31-4.08-1.03-2.02-1.19-3.44-3.37-3.65-5.71-.02-.5-.03-1-.01-1.49.18-1.9 1.12-3.72 2.58-4.96 1.66-1.44 3.98-2.13 6.15-1.72.02 1.48-.04 2.96-.04 4.44-.99-.32-2.15-.23-3.02.37-.63.41-1.11 1.04-1.36 1.75-.21.51-.15 1.07-.14 1.61.24 1.64 1.82 3.02 3.5 2.87 1.12-.01 2.19-.66 2.77-1.61.19-.33.4-.67.41-1.06.1-1.79.06-3.57.07-5.36.01-4.03-.01-8.05.02-12.07z',
    mail: 'M2 5h20v14H2V5zm2 3v9h16V8l-8 5-8-5zm1.5-1L12 11l6.5-4h-13z',
    globe: 'M12 2a10 10 0 1 0 0 20 10 10 0 0 0 0-20zm0 2c1.3 0 2.8 2.6 3 7H9c.2-4.4 1.7-7 3-7zM4.1 11a8 8 0 0 1 4.6-6.2C7.7 6.5 7.1 8.6 7 11H4.1zm0 2H7c.1 2.4.7 4.5 1.7 6.2A8 8 0 0 1 4.1 13zM12 20c-1.3 0-2.8-2.6-3-7h6c-.2 4.4-1.7 7-3 7zm3.3-.8c1-1.7 1.6-3.8 1.7-6.2h2.9a8 8 0 0 1-4.6 6.2zM17 11c-.1-2.4-.7-4.5-1.7-6.2A8 8 0 0 1 19.9 11H17z',
    copy: 'M8 2h12v15H8V2zm2 2v11h8V4h-8zM4 7h2v13h10v2H4V7z',
  };

  // bouton avec un logo et une couleur fixe (reste lisible avec n'importe quel thème)
  function logoButton(logo, text, color, onClick) {
    const b = button('', 'dt-btn', onClick);
    b.innerHTML = '<svg viewBox="0 0 24 24" width="18" height="18" fill="currentColor" aria-hidden="true"><path d="' + LOGOS[logo] + '"/></svg>';
    b.append(text);
    b.style.cssText = 'display:inline-flex;align-items:center;gap:10px;color:#fff;border:1px solid rgba(255,255,255,.35);background:' + color;
    return b;
  }

  // choix gardé dans config.json ; le menu et la page sont redessinés tout de suite
  function setLang(code) {
    langChoice = code;
    console.log('__DT_LANG_CHOICE__:' + (code || 'auto'));
    ensureTab();
    rerender();
  }

  function renderInfos(body) {
    const about = section(tr('À propos'));
    about.appendChild(el('p', 'dt-sub', tr('Développé par : Corex Institut')));
    about.appendChild(el('p', 'dt-sub', tr('Développeur : Benjamin Burban')));
    body.appendChild(about);

    const lang = section(tr('Langue'));
    lang.appendChild(logoButton('globe', tr('Changer de langue') + (langOpen ? ' ▴' : ' ▾'), 'var(--brand-500, #5865f2)', () => {
      langOpen = !langOpen;
      rerender();
    }));
    if (langOpen) {
      const list = el('div', 'dt-row');
      list.style.marginTop = '12px';
      // chaque langue est écrite dans sa propre langue
      [['', tr('Automatique (Discord)')], ['fr', 'Français'], ['en', 'English'], ['es', 'Español'], ['de', 'Deutsch'], ['it', 'Italiano'], ['pt', 'Português']].forEach(([code, name]) => {
        const on = langChoice === code;
        const b = button(on ? name + ' ✓' : name, 'dt-btn', () => setLang(code));
        b.style.cssText = 'color:#fff;border:1px solid rgba(255,255,255,.35);background:' + (on ? 'var(--brand-500, #5865f2)' : '#4e5058');
        list.appendChild(b);
      });
      lang.appendChild(list);
    }
    body.appendChild(lang);

    const git = section(tr('Code du projet'));
    git.appendChild(logoButton('github', tr('Voir le projet sur GitHub'), '#24292f', () => openLink(GITHUB_URL)));
    body.appendChild(git);

    const contact = section(tr('Contact'));
    contact.appendChild(logoButton('mail', tr('Nous contacter') + (contactOpen ? ' ▴' : ' ▾'), 'var(--brand-500, #5865f2)', () => {
      contactOpen = !contactOpen;
      rerender();
    }));
    if (contactOpen) {
      contact.appendChild(el('div', 'dt-sub2', tr('Par e-mail : {0}', MAIL)));
      const mail = el('div', 'dt-row');
      mail.append(
        logoButton('gmail', tr('Écrire avec Gmail'), '#c5221f', () => openLink('https://mail.google.com/mail/?view=cm&fs=1&to=' + encodeURIComponent(MAIL))),
        logoButton('copy', tr('Copier l’adresse'), '#4e5058', () => {
          navigator.clipboard.writeText(MAIL).then(
            () => toast(tr('Adresse copiée')),
            () => toast(tr('Copie impossible'))
          );
        })
      );
      contact.appendChild(mail);
      contact.appendChild(el('div', 'dt-sub2', tr('Par message privé sur TikTok : @benjamin_burban')));
      contact.appendChild(logoButton('tiktok', tr('Contacter sur TikTok'), '#010101', () => openLink(TIKTOK_URL)));
    }
    body.appendChild(contact);

    const store = section('Store Thèmes Vault');
    store.appendChild(el('p', 'dt-sub', tr('Arrive bientôt…')));
    body.appendChild(store);
  }

  // surligne le sous-onglet actif dans la colonne de gauche
  function syncSubs() {
    ['themes', 'layout', 'infos'].forEach((v) => {
      const s = document.getElementById('dt-sub-' + v);
      if (s) s.classList.toggle('dt-on', !!panel && view === v);
    });
  }

  // ---------- le panneau de droite ----------
  function rerender() {
    if (!panel) return;
    const body = panel.querySelector('.dt-body');
    const top = panel.scrollTop;
    body.textContent = '';
    if (draft) renderEditor(body);
    else if (view === 'layout') renderLayout(body);
    else if (view === 'infos') renderInfos(body);
    else renderGallery(body);
    syncSubs();
    panel.scrollTop = top;
  }

  function buildPanel() {
    const p = el('div');
    p.id = 'dt-panel';

    const head = el('div', 'dt-head');
    head.appendChild(el('h2', 'dt-title', LABEL));
    const doClose = () => {
      // le bouton "Fermer" des réglages Discord. On exclut la barre de titre : son bouton "Fermer"
      // ferme la fenêtre de l'app (c'était le bug).
      const real = [...document.querySelectorAll('[aria-label="Fermer"], [aria-label="Close"], [aria-label="Cerrar"], [aria-label="Schließen"], [aria-label="Chiudi"], [aria-label="Fechar"]')].find(
        (b) =>
          !b.classList.contains('dt-close') &&
          !b.closest('#dt-panel') &&
          !b.closest('[class*="bar_"], [class*="trailing_"], [class*="titleBar"], [class*="windowControls"], [class*="wordmark"]')
      );
      if (real) real.click();
      else document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', keyCode: 27, bubbles: true }));
    };
    // si un thème est en cours d'édition, on demande d'abord quoi en faire
    const close = button('×', 'dt-close', () => { if (draft) askLeaveEditor(doClose); else doClose(); });
    head.appendChild(close);
    p.appendChild(head);

    p.appendChild(el('div', 'dt-body'));

    // signature en bas au centre
    const foot = el('div', 'dt-foot');
    foot.appendChild(el('span', 'dt-sign', 'By Corex institut'));
    p.appendChild(foot);
    return p;
  }

  // ---------- ouverture / fermeture ----------
  // La zone de droite = le grand bloc "frère" de la colonne qui contient notre onglet.
  function findRegion(tab) {
    let node = tab;
    while (node.parentElement && node.parentElement !== document.body) {
      const parent = node.parentElement;
      const big = [...parent.children]
        .filter((k) => k !== node && k.id !== 'dt-panel' && k.offsetWidth > 400 && k.offsetHeight > 300)
        .sort((a, b) => b.offsetWidth * b.offsetHeight - a.offsetWidth * a.offsetHeight);
      if (big.length) return big[0];
      node = parent;
    }
    return null;
  }

  function closePanel() {
    if (draft) {
      draft = null;
      mockUpdate = null;
      applyTheme(selected, false);
    }
    if (panel) panel.remove();
    panel = null;
    document.body.classList.remove('dt-open');
    document.querySelectorAll('.dt-region').forEach((r) => r.classList.remove('dt-region'));
    const tab = document.getElementById('dt-tab');
    if (tab) {
      tab.classList.remove('dt-active');
      tab.setAttribute('aria-selected', 'false');
    }
  }

  function openPanel(v) {
    const tab = document.getElementById('dt-tab');
    if (!tab) return;
    const region = findRegion(tab);
    if (!region) return;
    closePanel();
    view = v || 'themes';
    if (getComputedStyle(region).position === 'static') region.style.position = 'relative';
    region.classList.add('dt-region'); // cache l'ancienne page derrière notre panneau
    document.body.classList.add('dt-open');
    tab.classList.add('dt-active');
    tab.setAttribute('aria-selected', 'true');
    panel = buildPanel();
    region.appendChild(panel);
    rerender();
  }

  // ---------- l'onglet dans la colonne de gauche ----------
  function findAnchor() {
    const cands = document.querySelectorAll('[role="tab"], [class*="sidebar"] [class*="item"]');
    for (const c of cands) {
      if (c.id === 'dt-tab' || c.closest('#dt-tab')) continue;
      if (!ANCHORS.includes(c.textContent.trim())) continue;
      if (c.parentElement && c.parentElement.children.length >= 4) return c;
    }
    return null;
  }

  function ensureTab() {
    const anchor = findAnchor();
    const existing = document.getElementById('dt-tab');
    if (!anchor) {
      if (panel) closePanel();
      return;
    }
    const lastSub = document.getElementById('dt-sub-infos');
    const lang = getLang();
    if (existing && lastSub && lastSub.nextElementSibling === anchor && existing.dataset.lang === lang) return;
    if (existing) existing.remove();
    document.querySelectorAll('.dt-subtab').forEach((s) => s.remove());

    const tab = anchor.cloneNode(true);
    tab.id = 'dt-tab';
    tab.dataset.lang = lang;
    console.log('__DT_LANG__:' + lang);
    tab.removeAttribute('data-list-item-id');
    tab.setAttribute('aria-selected', 'false');
    [...tab.classList].filter((c) => /selected/i.test(c)).forEach((c) => tab.classList.remove(c));
    setLabel(tab, LABEL);

    const oldSvg = tab.querySelector('svg');
    if (oldSvg) {
      const holder = document.createElement('div');
      holder.innerHTML = ICON;
      const icon = holder.firstChild;
      if (oldSvg.getAttribute('class')) icon.setAttribute('class', oldSvg.getAttribute('class'));
      oldSvg.replaceWith(icon);
    }

    tab.addEventListener('click', (e) => {
      e.preventDefault();
      e.stopPropagation();
      openPanel();
    });
    anchor.parentElement.insertBefore(tab, anchor);

    // sous-onglets sous "discord-thèmes" (visibles quand on est dans nos pages)
    [['themes', tr('Thèmes')], ['layout', tr('Positionnement')], ['soundboard', 'Soundboard'], ['infos', tr('Infos')]].forEach(([v, l]) => {
      const s = el('div', 'dt-subtab', l);
      s.id = 'dt-sub-' + v;
      s.addEventListener('click', (e) => {
        e.preventDefault();
        e.stopPropagation();
        if (v === 'soundboard') console.log('__SB_OPEN__');
        else if (!panel) openPanel(v);
        else if (draft) askLeaveEditor(() => openPanel(v));
        else { view = v; rerender(); }
      });
      anchor.parentElement.insertBefore(s, anchor);
    });
    if (panel) {
      tab.classList.add('dt-active');
      tab.setAttribute('aria-selected', 'true');
      rerender();
    }
    syncSubs();
  }

  // clic sur un autre onglet de Discord : on ferme notre panneau
  document.addEventListener(
    'click',
    (e) => {
      if (!panel || !e.target.closest) return;
      const t = e.target.closest('[role="tab"], [class*="sidebar"] [class*="item"]');
      if (t && !t.closest('#dt-tab') && !t.closest('.dt-subtab') && !panel.contains(t)) closePanel();
    },
    true
  );

  // ---------- démarrage ----------
  applyTheme(selected, false);
  applyLayout();
  window.__DT_TOAST__ = toast; // utilisé par l'app (export / import)

  // appelé par l'app quand le dossier des thèmes change (fichier ajouté, modifié, supprimé)
  window.__DT_UPDATE__ = (data) => {
    custom = Array.isArray(data.custom) ? data.custom : [];
    errors = Array.isArray(data.errors) ? data.errors : [];
    if (data.dirInfo) dirInfo = data.dirInfo;
    if (draft) return; // on ne casse pas l'édition en cours
    if (selected) {
      const t = [...P.themes, ...custom].find((x) => x.id === selected) || null;
      applyThemeObj(t); // si tu modifies le .json du thème actif, ça se voit tout de suite
      if (!t) selected = null;
    }
    rerender();
  };

  let waiting = false;
  new MutationObserver(() => {
    if (waiting) return;
    waiting = true;
    setTimeout(() => {
      waiting = false;
      try {
        ensureTab();
        if (tagBase()) applyLayout();
      } catch (_) {}
    }, 200);
  }).observe(document.body, { childList: true, subtree: true });
})();
