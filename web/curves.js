// The debug panel with colour curves for the whole picture.
//
// A curve is a list of points [in, out], each from 0 to 255. Red, green and
// blue go through their own curve first, then all three through the combined one.
import { settings, change } from "./settings.js";
import { el } from "./menu.js";

const STEPS = 64; // the same number as in curves.rs
const NAMES = { all: "Combined", r: "Red", g: "Green", b: "Blue" };
const straight = () => ({ all: [[0, 0], [255, 255]], r: [[0, 0], [255, 255]], g: [[0, 0], [255, 255]], b: [[0, 0], [255, 255]] });
const copy = (c) => JSON.parse(JSON.stringify(c));
const clamp = (v, low, high) => Math.min(high, Math.max(low, v));

const panel = document.querySelector("#curves");
let draft;
let line = "all";
let game;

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

/// Hands curves to the game: the unsaved ones while the panel is open.
export function send() {
  const now = draft ?? settings.curves ?? straight();
  const all = bend(now.all);
  const own = ["r", "g", "b"].map((k) => bend(now[k]));
  const table = new Float32Array(STEPS * 3);
  for (let i = 0; i < STEPS; i++) own.forEach((f, k) => { table[i * 3 + k] = all(f(i / (STEPS - 1) * 255)) / 255; });
  game.curves(table);
}

export const isOpen = () => !panel.hidden;

export function open() {
  draft = copy(settings.curves ?? straight());
  line = "all";
  panel.hidden = false;
  draw();
  panel.querySelector("[data-line=all]").focus();
}

/// Closing without saving goes back to the saved curves.
export function close() {
  draft = null;
  panel.hidden = true;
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
  change({ curves: copy(draft) });
  note.textContent = "Saved for the whole game.";
}

let graph;
let note;
let values;

function draw() {
  graph = svg("svg", { viewBox: "-8 -8 271 271", class: "graph " + line, role: "group", "aria-label": NAMES[line] + " curve" });
  graph.addEventListener("pointerdown", grab);
  graph.addEventListener("keydown", nudge);
  note = el("p", { role: "status" });
  values = el("textarea", { readOnly: true, rows: 2, spellcheck: false, "aria-label": "Values of all four curves" });
  values.addEventListener("focus", () => values.select());
  panel.replaceChildren(
    el("header", {}, el("strong", {}, "Curves"), button("Save", save, { className: "save" }), button("Close", close)),
    note,
    el("div", { className: "row", role: "group", "aria-label": "Curve" }, ...Object.entries(NAMES).map(([k, name]) =>
      button(name, () => { line = k; draw(); panel.querySelector(`[data-line=${k}]`).focus(); }, { "aria-pressed": k === line, "data-line": k }))),
    graph,
    el("div", { className: "row" },
      button("Reset this curve", () => { draft[line] = straight()[line]; changed(); }),
      button("Reset all", () => { draft = straight(); changed(); })),
    el("p", {}, "Tap the graph to add a point and drag it. Drag a point far outside to remove it. Arrow keys move a chosen point, Delete removes it."),
    el("label", {}, "Values, to copy", values));
  changed();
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
  values.value = JSON.stringify(draft);
  note.textContent = values.value === JSON.stringify(settings.curves ?? straight()) ? "Nothing to save." : "Not saved yet.";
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

export function setup(api) {
  game = api;
  addEventListener("keydown", (e) => {
    if (e.code === "F2" && !e.repeat && (isOpen() || game.ready())) {
      e.preventDefault();
      if (isOpen()) close(); else game.open();
    } else if (e.code === "Escape" && isOpen()) close();
  });
}
