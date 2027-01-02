const $ = id => document.getElementById(id);

const I18N = window.vault?.i18n || {lang:"en", strings:{}};
const t = (key, vars = {}) => (I18N.strings[key] ?? key).replace(/\{(\w+)\}/g, (_, n) => vars[n]);
const BUILTIN = ["Memes","Game SFX","Reactions","Notifications"];
const categoryLabel = c => c === "Imported" ? t("noCategory") : BUILTIN.includes(c) ? t(c) : c;
const tagLabel = c => (c === "Imported" ? t("imported") : categoryLabel(c)).toUpperCase();

const ICONS = {
  branch:"M6 3a2 2 0 1 0 .1 0M6 17a2 2 0 1 0 .1 0M18 5a2 2 0 1 0 .1 0M6 7v10M18 9q0 5-12 6", mail:"M3 5h18v14H3zM3 6l9 7 9-7",
  menu:"M4 6h16M4 12h16M4 18h16", min:"M5 12h14",
  wave:"M4 10v4M7.5 8v8M11 5v14M14.5 8v8M17.5 7v10M20.5 10v4", home:"M3 11l9-8 9 8M5 10v11h14V10M10 21v-6h4v6",
  note:"M9 18V5l11-2v12M9 18a3 3 0 1 1-6 0 3 3 0 0 1 6 0M20 15a3 3 0 1 1-6 0 3 3 0 0 1 6 0", folder:"M3 5h7l2 3h9v11H3zM7 12h10M7 15h6",
  star:"M12 2.5l2.9 6.2 6.6.8-4.9 4.6 1.3 6.6-5.9-3.3-5.9 3.3 1.3-6.6-4.9-4.6 6.6-.8z", clock:"M12 3a9 9 0 1 0 .1 0M12 7v5l3 3",
  smile:"M12 3a9 9 0 1 0 .1 0M8 14q4 4 8 0M9 9v1M15 9v1", pad:"M7 7h10a5 5 0 0 1 4 10q-2 2-5-2H8q-3 4-5 2A5 5 0 0 1 7 7M8 9v4M6 11h4M16 11h.1",
  chat:"M4 4h16v13H10l-4 4v-4H4zM8 9h.1M16 9h.1M8 13h8", bell:"M6 17v-7a6 6 0 0 1 12 0v7l2 1H4zM10 21h4",
  gear:"M12 8a4 4 0 1 0 .1 0M10 2h4l.5 3 2 1 3-1 2 4-2.5 2v2l2.500 2-2 4-3-1-2 1-.5 3h-4l-.5-3-2-1-3 1-2-4 2.500-2v-2L2.500 9l2-4 3 1 2-1z",
  search:"M10 3a7 7 0 1 0 .1 0M15 15l6 6", chevron:"M5 9l7 7 7-7", funnel:"M3 4h18l-7 8v7l-4 2v-9z",
  vol:"M3 9h4l5-5v16l-5-5H3zM16 8q3 4 0 8", mute:"M3 9h4l5-5v16l-5-5H3zM16 9l6 6M22 9l-6 6",
  square:"M4 4h16v16H4z", x:"M5 5l14 14M19 5L5 19", prev:"M6 5v14M19 5l-10 7 10 7z", next:"M18 5v14M5 5l10 7-10 7z",
  play:"M8 5l12 7-12 7z", pause:"M8 5v14M16 5v14", list:"M9 6h12M9 12h12M9 18h12M3 6h2M3 12h2M3 18h2", size:"M3 9q4-4 9 0t9 0M3 16q4-4 9 0t9 0"
};
const icon = n => `<svg viewBox="0 0 24 24"><path d="${ICONS[n]}"/></svg>`;
const setIcon = (el,n) => el.innerHTML = icon(n);
document.querySelectorAll("[data-i]").forEach(el => setIcon(el, el.dataset.i));

let sounds = []; // chargés depuis library.json par index.js

