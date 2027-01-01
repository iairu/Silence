// Starts the game and keeps the page around it up to date.
import init, * as game from "./game.js";
import { settings, change, onChange } from "./settings.js";
import * as input from "./input.js";
import * as menu from "./menu.js";
import * as debug from "./debug.js";
import * as places from "./places.js";
import * as title from "./title.js";
import { characterChoice } from "./ui/choice/character-choice.js";
import { introduction } from "./ui/intro/introduction.js";
import { play, wake, music, hush } from "./sound.js";

const SAVE = "untitled-rpg.save";
const $ = (s) => document.querySelector(s);
const root = document.documentElement;
let playing = false;
let view = null;
let mapOpen = false;
/// The size of the game file, filled in by the build.
const GAME_SIZE = Number("__GAME_SIZE__");
/// Every drawing of the interface, filled in by the build.
const DRAWINGS = [__DRAWINGS__];
let loaded = false;

const setText = (e, text) => { if (e.textContent !== text) e.textContent = text; };

/// Phones with very fine screens draw fewer pixels, which keeps them fast.
let scale = 1;
function fit() {
  scale = settings.sharp ? 1 : Math.min(1, 1.5 / devicePixelRatio);
  const s = $("#stage").style;
  s.width = s.height = `${100 * scale}%`;
  s.transform = `scale(${1 / scale})`;
}

/// How the world is painted.
function look() {
  const s = settings;
  game.set_look(mapOpen, s.base, s.step, s.strokes, s.rich, debug.reds(), s.blur, s.contrast, s.calm, s.bars, s.colours === "map", s.view === "3D");
}

function apply() {
  fit();
  look();
  const s = settings;
  root.classList.toggle("contrast", settings.contrast);
  root.classList.toggle("calm", settings.calm);
  root.classList.toggle("mirror", settings.mirror);
  root.style.setProperty("--size", settings.size);
  root.classList.toggle("bars", settings.bars);
  root.classList.toggle("map", mapOpen);
  $("#mapButton").setAttribute("aria-pressed", mapOpen);
  $("#viewButton").setAttribute("aria-pressed", s.view === "3D");
  setText($("#viewButton"), s.view === "3D" ? "3D" : "2.5D");
  input.deep(s.view === "3D" && !mapOpen);
  debug.send();
  pace();
}

/// Something lies over the game and takes the keys.
const busy = () => menu.isOpen() || debug.isOpen();
/// The drawn letters have a curled apostrophe and quotes as wide as a whole letter.
const plain = (json) => json.replace(/[‘’]/g, "'").replace(/[“”]/g, '\\"');

/// True while a painting hides the world, so that the brush has the graphics card for itself.
let unseen = false;
let hiding;
const cover = (on) => { clearTimeout(hiding); unseen = on; pace(); };
/// Hides it once the painting is there. Loading can be quicker than that: then it never hides.
const coverSoon = () => { clearTimeout(hiding); hiding = setTimeout(cover, 300, true); };
const pace = () => loaded && game.set_pace(settings.speed, !playing || mapOpen || busy() || travelling || document.hidden, unseen || (!playing && !places.isOpen()), playing && menu.isOpen());

/// The save on this device, or null. Some private windows refuse to answer.
function stored() {
  try { return localStorage.getItem(SAVE); } catch { return null; }
}

function store(text) {
  try { localStorage.setItem(SAVE, text); } catch { say("Progress can't be saved in this window"); }
}

function say(text, kind = "") {
  if (kind) $(`#feed [data-kind="${kind}"]`)?.remove();
  const line = document.createElement("div");
  line.dataset.kind = kind;
  line.textContent = text;
  $("#feed").append(line);
  if ($("#feed").children.length > 4) $("#feed").firstChild.remove();
  setTimeout(() => line.remove(), 3500);
}

function float(at, text, kind) {
  if (!at) return;
  const s = document.createElement("span");
  s.textContent = text;
  s.className = kind;
  s.style.left = at[0] / scale + "px";
  s.style.top = at[1] / scale + "px";
  s.addEventListener("animationend", () => s.remove());
  $("#numbers").append(s);
}

