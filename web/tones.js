// The second debug panel: levels and colour balance, before the curves.
//
// Levels are set for all three channels together and for each one alone. Colour balance moves
// the dark, middle and light parts on their own, and keeps the whole as bright as it was.
import { settings, change, LOOK } from "./settings.js";
import { el } from "./menu.js";

const NAMES = { all: "Combined", r: "Red", g: "Green", b: "Blue" };
const PARTS = { dark: "Dark parts", middle: "Middle parts", light: "Light parts" };
const WAYS = ["Cyan to red", "Magenta to green", "Yellow to blue"];
const plain = () => ({ from: 0, to: 255, middle: 1, low: 0, high: 255 });
const even = () => ({ dark: [0, 0, 0], middle: [0, 0, 0], light: [0, 0, 0] });
export const neutral = () => ({ levels: { all: plain(), r: plain(), g: plain(), b: plain() }, balance: even(), pin: none() });
const none = () => ({ ...LOOK.tones.pin, opacity: 0 });
const copy = (v) => JSON.parse(JSON.stringify(v));
const clamp = (v) => Math.min(1, Math.max(0, v));

const panel = document.querySelector("#tones");
let draft;
let line = "all";
let game;
let note;
let values;

const saved = () => ({ ...(settings.colours === "map" ? LOOK.tones : neutral()), ...settings.tones });
export const pin = () => (draft ?? saved()).pin;

/// What one brightness from 0 to 1 becomes in channel `k` (0 red, 1 green, 2 blue).
export function graded(v, k) {
  const t = draft ?? saved();
  for (const l of [t.levels["rgb"[k]], t.levels.all]) {
    const x = clamp((v * 255 - l.from) / Math.max(1, l.to - l.from)) ** (1 / l.middle);
    v = (l.low + x * (l.high - l.low)) / 255;
  }
  const dark = clamp((1 / 3 - v) * 4 + 0.5);
  const light = clamp((v - 2 / 3) * 4 + 0.5);
  const share = { dark, middle: 1 - dark - light, light };
  for (const [part, s] of Object.entries(t.balance)) v += (s[k] - (s[0] + s[1] + s[2]) / 3) / 100 * 0.35 * share[part];
  return clamp(v);
}

export const isOpen = () => !panel.hidden;

export function open() {
  draft = copy(saved());
  panel.hidden = false;
  draw();
  panel.querySelector(".save").focus();
}

/// Closing without saving goes back to what was saved.
export function close() {
  draft = null;
  panel.hidden = true;
  game.send();
  game.closed();
}

const button = (text, on, more = {}) => el("button", { type: "button", on, ...more }, text);

function slide(label, name, of, key, [min, max, step], tell = String) {
  const range = el("input", { type: "range", min, max, step, value: of[key], "aria-label": `${name} ${label}` });
  const value = el("span", {}, tell(of[key]));
  range.addEventListener("input", () => { of[key] = Number(range.value); value.textContent = tell(of[key]); told(); });
  return el("label", { className: "slide" }, label, range, value);
}

function draw() {
  note = el("p", { role: "status" });
  values = el("textarea", { readOnly: true, rows: 2, spellcheck: false, "aria-label": "Values of levels and colour balance" });
  values.addEventListener("focus", () => values.select());
  const l = draft.levels[line];
  const name = `${NAMES[line]} levels:`;
  const signed = (v) => (v > 0 ? "+" : "") + v;
  panel.replaceChildren(
    el("header", {}, el("strong", {}, "Colours"), button("Save", save, { className: "save" }), button("Close", close)),
    note,
    el("div", { role: "group", "aria-label": "Levels" }, el("strong", {}, "Levels"),
      el("div", { className: "row" }, ...Object.entries(NAMES).map(([k, n]) =>
        button(n, () => { line = k; draw(); panel.querySelector(`[data-line=${k}]`).focus(); }, { "aria-pressed": k === line, "data-line": k }))),
      slide("black from", name, l, "from", [0, 254, 1]), slide("middle", name, l, "middle", [0.2, 3, 0.02], (v) => v.toFixed(2)), slide("white from", name, l, "to", [1, 255, 1]),
      slide("darkest", name, l, "low", [0, 255, 1]), slide("brightest", name, l, "high", [0, 255, 1])),
    ...Object.entries(PARTS).map(([k, n]) => el("div", { className: "blur", role: "group", "aria-label": n }, el("strong", {}, n),
      ...WAYS.map((way, i) => slide(way, `${n}:`, draft.balance[k], i, [-100, 100, 1], signed)))),
    el("div", { className: "blur", role: "group", "aria-label": "Gradient map" }, el("strong", {}, "Gradient map over everything"),
      slide("Opacity", "Gradient map:", draft.pin, "opacity", [0, 1, 0.01], (v) => Math.round(v * 100) + "%"),
      ...draft.pin.stops.map((s, i) => {
        const color = el("input", { type: "color", value: s[1], "aria-label": `Colour ${i + 1}` });
        color.addEventListener("input", () => { s[1] = color.value; told(); });
        return el("div", { className: "row" }, color, slide(`Colour ${i + 1} at`, "Gradient map:", s, 0, [0, 1, 0.005], (v) => Math.round(v * 100) + "%"));
      })),
    el("div", { className: "row" },
      button("Reset these levels", () => { draft.levels[line] = plain(); draw(); }),
      button("Reset all levels", () => { draft.levels = neutral().levels; draw(); }),
      button("Back to the game's own", () => { change({ tones: undefined }); draft = copy(saved()); draw(); }),
      button("Reset balance", () => { draft.balance = even(); draw(); })),
    el("label", {}, "Values, to copy", values),
    button("Copy values", take));
  told();
}

function save() {
  change({ tones: copy(draft) });
  note.textContent = "Saved for the whole game.";
}

async function take() {
  values.focus();
  values.select();
  const done = await navigator.clipboard?.writeText(values.value).then(() => true, () => false) || document.execCommand("copy");
  note.textContent = done ? "Copied." : "Press Ctrl+C to copy the selected text.";
}

function told() {
  values.value = JSON.stringify(draft);
  note.textContent = values.value === JSON.stringify(saved()) ? "Nothing to save." : "Not saved yet.";
  game.send();
}

export function setup(api) {
  game = api;
  addEventListener("keydown", (e) => {
    if (e.code === "F4" && !e.repeat && !e.altKey && (isOpen() || game.ready())) {
      e.preventDefault();
      if (isOpen()) close(); else game.open();
    } else if (e.code === "Escape" && isOpen()) { e.preventDefault(); close(); }
  });
}