let view = "Home", categoryFilter = "", current = null, muted = false;
const audio = new Audio(); audio.volume = .7;
let monitorOn = true;
try { monitorOn = localStorage.getItem("monitor") !== "0"; } catch {}
function applyOutput(){ audio.muted = muted || !monitorOn; }
const tagClass = c => ({Reactions:"reactions",SFX:"sfx",Notifications:"notifications","Game SFX":"game"})[c] || "";
const secs = v => { const [m,s] = v.split(":").map(Number); return m*60+s; };
const time = v => Number.isFinite(v) ? String(Math.floor(v/60)).padStart(2,"0")+":"+String(Math.floor(v%60)).padStart(2,"0") : "00:00";
function toast(msg){ const t=$("toast"); t.textContent=msg; t.classList.add("show"); clearTimeout(t.timer); t.timer=setTimeout(()=>t.classList.remove("show"),2200); }

// l'icône de la carte suit l'état de lecture
function setPlayIcon(button){
  const playing = current?.id === button.dataset.id && !audio.paused;
  setIcon(button, playing ? "pause" : "play");
  button.title = t(playing ? "pause" : "play");
}
const syncCards = () => document.querySelectorAll(".card .play").forEach(setPlayIcon);

function card(s){
  const el = document.createElement("article"); el.className = "card";
  el.innerHTML = `<div class="name"></div><span class="tag"></span><div class="row"><button class="play" title="${t("play")}">${icon("play")}</button><span>${s.duration}</span><button class="dots" title="${t("remove")}">•••</button></div>`;
  el.querySelector(".name").textContent = s.name;
  el.querySelector(".tag").textContent = s.tag;
  const button = el.querySelector(".play");
  button.dataset.id = s.id;
  setPlayIcon(button);
  button.onclick = () => { if (current?.id !== s.id) play(s); else audio.paused ? audio.play() : audio.pause(); };
  el.querySelector(".dots").onclick = e => { e.stopPropagation(); openMenu(s, e.currentTarget); };
  return el;
}

const CATEGORIES = ["Memes","Game SFX","Reactions","Notifications"];
function closeMenu(){ document.querySelector(".menu")?.remove(); }
function openMenu(s, button){
  closeMenu();
  const menu = document.createElement("div"); menu.className = "menu";
  menu.onclick = e => e.stopPropagation();
  const add = (label, action, cls = "") => {
    const item = document.createElement("button"); item.textContent = label; item.className = cls;
    item.onclick = () => { closeMenu(); action(); };
    menu.append(item);
  };
  const title = document.createElement("p"); title.textContent = t("addToCategory"); menu.append(title);
  for (const c of CATEGORIES) add(categoryLabel(c), () => api(() => window.vault.setCategory(s.id, c)), s.category === c ? "checked" : "");
  if (s.category !== "Imported") add(t("noCategory"), () => api(() => window.vault.setCategory(s.id, "Imported")));
  menu.append(document.createElement("hr"));
  add(t("removeFromList"), () => removeSound(s), "danger");
  document.body.append(menu);
  const r = button.getBoundingClientRect(), h = menu.offsetHeight;
  menu.style.left = Math.max(8, r.right - menu.offsetWidth) + "px";
  menu.style.top = (r.bottom + h + 8 > innerHeight ? Math.max(8, r.top - h - 4) : r.bottom + 4) + "px";
}
async function removeSound(s){
  if (current?.id === s.id) { audio.pause(); audio.removeAttribute("src"); current = null; $("nowTitle").textContent = t("noSelection"); $("nowCategory").textContent = ""; progress(0, 0); }
  await api(() => window.vault.remove(s.id));
}
addEventListener("click", closeMenu);
addEventListener("keydown", e => { if (e.key === "Escape") closeMenu(); });
addEventListener("scroll", e => { if (!e.target.closest?.(".menu")) closeMenu(); }, true);
addEventListener("resize", closeMenu);

async function api(action){
  try { setLibrary(await action()); }
  catch (error) { console.error(error); toast(t("updateError")); }
}
function setLibrary(items){
  sounds = items.map(item => {
    const s = sounds.find(x => x.id === item.id) || {...item, duration:"0:00", file:item.url};
    s.category = item.category; s.tag = tagLabel(item.category);
    return s;
  });
  for (const s of sounds) {
    if (s.probed) continue;
    s.probed = true;
    const probe = new Audio(); probe.preload = "metadata"; probe.src = s.file;
    probe.onerror = () => { s.tag = t("unsupported"); toast(t("badFormat", {name: s.name})); render(); };
    probe.onloadedmetadata = () => { s.duration = Math.floor(probe.duration/60)+":"+String(Math.floor(probe.duration%60)).padStart(2,"0"); render(); };
  }
  render();
}

