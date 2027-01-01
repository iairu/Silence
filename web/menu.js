// The menu: gear, skills, settings, controls.
import { settings, change, KEYS, FIXED } from "./settings.js";
import { keyName, withKeys } from "./windows.js";
import { device } from "./input.js";

const TABS = ["Inventory", "Skills", "Settings", "Controls"];
/// Only there while the player is in the training yard.
const YARD = "Yard";
const dialog = document.querySelector("#menu");
const tabs = dialog.querySelector(".tabs");
const page = document.querySelector("#page");
let tab = "Inventory";
let game;

/// Makes an element. Text always goes in as text, never as markup.
export function el(tag, props = {}, ...children) {
  const e = document.createElement(tag);
  for (const [k, v] of Object.entries(props)) {
    if (k === "on") e.addEventListener("click", v);
    else if (k.includes("-") || k === "role") e.setAttribute(k, v);
    else e[k] = v;
  }
  e.append(...children.filter((c) => c != null));
  return e;
}
const button = (text, on, more = {}) => el("button", { type: "button", on, ...more }, text);

/// A drawing from ui/. The words beside it say the same, so it stays silent.
export const art = (name, className = "") => el("img", { src: `ui/${name}.webp`, alt: "", className, draggable: false, decoding: "sync" });
const icon = (name, bare) => art(name, bare ? "icon bare" : "icon");
/// Whatever is not listed here is a weapon.
const DRAWN = { Bow: "bow", Armour: "tunic", Charm: "amulet", "Fishing rod": "fish/rod", "Hand net": "fish/hand-net", "Long pole": "fish/long-pole", "Fish basket": "fish/fish-basket", "Bait tin": "fish/bait-tin" };
/// For fishing. Worth nothing as scrap, and without numbers.
const fishes = (item) => DRAWN[item.kind]?.startsWith("fish/");
/// The picture of a fish, or of what else came out of the water.
const FINDS = { "A boot": "boot", "A hat": "hat", "A plate": "plate", "Half a letter": "half-letter", "A very good spoon": "spoon", "A toy boat": "toy-boat" };
export const caught = (text) => "ui/fish/" + (Object.entries(FINDS).find(([k]) => text.startsWith(k))?.[1] ?? text.toLowerCase().replaceAll(" ", "-")) + ".webp";
export const ABILITY = ["spin", "let-go", "leap", "shout", "ward", "mend", "chorus"];

export function setup(api) {
  game = api;
  for (const name of [YARD, ...TABS]) {
    const t = button("", () => show(name), { role: "tab", id: "tab-" + name });
    t.append(art(name === YARD ? "controls" : name.toLowerCase()), name);
    tabs.append(t);
  }
  tabs.addEventListener("keydown", (e) => {
    const step = { ArrowRight: 1, ArrowLeft: -1 }[e.key];
    if (!step) return;
    const all = game.view()?.yard ? [YARD, ...TABS] : TABS;
    show(all[(all.indexOf(tab) + step + all.length) % all.length]);
    document.querySelector("#tab-" + tab).focus();
  });
  document.querySelector("#closeMenu").addEventListener("click", () => dialog.close());
  dialog.addEventListener("close", () => game.closed());
}

export const at = () => tab;
export const isOpen = () => dialog.open;
export const close = () => dialog.close();

export function open(name = tab) {
  if (!dialog.open) dialog.showModal();
  show(name);
}

function show(name) {
  tab = name;
  document.querySelector("#heading").textContent = name;
  for (const t of tabs.children) {
    t.hidden = t.id === "tab-" + YARD && !game.view()?.yard;
    const here = t.id === "tab-" + name;
    t.setAttribute("aria-selected", here);
    t.tabIndex = here ? 0 : -1;
  }
  page.setAttribute("aria-labelledby", "tab-" + name);
  page.scrollTop = 0;
  draw();
}

