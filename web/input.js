// Keyboard, mouse, touch and gamepad, all turned into the same few signals.
import { settings, FIXED } from "./settings.js";

// The same bits as in bridge.rs.
const BIT = { attack: 1, guard: 2, sprint: 4, dodge: 8, interact: 16, eat: 32 };
for (let i = 0; i < 7; i++) BIT["ability" + i] = 64 << i;
const ARROWS = { ArrowUp: "up", ArrowDown: "down", ArrowLeft: "left", ArrowRight: "right" };

const down = new Set();
const pads = new Set();
let pressed = 0;
let stick = [0, 0];
let aim = null;
let padWas = 0;
const actions = {};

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

const named = (code) => FIXED[code] ?? ARROWS[code] ?? Object.keys(settings.keys).find((k) => settings.keys[k] === code);

export function listen(canvas, isPlaying) {
  addEventListener("keydown", (e) => {
    const name = named(e.code);
    if (!name || !isPlaying() || e.ctrlKey || e.metaKey || e.altKey) return;
    // Enter and Space keep working on a focused button.
    if (e.target.closest?.("button") && (e.code === "Space" || e.code === "Enter")) return;
    e.preventDefault();
    // A key still held after the menu closes counts as held again.
    if (e.repeat) { down.add(name); return; }
    if (name === "attack" || name === "guard") aim = null;
    down.add(name);
    tap(name);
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
  canvas.addEventListener("pointermove", (e) => { if (e.pointerType === "mouse") point(e); });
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

function gamepad() {
  const p = navigator.getGamepads?.().find((g) => g?.connected && g.mapping === "standard");
  if (!p) return null;
  const is = (i) => p.buttons[i]?.pressed ?? false;
  const held = (is(2) || is(7) ? BIT.attack : 0) | (is(4) || is(6) ? BIT.guard : 0) | (is(5) || is(10) ? BIT.sprint : 0);
  const taps = (is(1) ? BIT.dodge : 0) | (is(0) ? BIT.interact : 0) | (is(3) ? BIT.eat : 0);
  const extra = (is(9) ? 1 << 20 : 0) | (is(8) ? 1 << 21 : 0);
  // Directional pad: four abilities, and three more with the right shoulder held.
  const pad = [12, 15, 13, 14].findIndex(is);
  const ability = pad < 0 ? 0 : is(5) ? (pad < 3 ? 64 << (4 + pad) : 0) : 64 << pad;
  const now = held | taps | extra | ability;
  const fresh = now & ~padWas;
  padWas = now;
  if (fresh & (1 << 20)) actions.menu?.();
  if (fresh & (1 << 21)) actions.map?.();
  const [x, y, ax, ay] = p.axes;
  if (Math.hypot(ax, ay) > 0.4) aim = [ax, ay];
  else if (fresh) aim = null;
  return { mv: Math.hypot(x, y) > 0.2 ? [x, y] : [0, 0], held, fresh: fresh & 0x1fff };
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
  return [x, y, aim?.[0] ?? 0, aim?.[1] ?? 0, held, taps];
}