function render(){
  const q = $("searchInput").value.trim().toLowerCase();
  let list = sounds.filter(s => (!q || (s.name+" "+categoryLabel(s.category)).toLowerCase().includes(q)) && (!categoryFilter || s.category === categoryFilter));
  if (view === "Recently Played") list = list.filter(s => s.played);
  const sort = sortMode;
  if (sort === "name") list.sort((a,b) => a.name.localeCompare(b.name));
  if (sort === "duration") list.sort((a,b) => secs(a.duration) - secs(b.duration));
  $("soundsGrid").replaceChildren(...list.map(s => card(s)));
  $("emptyState").hidden = list.length > 0;
  $("emptyState").textContent = t(sounds.length ? "noResults" : "empty");
  $("filterButton").classList.toggle("on", !!categoryFilter);
  $("listTitle").textContent = categoryFilter ? categoryLabel(categoryFilter) : t(q ? "results" : view === "Recently Played" ? "recentlyPlayed" : view === "Categories" ? "categories" : "mySounds");
  document.querySelectorAll("[data-view]").forEach(b => b.classList.toggle("active", b.dataset.view === view && !categoryFilter));
  document.querySelectorAll("[data-category]").forEach(b => {
    b.classList.toggle("active", b.dataset.category === categoryFilter);
    b.querySelector("em, small").textContent = sounds.filter(s => s.category === b.dataset.category).length;
  });
}

function progress(cur, total){
  $("currentTime").textContent = time(cur); $("totalTime").textContent = time(total);
  $("seekBar").max = total || 100; $("seekBar").value = cur;
  $("seekBar").style.setProperty("--p", (total ? cur/total*100 : 0) + "%");
  if (current) $("nowCategory").textContent = `${current.tag} • ${time(cur)} / ${time(total)}`;
}
function play(s){
  current = s; s.played = true;
  $("nowTitle").textContent = t("nowPlaying", {name: s.name});
  audio.src = s.file;
  audio.play().catch(() => toast(t("playError")));
  render();
}
function move(d){
  const list = sounds;
  if (!list.length) return toast(t("noImported"));
  const i = list.indexOf(current);
  play(list[i < 0 ? 0 : (i + d + list.length) % list.length]);
}
function showVolume(){
  const level = muted ? 0 : Math.round(audio.volume * 100);
  $("volumeBar").value = level;
  $("volumeBar").style.setProperty("--p", level + "%");
  setIcon($("volumeButton"), level ? "vol" : "mute");
}
function setVolume(level){
  audio.volume = level / 100; muted = false; applyOutput();
  try { localStorage.setItem("volume", level); } catch {}
  showVolume();
}
function toggleMute(){ muted = !muted; applyOutput(); showVolume(); }
$("volumeBar").oninput = e => setVolume(Number(e.target.value));
$("volumeButton").parentElement.onwheel = e => setVolume(Math.min(100, Math.max(0, Math.round(audio.volume * 100) - Math.sign(e.deltaY) * 5)));
function fit(){
  const bar = 36, height = innerHeight - bar; // hauteur de la barre de titre
  const k = Math.min(0.65, innerWidth/1810, height/1165); // compact: never above 65%
  Object.assign($("app").style, {top: bar + "px", width: innerWidth/k + "px", height: height/k + "px", transform: `scale(${k})`});
}
$("sidebarToggle").onclick = () => $("app").classList.toggle("collapsed");
$("minButton").onclick = () => window.vault?.window("minimize");
$("maxButton").onclick = () => window.vault?.window("maximize");
$("closeButton").onclick = () => window.vault?.window("close");