function happened(n) {
  play(n.k);
  switch (n.k) {
    case "hit": return float(n.at, n.n, n.heavy ? "heavy" : "");
    case "combo": return navigator.vibrate?.(30 + n.n);
    case "hurt": navigator.vibrate?.(40); return float(n.at, "−" + n.n, "hurt");
    case "parry": navigator.vibrate?.(20); return float(n.at, "Parry: " + n.text, "word");
    case "got": return say("Found " + n.text);
    case "wait": {
      const a = view.abilities[n.n];
      return say(n.left ? `${a.name}: ready in ${n.left} s` : a.name === "Let go" ? "No echo to let go" : "Too tired", "wait");
    }
    case "level": {
      say(`Level ${n.n}. You have a skill point`);
      const a = !view.demo && view.abilities.find((a) => a.from === n.n);
      return a && say(`You learned ${a.name}. Key ${a.keys}`);
    }
    case "taught": {
      const a = view?.abilities[n.n];
      return a && say(`You learned ${a.name}. Key ${a.keys}`);
    }
    case "leave": return void travel(n.n).catch(() => {
      game.command('{"do":"stay"}');
      travelling = false;
      cover(false);
      places.done();
      say("The way could not be loaded. Try again");
    });
    case "arrived": return arrived?.();
    case "rest": return say("Rested. The enemies are back");
    case "stole": return say("A crow took a meal. Hit it to get it back");
    case "lost": return say("A healer has died");
    case "began": meals = null; return say("A new journey begins");
    case "fell": return say("You fell. Your things are safe");
    case "died": return ["The Warden", "The last stook"].includes(n.text) ? say(`${n.text} is defeated`) : null;
  }
}

/// The next goal shows for a moment, then leaves the picture alone.
let goalTimer;
function showGoal() {
  $("#goal").classList.add("shown");
  clearTimeout(goalTimer);
  goalTimer = setTimeout(() => $("#goal").classList.remove("shown"), 7000);
}

/// Health is never shown, only felt: the edges redden once it runs low.
let low = 0;
function feel(v) {
  const was = low;
  low = v.spirit ? 0 : Math.min(1, Math.max(0, 1 - v.health / v.maxHealth / 0.4));
  $("#low").style.setProperty("--low", low.toFixed(2));
  if (!was !== !low) {
    setText($("#lowText"), low ? "Your health is low" : "");
    hush(Boolean(low));
  }
}
(function beat() {
  if (low && playing && !mapOpen && !busy() && !document.hidden) play("beat");
  setTimeout(beat, 1200 - 600 * low);
})();

/// Ability buttons, for touch and for players who want bars. Built once.
let resting = [];
function spells(v) {
  const box = $("#spells");
  if (!box.children.length) {
    box.append(...v.abilities.map((a, i) => {
      const b = document.createElement("button");
      b.type = "button";
      b.append(menu.art(menu.ABILITY[i]), Object.assign(document.createElement("b"), { textContent: a.keys.replace(" or ", "/") }), a.name);
      b.addEventListener("click", () => { input.tap("ability" + i); $("#game").focus(); });
      return b;
    }));
  }
  v.abilities.forEach((a, i) => {
    box.children[i].hidden = !a.can;
    box.children[i].classList.toggle("resting", a.left > 0);
    // Nothing on the screen says so, so a quiet sound does.
    if (resting[i] && !a.left && a.rest > 5) play("ready");
    resting[i] = a.left > 0;
  });
}

/// The combo counter. Each hit thuds through it, more at every milestone.
let combo = 0;
function count(n) {
  const box = $("#combo");
  if (n === combo) return;
  if (n >= 3) {
    setText(box.firstChild, String(n));
    const tier = [10, 25, 50, 100].filter((m) => n >= m).length;
    box.dataset.tier = tier;
    const far = 1.25 + 0.15 * tier;
    if (!settings.calm) box.firstChild.animate([{ transform: `scale(${far})` }, { transform: "scale(.94)", offset: .6 }, { transform: "none" }], { duration: 200 });
  }
  box.classList.toggle("on", n >= 3);
  combo = n;
}

/// Stays a moment after the player has walked on, so it can be read.
let noticed = 0;
function notice(text) {
  const box = $("#notice");
  if (text) {
    setText(box.lastChild, text);
    box.classList.add("on");
    noticed = performance.now();
  } else if (performance.now() - noticed > 2200) box.classList.remove("on");
}

