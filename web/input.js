// Keyboard, mouse, touch and gamepad, all turned into the same few signals.
import { settings, FIXED } from "./settings.js";

// The same bits as in bridge.rs.
const BIT = { attack: 1, guard: 2, sprint: 4, dodge: 8, interact: 16, eat: 32 };
for (let i = 0; i < 7; i++) BIT["ability" + i] = 64 << i;
BIT.throw = 64 << 7;
BIT.jump = 64 << 8;
/// Two presses of a direction within this many milliseconds are a dodge that way.
const TWICE = 280;
let last = { name: "", at: 0 };
const ARROWS = { ArrowUp: "up", ArrowDown: "down", ArrowLeft: "left", ArrowRight: "right" };

const down = new Set();
const pads = new Set();
let pressed = 0;
let stick = [0, 0];
let aim = null;
let padWas = 0;
const actions = {};

/// 3D: how far the view is turned to the right, and how far it looks down.
export const turn = [0, 0.3];
let is3D = false;
let edge = 0;
let before = 0;

/// What the player last used: "keys", "touch" or "pad". Hints name its buttons.
export let device = matchMedia("(pointer: coarse)").matches ? "touch" : "keys";

/// Gives the mouse back to the player and stops the view where it is.
export function free() {
  edge = 0;
  turnPad = [0, 0];
  freed = true;
  document.exitPointerLock?.();
}
let freed = false;

/// The mouse turns the view again, if the browser lets it.
export function hold() {
  freed = false;
  held = performance.now();
  if (!is3D || device !== "keys" || document.pointerLockElement) return;
  grab();
  // For a second after Escape a browser refuses, so the page goes on asking.
  clearInterval(again);
  again = setInterval(() => {
    const over = freed || !is3D || !canHold() || document.pointerLockElement || performance.now() - held > 3000;
    if (over) clearInterval(again);
    else grab();
  }, 200);
}
let held = -1000;
/// Whether the page has truly had the mouse. A slow browser may tell of a loss without it.
let had = false;
let again;
let canHold = () => false;
let grab = () => {};

/// Where blows go in 2.5D, as far from the middle as the mouse is, or null without a mouse.
export const aimed = () => aim;

export function deep(yes) {
  if (is3D && !yes) { freed = true; document.exitPointerLock?.(); }
  is3D = yes;
  edge = 0;
}

/// How far the mouse went. While it is held, some browsers on Windows now and then tell of one
/// jump half a window wide, which would turn the view right round. No hand does that.
function moved(e) {
  const steps = e.getCoalescedEvents?.() ?? [];
  const sum = [0, 0];
  for (const s of steps.length ? steps : [e]) {
    const far = Math.hypot(s.movementX, s.movementY);
    if (far < 160 || far < 4 * usual) { sum[0] += s.movementX; sum[1] += s.movementY; }
    usual = usual * 0.7 + Math.min(far, 160) * 0.3;
  }
  return sum;
}
let usual = 0;

function look(x, y) {
  turn[0] += x * settings.turnSpeed;
  turn[1] = Math.min(1.1, Math.max(0.02, turn[1] + y * settings.turnSpeed));
}

/// Runs `f` when the player asks for something outside the fight.
export const on = (name, f) => { actions[name] = f; };

export function tap(name) {
  if (BIT[name]) pressed |= BIT[name];
  else actions[name]?.();
}

export function letGo() {
  down.clear();
  pads.clear();
  stick = [0, 0];
  pressed = 0;
}

export const named = (code) => FIXED[code] ?? ARROWS[code] ?? Object.keys(settings.keys).find((k) => settings.keys[k] === code);

/// These open and close from anywhere in the game, so the page itself listens for them.
export const WINDOWS = new Set(["inventory", "skills", "settings", "controls", "menu", "map", "chat", "pause"]);