/// Rebuilds the open page, keeping the scroll position and the focused button.
export function draw() {
  if (!dialog.open) return;
  const top = page.scrollTop;
  const buttons = () => [...page.querySelectorAll("button, input")];
  const at = buttons().indexOf(document.activeElement);
  page.replaceChildren(...{ Yard: yard, Inventory: gear, Skills: skills, Settings: options, Controls: controls }[tab]());
  page.scrollTop = top;
  if (at >= 0) (buttons()[at] ?? buttons().at(-1) ?? page).focus();
}

const send = (command) => { game.command(command); };

function card(item, view, ...actions) {
  return el("div", { className: "item r" + item.rarity },
    icon(DRAWN[item.kind] ?? "sword"),
    el("strong", {}, item.name),
    fishes(item) ? el("small", {}, "For fishing") : el("small", {}, [item.junk ? "Junk" : view.rarities[item.rarity] ?? "Legendary", item.own ? "yours from the start" : item.kind, `power ${item.power}`].join(" · ")),
    item.trait && el("small", {}, item.trait),
    item.sign && el("small", { className: "sign" }, [item.past, item.sign].filter(Boolean).join(". ") + "."),
    actions.length ? el("div", { className: "row" }, ...actions) : null);
}

function gear() {
  const v = game.view();
  if (!v) return [el("p", {}, "Start the game first.")];
  const empty = (name, drawing) => el("div", { className: "item empty" }, icon(drawing), el("strong", {}, name), el("small", {}, "Nothing yet"));
  const worn = [card(v.weapon, v),
    v.armor ? card(v.armor, v) : empty("Armour", "no-tunic"),
    v.charm ? card(v.charm, v) : empty("Charm", "no-amulet"),
    ...v.tool ? [card(v.tool, v)] : []];
  return [
    el("p", {}, `${v.who}, level ${v.level}, ${Math.floor(v.xp * 100)}% of the way to the next. Meals: ${v.meals}. Next: ${v.goal}.`),
    el("p", {}, `Third blow in a row: ${v.third[0]}. It hits everything around you and ${v.third[1]}.`),
    el("h2", {}, "Wearing"),
    el("div", { className: "items" }, ...worn),
    v.weapon.moves ? el("p", {}, v.weapon.moves.idea) : null,
    v.weapon.moves ? el("ul", { className: "ways" }, ...["Press", "Hold and let go", "While running"].map((how, i) => el("li", {}, el("b", {}, how + ": "), v.weapon.moves.ways[i]))) : null,
    el("h2", {}, `Bag (${v.bag.length} of 24)`),
    v.bag.length ? null : el("p", {}, "Empty. Enemies and chests drop gear."),
    el("div", { className: "items" }, ...v.bag.map((i) => card(i, v,
      button("Wear", () => send({ do: "equip", id: i.id }), { "aria-label": "Wear " + i.name }),
      fishes(i) ? null : button("Salvage", () => send({ do: "salvage", id: i.id }), { "aria-label": "Salvage " + i.name })))),
    v.catch.length ? el("h2", {}, `In the basket (${v.catch.length} of 8)`) : null,
    v.catch.length ? el("p", {}, "Rest at a fire to fry what can be eaten.") : null,
    el("div", { className: "items seeds" }, ...v.catch.map((f) => el("div", { className: "item" },
      el("img", { className: "icon", src: caught(f.name), alt: "" }), el("strong", {}, f.name), el("small", {}, `${f.long} cm`)))),
    v.seeds.length ? el("h2", {}, "Seeds") : null,
    v.seeds.length ? el("p", {}, `${withKeys("Throw the one in hand {throw}.", device)} ${v.supper ? `From the last fire: ${v.supper.toLowerCase()}, until you sleep.` : ""}`) : null,
    el("div", { className: "items seeds" }, ...v.seeds.map((s) => el("div", { className: "item" + (s.hand ? " known" : "") },
      el("strong", {}, `${s.name} (${s.count})`),
      el("small", {}, `Thrown: ${s.thrown}.`), el("small", {}, s.eaten ? `Eaten: ${s.eaten}.` : "Nobody eats these."),
      el("div", { className: "row" },
        s.hand ? null : button("To hand", () => send({ do: "hold", seed: s.id }), { "aria-label": "Take to hand: " + s.name }),
        s.eaten ? button("Eat", () => send({ do: "taste", seed: s.id }), { disabled: !v.fire, "aria-label": "Eat " + s.name }) : null,
        button("Plant", () => send({ do: "plant", seed: s.id }), { "aria-label": "Plant " + s.name }))))),
    v.pockets.length ? el("h2", {}, "Pockets") : null,
    v.pockets.length ? el("p", {}, v.pockets.join(", ")) : null,
    ...v.laws ? laws(v.laws) : [],
    el("h2", {}, "Forge"),
    el("p", {}, `${v.forgeCost} scrap of one rarity make a new item of that rarity. Salvaged gear sometimes gives better scrap than it was.`),
    ...v.rarities.map((name, r) => el("div", { className: "setting" },
      el("span", {}, `${name} scrap: ${v.scrap[r]}`),
      el("div", { className: "row" }, ...v.kinds.map((kind, k) =>
        button(kind, () => send({ do: "forge", rarity: r, kind: k }),
          { disabled: v.scrap[r] < v.forgeCost, "aria-label": `Forge ${name} ${kind}` }))))),
  ].filter(Boolean);
}