$("importButton").onclick = async () => {
  $("importButton").disabled = true;
  await api(window.vault.import);
  $("importButton").disabled = false;
};
$("searchInput").oninput = render;
$("navigation").onclick = e => { const b = e.target.closest("[data-view]"); if (b) { view = b.dataset.view; categoryFilter = ""; render(); } };
$("categoryNavigation").onclick = e => { if (e.target.closest(".del")) return askDelete(e.target.closest("[data-category]").dataset.category); const b = e.target.closest("[data-category]"); if (b) { view = "Categories"; categoryFilter = b.dataset.category; render(); } };
let sortMode = "recent";
function popup(button, title, entries){
  const open = document.querySelector(".menu")?.dataset.owner === button.id;
  closeMenu();
  if (open) return;
  const menu = document.createElement("div"); menu.className = "menu"; menu.dataset.owner = button.id;
  menu.onclick = e => e.stopPropagation();
  const heading = document.createElement("p"); heading.textContent = title; menu.append(heading);
  for (const [label, checked, action] of entries) {
    const item = document.createElement("button"); item.textContent = label; item.className = checked ? "checked" : "";
    item.onclick = () => { closeMenu(); action(); };
    menu.append(item);
  }
  document.body.append(menu);
  const r = button.getBoundingClientRect();
  menu.style.left = Math.max(8, r.right - menu.offsetWidth) + "px";
  if (button.classList.contains("select")) { menu.style.width = r.width + "px"; menu.style.left = r.left + "px"; }
  menu.style.top = r.bottom + 6 + "px";
}
$("sortButton").onclick = e => {
  e.stopPropagation();
  popup($("sortButton"), t("sortBy"), ["recent","name","duration"].map(mode =>
    [t(mode), sortMode === mode, () => { sortMode = mode; $("sortLabel").textContent = t("sortPrefix", {value: t(mode)}); render(); }]));
};
$("filterButton").onclick = e => {
  e.stopPropagation();
  const choices = [[t("allSounds"), ""], ...CATEGORIES.map(c => [categoryLabel(c), c]), [t("noCategory"), "Imported"]];
  popup($("filterButton"), t("showOnly"), choices.map(([label, value]) =>
    [label, categoryFilter === value, () => { categoryFilter = value; view = value ? "Categories" : "Home"; render(); }]));
};
$("volumeButton").onclick = toggleMute;
$("mainPlayButton").onclick = () => { if (!current) return toast(t("chooseFirst")); audio.paused ? audio.play() : audio.pause(); };
$("previousButton").onclick = () => move(-1);
$("nextButton").onclick = () => move(1);
$("seekBar").oninput = () => { if (current) audio.currentTime = Number($("seekBar").value); };
audio.onplay = () => { setIcon($("mainPlayButton"),"pause"); syncCards(); };
audio.onpause = () => { setIcon($("mainPlayButton"),"play"); syncCards(); };
audio.onemptied = syncCards;
applyOutput();
audio.ontimeupdate = () => { if (current) progress(audio.currentTime, audio.duration); };
addEventListener("resize", fit);
let savedVolume = null;
try { savedVolume = localStorage.getItem("volume"); } catch {}
setVolume(savedVolume === null ? 70 : Number(savedVolume));
const CATEGORY_ICONS = {"Memes":"smile", "Game SFX":"pad", "Reactions":"chat", "Notifications":"bell"};
function saveCategories(){ try { localStorage.setItem("allCategories", JSON.stringify(CATEGORIES)); } catch {} }
function buildCategories(){
  $("categoryNavigation").replaceChildren(...CATEGORIES.map(name => {
    const button = document.createElement("button"); button.className = "nav"; button.dataset.category = name;
    button.innerHTML = `<i>${icon(CATEGORY_ICONS[name] || "folder")}</i><span class="label"></span><small>0</small><span class="del" title="${t("deleteCategory")}">${icon("x")}</span>`;
    button.querySelector(".label").textContent = categoryLabel(name);
    return button;
  }));
}
try {
  const stored = JSON.parse(localStorage.getItem("allCategories"));
  if (stored) CATEGORIES.splice(0, CATEGORIES.length, ...stored);
  else CATEGORIES.push(...(JSON.parse(localStorage.getItem("categories")) || []));
} catch {}
buildCategories();

function askDelete(name){
  $("deleteText").textContent = t("deleteText", {name: categoryLabel(name)});
  const dialog = $("deleteDialog");
  dialog.returnValue = "";
  dialog.onclose = async () => {
    if (dialog.returnValue !== "delete") return;
    CATEGORIES.splice(CATEGORIES.indexOf(name), 1);
    saveCategories(); buildCategories();
    if (categoryFilter === name) { categoryFilter = ""; view = "Home"; }
    for (const s of sounds.filter(s => s.category === name)) await api(() => window.vault.setCategory(s.id, "Imported"));
    render();
  };
  dialog.showModal();
}

