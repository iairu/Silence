// The painting of the place the player is in, inside the drawn window border.
// It starts as a drawing on parchment, and the brush paints it in as loading goes on.
// Leaving takes the colour away again, back to the drawing.
// It shows while the game loads, when a player comes back, while it saves for one who
// leaves, and on the way from place to place. Every place gets the same frame, so it
// never hints at anything.
import { drawIn } from "./draw-in.js";
import { LIST } from "./places-list.js";

/// The places of the game by key. Those without a number are not in the game yet.
export const PLACES = Object.fromEntries(LIST.map(([key, title, painting, drawing, strokes, focus, tiny, tinyColour, look], i) => [key, { key, name: title.replace("’", "'"), painting, drawing, strokes, focus, tiny, tinyColour, look, number: i + 1 }]));
const START = "noonstead";
/// The place with this number in the game.
export const byNumber = (n) => PLACES[LIST[n - 1]?.[0]];
/// Where the ways from a place lead: from a town its roads, from a road its two towns.
export const around = (p) => Object.values(PLACES).filter((o) => o.number && (p.look ? p.key.split("-").includes(o.key) : o.look && o.key.split("-").includes(p.key)));
/// The tune of a place. Every road of one kind shares one.
const ROAD = { passable: "road-safe", overgrown: "road-dangerous", devotable: "road-devotable", forbidden: "road-dangerous" };
export const tune = (p) => ROAD[p.look] ?? p.key;
/// What belongs to a place and is not needed before one goes there.
export const files = (p) => [p.drawing, p.painting, p.strokes].map((f) => `ui/places/${f}.webp`);
export const grounds = (p) => ["", "-sky"].map((s) => `ui/land/${String(p.number).padStart(2, "0")}${s}.webp`);

const SAY = {
  first: () => "Loading", login: (name) => `Returning to ${name}`, leave: () => "Saving your journey",
  arrive: (name) => `Arriving in ${name}`, road: (name) => `On the way to ${name}`,
};

const screen = document.querySelector("#place");
const $ = (q) => screen.querySelector(q);
/// 12 parts in 100 of the parchment always stay, as Ondrej wants it.
const places = drawIn($("canvas"), { keep: 0.12 });
/// The very first loading draws the night of the main menu, in the same box the menu
/// uses, so that the menu takes over without a jump. Its parchment is in the painting.
const night = drawIn($(".night"), { keep: 0 });
const NIGHT = { concept: "ui/title/night-drawing.webp", finished: "ui/title/night.webp", strokes: "ui/title/night-strokes.webp" };
let brush = places;
let since = 0;
let turn = 0;
let broken = false;

/// Waits until a picture can be drawn at once. A missing one holds nothing up.
const kept = [];
export async function fetched(src) {
  const picture = new Image();
  kept.push(picture);
  const arrived = new Promise((done) => { picture.onload = picture.onerror = done; });
  picture.src = src;
  await arrived;
  // The many large drawings of characters would fill a phone's memory all at once.
  if (!/people|scenes|paintings/.test(src)) await picture.decode().catch(() => {});
}

/// The very first screen stays dark until its own frame is there.
export async function first(id, drawings) {
  const drawing = show(id, "first");
  await Promise.all([drawing, ...drawings.filter((d) => d.startsWith("ui/place-")).map(fetched)]);
  screen.classList.add("drawn");
}

export const isOpen = () => screen.classList.contains("on");

/// Shows a place. On a road, `to` is the town it leads to. Resolves once the drawing is there.
export function show(id, moment, to) {
  const place = PLACES[id] ?? PLACES[START];
  const first = moment === "first";
  const canvas = $(first ? ".night" : "canvas");
  screen.classList.toggle("first", first);
  brush = first ? night : places;
  const mine = ++turn;
  since = performance.now();
  broken = false;
  screen.style.setProperty("--f", place.focus + "%");
  canvas.classList.remove("painted");
  const back = moment === "leave";
  $(".tiny").src = "data:image/webp;base64," + (back ? place.tinyColour : place.tiny);
  const [concept, finished, strokes] = first ? Object.values(NIGHT) : files(place);
  const drawn = new Promise((done) => {
    const shown = () => { if (mine === turn) canvas.classList.add("painted"); done(); };
    brush.load({ concept, finished, strokes, shown, back }).catch(() => { if (mine === turn) broken = true; done(); });
  });
  const say = SAY[moment](PLACES[to]?.name ?? place.name);
  $("h2 span").textContent = first ? document.title : place.name;
  $(".say span").textContent = say;
  $(".load").setAttribute("aria-label", say);
  progress(0);
  screen.classList.add("on");
  return drawn;
}

/// Real progress, from 0 to 1.
export function progress(p) {
  const percent = Math.round(Math.min(1, Math.max(0, p)) * 100);
  brush.progress(percent / 100);
  screen.style.setProperty("--p", percent / 100);
  $(".say b").textContent = percent + "%";
  $(".load").setAttribute("aria-valuenow", percent);
}

/// Fills the bar, lets the brush finish and fades away. Stays long enough to be seen.
/// `under` puts the next screen in place while this one still covers everything.
export async function done(under) {
  const mine = turn;
  const wait = (ms) => new Promise((r) => setTimeout(r, ms));
  progress(1);
  if (!broken) await Promise.race([brush.finish(), wait(4000)]);
  await wait(Math.max(450, 1400 - (performance.now() - since)));
  await under?.();
  if (mine === turn) screen.classList.remove("on");
}