// The two slips one holds together, as long as the page is open.
const slips = { who: null, must: null };

/// Two slips make a law. Everything else happens out there, with a nail.
function laws(l) {
  const half = (label, key) => el("div", { className: "setting", role: "group", "aria-label": label },
    el("span", {}, label),
    l[key].length ? el("div", { className: "row" }, ...l[key].map(([id, words]) =>
      button(words, () => { slips[key] = slips[key] === id ? null : id; draw(); }, { "aria-pressed": slips[key] === id }))) : el("span", {}, "You need the other half"));
  const words = (law) => ["who", "must"].map((k, i) => l[k].find(([id]) => id === law[i])?.[1]).join(" ");
  return [
    el("h2", {}, "Laws"),
    l.hand ? el("p", {}, withKeys(`In your hand: “${words(l.hand)}.” Hold {attack} in front of a door, a post or a tree to nail it up.`, device))
      : el("p", {}, "Put two slips together. Whoever is close to them has to obey, and so do you."),
    l.counts ? null : el("p", {}, "Nobody here cares about paper. Where you found it, they do."),
    l.up.length ? el("p", {}, withKeys(`Up here: ${l.up.map((u) => `“${u.join(" ")}.”`).join(" ")} {attack} tears it down.`, device)) : null,
    half("First half", "who"), half("Second half", "must"),
    el("div", { className: "row" },
      button("Put them together", () => send({ do: "law", law: [slips.who, slips.must] }), { disabled: !slips.who || !slips.must }),
      l.hand ? button("Put it away", () => send({ do: "law", law: null })) : null),
    el("p", {}, l.nails > 1 ? `You have ${l.nails} nails. One more law, and the oldest comes down.` : "You have one nail. A new law takes the old one down."),
  ];
}

function skills() {
  const v = game.view();
  if (!v) return [el("p", {}, "Start the game first.")];
  const branches = [...new Set(v.skills.map((s) => s.branch))];
  return [
    el("div", { className: "setting" },
      el("strong", {}, `${v.points} points to spend`),
      button("Take all points back", () => send({ do: "forget_all" }))),
    el("h2", {}, "Abilities"),
    el("div", { className: "items" }, ...v.abilities.map((a, i) => el("div", { className: "item" + (a.can ? "" : " empty") },
      icon(ABILITY[i]), el("strong", {}, a.name), el("span", { className: "key" }, "Key " + a.keys), el("small", {}, a.text), el("small", {}, a.can ? `Ready again after ${a.rest} s` : `You learn this at level ${a.from}`)))),
    el("h2", {}, "Skill points"),
    el("p", {}, "You gain a point with every level. Taking points back is always free."),
    ...branches.flatMap((b) => [
      el("h2", {}, b),
      el("div", { className: "items" }, ...v.skills.filter((s) => s.branch === b).map((s) =>
        el("div", { className: "item" + (s.known ? " known" : "") },
          icon(s.known ? s.branch.toLowerCase() : "unknown", true),
          el("strong", {}, s.name), el("small", {}, s.text),
          el("div", { className: "row" }, s.known ? "Learned" :
            button("Learn", () => send({ do: "learn", skill: s.id }),
              { disabled: !s.open || !v.points, "aria-label": "Learn " + s.name }))))),
    ]),
  ];
}