let meals = null;
function hud() {
  const v = view;
  count(v.combo);
  feel(v);
  spells(v);
  if (meals !== null && v.meals < meals) say(v.meals ? `Meals left: ${v.meals}` : "That was your last meal");
  meals = v.meals;
  $("#menuButton").classList.toggle("news", v.points > 0);
  $("#menuButton").setAttribute("aria-label", v.points ? "Menu, skill points to spend" : "Menu");
  if ($("#goal").textContent !== v.goal) showGoal();
  $(".health i").style.transform = `scaleX(${Math.max(0, v.health / v.maxHealth)})`;
  setText($("#healthText"), `${Math.max(0, v.health)} / ${v.maxHealth}`);
  $(".stamina i").style.transform = `scaleX(${Math.max(0, v.stamina / 100)})`;
  setText($("#level"), `Level ${v.level}${v.points ? ` · ${v.points} to spend` : ""}`);
  setText($("#meals"), `Meals ${v.meals}`);
  setText($("#goal"), v.goal);
  const names = Array.from({ length: v.echoSlots }, (_, i) => v.echoes[i] ?? "");
  const key = names.join();
  const box = $("#echoes");
  if (box.dataset.key !== key) {
    box.dataset.key = key;
    box.replaceChildren(...names.map((n) => {
      const s = document.createElement("span");
      s.textContent = n || "echo";
      if (n) s.className = "full";
      return s;
    }));
  }
  box.classList.toggle("primed", v.primed);
  $("#talk").hidden = !v.talk;
  setText($("#talk b"), v.speaker ?? "");
  setText($("#talk span"), v.talk ?? "");
  answers(v.asks ?? []);
  notice(v.notice);
  root.classList.toggle("spirit", v.spirit);
  $("#over").hidden = !v.over;
  root.classList.toggle("over", v.over);
  $("#near").hidden = !v.near;
  if (v.near) setText($("#near"), v.near);
  $("#boss").hidden = !v.boss;
  if (v.boss) {
    setText($("#boss span"), v.boss.name);
    $("#boss i").style.transform = `scaleX(${v.boss.health})`;
  }
}

let shown = "";
function frame() {
  requestAnimationFrame(frame);
  if (playing && !busy() && !travelling) {
    const now = input.read();
    if (!mapOpen) {
      game.set_input(...now);
      game.set_turn(...input.turn);
    }
  }
  for (const n of JSON.parse(plain(game.take_notes()))) happened(n);
  const save = game.take_save();
  if (save) { store(save); left?.(); }
  const now = game.view();
  if (now && now !== shown) {
    const first = !view;
    const v0 = view;
    shown = now;
    view = JSON.parse(plain(now));
    hud();
    if (first) entered();
    if (!travelling) music(view.demo ? null : places.tune(places.byNumber(view.place)));
    if (v0?.place !== view.place || v0?.ways.join() !== view.ways.join()) lookAhead([view.place, ...view.ways].map(places.byNumber).filter(Boolean));
    // The test level keeps its own colours.
    if (v0?.demo !== view.demo) debug.send();
    if (waiting) { waiting = false; menu.draw(); }
  }
}

/// The first picture of the world is there.
let entered;
const world = new Promise((done) => { entered = done; });

const place = () => { try { return JSON.parse(stored()).place; } catch { return ""; } };

/// Asks over the main menu. Without `yes` it only tells something.
function ask(text, yes, no) {
  const box = $("#ask");
  setText($("#askText"), text);
  $("#askYes").hidden = !yes;
  setText($("#askYes"), yes ?? "");
  setText($("#askNo"), no);
  box.showModal();
  $("#askNo").focus();
  return new Promise((done) => {
    const answer = (sure) => { box.onclose = null; box.close(); done(sure); };
    $("#askYes").onclick = () => answer(true);
    $("#askNo").onclick = () => answer(false);
    box.onclose = () => done(false);
  });
}

let intro;
const apple = /iPhone|iPad/.test(navigator.userAgent) || (navigator.platform === "MacIntel" && navigator.maxTouchPoints > 1);
let install = null;

/// The main menu. It is built anew each time, and gone while the game is played.
function showTitle() {
  music("menu");
  title.open({
    place: stored() && (places.PLACES[place()] ?? places.byNumber(1)).name,
    offline: Boolean(install) || (apple && navigator.standalone !== true),
    choose: {
      continue: login,
      new: fresh,
      settings: () => openMenu("Settings"),
      offline: async () => {
        if (!install) return ask("To play offline, tap Share and then Add to Home Screen.", null, "All right");
        const asked = install;
        install = null;
        await asked.prompt();
        showTitle();
      },
    },
  });
}