$("addCategory").onclick = () => { $("categoryName").value = ""; $("categoryError").textContent = ""; $("categoryDialog").showModal(); };
$("categoryCancel").onclick = () => $("categoryDialog").close();
$("categoryForm").onsubmit = e => {
  const name = $("categoryName").value.trim();
  const taken = [...CATEGORIES, ...CATEGORIES.map(categoryLabel), "Imported", t("noCategory")].some(c => c.toLowerCase() === name.toLowerCase());
  if (!name || taken) { e.preventDefault(); $("categoryError").textContent = t(name ? "exists" : "enterName"); return; }
  CATEGORIES.push(name);
  saveCategories(); buildCategories();
  render();
};
// textes fixes de index.html
function setText(selector, key){
  const node = [...document.querySelector(selector).childNodes].find(n => n.nodeType === 3 && n.textContent.trim());
  node.textContent = t(key);
}
function translatePage(){
  document.documentElement.lang = I18N.lang;
  [["#importButton","import"],[".heading","navigation"],[".heading.cats","categoriesHeading"],['[data-view="Home"]',"home"],
   ['[data-view="My Sounds"]',"mySounds"],['[data-view="Categories"]',"categories"],['[data-view="Recently Played"]',"recentlyPlayed"],
   ["#filterButton","filters"],["#sortLabel","recent"],["#nowTitle","noSelection"],["#categoryDialog h3","newCategory"],
   ["#categoryCancel","cancel"],["#categoryForm .primary","create"],["#deleteDialog h3","deleteCategory"],
   ['#deleteDialog [value="cancel"]',"cancel"],["#deleteDialog .danger-btn","delete"]].forEach(([s, k]) => setText(s, k));
  $("sortLabel").textContent = t("sortPrefix", {value: t("recent")});
  $("searchInput").placeholder = t("search");
  $("categoryName").placeholder = t("categoryName");
  for (const [id, key] of [["sidebarToggle","sidebar"],["minButton","minimize"],["maxButton","maximize"],["closeButton","close"],["addCategory","newCategory"]]) $(id).title = t(key);
}
if (window.vault) translatePage();
document.querySelectorAll("[data-t]").forEach(el => el.textContent = t(el.dataset.t));
function showPrefs(open){
  closeMenu();
  $("prefs").hidden = !open;
  try { open ? sessionStorage.setItem("prefs", "1") : sessionStorage.removeItem("prefs"); } catch {}
}
$("settingsButton").onclick = () => showPrefs(true);
$("prefsBack").onclick = () => showPrefs(false);
addEventListener("keydown", e => { if (e.key === "Escape") showPrefs(false); });
document.querySelectorAll("[data-tab]").forEach(tab => tab.onclick = () => {
  document.querySelectorAll("[data-tab]").forEach(x => x.classList.toggle("active", x === tab));
  document.querySelectorAll("[data-panel]").forEach(p => p.hidden = p.dataset.panel !== tab.dataset.tab);
});
document.querySelectorAll("[data-link]").forEach(b => b.onclick = () => window.vault?.openLink(b.dataset.link));
const LANGS = [["auto", t("automatic")], ["fr","Français"], ["en","English"], ["es","Español"], ["it","Italiano"]];
const choice = I18N.choice || "auto";
$("languageButton").querySelector("span").textContent = LANGS.find(l => l[0] === choice)[1];
$("languageButton").onclick = e => {
  e.stopPropagation();
  popup($("languageButton"), t("language"), LANGS.map(([code, label]) => [label, choice === code, () => window.vault?.setLanguage(code)]));
};

function showAudioOptions(){
  $("monitorSwitch").classList.toggle("on", monitorOn);
  $("monitorSwitch").setAttribute("aria-checked", monitorOn);
  $("monitorSwitch").title = t(monitorOn ? "on" : "off");
}
$("monitorSwitch").onclick = () => {
  monitorOn = !monitorOn;
  try { localStorage.setItem("monitor", monitorOn ? "1" : "0"); } catch {}
  applyOutput(); showAudioOptions();
};
showAudioOptions();

// logos officiels facultatifs : assets/github.png et assets/outlook.png
document.querySelectorAll("[data-logo]").forEach(el => {
  const image = new Image(); image.alt = "";
  image.onload = () => el.replaceChildren(image);
  image.src = "assets/" + el.dataset.logo + ".png";
});
try { if (sessionStorage.getItem("prefs")) showPrefs(true); } catch {}
fit(); render();
if (window.vault) api(window.vault.list);
else toast("Start the app with: npm start");
