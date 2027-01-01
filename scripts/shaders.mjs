// Plays through a few places of dist/ and writes down every shader the game hands to the
// graphics card, so that the page can have them translated while it loads.
//   node scripts/shaders.mjs          writes web/shaders.json
//   node scripts/shaders.mjs --check  only says whether that file is still right
import { createServer } from "node:http";
import { readFile, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { extname, join } from "node:path";

const { chromium } = createRequire(import.meta.url)("playwright");
const root = join(import.meta.dirname, "..");
const TYPES = { ".html": "text/html", ".js": "text/javascript", ".css": "text/css", ".wasm": "application/wasm", ".json": "application/json" };
const server = createServer(async (ask, answer) => {
  const path = new URL(ask.url, "http://x").pathname;
  // The page must not prepare anything here, or what it knows already would count as used.
  if (path === "/shaders.json") return answer.end('{"parts":[],"programs":[]}');
  try {
    const file = await readFile(join(root, "dist", path.endsWith("/") ? path + "index.html" : path));
    answer.writeHead(200, { "content-type": TYPES[extname(path) || ".html"] ?? "application/octet-stream" }).end(file);
  } catch { answer.writeHead(404).end(); }
}).listen(0);
const browser = await chromium.launch({ args: ["--use-gl=angle", "--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist"] });
const page = await (await browser.newContext({ viewport: { width: 300, height: 200 }, serviceWorkers: "block" })).newPage();
await page.addInitScript(() => {
  window.programs = [];
  const gl = WebGL2RenderingContext.prototype;
  const { shaderSource, attachShader, linkProgram } = gl;
  gl.shaderSource = function (s, text) { s.text = text; return shaderSource.call(this, s, text); };
  gl.attachShader = function (p, s) { (p.parts ??= []).push(s.text); return attachShader.call(this, p, s); };
  // Only the game's own canvas counts: not the page's brush, and not what was warmed up.
  gl.linkProgram = function (p) { if (this.canvas.id === "game") window.programs.push(p.parts); return linkProgram.call(this, p); };
});
await page.goto(`http://localhost:${server.address().port}/`);
await page.locator("#title [data-item=new]").click({ timeout: 90_000 });
await page.locator("#choice .cc-go").click();
await page.locator(".in-skip").click();
await page.evaluate(async () => { window.game = await import("./game.js"); });
const settle = async () => { await page.waitForFunction(() => !document.querySelector("#place.on"), null, { timeout: 90_000 }); await page.waitForTimeout(1500); };
await settle();
await page.keyboard.press("v");
await page.waitForTimeout(1500);
await page.evaluate(() => window.game.command('{"do":"know_all"}'));
for (const place of [6, 23, 52, 30]) {
  await page.evaluate((place) => window.game.command(JSON.stringify({ do: "go", place })), place);
  await page.waitForTimeout(800);
  await settle();
}
const seen = await page.evaluate(() => window.programs);
await browser.close();
server.close();

const parts = [...new Set(seen.flat())].sort();
const programs = [...new Set(seen.map((p) => p.map((text) => parts.indexOf(text)).join()))].sort().map((p) => p.split(",").map(Number));
const text = JSON.stringify({ parts, programs });
const file = join(root, "web", "shaders.json");
if (process.argv.includes("--check")) {
  const same = text === await readFile(file, "utf8").catch(() => "");
  console.log(same ? "The shaders are up to date." : "web/shaders.json is old: run node scripts/shaders.mjs");
  process.exit(same ? 0 : 1);
}
await writeFile(file, text);
console.log(`${programs.length} programs, ${parts.length} shaders, ${(text.length / 1e3).toFixed(0)} kB`);
