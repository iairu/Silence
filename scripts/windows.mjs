// How long Windows needs to translate the game's shaders, which no other system shows: there
// every shader goes through Direct3D. Run by CI on a Windows machine.
//   node scripts/windows.mjs            each program of web/shaders.json
//   node scripts/windows.mjs --parts    also the largest ones without one function at a time
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { join } from "node:path";

const { chromium } = createRequire(import.meta.url)("playwright");
const { parts, programs } = JSON.parse(await readFile(join(import.meta.dirname, "..", "web", "shaders.json"), "utf8"));
const angle = process.platform === "win32" ? ["--use-angle=d3d11-warp"] : ["--use-angle=swiftshader", "--enable-unsafe-swiftshader"];
const browser = await chromium.launch({ args: [...angle, "--ignore-gpu-blocklist", "--disable-gpu-shader-disk-cache"] });
const page = await browser.newPage();
await page.evaluate(() => {
  const gl = document.createElement("canvas").getContext("webgl2");
  window.about = gl.getParameter(gl.getExtension("WEBGL_debug_renderer_info")?.UNMASKED_RENDERER_WEBGL ?? gl.RENDERER);
  const ext = gl.getExtension("KHR_parallel_shader_compile");
  window.take = async (vertex, fragment) => {
    const p = gl.createProgram();
    const began = performance.now();
    for (const [kind, text] of [[gl.VERTEX_SHADER, vertex], [gl.FRAGMENT_SHADER, fragment]]) {
      const s = gl.createShader(kind);
      gl.shaderSource(s, text);
      gl.compileShader(s);
      gl.attachShader(p, s);
    }
    gl.linkProgram(p);
    while (ext && !gl.getProgramParameter(p, ext.COMPLETION_STATUS_KHR)) await new Promise((r) => setTimeout(r, 5));
    const ok = gl.getProgramParameter(p, gl.LINK_STATUS);
    return [Math.round(performance.now() - began), ok ? "" : "FAILED " + gl.getProgramInfoLog(p).slice(0, 200)];
  };
});
console.log(await page.evaluate(() => window.about));
const take = (v, f) => page.evaluate(([v, f]) => window.take(v, f), [v, f]);
let all = 0;
const name = (f) => /pinned/.test(f) ? "filter" : /strokes_over/.test(f) ? "painted" : /apply_pbr/.test(f) ? "plain" : "small";
const times = [];
for (const [v, f] of programs) {
  const [ms, wrong] = await take(parts[v], parts[f]);
  all += ms;
  times.push([ms, v, f]);
  console.log(`${String(ms).padStart(6)} ms  ${name(parts[f])} ${parts[f].length} ${wrong}`);
}
console.log(`${String(all).padStart(6)} ms  all of them, one after the other`);

// Without one function: what is left tells what that function costs.
if (process.argv.includes("--parts")) {
  for (const kind of ["painted", "filter"]) {
    const [whole, v, f] = times.filter((t) => name(parts[t[2]]) === kind).sort((a, b) => b[0] - a[0])[0];
    const text = parts[f];
    console.log(`\n${kind}: ${whole} ms`);
    for (const m of text.matchAll(/^(\w+) (\w+)\([^;{]*\) \{$/gm)) {
      const [head, type, fn] = m;
      const end = text.indexOf("\n}\n", m.index);
      if (fn === "main" || type === "void" || end - m.index < 500) continue;
      const none = /^(float|vec\d|mat\d|int|uint|bool|ivec\d|uvec\d)$/.test(type) ? `${type}(0)` : null;
      if (!none) continue;
      const less = text.slice(0, m.index) + head + `\n    return ${none};` + text.slice(end);
      const [ms, wrong] = await take(parts[v], less);
      if (Math.abs(ms - whole) > whole * 0.04 || wrong) console.log(`${String(whole - ms).padStart(6)} ms  ${fn} ${wrong}`);
    }
  }
}
await browser.close();