/// A player who comes back sees the place they left first.
async function login() {
  wake();
  places.show(place(), "login");
  pace();
  await places.done(begin);
}

/// A new journey: who will it be, then how they came here.
function fresh() {
  wake();
  title.close();
  $("#choice").hidden = false;
  const close = () => { choice.remove(); $("#choice").hidden = true; };
  const choice = characterChoice($("#choice"), {
    base: "ui/choice/",
    back: () => { close(); showTitle(); },
    choose: async (who) => {
      if (stored() && !await ask("Start a new journey? The one you have will be lost.", "Start anew", "Keep mine")) return choice.focus();
      $("#intro").hidden = false;
      const told = intro.show(who);
      setTimeout(close, 500);
      await told;
      // The old journey is only gone now, at the very end.
      game.command(JSON.stringify({ do: "begin", who }));
      waiting = true;
      begin();
      setTimeout(() => { $("#intro").hidden = true; $("#intro .in").replaceChildren(); }, 500);
    },
  });
  // Phones show only the faces; screen readers still get the names.
  for (const r of choice.el.querySelectorAll("input")) r.ariaLabel = r.parentElement.textContent;
  choice.focus();
}

/// From one place to the next. The world waits until the next one can be drawn.
let arrived = null;
let travelling = false;
async function travel(number) {
  const to = places.byNumber(number);
  const from = places.byNumber(view.place).key;
  const ends = to.key.split("-");
  travelling = true;
  if (debug.isOpen()) debug.close();
  input.letGo();
  music(places.tune(to));
  places.show(to.key, ends[1] ? "road" : "arrive", ends.find((e) => e !== from));
  coverSoon();
  await bring(to, (share) => places.progress(0.85 * share));
  const there = new Promise((done) => { arrived = done; });
  cover(false);
  game.command('{"do":"arrive"}');
  await there;
  arrived = null;
  // A few pictures of the new place are drawn under the painting before it fades.
  for (let i = 0; i < 4; i++) await new Promise(requestAnimationFrame);
  travelling = false;
  await places.done(pace);
  $("#game").focus();
  showGoal();
}

/// What one sees through the gateway from one place to another: its painting. At the edge
/// of a town that is the road, with the town it leads to small at its end.
async function distance(from, to) {
  const canvas = new OffscreenCanvas(480, 270);
  const c = canvas.getContext("2d", { willReadFrequently: true });
  const painting = async (p) => createImageBitmap(await (await fetch(places.files(p)[1])).blob(), { resizeWidth: 480, resizeHeight: 270, resizeQuality: "high" });
  const end = to.look && places.around(to).find((p) => p !== from);
  if (end) {
    c.drawImage(await painting(end), 150, 88, 180, 101);
    c.globalCompositeOperation = "destination-in";
    const soft = c.createRadialGradient(0, 0, 0.25, 0, 0, 1);
    soft.addColorStop(0, "#000");
    soft.addColorStop(1, "#0000");
    c.setTransform(76, 0, 0, 46, 240, 140);
    c.fillStyle = soft;
    c.fillRect(-9, -9, 18, 18);
    c.resetTransform();
    c.globalCompositeOperation = "destination-over";
  }
  c.drawImage(await painting(to), 0, 0);
  const d = c.getImageData(0, 0, 480, 270);
  return [480, new Uint8Array(d.data.buffer)];
}

/// Hands the ground and the sky of a place to the game.
async function bring(place, tell) {
  let done = 0;
  const sheets = await Promise.all(places.grounds(place).map(async (f) => {
    const sheet = await pixels(f);
    tell(++done / 2);
    return sheet;
  }));
  for (const sheet of sheets) game.add_sheet(...sheet);
  for (const to of places.around(place)) game.add_gate(to.number, ...await distance(place, to));
}

/// Fetches what the next places need, so that the way there is short, one file at a time.
const ahead = new Set();
let busyAhead = false;
async function lookAhead(all) {
  for (const place of all) for (const f of [...places.files(place), ...places.grounds(place), `music/${places.tune(place)}.mp3`]) ahead.add(f);
  if (busyAhead) return;
  busyAhead = true;
  // What is fetched before the offline copy is in charge would not be kept.
  if (!navigator.serviceWorker?.controller) {
    await Promise.race([navigator.serviceWorker ? new Promise((r) => navigator.serviceWorker.addEventListener("controllerchange", r, { once: true })) : 0,
      new Promise((r) => setTimeout(r, 15000))]);
  }
  for (const f of ahead) {
    if (!lookedUp.has(f)) await fetch(f).then((a) => a.blob()).then(() => lookedUp.add(f), () => {});
  }
  busyAhead = false;
}
const lookedUp = new Set();