/// Nadir, in the test level: what they have written down, and what they should bring.
const HABITS = { normal: "Normal blows", charged: "Charged blows", running: "Sprinting attacks", far: "Shots from far away", dodging: "Dodging", parrying: "Parrying" };
export const habit = (id) => HABITS[id];
const hunt = { wish: null, two: false };
function nadir() {
  const choose = (label, key, items) => el("div", { className: "setting", role: "group", "aria-label": label }, el("span", {}, label),
    el("div", { className: "row" }, ...items.map(([id, name]) => button(name, () => { hunt[key] = id; draw(); }, { "aria-pressed": hunt[key] === id }))));
  return [
    choose("Nadir has an answer to", "wish", [[null, "What I use most"], ...Object.entries(HABITS)]),
    choose("How many answers", "two", [[false, "One"], [true, "Two"]]),
    el("div", { className: "setting" }, el("span", {}, "They learn from how you fight, and come back with an answer to it. Nothing here counts."),
      button("Meet Nadir", () => { send({ do: "hunt", ...hunt }); close(); })),
  ];
}

/// What was built last, and where one stands to see it.
const NEW = [["The night watch", 7, -49, -4], ["The white tower", 65, 52, 27]];

// What is chosen in the yard, as long as the page is open.
const pick = { foe: null, other: null, bet: null, stake: 5 };

/// The training yard: a shadow, how fast, and a bet with Bertil.
function yard() {
  const v = game.view(), y = v?.yard;
  if (!y) return [el("p", {}, "Rest at any fire, and then close your eyes.")];
  const has = (id) => y.met.some((m) => m.id === id);
  if (!has(pick.foe)) pick.foe = y.met[0]?.id ?? null;
  const two = pick.bet === "Both";
  if (!has(pick.other)) pick.other = y.met[1]?.id ?? pick.foe;
  const group = (label, key, items) => el("div", { className: "setting", role: "group", "aria-label": label }, el("span", {}, label),
    el("div", { className: "row" }, ...items.map((m) => button(m.name, () => { pick[key] = m.id; draw(); }, { "aria-pressed": pick[key] === m.id }))));
  const chosen = y.kinds.find((k) => k.id === pick.bet);
  const stake = Math.min(pick.stake, y.most, y.coins);
  const input = el("input", { type: "range", min: 1, max: Math.max(1, Math.min(y.most, y.coins)), step: 1, value: stake, "aria-label": "Coins to bet" });
  input.addEventListener("change", () => { pick.stake = Number(input.value); draw(); });
  const no = !chosen ? "" : y.coins < 1 ? "You have no coins." : y.bets < 1 ? "No more bets today. Rest first."
    : pick.bet === "WithThat" && !v.weapon.junk ? "Wear a junk weapon for this one." : "";
  return [
    el("p", {}, `Bertil, by the bench: “${y.said}”`),
    y.time ? el("p", {}, `Last time: ${y.time.toFixed(1)} s, ${y.dealt} damage, hit ${y.hits} ${y.hits === 1 ? "time" : "times"}.`) : null,
    y.met.length ? group("Shadow", "foe", y.met) : el("p", {}, "You haven't fought with anybody yet. Come back when you have."),
    group("A bet?", "bet", [{ id: null, name: "No" }, ...y.kinds]),
    chosen ? el("p", {}, `${chosen.rule}. Pays ${chosen.pays} times what you bet.`) : null,
    two && y.met.length ? group("The other one", "other", y.met) : null,
    chosen ? el("p", {}, `You have ${y.coins} coins. ${y.bets} of 3 bets left until you sleep.`) : null,
    chosen && !no ? el("div", { className: "setting" }, el("span", {}, `Coins to bet: ${stake}`), input) : null,
    no ? el("p", {}, no) : null,
    el("div", { className: "setting" },
      button("Begin", () => { send({ do: "face", foe: pick.foe, other: two ? pick.other : null, bet: chosen ? [pick.bet, stake] : null }); close(); }, { disabled: !pick.foe || !!no }),
      button("Open your eyes", () => { send({ do: "yard" }); close(); })),
    choice("Speed in the yard", "yardSpeed", [["Half", 0.5], ["Three quarters", 0.75], ["Normal", 1], ["Faster", 1.25]]),
    toggle("Show numbers", "yardNumbers"),
  ].filter(Boolean);
}

