// What lies over the game besides the inventory: the pause menu and the chat.
// Also how keys are called, so that every hint can name the right one.
import { settings } from "./settings.js";
import { el } from "./menu.js";

const KEPT = "untitled-rpg.chat";
const MOST = 200;
const pauseBox = document.querySelector("#pause");
const chatBox = document.querySelector("#chat");
const list = chatBox.querySelector("ol");

let opened = 0;
/// The pause menu. Each choice closes it and does one thing.
export const pause = {
  isOpen: () => pauseBox.open,
  close: () => pauseBox.close(),
  /// `held` says that an Escape may still be down, which must not close it again.
  open(held) {
    opened = held ? performance.now() : -1000;
    pauseBox.showModal();
    pauseBox.querySelector("button").focus();
  },
  setup(choices, closed) {
    pauseBox.querySelector("div").append(...choices.map(([text, does]) =>
      el("button", { type: "button", on: () => { pauseBox.returnValue = text; pauseBox.close(text); does?.(); } }, text)));
    // The press that opened it must not close it at once.
    pauseBox.addEventListener("cancel", (e) => { if (performance.now() - opened < 250) e.preventDefault(); });
    pauseBox.addEventListener("close", () => { const by = pauseBox.returnValue; pauseBox.returnValue = ""; closed(by); });
  },
};

/// The chat keeps what people said, what the player answered, and every message.
let lines = [];
try { lines = JSON.parse(localStorage.getItem(KEPT)) ?? []; } catch { /* a private window */ }

const line = ([who, text]) => el("li", { className: who ? "" : "told" }, who ? el("b", {}, who) : null, text);
export const chat = {
  isOpen: () => chatBox.open,
  close: () => chatBox.close(),
  open() {
    list.replaceChildren(...lines.length ? lines.map(line) : [el("li", { className: "told" }, "Nothing yet. What people tell you is kept here.")]);
    chatBox.showModal();
    list.scrollTop = list.scrollHeight;
    list.focus();
  },
  setup(closed) {
    chatBox.querySelector("button").addEventListener("click", () => chatBox.close());
    chatBox.addEventListener("close", closed);
  },
  /// `who` is empty for messages nobody spoke.
  add(who, text) {
    const last = lines.at(-1);
    if (!text || (last && last[0] === who && last[1] === text)) return;
    lines.push([who, text]);
    lines = lines.slice(-MOST);
    try { localStorage.setItem(KEPT, JSON.stringify(lines)); } catch { /* a private window */ }
  },
  forget() {
    lines = [];
    try { localStorage.removeItem(KEPT); } catch { /* a private window */ }
  },
};

const SHORT = { "": "None", Space: "Space", ShiftLeft: "Shift", ShiftRight: "Right Shift", ControlLeft: "Ctrl", ControlRight: "Right Ctrl", AltLeft: "Alt",
  Comma: "comma", Period: "full stop", Tab: "Tab", Enter: "Enter", ArrowUp: "up arrow", ArrowDown: "down arrow", ArrowLeft: "left arrow", ArrowRight: "right arrow" };
/// A key as people call it.
export const keyName = (code) => SHORT[code] ?? code.replace(/^Key|^Digit/, "").replace(/([a-z])([A-Z0-9])/g, "$1 $2");

const BUTTONS = {
  touch: { dodge: "the Dodge button", guard: "the Guard button", attack: "the Attack button", eat: "the Eat button", throw: "the Throw button", interact: "the button in the middle", bag: "Menu" },
  pad: { dodge: "B", guard: "the left shoulder button", attack: "X", eat: "Y", throw: "the right trigger", interact: "A", bag: "Start" },
};
const TWICE = () => `${keyName(settings.keys.up)} twice`;
const MOUSE = { attack: "left click or ", guard: "right click or " };

/// Fills {dodge}, {guard} and the like with what the player would press right now.
export const withKeys = (text, device) => text.replace(/\{(\w+)\}/g, (_, name) =>
  `(${BUTTONS[device]?.[name] ?? (name === "dodge" && !settings.keys.dodge ? TWICE() : null) ?? (name === "interact" ? "F" : name === "bag" ? "B" : (MOUSE[name] ?? "") + keyName(settings.keys[name] ?? name))})`);

/// The compass. Its N is where the ground painting has its top.
const dial = document.querySelector("#compass");
const WAYS = ["north", "north-east", "east", "south-east", "south", "south-west", "west", "north-west"];
let pointed = "";
/// `ahead` is how far the picture is turned, in radians; `facing` is east and south.
export function compass(ahead, [x, y]) {
  const own = Math.atan2(x, -y);
  const key = `${ahead.toFixed(2)} ${own.toFixed(2)}`;
  if (key === pointed) return;
  pointed = key;
  dial.style.setProperty("--ahead", `${-ahead}rad`);
  dial.style.setProperty("--own", `${own}rad`);
  const way = `You face ${WAYS[((Math.round(own / (Math.PI / 4)) % 8) + 8) % 8]}`;
  if (dial.getAttribute("aria-label") !== way) dial.setAttribute("aria-label", way);
}
