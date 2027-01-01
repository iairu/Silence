// Plays the built game for a moment in a real browser.
// Usage: node tests/browser.mjs [folder for pictures]
import { createServer } from "node:http";
import { readFile, mkdir } from "node:fs/promises";
import { createRequire } from "node:module";
import { extname, join, normalize } from "node:path";
import assert from "node:assert/strict";

const { chromium } = createRequire(import.meta.url)("playwright");
const pictures = process.argv[2] ?? "pictures";
await mkdir(pictures, { recursive: true });

const TYPES = {
  ".html": "text/html", ".js": "text/javascript", ".css": "text/css", ".wasm": "application/wasm",
  ".svg": "image/svg+xml", ".png": "image/png", ".webmanifest": "application/manifest+json",
};
// Drawings that had to come over the network after the first loading bar. The offline
// copy fetches them too, but not as pictures.
let late = null;
const server = createServer(async (req, res) => {
  if (["image", "font"].includes(req.headers["sec-fetch-dest"]) && !req.url.startsWith("/ui/places/")) late?.push(req.url);
  const path = normalize(new URL(req.url, "http://x").pathname);
  try {
    const file = join("dist", path.endsWith("/") ? path + "index.html" : path);
    const body = await readFile(file);
    res.writeHead(200, { "content-type": TYPES[extname(file)] ?? "application/octet-stream",
      // As on GitHub Pages. The game itself is too large for the store of some test machines.
      "cache-control": path.endsWith(".wasm") ? "no-store" : "max-age=600" }).end(body);
  } catch {
    res.writeHead(404).end();
  }
}).listen(0);
const url = `http://localhost:${server.address().port}/`;

// Software drawing, so it also runs on machines without a graphics card.
const browser = await chromium.launch({
  args: ["--use-gl=angle", "--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist"],
});
// Slow frames slow the game itself, so it is played small and only grows for pictures.
const SMALL = { width: 420, height: 240 };
const LARGE = { width: 844, height: 390 };
const context = await browser.newContext({ viewport: SMALL, hasTouch: true });
const page = await context.newPage();
const errors = [];
page.on("pageerror", (e) => errors.push(String(e)));
page.on("console", (m) => { if (m.type() === "error" || m.text().startsWith("%cERROR")) errors.push(m.text()); });

const item = (id) => page.locator(`#title [data-item=${id}]`);
// The main menu comes up under the painting, and can be used once that is gone.
const title = async () => {
  await item("new").waitFor({ timeout: 90_000 });
  await page.locator("#place").waitFor({ state: "hidden", timeout: 90_000 });
};
const choose = async (name) => {
  await page.getByRole("radio", { name }).check({ force: true });
  await picture("choice");
  await page.getByRole("button", { name: "Choose " + name }).click();
  if (await page.locator("#ask").isVisible()) await page.locator("#askYes").click();
  await page.locator("#intro h1", { hasText: name }).waitFor();
  await page.waitForTimeout(2000);
  await picture("introduction");
  await page.locator("#intro .in-skip").click();
  await page.locator("#title").waitFor({ state: "hidden" });
};
const start = async (id = "continue") => {
  await title();
  await item(id).click();
  if (id === "new") await choose("Warden");
  await page.waitForFunction(() => document.querySelector("#healthText").textContent.includes("/"), null, { timeout: 90_000 });
  await page.locator("#place").waitFor({ state: "hidden", timeout: 90_000 });
};
const health = () => page.locator("#healthText").textContent();
const redness = () => page.evaluate(() => Number(document.querySelector("#low").style.getPropertyValue("--low")));
const picture = async (name) => {
  await page.setViewportSize(LARGE);
  await page.waitForTimeout(1000);
  await page.screenshot({ path: join(pictures, name + ".png") });
  await page.setViewportSize(SMALL);
};