export function listen(canvas, isPlaying) {
  canHold = isPlaying;
  grab = () => canvas.requestPointerLock?.()?.catch?.(() => {});
  // Escape takes the mouse back without ever reaching the page, so this is how it is told.
  document.addEventListener("pointerlockchange", () => {
    if (document.pointerLockElement) {
      held = Math.max(held, performance.now() - 200);
      had = true;
      // Something opened while the browser was still thinking about it.
      if (freed || !isPlaying()) document.exitPointerLock();
      return;
    }
    if (!had) return;
    had = false;
    // The Escape that closed a menu may also take the mouse. That must not open it again.
    if (performance.now() - held < 700) return;
    if (!freed && isPlaying()) actions.lost?.();
  });
  addEventListener("pointerdown", (e) => { device = e.pointerType === "touch" ? "touch" : "keys"; }, true);
  addEventListener("keydown", (e) => {
    device = "keys";
    const name = named(e.code);
    if (!name || WINDOWS.has(name) || !isPlaying() || e.ctrlKey || e.metaKey || e.altKey) return;
    // Enter and Space keep working on a focused button.
    if (e.target.closest?.("button") && (e.code === "Space" || e.code === "Enter")) return;
    e.preventDefault();
    // A key still held after the menu closes counts as held again.
    if (e.repeat) { down.add(name); return; }
    if (name === "attack" || name === "guard") aim = null;
    down.add(name);
    tap(name);
    if (["up", "down", "left", "right"].includes(name)) {
      const twice = last.name === name && e.timeStamp - last.at < TWICE;
      if (twice) tap("dodge");
      last = { name: twice ? "" : name, at: e.timeStamp };
    } else last.name = "";
  });
  addEventListener("keyup", (e) => { const n = named(e.code); if (n) down.delete(n); });
  addEventListener("blur", letGo);

  const point = (e) => {
    const r = canvas.getBoundingClientRect();
    const x = e.clientX - r.left - r.width / 2;
    // The ground is foreshortened; undo that.
    const y = (e.clientY - r.top - r.height / 2) / 0.74;
    aim = [x, y];
  };
  canvas.addEventListener("pointermove", (e) => {
    if (e.pointerType === "mouse") point(e);
    if (!is3D || !isPlaying() || document.body.classList.contains("choosing")) return;
    if (e.pointerType === "mouse") {
      const [x, y] = moved(e);
      look(x * 0.004, y * 0.003);
      // Where a page may not hold the mouse, its edges go on turning.
      const side = (e.offsetX / canvas.clientWidth - 0.5) * 2;
      edge = document.pointerLockElement || Math.abs(side) < 0.85 ? 0 : Math.sign(side);
    } else if (finger?.id === e.pointerId && fingers.size < 2) {
      look((e.clientX - finger.x) * 0.007, (e.clientY - finger.y) * 0.005);
      finger = { id: e.pointerId, x: e.clientX, y: e.clientY };
    }
  });
  canvas.addEventListener("pointerleave", () => { edge = 0; });
  canvas.addEventListener("wheel", (e) => {
    if (!isPlaying()) return;
    e.preventDefault();
    actions.zoom?.(Math.exp(Math.sign(e.deltaY) * Math.min(Math.abs(e.deltaY) * (e.deltaMode ? 30 : 1), 120) * 0.0011));
  }, { passive: false });
  // Two fingers pinch the view.
  const fingers = new Map();
  const apart = () => { const [a, b] = [...fingers.values()]; return Math.hypot(a[0] - b[0], a[1] - b[1]); };
  canvas.addEventListener("pointerdown", (e) => { if (e.pointerType === "touch") fingers.set(e.pointerId, [e.clientX, e.clientY]); });
  for (const end of ["pointerup", "pointercancel"]) addEventListener(end, (e) => fingers.delete(e.pointerId));
  canvas.addEventListener("pointermove", (e) => {
    if (!fingers.has(e.pointerId)) return;
    const was = fingers.size === 2 && apart();
    fingers.set(e.pointerId, [e.clientX, e.clientY]);
    if (was && isPlaying()) actions.zoom?.(was / Math.max(apart(), 10));
  });
  let finger = null;
  canvas.addEventListener("pointerdown", (e) => {
    if (!is3D || !isPlaying() || document.body.classList.contains("choosing")) return;
    if (e.pointerType !== "mouse") finger = { id: e.pointerId, x: e.clientX, y: e.clientY };
    else if (!document.pointerLockElement) { freed = false; grab(); }
  });
  for (const end of ["pointerup", "pointercancel"]) addEventListener(end, (e) => { if (finger?.id === e.pointerId) finger = null; });
  canvas.addEventListener("pointerdown", (e) => {
    if (e.pointerType !== "mouse") return;
    document.activeElement?.blur();
    point(e);
    const name = e.button === 2 ? "guard" : e.button === 0 ? "attack" : null;
    if (name) { down.add("mouse-" + name); tap(name); }
  });
  addEventListener("pointerup", (e) => {
    if (e.pointerType !== "mouse") return;
    down.delete(e.button === 2 ? "mouse-guard" : "mouse-attack");
  });
  addEventListener("contextmenu", (e) => e.preventDefault());
  touch();
}

function touch() {
  const base = document.querySelector("#stick");
  const knob = base.firstElementChild;
  const move = (e) => {
    const r = base.getBoundingClientRect();
    let x = (e.clientX - r.left - r.width / 2) / (r.width / 2);
    let y = (e.clientY - r.top - r.height / 2) / (r.height / 2);
    const far = Math.hypot(x, y);
    // Pushing well past the edge means sprint.
    if (far > 1.25) pads.add("sprint"); else pads.delete("sprint");
    if (far > 1) { x /= far; y /= far; }
    stick = far < 0.15 ? [0, 0] : [x, y];
    knob.style.transform = `translate(${x * 40}%, ${y * 40}%)`;
    aim = null;
  };
  base.addEventListener("pointerdown", (e) => { base.setPointerCapture(e.pointerId); move(e); });
  base.addEventListener("pointermove", (e) => { if (base.hasPointerCapture(e.pointerId)) move(e); });
  base.addEventListener("lostpointercapture", () => {
    stick = [0, 0];
    pads.delete("sprint");
    knob.style.transform = "";
  });
  for (const b of document.querySelectorAll("[data-hold], [data-tap]")) {
    const name = b.dataset.hold ?? b.dataset.tap;
    b.addEventListener("pointerdown", (e) => {
      b.setPointerCapture(e.pointerId);
      aim = null;
      if (b.dataset.hold) pads.add(name);
      tap(name);
    });
    b.addEventListener("lostpointercapture", () => pads.delete(name));
  }
}

