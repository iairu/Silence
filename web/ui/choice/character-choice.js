// The character choice screen.
//   import { characterChoice, frames } from "./character-choice.js";
//   const menu = characterChoice(host, { base: "ui/character-choice/", start: "warden", choose: id => …, back: () => … });
// Give frames(base) to the first loading bar of the whole game, so that nothing flashes in later.
import { characters } from "./characters.js";
const ART = ["background", "title", "frame", "name", "slot", "slot-on", "button", "button-on", "button-down"];
export const frames = (base = "") => [...ART.map(n => `${base}art/${n}.webp`), ...characters.flatMap(c => [`${base}faces/${c.id}.webp`, `${base}paintings/${c.id}.webp`])];
const GROUPS = ["", "Oath", "Hearth", "Song"];
const el = (tag, cls, ...kids) => { const e = document.createElement(tag); if (cls) e.className = cls; e.append(...kids); return e; };
const pic = (src, alt = "") => { const i = new Image(); i.decoding = "sync"; i.alt = alt; i.draggable = false; i.src = src; return i; };
let count = 0;
export function characterChoice(host, { base = "", start = "fighter", choose = () => {}, back } = {}) {
  const group = "character-" + ++count;
  const root = el("form", "cc");
  root.style.backgroundImage = `url(${base}art/background.webp)`;
  const title = el("h1", "cc-title", pic(base + "art/title.webp"), el("span", "", "Choose your character"));
  const art = el("div", "cc-art"), frame = el("div", "cc-frame");
  const paintings = new Map(characters.map(c => { const i = pic(`${base}paintings/${c.id}.webp`); art.append(i); return [c.id, i]; }));
  art.append(frame);
  // The roster: one row for those without a bond, and one for each bond.
  const list = el("fieldset", "cc-list", el("legend", "cc-hide", "Characters")), radios = [];
  for (const g of GROUPS) {
    const row = el("div", "cc-row", el("p", "cc-bond", g || "No bond yet"));
    for (const c of characters.filter(c => c.bond === g)) {
      const r = el("input"); r.type = "radio"; r.name = group; r.value = c.id; radios.push(r);
      row.append(el("label", "cc-pick", r, pic(`${base}faces/${c.id}.webp`), el("i", "off"), el("i", "on"), el("b", "", c.name)));
    }
    list.append(row);
  }
  const name = el("h2", "cc-name"), facts = el("dl", "cc-facts"), about = el("div", "cc-about", name, facts);
  about.setAttribute("aria-live", "polite");
  const go = el("button", "cc-go", el("span")); go.type = "submit";
  const buttons = el("div", "cc-buttons", go);
  if (back) { const b = el("button", "cc-back", el("span", "", "Back")); b.type = "button"; b.onclick = back; buttons.prepend(b); }
  root.append(title, art, list, about, buttons);
  for (const [k, v] of Object.entries({ frame: "frame", slot: "slot", on: "slot-on", name: "name", b: "button", bon: "button-on", bdown: "button-down" })) root.style.setProperty("--" + k, `url("${new URL(`${base}art/${v}.webp`, document.baseURI)}")`);
  host.append(root);
  let now;
  function show(id) {
    const c = characters.find(c => c.id === id) ?? characters[0];
    if (now === c.id) return;
    now = c.id;
    radios.find(r => r.value === now).checked = true;
    for (const [k, i] of paintings) i.classList.toggle("on", k === now);
    paintings.get(now).alt = `Drawing of the ${c.name}`;
    name.replaceChildren(el("span", "", c.name), ...(c.bond ? [el("small", "", "Leans towards " + c.bond)] : [el("small", "", "No bond yet")]));
    facts.replaceChildren(...[["Carries", c.weapon + "."], ["In a fight", c.fight], c.more].map(([a, b]) => el("div", "", el("dt", "", a), el("dd", "", b))));
    go.firstChild.textContent = "Choose " + c.name;
  }
  const step = d => { const i = characters.findIndex(c => c.id === now); show(characters[(i + d + characters.length) % characters.length].id); };
  root.onchange = e => show(e.target.value);
  root.onsubmit = e => { e.preventDefault(); choose(now); };
  // Left and right go through everyone. Up and down go to the picture above or below, wherever the layout put it.
  root.onkeydown = e => {
    if (e.key === "Escape" && back) { e.preventDefault(); return back(); }
    if (e.target.type !== "radio") return;
    if (e.key === "Enter") { e.preventDefault(); return root.requestSubmit(); }
    if (e.key !== "ArrowUp" && e.key !== "ArrowDown") return;
    e.preventDefault();
    const at = r => { const b = r.parentElement.getBoundingClientRect(); return [b.left + b.width / 2, b.top + b.height / 2]; }, [x, y] = at(e.target), s = e.key === "ArrowUp" ? -1 : 1;
    const to = radios.map(r => [r, ...at(r)]).filter(([, , v]) => (v - y) * s > 9).sort((a, b) => Math.abs(a[2] - y) + Math.abs(a[1] - x) * 2 - Math.abs(b[2] - y) - Math.abs(b[1] - x) * 2)[0];
    if (to) { to[0].focus(); show(to[0].value); }
  };
  let x0 = null;
  art.onpointerdown = e => { x0 = e.clientX; };
  art.onpointerup = e => { if (x0 !== null && Math.abs(e.clientX - x0) > 36) step(e.clientX < x0 ? 1 : -1); x0 = null; };
  show(start);
  return { el: root, show, get chosen() { return now; }, focus: () => radios.find(r => r.checked).focus(), remove: () => root.remove() };
}
