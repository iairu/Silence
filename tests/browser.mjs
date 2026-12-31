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
const server = createServer(async (req, res) => {
  const path = normalize(new URL(req.url, "http://x").pathname);
  try {
    const file = join("dist", path.endsWith("/") ? path + "index.html" : path);
    const body = await readFile(file);
    res.writeHead(200, { "content-type": TYPES[extname(file)] ?? "application/octet-stream" }).end(body);
  } catch {
    res.writeHead(404).end();
  }
}).listen(0);
const url = `http://localhost:${server.address().port}/`;

// Software drawing, so it also runs on machines without a graphics card.
const browser = await chromium.launch({
  args: ["--use-gl=angle", "--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist"],
});
const context = await browser.newContext({ viewport: { width: 844, height: 390 }, hasTouch: true });
const page = await context.newPage();
const errors = [];
page.on("pageerror", (e) => errors.push(String(e)));
page.on("console", (m) => { if (m.type() === "error") errors.push(m.text()); });

const start = async () => {
  await page.locator("#play").click({ timeout: 90_000 });
  await page.waitForFunction(() => document.querySelector("#healthText").textContent.includes("/"));
};
const health = () => page.locator("#healthText").textContent();
const picture = (name) => page.screenshot({ path: join(pictures, name + ".png") });

try {
  await page.goto(url);
  await start();
  await picture("view-2.5d");

  // The view folds flat and stays so after a reload.
  await page.keyboard.press("v");
  await page.waitForTimeout(3000);
  assert.equal(await page.locator("#viewButton").textContent(), "View: 2D");
  await picture("view-2d");

  // Resting saves the game.
  await page.keyboard.press("e");
  await page.waitForFunction(() => localStorage.getItem("untitled-rpg.save"));

  // The menu opens, pauses, and closes by keyboard alone.
  await page.keyboard.press("Tab");
  await page.locator("#menu[open]").waitFor();
  await picture("menu");
  const before = await health();
  await page.waitForTimeout(500);
  assert.equal(await health(), before);
  await page.keyboard.press("Escape");
  await page.locator("#menu:not([open])").waitFor({ state: "attached" });
  await page.waitForTimeout(300);

  // Walking into the meadow gets you into a fight.
  // The menu's last word can come late on a slow machine; it must not drop the key.
  await page.keyboard.down("d");
  await page.evaluate(() => document.querySelector("#menu").dispatchEvent(new Event("close")));
  await page.waitForFunction((h) => document.querySelector("#healthText").textContent !== h, before, { timeout: 20_000 });
  await page.keyboard.up("d");
  await picture("fight");

  // The player has fallen; the save says so, next to a healer.
  await page.evaluate(() => {
    const key = "untitled-rpg.save";
    const save = JSON.parse(localStorage.getItem(key));
    localStorage.setItem(key, JSON.stringify({ ...save, spirit: { x: 7.8, y: 15.8 } }));
  });

  // With the network gone, the installed copy still starts, save and all.
  await page.evaluate(() => navigator.serviceWorker.ready);
  server.close();
  server.closeAllConnections();
  await context.setOffline(true);
  await page.reload();
  await page.locator("#play").waitFor({ timeout: 90_000 });
  assert.equal(await page.locator("#play").textContent(), "Continue");
  await start();
  assert.equal(await page.locator("#viewButton").textContent(), "View: 2D");

  // The healer talks, then lifts the player where they stand.
  assert.match(await health(), /^0 /);
  await page.keyboard.press("e");
  await page.locator("#talk").waitFor();
  await picture("healer");
  await page.locator("#near", { hasText: "Go on" }).click();
  await page.locator("#near", { hasText: "Stand up" }).click();
  await page.locator("#talk").waitFor({ state: "hidden" });
  assert.match(await health(), /^[1-9]/);
  assert.deepEqual(errors, []);
  console.log("The browser game works, online and offline.");
} catch (e) {
  await picture("failed").catch(() => {});
  console.error(errors.join("\n"));
  throw e;
} finally {
  await browser.close();
  server.close();
}
