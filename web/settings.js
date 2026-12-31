// What the player chose, kept on this device.
const KEY = "untitled-rpg.settings";

export const KEYS = {
  up: "KeyW", down: "KeyS", left: "KeyA", right: "KeyD", attack: "KeyJ", guard: "KeyK",
  dodge: "Space", sprint: "ShiftLeft", interact: "KeyE", eat: "KeyQ", map: "KeyM", menu: "Tab",
};

const start = {
  bars: false, base: 0, step: 0, strokes: 1, rich: 1, blur: 1, contrast: matchMedia("(prefers-contrast: more)").matches,
  calm: matchMedia("(prefers-reduced-motion: reduce)").matches, speed: 1, volume: 0.5, size: 1,
  mirror: false, sharp: false, keys: { ...KEYS },
};

function read() {
  try { return JSON.parse(localStorage.getItem(KEY)) ?? {}; } catch { return {}; }
}

const saved = read();
export const settings = { ...start, ...saved, keys: { ...KEYS } };
// Only keys that still do something are taken over.
for (const k of Object.keys(KEYS)) settings.keys[k] = saved.keys?.[k] ?? KEYS[k];

const listeners = [];
export const onChange = (f) => listeners.push(f);

export function change(values) {
  Object.assign(settings, values);
  try { localStorage.setItem(KEY, JSON.stringify(settings)); } catch { /* private window */ }
  for (const f of listeners) f();
}
