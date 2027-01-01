// What the player chose, kept on this device.
const KEY = "untitled-rpg.settings";

export const KEYS = {
  up: "KeyW", down: "KeyS", left: "KeyA", right: "KeyD", attack: "KeyJ", guard: "KeyK",
  jump: "Space", dodge: "", sprint: "ShiftLeft", eat: "KeyC", throw: "Digit1", map: "KeyM", menu: "Tab",
  skills: "KeyN", settings: "KeyO", controls: "KeyH", chat: "Enter", pause: "KeyP",
  view: "KeyV", lookLeft: "Comma", lookRight: "Period", further: "Minus", closer: "Equal",
};

/// These never change, whatever the other keys are set to. Y and Z trade places
/// between keyboard layouts, so both do the same.
export const FIXED = {
  KeyB: "inventory", KeyI: "inventory", KeyF: "interact", KeyQ: "ability0", KeyE: "ability1", KeyR: "ability2", KeyT: "ability3",
  KeyG: "ability4", KeyY: "ability5", KeyZ: "ability5", KeyX: "ability6",
};

/// The look of the whole picture, as Ondrej set it in the debug panel. Curves are
/// points [in, out] from 0 to 255. Three layers lie over the picture, each with a
/// channel (r, g or b) blurred: up and down, left and right, and widely up and down. Each has its own
/// saturation and a gradient map from dark to light, used as strongly as `map` says.
export const LOOK = {
  // How much of a strong red is kept. 1 is all of it, as it was before.
  reds: 0.35,
  // Levels and colour balance, before the curves. "As before" leaves them out.
  tones: {
    levels: { all: { from: 14, to: 217, middle: 0.82, low: 0, high: 255 }, r: { from: 0, to: 255, middle: 1, low: 0, high: 255 }, g: { from: 0, to: 255, middle: 1, low: 0, high: 255 }, b: { from: 0, to: 255, middle: 1, low: 0, high: 255 } },
    balance: { dark: [-10, -18, 21], middle: [6, 10, 47], light: [-1, 6, 6] },
    // A gradient map over the finished picture, in pin light: each colour stands for one brightness.
    pin: { opacity: 0.43, stops: [[0, "#440e0e"], [0.139, "#1d1447"], [0.534, "#25d3a7"], [1, "#ecf69f"]] },
  },
  // For places that take their colours from their own map: Ondrej's curves of 1 January lie over the map's own.
  mapCurves: {
    all: [[0, 0], [31, 22], [78, 55], [107, 93], [172, 153], [197, 181], [214, 235], [255, 255]],
    r: [[0, 0], [36, 36], [78, 98], [134, 113], [185, 187], [255, 255]],
    g: [[0, 0], [255, 255]],
    b: [[0, 0], [21, 16], [49, 35], [62, 71], [91, 94], [133, 122], [150, 174], [181, 200], [255, 255]],
  },
  mapSmear: {
    down: { channel: "b", size: 20.5, opacity: 0.95, saturation: 1, map: 0, colors: ["#1d1430", "#b68c2f", "#ffe3a8"] },
    across: { channel: "r", size: 13, opacity: 0.2, saturation: 1, map: 0, colors: ["#0f1f33", "#3f7f78", "#f2ecd0"] },
    tall: { channel: "b", size: 50, opacity: 0.25, saturation: 1, map: 0, colors: ["#1d1430", "#b68c2f", "#ffe3a8"] },
  },
  // For everything else, and for everything when "Colours" is set to "As before".
  curves: {
    all: [[0, 0], [26, 5], [54, 46], [117, 115], [157, 161], [197, 184], [255, 255]],
    r: [[0, 0], [21, 43], [63, 60], [94, 104], [146, 171], [155, 238], [255, 255]],
    g: [[0, 0], [255, 255]],
    b: [[0, 0], [42, 51], [81, 66], [255, 255]],
  },
  smear: {
    down: { channel: "b", size: 20.5, opacity: 0.95, saturation: 0.55, map: 0.15, colors: ["#1d1430", "#b68c2f", "#ffe3a8"] },
    across: { channel: "r", size: 13, opacity: 0.2, saturation: 1, map: 0.7, colors: ["#0f1f33", "#3f7f78", "#f2ecd0"] },
    tall: { channel: "b", size: 50, opacity: 0.25, saturation: 1, map: 0, colors: ["#1d1430", "#b68c2f", "#ffe3a8"] },
  },
};

const start = {
  // How much of the curves shows: Ondrej wants a quarter of them over the maps' own colours.
  shows: { mapCurves: 0.25, curves: 1 },
  bars: false, strike: true, far: true, zones: true, glow: true, rate: true, zoom: 1, base: 0, step: 0, strokes: 1, rich: 1, blur: 1, contrast: matchMedia("(prefers-contrast: more)").matches,
  yardSpeed: 1, yardNumbers: true, calm: matchMedia("(prefers-reduced-motion: reduce)").matches, speed: 1, volume: 0.5, music: 0.6, size: 1,
  colours: "map", view: "2.5D", turnSpeed: 1, curves: LOOK.curves, mapCurves: LOOK.mapCurves, smear: LOOK.smear, mapSmear: LOOK.mapSmear, mirror: false, sharp: false, reds: LOOK.reds, keys: { ...KEYS },
};

function read() {
  try { return JSON.parse(localStorage.getItem(KEY)) ?? {}; } catch { return {}; }
}

const saved = read();
export const settings = { ...start, ...saved, keys: { ...KEYS } };
for (const set of ["smear", "mapSmear"]) {
  settings[set] = {};
  for (const k of ["down", "across", "tall"]) settings[set][k] = { ...start[set][k], ...saved[set]?.[k] };
}
// Versions before this look kept "nothing chosen" as null.
settings.curves ??= LOOK.curves;
// Space was for dodging until jumping came. Pressing a direction twice dodges now.
if (saved.keys && !("jump" in saved.keys) && saved.keys.dodge === "Space") saved.keys.dodge = "";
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
