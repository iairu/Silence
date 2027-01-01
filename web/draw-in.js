// A painting that paints itself over its parchment drawing while the game loads.
// const d = drawIn(canvas, { keep: .12 });
// d.load({ concept, finished, strokes });  d.progress(0.4);  await d.finish();
// The drawing shows first. Colour starts as soon as the finished painting has arrived.
// load({ ..., back: true }) starts with the finished painting and takes the colour away again, back to the drawing.
// progress() takes the real loading progress, 0 to 1. The brush follows it smoothly and never runs ahead.
const VS = `#version 300 es
in vec2 a;out vec2 v;void main(){v=vec2(a.x*.5+.5,.5-a.y*.5);gl_Position=vec4(a,0,1);}`;
const FS = `#version 300 es
precision highp float;in vec2 v;out vec4 o;uniform sampler2D C,F,S;uniform float p,keep,ready;
float lum(vec3 c){return dot(c,vec3(.3,.59,.11));}
void main(){
  vec3 c=texture(C,v).rgb;if(ready<.5){o=vec4(c,1);return;}
  vec3 f=texture(F,v).rgb,wide=textureLod(F,v,4.5).rgb;
  float s=texture(S,v).r+(lum(c)-.4)*.035,q=p*1.20+.03;          // the cloth's own grain roughens each stroke
  float wash=smoothstep(s-.02,s+.10,q)*step(.0001,p),brush=smoothstep(s+.065,s+.105,q);
  vec3 thin=mix(c,wide*(.45+1.05*lum(c)),.62);                    // a thin wash of colour, the drawing still shows
  vec3 x=mix(mix(c,thin,wash),f,brush);
  float wet=brush*(1.-smoothstep(s+.105,s+.19,q));x=mix(x,x*x*(3.-2.*x),wet*.45)+wet*.025;   // fresh paint is a little richer
  o=vec4(mix(x,c,keep*brush),1);                                  // a little parchment always stays
}`;
// Fetched first, so that the graphics card may use the picture wherever the game is hosted.
const picture = async url => {
  const r = await fetch(url); if (!r.ok) throw new Error(url + " " + r.status);
  const i = new Image(), u = URL.createObjectURL(await r.blob()); i.src = u;
  try { await i.decode(); } finally { URL.revokeObjectURL(u); } return i;
};
export function drawIn(canvas, { keep = .12 } = {}) {
  const calm = matchMedia("(prefers-reduced-motion: reduce)").matches;
  let gl, U = {}, tex = [], turn = 0, goal = 0, at = 0, raf = 0, last = 0, ready = 0, imgs = [], wait = [], flat = null, back = false;
  canvas.width = 1920; canvas.height = 1080;
  function setup() {
    gl = canvas.getContext("webgl2", { alpha: false, antialias: false, powerPreference: "low-power" });
    if (!gl) { flat = canvas.getContext("2d"); return; }
    const P = gl.createProgram();
    for (const [t, s] of [[gl.VERTEX_SHADER, VS], [gl.FRAGMENT_SHADER, FS]]) { const h = gl.createShader(t); gl.shaderSource(h, s); gl.compileShader(h); gl.attachShader(P, h); }
    gl.linkProgram(P); gl.useProgram(P);
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer()); gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
    const a = gl.getAttribLocation(P, "a"); gl.enableVertexAttribArray(a); gl.vertexAttribPointer(a, 2, gl.FLOAT, false, 0, 0);
    for (const k of ["C", "F", "S", "p", "keep", "ready"]) U[k] = gl.getUniformLocation(P, k);
    tex = [0, 1, 2].map(i => { const t = gl.createTexture(); gl.activeTexture(gl.TEXTURE0 + i); gl.bindTexture(gl.TEXTURE_2D, t); gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, 1, 1, 0, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array([58, 32, 20, 255])); for (const e of [gl.TEXTURE_WRAP_S, gl.TEXTURE_WRAP_T]) gl.texParameteri(gl.TEXTURE_2D, e, gl.CLAMP_TO_EDGE); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, i === 1 ? gl.LINEAR_MIPMAP_LINEAR : gl.LINEAR); return t; });
    gl.uniform1i(U.C, 0); gl.uniform1i(U.F, 1); gl.uniform1i(U.S, 2);
  }
  function put(i, img) { imgs[i] = img; if (!gl) return; gl.activeTexture(gl.TEXTURE0 + i); gl.bindTexture(gl.TEXTURE_2D, tex[i]); gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, img); if (i === 1) gl.generateMipmap(gl.TEXTURE_2D); }
  function draw() {
    if (!imgs[0]) return; const ink = back ? 1 - at : at;
    if (!gl) { const w = canvas.width, h = canvas.height; flat.globalAlpha = 1; flat.drawImage(imgs[0], 0, 0, w, h); if (ready) { flat.globalAlpha = ink * (1 - keep); flat.drawImage(imgs[1], 0, 0, w, h); } return; }
    gl.viewport(0, 0, canvas.width, canvas.height); gl.uniform1f(U.p, ink); gl.uniform1f(U.keep, keep); gl.uniform1f(U.ready, ready); gl.drawArrays(gl.TRIANGLES, 0, 3);
  }
  function step(now) {
    raf = 0; const dt = Math.min(.12, (now - last) / 1000 || .016); last = now;
    if (ready) { const gap = goal - at; at = calm ? goal : gap < .0015 ? goal : at + Math.min(gap, Math.max(gap * 5, .22) * dt); draw(); }
    if (ready && at >= 1) wait.splice(0).forEach(f => f());
    if (ready && at !== goal) wake();
  }
  function wake() { if (!raf) { raf = requestAnimationFrame(t => { if (!last || t - last > 200) last = t - 16; step(t); }); } }
  setup();
  canvas.addEventListener("webglcontextlost", e => { e.preventDefault(); cancelAnimationFrame(raf); raf = 0; });
  canvas.addEventListener("webglcontextrestored", () => { setup(); imgs.forEach((m, i) => m && put(i, m)); draw(); wake(); });
  return {
    async load({ concept, finished, strokes, shown, back: undo = false }) {
      const mine = ++turn; ready = 0; at = goal = 0; back = undo; wait.splice(0).forEach(f => f());
      const later = Promise.all([picture(finished), picture(strokes)]); later.catch(() => {});
      const c = await picture(concept); if (mine !== turn) return false;
      put(0, c); if (!undo) { draw(); shown?.(); }
      const [f, s] = await later; if (mine !== turn) return false;
      put(1, f); put(2, s); ready = 1; draw(); if (undo) shown?.(); wake(); return true;
    },
    progress(p) { p = Math.max(0, Math.min(1, p)); if (p < goal) at = Math.min(at, p); goal = p; if (ready) { if (p === at) draw(); wake(); } },
    // The last strokes are finished before the screen goes away.
    finish() { goal = 1; if (ready && at >= 1) return Promise.resolve(); wake(); return new Promise(f => wait.push(f)); },
    set keep(k) { keep = k; draw(); }, get keep() { return keep; },
  };
}
