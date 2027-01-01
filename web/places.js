// The painting of the place the player is in, inside the drawn window border.
// It shows while the game loads, when a player comes back, and while it saves for
// one who leaves. Every place gets the same frame, so it never hints at anything.

/// The places the game has so far. `focus` is the part to keep on narrow screens.
export const PLACES = { noonstead: { name: "Noonstead", focus: 50 }, greenmantle: { name: "The Greenmantle", focus: 50 } };

const SAY = { first: () => "Loading", login: (name) => `Returning to ${name.replace(/^The /, "the ")}`, leave: () => "Saving your journey" };

const screen = document.querySelector("#place");
const $ = (q) => screen.querySelector(q);
let since = 0;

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
  show(id, "first");
  await Promise.all([...drawings.filter((d) => d.startsWith("ui/place-")), $("img").src].map(fetched));
  screen.classList.add("drawn");
}

export const isOpen = () => screen.classList.contains("on");

export function show(id, moment) {
  const key = id in PLACES ? id : "greenmantle";
  const place = PLACES[key];
  const picture = $("img");
  since = performance.now();
  picture.classList.remove("in");
  picture.style.objectPosition = `${place.focus}% 50%`;
  picture.src = `ui/places/${key}.webp`;
  picture.decode().catch(() => {}).then(() => picture.classList.add("in"));
  $("h2 span").textContent = moment === "first" ? document.title : place.name;
  $(".say span").textContent = SAY[moment](place.name);
  $(".load").setAttribute("aria-label", SAY[moment](place.name));
  progress(0);
  screen.classList.add("on");
}

/// Real progress, from 0 to 1.
export function progress(p) {
  const percent = Math.round(Math.min(1, Math.max(0, p)) * 100);
  screen.style.setProperty("--p", percent / 100);
  $(".say b").textContent = percent + "%";
  $(".load").setAttribute("aria-valuenow", percent);
}

/// Fills the bar and fades away. Stays long enough to be seen. `under` puts the next
/// screen in place while this one still covers everything.
export async function done(under) {
  progress(1);
  await new Promise((r) => setTimeout(r, Math.max(250, 1400 - (performance.now() - since))));
  await under?.();
  screen.classList.remove("on");
}