/// Saves, shows that, and goes back to the main menu.
let left;
async function leave() {
  menu.close();
  input.letGo();
  playing = false;
  pace();
  places.show(place(), "leave");
  coverSoon();
  const saved = new Promise((done) => { left = done; });
  // The test level is never saved. The journey is as it was before.
  if (view.demo) game.command('{"do":"return"}');
  game.command('{"do":"save"}');
  places.progress(0.5);
  await saved;
  await places.done(() => {
    $("#hud").hidden = true;
    showTitle();
  });
  cover(false);
}

function begin() {
  playing = true;
  title.close();
  $("#hud").hidden = false;
  $("#game").focus();
  showGoal();
  navigator.storage?.persist?.();
  pace();
}

let waiting = false;
menu.setup({
  view: () => view,
  command: (c) => { game.command(JSON.stringify(c)); waiting = true; },
  closed: () => { pace(); if (playing) $("#game").focus(); },
  debug: () => { menu.close(); openDebug(); },
  playing: () => playing,
  leave,
});

const openDebug = () => { input.letGo(); debug.open(); pace(); };
debug.setup({
  look: () => look(),
  filter: (table, blur) => game.set_filter(table, blur),
  command: (c) => game.command(JSON.stringify(c)),
  ready: () => playing && !menu.isOpen(),
  open: openDebug,
  closed: () => { pace(); $("#game").focus(); },
  mapped: () => settings.colours === "map" && !view?.demo,
});

function setMap(open) {
  if (!playing || open === mapOpen) return;
  mapOpen = open;
  if (open) input.letGo();
  apply();
  showGoal();
}
const openMenu = (tab) => { if (debug.isOpen()) debug.close(); setMap(false); input.letGo(); menu.open(tab); pace(); };
input.on("menu", () => (menu.isOpen() ? menu.close() : playing && openMenu()));
// B opens the inventory from anywhere in the game, and closes it again.
addEventListener("keydown", (e) => {
  if (e.code !== "KeyB" || e.repeat || e.ctrlKey || e.metaKey || e.altKey || !playing || debug.isOpen()) return;
  e.preventDefault();
  if (menu.isOpen() && menu.at() === "Inventory") menu.close();
  else openMenu("Inventory");
});
/// What the player can say now. Picked by touch, mouse, number keys or directional pad.
function answers(says) {
  const box = $("#asks");
  const key = says.join("|");
  if (box.dataset.key === key) return;
  box.dataset.key = key;
  box.hidden = !says.length;
  box.replaceChildren(...says.map((text, n) => {
    const b = document.createElement("button");
    b.type = "button";
    b.textContent = text;
    b.dataset.n = n + 1;
    b.addEventListener("click", () => answer(n));
    return b;
  }));
}
function answer(n) {
  if (!$("#asks").children[n]) return false;
  game.command(JSON.stringify({ do: "answer", n }));
  $("#game").focus();
  return true;
}
input.on("answer", answer);
addEventListener("keydown", (e) => {
  const n = /^(?:Digit|Numpad)([1-4])$/.exec(e.code)?.[1];
  if (!n || e.repeat || e.ctrlKey || e.metaKey || e.altKey || !playing || busy() || !answer(n - 1)) return;
  e.preventDefault();
  e.stopImmediatePropagation();
}, true);

/// 2.5D or 3D, at any moment.
const turnView = () => { change({ view: settings.view === "3D" ? "2.5D" : "3D" }); $("#game").focus(); };
input.on("view", () => { if (!menu.isOpen() && !mapOpen) turnView(); });
$("#viewButton").addEventListener("click", () => { setMap(false); turnView(); });
input.on("map", () => { if (!menu.isOpen()) setMap(!mapOpen); });
addEventListener("keydown", (e) => { if (e.code === "Escape") setMap(false); });
$("#game").addEventListener("pointerdown", () => setMap(false));
input.listen($("#game"), () => playing && !busy());
$("#menuButton").addEventListener("click", () => openMenu());
$("#mapButton").addEventListener("click", () => setMap(!mapOpen));
$("#near").addEventListener("click", () => input.tap("interact"));
document.addEventListener("visibilitychange", () => { input.letGo(); pace(); });

