// The main menu "By the fire": warm stones around a fire whose eyes follow the chosen one.
// Drawn for Silence; the pictures are in ui/title. Arrow keys move, Enter chooses.
const host = document.querySelector("#title");
const art = (name, more = "") => `<img decoding="sync" ${more} src="ui/title/${name}.webp" alt="">`;
const GRASS = [[-.06, 1], [.34, .8], [.66, 1.1]];
const EYES = [[9, 47, .7], [18.5, 40, 1], [34.5, 46, .8], [41, 52, .6], [77, 42, .8]];

const SCENE = `
  <div class="mm-scene">${art("night")}${EYES.map(([x, y, s], i) => `<i class="mm-eyes" style="left:${x}%;top:${y}%;--s:${s};--d:${i * 1.7}s"></i>`).join("")}</div>
  <div class="mm-lit"><div class="mm-scene">${art("night-lit")}</div></div>
  <div class="mm-shade"></div><div class="mm-glow"></div>
  <div class="mm-who">${art("warden-night")}</div>
  ${GRASS.map(([x, s], i) => art("menu-grass", `class="mm-grass g${i}" style="--x:${x};--s:${s}"`)).join("")}
  <div class="mm-fire">${art("menu-fire-back", 'class="mm-logs"')}
    <div class="mm-ember">${[1, 2, 3].map((k) => art(`menu-ember-${k}`)).join("")}<b></b><b></b></div>
    ${art("menu-fire-front", 'class="mm-logs"')}${"<s></s>".repeat(9)}</div>
  <h1 class="mm-title"><img decoding="sync" src="ui/title/menu-title.webp" alt="Silence"></h1>
  <nav aria-label="Main menu"><ul></ul></nav>`;

let buttons = [];
let scene;

export const isOpen = () => !host.hidden;

/// `place` is where the saved journey goes on; without one there is no Continue.
export function open({ place, offline, choose }) {
  scene?.remove();
  scene = document.createElement("div");
  scene.className = "mm mm-fire";
  scene.innerHTML = SCENE;
  const items = [place && ["continue", "Continue", place], ["new", "New journey"], ["settings", "Settings"],
    offline && ["offline", "Play offline"]].filter(Boolean);
  buttons = items.map(([id, name, note], i) => {
    const b = document.createElement("button");
    b.type = "button";
    b.dataset.item = id;
    b.innerHTML = art("menu-stone") + art("menu-stone-on", 'class="on"') + "<span></span>";
    b.querySelector("span").append(name);
    if (note) b.querySelector("span").append(" ", Object.assign(document.createElement("small"), { textContent: note }));
    b.addEventListener("click", () => { pick(i); choose[id](); });
    b.addEventListener("focus", () => pick(i));
    b.addEventListener("pointerenter", (e) => e.pointerType === "mouse" && pick(i));
    const li = document.createElement("li");
    li.className = i % 2 ? "odd" : "";
    li.append(b);
    scene.querySelector("ul").append(li);
    return b;
  });
  host.append(scene);
  host.hidden = false;
  buttons[0].focus();
  pick(0);
}

/// Takes the whole scene away, so nothing moves behind the game.
export function close() {
  scene?.remove();
  scene = null;
  buttons = [];
  host.hidden = true;
}

/// One stone is always lit, and the fire looks at it.
function pick(i) {
  buttons.forEach((b, k) => b.classList.toggle("sel", k === i));
  const a = scene.querySelector(".mm-ember").getBoundingClientRect();
  const r = buttons[i].getBoundingClientRect();
  const x = r.x + r.width / 2 - a.x - a.width / 2;
  const y = r.y + r.height / 2 - a.y - a.height * .7;
  const far = Math.hypot(x, y) || 1;
  scene.style.setProperty("--ex", x / far);
  scene.style.setProperty("--ey", y / far);
}

addEventListener("keydown", (e) => {
  const step = { ArrowDown: 1, ArrowRight: 1, ArrowUp: -1, ArrowLeft: -1 }[e.key];
  if (!step || !isOpen() || !scene || document.querySelector("dialog[open], #place.on")) return;
  e.preventDefault();
  const now = buttons.findIndex((b) => b.classList.contains("sel"));
  buttons[buttons.includes(document.activeElement) ? (now + step + buttons.length) % buttons.length : now].focus();
});