try {
  await page.goto(url);
  // Without a journey there is nothing to continue.
  await title();
  assert.equal(await item("continue").count(), 0);
  // Every drawing came with the first loading bar, so nothing flashes in later.
  late = [];
  await picture("title");
  await start("new");
  assert.equal(await page.locator("#title img").count(), 0);
  await picture("view-2.5d");

  // No bars or numbers unless asked for, and no red edges while healthy.
  assert.equal(await page.locator(".vitals").isVisible(), false);
  assert.equal(await redness(), 0);

  // The map opens in 2D, holds the game still, and closes again.
  await page.keyboard.press("m");
  await page.locator("#mapButton[aria-pressed=true]").waitFor();
  await page.waitForTimeout(3000);
  await picture("map");
  await page.keyboard.press("m");
  await page.locator("#mapButton[aria-pressed=false]").waitFor();

  // Resting saves the game. F interacts.
  await page.keyboard.press("f");
  await page.waitForFunction(() => localStorage.getItem("untitled-rpg.save"));

  // The menu opens, pauses, and closes by keyboard alone.
  await page.keyboard.press("Tab");
  await page.locator("#menu[open]").waitFor();
  await picture("menu");
  // Every drawing the menu asks for is there.
  for (const name of ["Skills", "Settings", "Controls", "Inventory"]) {
    await page.locator("#tab-" + name).click();
    await page.waitForFunction(() => [...document.querySelectorAll("#menu img")].every((i) => i.complete && i.naturalWidth > 0));
  }
  const before = await health();
  await page.waitForTimeout(500);
  assert.equal(await health(), before);
  await page.keyboard.press("Escape");
  await page.locator("#menu:not([open])").waitFor({ state: "attached" });
  await page.waitForTimeout(300);

  // Escape pauses in the middle of the screen, and everything stops, sound too.
  const pause = page.locator("#pause[open]");
  await page.keyboard.press("Escape");
  await pause.waitFor();
  await page.locator(".still").waitFor({ state: "attached" });
  await picture("paused");
  assert.equal(await page.locator("#cross i").isVisible(), false);
  // A page opened from there leads back there.
  await pause.getByRole("button", { name: "Settings" }).click();
  await page.locator("#menu[open]").waitFor();
  await page.keyboard.press("Escape");
  await pause.waitFor();
  await page.keyboard.press("Escape");
  await page.locator("#pause:not([open])").waitFor({ state: "attached" });
  await page.locator("#cross i").waitFor();

  // Enter opens the chat and closes it. It kept what the game said.
  await page.keyboard.press("Enter");
  await page.locator("#chat[open]", { hasText: "A new journey begins" }).waitFor();
  await picture("chat");
  await page.keyboard.press("Enter");
  await page.locator("#chat:not([open])").waitFor({ state: "attached" });

  // 3D and back, and in 3D forward is where the view looks.
  const spot = () => page.evaluate(async () => JSON.parse((await import("./game.js")).view()).at);
  await page.keyboard.press("v");
  await page.locator("#viewButton[aria-pressed=true]").waitFor();
  await page.evaluate(async () => { (await import("./input.js")).turn[0] = -Math.PI / 2; });
  const from = await spot();
  await page.keyboard.down("w");
  // As far as it takes, not as long: a slow machine draws only a few pictures a second.
  for (let i = 0; i < 100 && from[0] - (await spot())[0] < 1.2; i++) await page.waitForTimeout(100);
  await page.keyboard.up("w");
  const to = await spot();
  assert.ok(from[0] - to[0] > 1 && Math.abs(to[1] - from[1]) < 1, `3D walk went from ${from} to ${to}`);
  await picture("3d");
  await page.keyboard.press("v");
  await page.locator("#viewButton[aria-pressed=false]").waitFor();

  // A new character knows two abilities. The test level has them all.
  assert.equal(await page.locator("#spells button:not([hidden])").count(), 2);
  const level = async (name) => {
    await page.keyboard.press("b");
    await page.locator("#tab-Settings").click();
    await page.getByRole("button", { name }).click();
    await page.locator("#menu:not([open])").waitFor({ state: "attached" });
  };
  await level("Play the test level");
  await page.locator("#spells button:nth-child(7):not([hidden])").waitFor({ state: "attached" });

  // Every ability button answers, and Y and Z are the same one.
  const resting = (n) => page.locator(`#spells button:nth-child(${n}).resting`).waitFor({ state: "attached" });
  for (const [key, n] of [["q", 1], ["t", 4], ["g", 5], ["z", 6], ["x", 7]]) {
    await page.keyboard.press(key);
    await resting(n);
  }
  await page.keyboard.press("y");
  await page.locator("#feed", { hasText: "Mend: ready in" }).waitFor();
  await page.keyboard.press("e");
  await page.locator("#feed", { hasText: "No echo to let go" }).waitFor();
  await page.keyboard.press("r");
  await resting(3);
  await picture("abilities");
  await level("Back to my journey");
  await page.locator("#spells button:nth-child(7)[hidden]").waitFor({ state: "attached" });

  // Taking all red out with a curve takes it out of the picture; saving keeps it.
  await page.keyboard.press("F2");
  await page.locator("#debug button", { hasText: "Reset all curves" }).click();
  await page.getByRole("slider", { name: "Curves opacity" }).fill("1");
  await page.locator("#debug [data-line=r]").click();
  await page.locator("#debug circle").last().focus();
  for (let i = 0; i < 26; i++) await page.keyboard.press("Shift+ArrowDown");
  await page.locator("#debug .save").click();
  const reddest = async () => page.evaluate(async (png) => {
    const image = await createImageBitmap(await (await fetch("data:image/png;base64," + png)).blob());
    const c = new OffscreenCanvas(80, 80).getContext("2d");
    c.drawImage(image, 0, 200, 60, 80, 0, 0, 60, 80);
    return Math.max(...c.getImageData(0, 0, 60, 80).data.filter((_, i) => i % 4 === 0));
  }, (await page.screenshot()).toString("base64"));
  let red;
  for (let i = 0; i < 20 && !((red = await reddest()) < 4); i++) await page.waitForTimeout(1000);
  assert.ok(red < 4, `red is still ${red}`);
  const kept = () => page.evaluate(() => JSON.parse(localStorage.getItem("untitled-rpg.settings")).mapCurves.r);
  assert.deepEqual(await kept(), [[0, 0], [255, 0]]);
  await picture("curves");
  await page.locator("#debug button", { hasText: "Reset all curves" }).click();
  // Each blur keeps its own channel.
  await page.getByRole("button", { name: "Vertical blur: Green", exact: true }).click();
  await page.getByRole("slider", { name: "Horizontal blur size" }).fill("10");
  // A full gradient map from black to green leaves no red.
  const across = (name) => page.locator(`#debug [aria-label="Horizontal blur ${name}"]`);
  await across("opacity").fill("1");
  await across("saturation").fill("0.5");
  await across("gradient map").fill("1");
  for (const [k, color] of [["dark", "#000000"], ["middle", "#008000"], ["light", "#00ff00"]]) {
    await across(`gradient map ${k} colour`).fill(color);
  }
  for (let i = 0; i < 20 && !((red = await reddest()) < 4); i++) await page.waitForTimeout(1000);
  assert.ok(red < 4, `red is still ${red} under the gradient map`);
  await page.locator("#debug .save").click();
  await page.keyboard.press("Escape");
  await page.locator("#debug").waitFor({ state: "hidden" });
  assert.deepEqual(await kept(), [[0, 0], [255, 255]]);
  assert.deepEqual(await page.evaluate(() => JSON.parse(localStorage.getItem("untitled-rpg.settings")).mapSmear),
    {
      down: { channel: "g", size: 20.5, opacity: 0.95, saturation: 1, map: 0, colors: ["#1d1430", "#b68c2f", "#ffe3a8"] },
      across: { channel: "r", size: 10, opacity: 1, saturation: 0.5, map: 1, colors: ["#000000", "#008000", "#00ff00"] },
      tall: { channel: "b", size: 50, opacity: 0.25, saturation: 1, map: 0, colors: ["#1d1430", "#b68c2f", "#ffe3a8"] },
    });

  // B opens the inventory, switches to it from another page, and closes it.
  const inventory = page.locator("#menu[open] #tab-Inventory[aria-selected=true]");
  await page.keyboard.press("b");
  await inventory.waitFor();
  await page.locator("#tab-Skills").click();
  await page.keyboard.press("b");
  await inventory.waitFor();
  await page.keyboard.press("b");
  await page.locator("#menu:not([open])").waitFor({ state: "attached" });

  // Walking into the meadow gets you into a fight.
  // The menu's last word can come late on a slow machine; it must not drop the key.
  await page.keyboard.down("d");
  await page.evaluate(() => document.querySelector("#menu").dispatchEvent(new Event("close")));
  await page.waitForFunction((h) => document.querySelector("#healthText").textContent !== h, before, { timeout: 240_000 });
  await page.keyboard.up("d");
  await picture("fight");

  // A road shows its own painting on the way, and is there to walk on after it.
  const go = async (name) => {
    await page.keyboard.press("F2");
    await page.getByRole("combobox", { name: "Go to a place" }).selectOption({ label: name });
  };
  const at = (n) => page.waitForFunction(async (n) => JSON.parse((await import("./game.js")).view()).place === n
    && !document.querySelector("#place.on"), n, { timeout: 90_000 });
  await go("Noon Road");
  await page.locator("#place.on h2", { hasText: "Noon Road" }).waitFor();
  await at(61);
  await picture("road");
  await go("Noonstead");
  await page.locator("#place.on .say", { hasText: "Arriving in Noonstead" }).waitFor();
  await at(1);
  await page.waitForFunction(() => JSON.parse(localStorage.getItem("untitled-rpg.save")).place === "noonstead");

  // The player has fallen; the save says so, next to a healer.
  await page.evaluate(() => {
    const key = "untitled-rpg.save";
    const save = JSON.parse(localStorage.getItem(key));
    localStorage.setItem(key, JSON.stringify({ ...save, spirit: { x: 7.8, y: 15.8 } }));
    // The blurred layers are checked by now. Without them a slow machine plays the fights faster.
    const look = JSON.parse(localStorage.getItem("untitled-rpg.settings"));
    for (const layer of Object.values(look.mapSmear)) layer.opacity = 0;
    for (const layer of Object.values(look.smear)) layer.opacity = 0;
    localStorage.setItem("untitled-rpg.settings", JSON.stringify(look));
  });

  assert.deepEqual(late, []);

  // With the network gone, the installed copy still starts, save and all.
  await page.evaluate(() => navigator.serviceWorker.ready);
  await page.waitForFunction(() => caches.match("./ui/land/01-sky.webp"), null, { timeout: 60_000 });
  server.close();
  server.closeAllConnections();
  await context.setOffline(true);
  await page.reload();
  await title();
  assert.equal(await item("continue").textContent(), "Continue Noonstead");
  await start();

  // The healer talks, then lifts the player where they stand.
  assert.match(await health(), /^0 /);
  await page.keyboard.press("f");
  await page.locator("#talk").waitFor();
  await picture("healer");
  await page.locator("#near", { hasText: "Go on" }).click();
  await page.locator("#near", { hasText: "Stand up" }).click();
  await page.locator("#talk").waitFor({ state: "hidden" });
  assert.match(await health(), /^[1-9]/);

  // A place that was never fetched cannot be reached offline. One simply stays.
  await go("Honeyfold");
  await page.locator("#feed", { hasText: "The way could not be loaded" }).waitFor({ timeout: 60_000 });
  await at(1);

  // Half healthy shows nothing. The boars of the test level soon turn the edges red.
  assert.equal(await redness(), 0);
  await level("Play the test level");
  await page.keyboard.down("d");
  await page.waitForFunction(() => Number(document.querySelector("#low").style.getPropertyValue("--low")) > 0, null, { timeout: 240_000 });
  await page.keyboard.up("d");
  await picture("low-health");
  // Coming back saves the journey, a moment after one is there. Only then may the save be changed.
  await page.evaluate(() => localStorage.removeItem("untitled-rpg.save"));
  await level("Back to my journey");
  await page.waitForFunction(() => localStorage.getItem("untitled-rpg.save"));

  // Falling with no healer left ends the game; F starts a new one.
  await page.evaluate(() => {
    const key = "untitled-rpg.save";
    const save = JSON.parse(localStorage.getItem(key));
    save.unseen.wounds = [1, 1];
    localStorage.setItem(key, JSON.stringify({ ...save, spirit: { x: 7.8, y: 15.8 } }));
  });
  await page.reload();
  await start();
  await page.locator("#over").waitFor({ timeout: 90_000 });
  await page.locator("#near", { hasText: "Start a new game" }).waitFor({ timeout: 90_000 });
  await picture("game-over");
  await page.keyboard.press("f");
  await page.locator("#over").waitFor({ state: "hidden" });
  assert.match(await health(), /^100 /);

  // Leaving shows the place while it saves, then the title. Coming back shows it again.
  await page.locator("#menuButton").click();
  await page.locator("#pause button", { hasText: "Save and leave" }).click();
  await page.locator("#place h2", { hasText: "Noonstead" }).waitFor();
  await picture("leave");
  await title();
  assert.equal(await page.evaluate(() => JSON.parse(localStorage.getItem("untitled-rpg.save")).place), "noonstead");

  // A new journey asks first, then starts from the beginning.
  await page.evaluate(() => document.activeElement.blur());
  await page.keyboard.press("ArrowRight");
  await page.keyboard.press("ArrowRight");
  await page.keyboard.press("Enter");
  // Changing one's mind leads back, with the journey still there.
  await page.getByRole("button", { name: "Back" }).click();
  assert.equal(await item("continue").count(), 1);
  await item("new").click();
  await choose("Courier");
  await page.locator("#feed", { hasText: "A new journey begins" }).waitFor();
  await page.waitForFunction(() => JSON.parse(localStorage.getItem("untitled-rpg.save")).hero.who === "courier");
  assert.deepEqual(errors.filter((e) => !/ERR_INTERNET_DISCONNECTED|ERR_FAILED/.test(e)), []);
  console.log("The browser game works, online and offline.");
} catch (e) {
  await picture("failed").catch(() => {});
  console.error(errors.join("\n"));
  throw e;
} finally {
  await browser.close();
  server.close();
}