function choice(label, key, values) {
  return el("div", { className: "setting", role: "group", "aria-label": label },
    el("span", {}, label),
    el("div", { className: "row" }, ...values.map(([text, value]) =>
      button(text, () => { change({ [key]: value }); draw(); }, { "aria-pressed": settings[key] === value }))));
}

function slider(label, key, min, max, step) {
  const input = el("input", { type: "range", min, max, step, value: settings[key], "aria-label": label });
  input.addEventListener("change", () => change({ [key]: Number(input.value) }));
  return el("div", { className: "setting" }, el("span", {}, label), input);
}

function toggle(label, key) {
  return el("div", { className: "setting" }, el("span", {}, label),
    el("button", { type: "button", className: "switch", role: "switch", "aria-label": label, "aria-checked": settings[key],
      on: () => { change({ [key]: !settings[key] }); draw(); } }));
}

function options() {
  return [
    choice("View", "view", [["2.5D", "2.5D"], ["3D", "3D"]]),
    slider("Turning speed in 3D", "turnSpeed", 0.3, 2.5, 0.1),
    choice("Colours", "colours", [["Like the map", "map"], ["As before", "before"]]),
    toggle("Bars and numbers", "bars"),
    toggle("Something far away", "far"),
    toggle("Rich light and air", "glow"),
    toggle("Names of places on the screen", "zones"),
    toggle("Held blows can strike townsfolk", "strike"),
    choice("Game speed", "speed", [["Full", 1], ["85%", 0.85], ["70%", 0.7], ["50%", 0.5]]),
    choice("Text size", "size", [["Normal", 1], ["Large", 1.25], ["Largest", 1.5]]),
    toggle("High contrast", "contrast"),
    toggle("Frames per second", "rate"),
    toggle("Calm motion", "calm"),
    toggle("Sharpest picture (slower)", "sharp"),
    toggle("Swap touch sides", "mirror"),
    slider("Sounds", "volume", 0, 1, 0.05),
    slider("Music", "music", 0, 1, 0.05),
    el("h2", {}, "Art lab"),
    el("p", {}, "Compare versions of the look on everything at once."),
    choice("Base blend", "base", [["Difference", 0], ["Exclusion", 1], ["None", 2]]),
    choice("Show", "step", [["Finished", 0], ["Masks only", 1], ["Before colour", 2]]),
    slider("Brush strokes", "strokes", 0, 2, 0.25),
    slider("Overlay colour", "rich", 0, 2, 0.25),
    slider("Blur radius", "blur", 0.4, 2.6, 0.2),
    game.playing() ? el("div", { className: "setting" }, el("span", {}, "Debug: curves and blur (F2)"), button("Open", () => game.debug(), { "aria-label": "Open the debug panel" })) : null,
    game.playing() ? el("div", { className: "setting" }, el("span", {}, "Debug: levels and colour balance (F4)"), button("Open", () => game.tones(), { "aria-label": "Open levels and colour balance" })) : null,
    game.playing() && !game.view().yard ? el("h2", {}, "Testing") : null,
    game.playing() && !game.view().yard ? el("div", { className: "setting" },
      el("span", {}, game.view().demo ? "You are in the Warden's meadow. Nothing here counts." : "The Warden's meadow, with every ability. Nothing in it counts."),
      button(game.view().demo ? "Back to my journey" : "Play the test level", () => { send({ do: game.view().demo ? "return" : "demo" }); close(); })) : null,
    game.playing() && !game.view().yard && !game.view().demo ? el("div", { className: "setting" },
      el("span", {}, "Go straight to a new place. Your journey goes on from there."),
      el("div", { className: "row" }, ...NEW.map(([name, place, x, y]) => button(name, () => { send({ do: "go", place, at: { x, y } }); close(); })))) : null,
    ...(game.playing() && !game.view().yard ? nadir() : []),
    el("h2", {}, "Progress"),
    el("div", { className: "setting" }, el("span", {}, "Progress is saved on this device."),
      game.playing() ? button("Save and leave", () => game.leave()) : null),
  ].filter(Boolean);
}