$("#spellsButton").addEventListener("click", () => {
  const open = root.classList.toggle("spells");
  $("#spellsButton").setAttribute("aria-expanded", open);
});

// Touch controls appear with the first touch and leave with the first key.
const touching = (yes) => { $("#touch").hidden = !yes; };
touching(matchMedia("(pointer: coarse)").matches);
addEventListener("pointerdown", (e) => touching(e.pointerType === "touch"), true);
addEventListener("keydown", () => touching(false), true);
// Browsers stay silent until the first press or tap.
for (const e of ["pointerdown", "pointerup", "keydown"]) addEventListener(e, wake, true);

// Offline play and installing.
if ("serviceWorker" in navigator && window.isSecureContext) {
  navigator.serviceWorker.register("sw.js").catch((e) => console.warn("offline copy:", e));
}
addEventListener("beforeinstallprompt", (e) => {
  e.preventDefault();
  install = e;
  if (title.isOpen()) showTitle();
});

/// A painting of the land as plain pixels, which is how the game wants it.
async function pixels(src) {
  const picture = await createImageBitmap(await (await fetch(src)).blob());
  const canvas = Object.assign(document.createElement("canvas"), { width: picture.width, height: picture.height });
  const pen = canvas.getContext("2d", { willReadFrequently: true });
  pen.drawImage(picture, 0, 0);
  return [picture.width, new Uint8Array(pen.getImageData(0, 0, picture.width, picture.height).data.buffer)];
}

async function boot() {
  if (!document.createElement("canvas").getContext("webgl2")) {
    throw new Error("This browser has no WebGL 2, which the game needs to draw.");
  }
  // One bar for everything: the drawings and letters of every screen, so none of
  // them appears late, then the game itself.
  const share = { drawings: 0, game: 0, world: 0 };
  const tell = (part, done) => {
    share[part] = done;
    places.progress(0.2 * share.drawings + 0.65 * share.game + 0.15 * share.world);
  };
  await places.first(place(), DRAWINGS);
  const download = async (cache) => {
    const answer = await fetch(new URL("game_bg.wasm", import.meta.url), { cache });
    if (!answer.ok) throw new Error("The game could not be downloaded.");
    let bytes = 0;
    const counted = answer.body.pipeThrough(new TransformStream({
      transform(part, out) {
        bytes += part.length;
        tell("game", Math.min(1, bytes / GAME_SIZE));
        out.enqueue(part);
      },
    }));
    await init({ module_or_path: new Response(counted, { headers: { "content-type": "application/wasm" } }) });
  };
  let drawn = 0;
  const told = introduction($("#intro"), "ui/intro/").then((i) => { intro = i; });
  const pictures = DRAWINGS.filter((d) => d.endsWith(".webp"));
  await Promise.all([
    told,
    // A browser whose own store is full breaks off. Then it goes without that store.
    download("default").catch(() => download("no-store")),
    ...["400 1rem Gaegu", "700 1rem Gaegu", "700 1rem 'Gaegu as drawn'"].map((f) => document.fonts.load(f)),
    ...pictures.map((d) => places.fetched(d).then(() => tell("drawings", ++drawn / pictures.length))),
  ]);
  await bring(places.PLACES[place()] ?? places.byNumber(1), () => {});
  loaded = true;
  apply();
  onChange(apply);
  const saved = stored();
  try {
    game.start(saved ?? "");
  } catch (e) {
    if (!saved || !/save|JSON|missing|column/.test(String(e))) throw e;
    // Never throw an unreadable save away: set it aside and start fresh.
    localStorage.setItem(`${SAVE}.old-${Date.now()}`, saved);
    localStorage.removeItem(SAVE);
    game.start("");
  }
  frame();
  await world;
  tell("world", 1);
  await places.done(showTitle);
  pace();
  // On a home screen every place has to work offline. In a plain browser window that
  // would only cost a phone's data.
  const everything = () => navigator.serviceWorker?.ready.then(() => lookAhead([places.PLACES.noonstead, ...Object.values(places.PLACES)]));
  if (navigator.standalone || matchMedia("(display-mode: standalone)").matches) everything();
  addEventListener("appinstalled", everything);
}

boot().catch((e) => {
  console.error(e);
  places.done();
  $("#loading").hidden = false;
  setText($("#loading"), "The game could not start. " + (e?.message ?? e));
});
