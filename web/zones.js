// The name of a place appears on the screen when one walks into it, and smaller the names
// of its parts on the way through. Never in a fight or a talk, and the same name not twice
// within half a minute.
const box = document.querySelector("#zone");
const [large, under] = box.children;

let place = 0;
let part = null;
/// What waits for a quiet moment: { text, under, part }.
let next = null;
const seen = new Map();
let until = 0;
let hiding;

function show({ text, below, small }) {
  const now = performance.now();
  if (small && now - (seen.get(text) ?? -1e9) < 30000) return;
  seen.set(text, now);
  box.classList.toggle("small", small);
  large.textContent = text;
  under.textContent = below;
  under.hidden = !below;
  box.classList.add("on");
  clearTimeout(hiding);
  const long = small ? 2600 : 4200;
  hiding = setTimeout(() => box.classList.remove("on"), long);
  until = now + long + 700;
}

/// `name` is what the place is called, `quiet` is false while something else matters more.
export function walk(view, name, quiet, wanted) {
  if (!wanted) { box.classList.remove("on"); next = null; [place, part] = [view.place, view.part]; return; }
  if (view.place !== place) {
    [place, part] = [view.place, view.part];
    next = [{ text: name, below: view.under, small: false }];
    if (part) next.push({ text: part, below: "", small: true });
  } else if (view.part !== part) {
    part = view.part;
    // The name of the whole place comes first. Of its parts only the newest counts.
    next = (next ?? []).filter((n) => !n.small);
    if (part) next.push({ text: part, below: "", small: true });
  }
  if (!quiet) { box.classList.remove("on"); until = 0; return; }
  if (next?.length && performance.now() > until) show(next.shift());
}

/// Back in the main menu nothing stays on the screen, and the next start names the place again.
export function clear() {
  box.classList.remove("on");
  [place, part, next, until] = [0, null, null, 0];
  seen.clear();
}