const NAMES = {
  up: "Up", down: "Down", left: "Left", right: "Right", attack: "Attack, hold for a heavy one",
  guard: "Guard with a dash, just in time to parry", jump: "Jump", dodge: "Dodge with one key, if you like", sprint: "Sprint",
  eat: "Eat", throw: "Throw the seed in hand", map: "Map", menu: "Inventory and the other pages", skills: "Skills", settings: "Settings", controls: "Controls",
  chat: "Chat", pause: "Pause, as Escape does",
  view: "Switch between 2.5D and 3D", lookLeft: "Turn left in 3D", lookRight: "Turn right in 3D", further: "Camera further away", closer: "Camera closer",
};

function controls() {
  const row = (name) => {
    const b = button(keyName(settings.keys[name]), () => {
      b.textContent = "Press a key…";
      const take = (e) => {
        e.preventDefault();
        e.stopImmediatePropagation();
        if (e.code !== "Escape" && !FIXED[e.code]) {
          const keys = { ...settings.keys };
          // A key does one thing: whoever had it gets the old key instead.
          const other = Object.keys(keys).find((k) => keys[k] === e.code);
          if (other) keys[other] = keys[name];
          keys[name] = e.code;
          change({ keys });
        }
        draw();
      };
      addEventListener("keydown", take, { capture: true, once: true });
    }, { "aria-label": `${NAMES[name]}: ${keyName(settings.keys[name])}. Change key` });
    return el("div", { className: "setting" }, el("span", {}, NAMES[name]), b);
  };
  return [
    el("p", {}, "Press a direction twice to dodge that way, such as W and W again. Mouse: left attacks, right dashes behind your guard. Arrow keys also move. Without a mouse, attacks turn to the nearest enemy."),
    el("p", {}, "In 3D, the mouse, a finger on the picture or the right stick turns the view. Opening anything frees the mouse at once. The mouse wheel, two fingers or the keys below move the camera closer or further away."),
    el("p", {}, "Gamepad: X attack, left shoulder guard, B dodge, press the right stick to jump, right shoulder sprint, A use, Y eat, start button pause, back button map. In menus the directional pad moves, A picks and B goes back. Directional pad: four abilities, three more while holding the right shoulder."),
    el("p", {}, "Touch: drag the stick past its edge to sprint."),
    ...[["Pause", "Escape"], ["Inventory", "B or I"], ["Interact", "F"], ["Abilities, explained under Skills", "Q, E, R, T, G, Y or Z, X"]].map(([name, key]) => el("div", { className: "setting" },
      el("span", {}, name), el("span", {}, key))),
    ...Object.keys(NAMES).map(row),
    button("Reset keys", () => { change({ keys: { ...KEYS } }); draw(); }),
  ];
}