/// The gamepad in menus: up and down go through the buttons, A picks one, B and start go back.
export function menuPad(box, back) {
  const p = navigator.getGamepads?.().find((g) => g?.connected && g.mapping === "standard");
  if (!p) return;
  const now = [0, 1, 9, 12, 13, 14, 15].reduce((all, i) => all | (p.buttons[i]?.pressed ? 1 << i : 0), 0);
  const fresh = now & ~menuWas;
  menuWas = now;
  // Whatever closed the menu is not pressed again in the game.
  padWas = -1;
  if (!fresh) return;
  device = "pad";
  const all = [...box.querySelectorAll("button:not(:disabled), input")].filter((b) => b.checkVisibility?.() ?? true);
  const at = all.indexOf(document.activeElement);
  const step = fresh & (1 << 12 | 1 << 14) ? -1 : fresh & (1 << 13 | 1 << 15) ? 1 : 0;
  if (step) all[(Math.max(at, step < 0 ? 0 : -1) + step + all.length) % all.length]?.focus();
  else if (fresh & 1) document.activeElement?.click?.();
  else back();
}
let menuWas = -1;

let turnPad = [0, 0];
function gamepad() {
  const p = navigator.getGamepads?.().find((g) => g?.connected && g.mapping === "standard");
  if (!p) return null;
  const is = (i) => p.buttons[i]?.pressed ?? false;
  const held = (is(2) || is(7) ? BIT.attack : 0) | (is(4) || is(6) ? BIT.guard : 0) | (is(5) || is(10) ? BIT.sprint : 0);
  const taps = (is(1) ? BIT.dodge : 0) | (is(0) ? BIT.interact : 0) | (is(3) ? BIT.eat : 0) | (is(7) ? BIT.throw : 0) | (is(11) ? BIT.jump : 0);
  const extra = (is(9) ? 1 << 20 : 0) | (is(8) ? 1 << 21 : 0);
  // Directional pad: four abilities, and three more with the right shoulder held.
  const pad = [12, 15, 13, 14].findIndex(is);
  const fits = pad >= 0 && !(padWas & (64 << pad)) && actions.answer?.(pad);
  const ability = pad < 0 || fits ? 0 : is(5) ? (pad < 3 ? 64 << (4 + pad) : 0) : 64 << pad;
  const now = held | taps | extra | ability;
  const fresh = now & ~padWas;
  padWas = now;
  menuWas = -1;
  if (fresh || Math.hypot(p.axes[0], p.axes[1]) > 0.4) device = "pad";
  if (fresh & (1 << 20)) actions.pause?.();
  if (fresh & (1 << 21)) actions.map?.();
  const [x, y, ax, ay] = p.axes;
  if (is3D) turnPad = Math.hypot(ax, ay) > 0.2 ? [ax, ay] : [0, 0];
  else if (Math.hypot(ax, ay) > 0.4) aim = [ax, ay];
  else if (fresh) aim = null;
  return { mv: Math.hypot(x, y) > 0.2 ? [x, y] : [0, 0], held, fresh: fresh & 0x7fff };
}

/// Everything held or pressed since the last call.
export function read() {
  const has = (n) => down.has(n) || down.has("mouse-" + n) || pads.has(n);
  let x = down.has("right") - down.has("left") + stick[0];
  let y = down.has("down") - down.has("up") + stick[1];
  let held = 0;
  for (const n of ["attack", "guard", "sprint"]) if (has(n)) held |= BIT[n];
  let taps = pressed;
  pressed = 0;
  const g = gamepad();
  if (g) { x += g.mv[0]; y += g.mv[1]; held |= g.held; taps |= g.fresh; }
  const now = performance.now();
  const time = Math.min(0.1, (now - before) / 1000);
  before = now;
  if (!is3D) return [x, y, aim?.[0] ?? 0, aim?.[1] ?? 0, held, taps];
  // Walking sideways turns the view a little by itself, so that fingers can stay on the stick.
  const own = settings.calm ? 0 : Math.max(-1, Math.min(1, x)) * 0.5;
  look((has("lookRight") - has("lookLeft") + edge + turnPad[0] + own) * 2.2 * time, turnPad[1] * 1.4 * time);
  // Ahead is where the view looks. Blows turn to the nearest enemy, or go ahead.
  const [s, c] = [Math.sin(turn[0]), Math.cos(turn[0])];
  return [x * c - y * s, x * s + y * c, 0, 0, held, taps];
}
