// Starts the game and keeps the page around it up to date.
import init, * as game from "./game.js";
import { settings, change, onChange } from "./settings.js";
import * as input from "./input.js";
import * as menu from "./menu.js";
import { play, wake } from "./sound.js";

const SAVE = "untitled-rpg.save";
const $ = (s) => document.querySelector(s);
const root = document.documentElement;
let playing = false;
let view = null;

const setText = (e, text) => { if (e.textContent !== text) e.textContent = text; };

/// Phones with very fine screens draw fewer pixels, which keeps them fast.
let scale = 1;
function fit() {
  scale = settings.sharp ? 1 : Math.min(1, 1.5 / devicePixelRatio);
  const s = $("#stage").style;
  s.width = s.height = `${100 * scale}%`;
  s.transform = `scale(${1 / scale})`;
}

function apply() {
  fit();
  const s = settings;
  game.set_look(s.flat, s.base, s.step, s.strokes, s.rich, s.blur, s.contrast, s.calm);
  root.classList.toggle("contrast", settings.contrast);
  root.classList.toggle("calm", settings.calm);
  root.classList.toggle("mirror", settings.mirror);
  root.style.setProperty("--size", settings.size);
  setText($("#viewButton"), settings.flat ? "View: 2D" : "View: 2.5D");
  pace();
}

const pace = () => game.set_pace(settings.speed, !playing || menu.isOpen() || document.hidden);

/// The save on this device, or null. Some private windows refuse to answer.
function stored() {
  try { return localStorage.getItem(SAVE); } catch { return null; }
}

function store(text) {
  try { localStorage.setItem(SAVE, text); } catch { say("Progress can't be saved in this window"); }
}

function say(text) {
  const line = document.createElement("div");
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
    case "hurt": navigator.vibrate?.(40); return float(n.at, "−" + n.n, "hurt");
    case "parry": navigator.vibrate?.(20); return float(n.at, "Parry: " + n.text, "word");
    case "got": return say("Found " + n.text);
    case "level": return say(`Level ${n.n}. You have a skill point`);
    case "rest": return say("Rested. The meadow is full again");
    case "fell": return say("You fell. Your things are safe");
    case "died": return n.text === "The Warden" ? say("The Warden is defeated") : null;
  }
}

function hud() {
  const v = view;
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
  setText($("#talk"), v.talk ?? "");
  root.classList.toggle("spirit", v.spirit);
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
  if (playing && !menu.isOpen()) game.set_input(...input.read());
  for (const n of JSON.parse(game.take_notes())) happened(n);
  const save = game.take_save();
  if (save) store(save);
  const now = game.view();
  if (now && now !== shown) {
    const first = !view;
    shown = now;
    view = JSON.parse(now);
    hud();
    if (first) ready();
    if (waiting) { waiting = false; menu.draw(); }
  }
}

function ready() {
  $("#loading").hidden = true;
  $("#startButtons").hidden = false;
  setText($("#play"), stored() ? "Continue" : "Play");
}

function begin() {
  playing = true;
  wake();
  $("#title").hidden = true;
  $("#hud").hidden = false;
  $("#game").focus();
  navigator.storage?.persist?.();
  pace();
}

let waiting = false;
menu.setup({
  view: () => view,
  command: (c) => { game.command(JSON.stringify(c)); waiting = true; },
  closed: () => { pace(); if (playing) $("#game").focus(); },
  wipe: () => { localStorage.removeItem(SAVE); location.reload(); },
});

const openMenu = (tab) => { input.letGo(); menu.open(tab); pace(); };
input.on("menu", () => (menu.isOpen() ? menu.close() : playing && openMenu()));
input.on("view", () => change({ flat: !settings.flat }));
input.listen($("#game"), () => playing && !menu.isOpen());
$("#menuButton").addEventListener("click", () => openMenu());
$("#viewButton").addEventListener("click", () => change({ flat: !settings.flat }));
$("#near").addEventListener("click", () => input.tap("interact"));
$("#play").addEventListener("click", begin);
$("#titleSettings").addEventListener("click", () => openMenu("Settings"));
document.addEventListener("visibilitychange", () => { input.letGo(); pace(); });

// Touch controls appear with the first touch and leave with the first key.
const touching = (yes) => { $("#touch").hidden = !yes; };
touching(matchMedia("(pointer: coarse)").matches);
addEventListener("pointerdown", (e) => touching(e.pointerType === "touch"), true);
addEventListener("keydown", () => touching(false), true);

// Offline play and installing.
if ("serviceWorker" in navigator && window.isSecureContext) {
  navigator.serviceWorker.register("sw.js").catch((e) => console.warn("offline copy:", e));
}
addEventListener("beforeinstallprompt", (e) => {
  e.preventDefault();
  $("#install").hidden = false;
  $("#install").onclick = () => { e.prompt(); $("#install").hidden = true; };
});
const apple = /iPhone|iPad/.test(navigator.userAgent) || (navigator.platform === "MacIntel" && navigator.maxTouchPoints > 1);
$("#installHint").hidden = !apple || navigator.standalone === true;

async function boot() {
  if (!document.createElement("canvas").getContext("webgl2")) {
    throw new Error("This browser has no WebGL 2, which the game needs to draw.");
  }
  await init();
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
}

boot().catch((e) => {
  console.error(e);
  setText($("#loading"), "The game could not start. " + (e?.message ?? e));
});
