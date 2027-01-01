// The debug panel: colour curves and three blurred layers over the whole picture.
//
// A curve is a list of points [in, out], each from 0 to 255. Red, green and
// blue go through their own curve first, then all three through the combined one.
// Levels and colour balance, in tones.js, come just before the curves. The layers come before both: the first and the last blur a channel only up and
// down, the middle one only left and right. Each has its own saturation and gradient map.
import { settings, change, LOOK } from "./settings.js";
import { el } from "./menu.js";
import { graded, pin } from "./tones.js";
import { LIST } from "./places-list.js";

const STEPS = 64; // the same number as in filter.rs
const NAMES = { all: "Combined", r: "Red", g: "Green", b: "Blue" };
const straight = () => ({ all: [[0, 0], [255, 255]], r: [[0, 0], [255, 255]], g: [[0, 0], [255, 255]], b: [[0, 0], [255, 255]] });
const LAYERS = { down: "Vertical blur", across: "Horizontal blur", tall: "Second vertical blur" };
const copy = (c) => JSON.parse(JSON.stringify(c));
const percent = (v) => Math.round(v * 100) + "%";
const clamp = (v, low, high) => Math.min(high, Math.max(low, v));

const panel = document.querySelector("#debug");
let draft;
let smear;
let shows; // how much of the curves shows, while the panel is open
let keep; // how much of a strong red is kept, while the panel is open
let line = "all";
let game;
/// Which curves are in use: those for the colours of the maps, or the earlier ones.
const which = () => (game.mapped() ? "mapCurves" : "curves");
const blurs = () => (game.mapped() ? "mapSmear" : "smear");

/// The height of a smooth curve through the points. It never swings past them.
function bend(points) {
  const n = points.length - 1;
  const rise = points.slice(1).map(([x, y], i) => (y - points[i][1]) / (x - points[i][0]));
  const tilt = points.map((_, i) => {
    if (i === 0) return rise[0];
    if (i === n) return rise[n - 1];
    const [a, b] = [rise[i - 1], rise[i]];
    return a * b <= 0 ? 0 : 2 * a * b / (a + b);
  });
  return (x) => {
    if (x <= points[0][0]) return points[0][1];
    if (x >= points[n][0]) return points[n][1];
    const i = points.findIndex((p) => p[0] > x) - 1;
    const wide = points[i + 1][0] - points[i][0];
    const t = (x - points[i][0]) / wide;
    return clamp((1 + 2 * t) * (1 - t) ** 2 * points[i][1] + t * (1 - t) ** 2 * wide * tilt[i]
      + t * t * (3 - 2 * t) * points[i + 1][1] + t * t * (t - 1) * wide * tilt[i + 1], 0, 255);
  };
}

/// "#ff8000" as red, green and blue from 0 to 1.
const parts = (color) => [1, 3, 5].map((i) => parseInt(color.slice(i, i + 2), 16) / 255);

export const reds = () => keep ?? settings.reds;

/// Hands everything to the game: the unsaved ones while the panel is open.
export function send() {
  const now = draft ?? settings[which()];
  const much = shows ?? settings.shows[which()];
  const all = bend(now.all);
  const own = ["r", "g", "b"].map((k) => bend(now[k]));
  const table = new Float32Array(STEPS * 3);
  for (let i = 0; i < STEPS; i++) own.forEach((f, k) => {
    const v = graded(i / (STEPS - 1), k);
    table[i * 3 + k] = v + (all(f(v * 255)) / 255 - v) * much;
  });
  const layers = Object.keys(LAYERS).map((k) => (smear ?? settings[blurs()])[k]);
  const over = pin();
  // Players who ask for high contrast get a sharp picture without layers.
  game.filter(table, new Float32Array([...layers.flatMap((s) => ["rgb".indexOf(s.channel), s.size,
    settings.contrast ? 0 : s.opacity, s.saturation, s.map, ...s.colors.flatMap(parts)]),
    ...over.stops.flatMap(([at, color]) => [...parts(color), at]), settings.contrast ? 0 : over.opacity]));
}

export const isOpen = () => !panel.hidden;

export function open() {
  draft = copy(settings[which()]);
  smear = copy(settings[blurs()]);
  keep = settings.reds;
  shows = settings.shows[which()];
  line = "all";
  panel.hidden = false;
  draw();
  panel.querySelector("[data-line=all]").focus();
}

/// Closing without saving goes back to what was saved.
export function close() {
  draft = smear = keep = shows = null;
  panel.hidden = true;
  game.look();
  send();
  game.closed();
}

const svg = (tag, props) => {
  const e = document.createElementNS("http://www.w3.org/2000/svg", tag);
  for (const [k, v] of Object.entries(props)) e.setAttribute(k, v);
  return e;
};
const button = (text, on, more = {}) => el("button", { type: "button", on, ...more }, text);

