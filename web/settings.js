// What the player chose, kept on this device.
const KEY = "untitled-rpg.settings";

export const KEYS = {
  up: "KeyW", down: "KeyS", left: "KeyA", right: "KeyD", attack: "KeyJ", guard: "KeyK",
  dodge: "Space", sprint: "ShiftLeft", eat: "KeyC", map: "KeyM", menu: "Tab",
};

/// These never change, whatever the other keys are set to. Y and Z trade places
/// between keyboard layouts, so both do the same.
export const FIXED = {
  KeyB: "inventory", KeyF: "interact", KeyQ: "ability0", KeyE: "ability1", KeyR: "ability2", KeyT: "ability3",
  KeyG: "ability4", KeyY: "ability5", KeyZ: "ability5", KeyX: "ability6",
};

const start = {
  bars: false, base: 0, step: 0, strokes: 1, rich: 1, blur: 1, contrast: matchMedia("(prefers-contrast: more)").matches,
  calm: matchMedia("(prefers-reduced-motion: reduce)").matches, speed: 1, volume: 0.5, size: 1,
  // One channel (r, g or b) blurred only up and down, one only left and right.
  curves: null, smear: { down: { channel: "r", size: 4 }, across: { channel: "b", size: 4 } }, mirror: false, sharp: false, keys: { ...KEYS },
};

function read() {
  try { return JSON.parse(localStorage.getItem(KEY)) ?? {}; } catch { return {}; }
}

const saved = read();
export const settings = { ...start, ...saved, keys: { ...KEYS } };
// Only keys that still do something are taken over.
for (const k of Object.keys(KEYS)) {
  const key = saved.keys?.[k];
  settings.keys[k] = key && !FIXED[key] ? key : KEYS[k];
}

const listeners = [];
export const onChange = (f) => listeners.push(f);

export function change(values) {
  Object.assign(settings, values);
  try { localStorage.setItem(KEY, JSON.stringify(settings)); } catch { /* private window */ }
  for (const f of listeners) f();
}