/// Moves point `i`, keeping it between its neighbours.
function move(i, x, y) {
  const points = draft[line];
  const low = i ? points[i - 1][0] + 4 : 0;
  const high = i < points.length - 1 ? points[i + 1][0] - 4 : 255;
  points[i] = [Math.round(clamp(x, low, high)), Math.round(clamp(y, 0, 255))];
}

/// The two ends stay; everything between them can go.
function remove(i) {
  if (i < 1 || i >= draft[line].length - 1) return false;
  draft[line].splice(i, 1);
  return true;
}

function save() {
  change({ [which()]: copy(draft), [blurs()]: copy(smear), reds: keep, shows: { ...settings.shows, [which()]: shows } });
  note.textContent = "Saved for the whole game.";
}

/// Some windows keep pages away from the clipboard; the text is then selected instead.
async function take() {
  values.focus();
  values.select();
  const done = await navigator.clipboard?.writeText(values.value).then(() => true, () => false) || document.execCommand("copy");
  note.textContent = done ? "Copied." : "Press Ctrl+C to copy the selected text.";
}

let graph;
let note;
let values;

function draw() {
  graph = svg("svg", { viewBox: "-8 -8 271 271", class: "graph " + line, role: "group", "aria-label": NAMES[line] + " curve" });
  graph.addEventListener("pointerdown", grab);
  graph.addEventListener("keydown", nudge);
  note = el("p", { role: "status" });
  values = el("textarea", { readOnly: true, rows: 2, spellcheck: false, "aria-label": "Values of all curves and blurs" });
  values.addEventListener("focus", () => values.select());
  panel.replaceChildren(
    el("header", {}, el("strong", {}, "Debug"), button("Save", save, { className: "save" }), button("Close", close)),
    note,
    el("div", { className: "row", role: "group", "aria-label": "Curve" }, ...Object.entries(NAMES).map(([k, name]) =>
      button(name, () => { line = k; draw(); panel.querySelector(`[data-line=${k}]`).focus(); }, { "aria-pressed": k === line, "data-line": k }))),
    graph,
    el("div", { className: "row" },
      button("Reset this curve", () => { draft[line] = straight()[line]; changed(); }),
      button("Reset all curves", () => { draft = straight(); changed(); }),
      button("Back to the game's look", () => { draft = copy(LOOK[which()]); smear = copy(LOOK[blurs()]); keep = LOOK.reds; shows = which() === "curves" ? 1 : 0.25; draw(); })),
    opacity(),
    el("div", { className: "row" }, button("Levels and colour balance (F4)", () => game.tones())),
    el("p", {}, "Tap the graph to add a point and drag it. Drag a point far outside to remove it. Arrow keys move a chosen point, Delete removes it."),
    strong(),
    ...Object.keys(LAYERS).map(layer),
    travels(),
    el("label", {}, "Values, to copy", values),
    button("Copy values", take));
  changed();
}

/// How much of all four curves shows over the picture without them.
function opacity() {
  const range = el("input", { type: "range", min: 0, max: 1, step: 0.05, value: shows, "aria-label": "Curves opacity" });
  const value = el("span", {}, percent(shows));
  range.addEventListener("input", () => { shows = Number(range.value); value.textContent = percent(shows); told(); });
  return el("label", { className: "slide" }, "Curves opacity", range, value);
}

/// How much of a strong red is kept. Fires always keep all of theirs.
function strong() {
  const range = el("input", { type: "range", min: 0, max: 1, step: 0.05, value: keep, "aria-label": "Strong reds" });
  const value = el("span", {}, percent(keep));
  range.addEventListener("input", () => { keep = Number(range.value); value.textContent = percent(keep); game.look(); told(); });
  return el("label", { className: "slide" }, "Strong reds", range, value);
}

/// The settings of one layer: its blurred channel, how much of it shows, and its colours.
function layer(k) {
  const name = LAYERS[k];
  const slide = (key, label, max, step, tell) => {
    const range = el("input", { type: "range", min: 0, max, step, value: smear[k][key], "aria-label": `${name} ${label}` });
    const value = el("span", {}, tell(smear[k][key]));
    range.addEventListener("input", () => { smear[k][key] = Number(range.value); value.textContent = tell(smear[k][key]); told(); });
    return el("label", { className: "slide" }, label, range, value);
  };
  const picks = ["r", "g", "b"].map((c) => button(NAMES[c], () => { smear[k].channel = c; show(); }, { "aria-label": `${name}: ${NAMES[c]}` }));
  const strip = el("div", { className: "strip" });
  const colors = ["Dark", "Middle", "Light"].map((label, i) => {
    const pick = el("input", { type: "color", value: smear[k].colors[i], "aria-label": `${name} gradient map ${label.toLowerCase()} colour` });
    pick.addEventListener("input", () => { smear[k].colors[i] = pick.value; show(); });
    return el("label", {}, label, pick);
  });
  const show = () => {
    strip.style.background = `linear-gradient(90deg, ${smear[k].colors})`;
    picks.forEach((b, i) => b.setAttribute("aria-pressed", "rgb"[i] === smear[k].channel));
    told();
  };
  show();
  return el("div", { className: "blur", role: "group", "aria-label": name },
    el("strong", {}, name), el("div", { className: "row" }, ...picks),
    slide("size", "size", 60, 0.5, (v) => v || "Off"),
    slide("opacity", "opacity", 1, 0.05, percent),
    slide("saturation", "saturation", 2, 0.05, percent),
    slide("map", "gradient map", 1, 0.05, (v) => (v ? percent(v) : "Off")),
    el("div", { className: "colors" }, ...colors), strip);
}

function changed(focus = -1) {
  const path = (points) => {
    const f = bend(points);
    return "M" + Array.from({ length: 86 }, (_, i) => `${i * 3} ${(255 - f(i * 3)).toFixed(1)}`).join("L");
  };
  graph.replaceChildren(
    svg("path", { class: "grid", d: "M0 0H255V255H0ZM64 0V255M128 0V255M191 0V255M0 64H255M0 128H255M0 191H255M0 255L255 0" }),
    ...Object.keys(NAMES).filter((k) => k !== line).map((k) => svg("path", { class: "other " + k, d: path(draft[k]) })),
    svg("path", { class: "line", d: path(draft[line]) }),
    ...draft[line].map(([x, y], i) => svg("circle", {
      cx: x, cy: 255 - y, r: 6, tabindex: 0, role: "button", "data-i": i,
      "aria-label": `Point ${i + 1} of ${draft[line].length}: ${x} becomes ${y}`,
    })));
  if (focus >= 0) graph.querySelector(`[data-i="${focus}"]`)?.focus();
  told();
}

/// Shows the new values, on the game too, and whether they are saved.
function told() {
  values.value = JSON.stringify({ curves: draft, blur: smear, reds: keep, opacity: shows });
  const saved = JSON.stringify({ curves: settings[which()], blur: settings[blurs()], reds: settings.reds, opacity: settings.shows[which()] });
  note.textContent = values.value === saved ? "Nothing to save." : "Not saved yet.";
  send();
}

function grab(e) {
  if (e.button) return;
  e.preventDefault();
  const box = graph.getBoundingClientRect();
  const spot = (e) => [(e.clientX - box.left) / box.width * 271 - 8, 263 - (e.clientY - box.top) / box.height * 271];
  const [x, y] = spot(e);
  const points = draft[line];
  let i = points.findIndex((p) => Math.hypot(p[0] - x, p[1] - y) < 16);
  if (i < 0) {
    // No room for another point this close to one that is there.
    if (points.some((p) => Math.abs(p[0] - x) < 8)) return;
    i = points.findIndex((p) => p[0] > x);
    if (i < 1) return;
    points.splice(i, 0, [x, y]);
  }
  move(i, x, y);
  changed(i);
  graph.setPointerCapture(e.pointerId);
  const drag = (e) => {
    const [x, y] = spot(e);
    if (Math.max(-x, x - 255, -y, y - 255) > 45 && remove(i)) { stop(); return changed(); }
    move(i, x, y);
    changed(i);
  };
  const stop = () => {
    graph.removeEventListener("pointermove", drag);
    graph.removeEventListener("lostpointercapture", stop);
  };
  graph.addEventListener("pointermove", drag);
  graph.addEventListener("lostpointercapture", stop);
}

function nudge(e) {
  const i = Number(e.target.dataset?.i ?? -1);
  if (i < 0) return;
  const by = e.shiftKey ? 10 : 1;
  const step = { ArrowLeft: [-by, 0], ArrowRight: [by, 0], ArrowUp: [0, by], ArrowDown: [0, -by] }[e.key];
  const [x, y] = draft[line][i];
  if (step) move(i, x + step[0], y + step[1]);
  else if (e.key !== "Delete" || !remove(i)) return;
  e.preventDefault();
  changed(step ? i : i - 1);
}

/// For testing: every way opens, and any place can be reached at once.
function travels() {
  const all = button("Know every way", () => { game.command({ do: "know_all" }); all.textContent = "Every way is known"; });
  const go = el("select", { "aria-label": "Go to a place" }, new Option("Go to a place", ""), ...LIST.map((p, i) => new Option(p[1], i + 1)));
  go.addEventListener("change", () => { const place = Number(go.value); close(); game.command({ do: "go", place }); });
  return el("div", { className: "row" }, all, go);
}

export function setup(api) {
  game = api;
  addEventListener("keydown", (e) => {
    if (e.code === "F2" && !e.repeat && (isOpen() || game.ready())) {
      e.preventDefault();
      if (isOpen()) close(); else game.open();
    } else if (e.code === "Escape" && isOpen()) { e.preventDefault(); close(); }
  });
}
