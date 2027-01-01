// The graphics card has to translate every shader once. On Windows that takes seconds for the
// large ones, and whoever asks for a result too early makes the whole window stand still. So
// they are translated here while the game loads, two at a time, and nobody asks before they
// are done. The game then gets exactly these programs instead of having its own made.

const AT_ONCE = 2;
const TAKES_PROGRAM = [
  "getProgramParameter", "getProgramInfoLog", "getUniformBlockIndex", "uniformBlockBinding", "getUniformLocation",
  "useProgram", "deleteProgram", "getActiveUniform", "getActiveUniforms", "getActiveUniformBlockParameter",
  "getActiveUniformBlockName", "getUniformIndices", "getActiveAttrib", "getAttribLocation", "getFragDataLocation",
  "getUniform", "isProgram", "validateProgram", "transformFeedbackVaryings", "bindAttribLocation",
];

/// Hands the game a finished program whenever it is about to make the same one.
function handOver(gl, ready) {
  const own = {};
  for (const n of ["shaderSource", "compileShader", "getShaderParameter", "getShaderInfoLog", "attachShader", "linkProgram"]) own[n] = gl[n].bind(gl);
  const sources = new Set([...ready.keys()].flatMap((k) => k.split("\0")));
  const text = new WeakMap(), put = new WeakMap(), stands = new WeakMap();
  const waits = (s) => sources.has(text.get(s));
  gl.shaderSource = (s, t) => { text.set(s, t); if (!sources.has(t)) own.shaderSource(s, t); };
  gl.compileShader = (s) => { if (!waits(s)) own.compileShader(s); };
  gl.getShaderParameter = (s, what) => waits(s) && what === gl.COMPILE_STATUS ? true : own.getShaderParameter(s, what);
  gl.getShaderInfoLog = (s) => waits(s) ? "" : own.getShaderInfoLog(s);
  gl.attachShader = (p, s) => { put.set(p, [...(put.get(p) ?? []), s]); };
  gl.linkProgram = (p) => {
    const shaders = put.get(p) ?? [];
    const key = shaders.map((s) => text.get(s)).join("\0");
    const done = ready.get(key);
    // Every program is handed out once, since it remembers what it was used with.
    ready.delete(key);
    if (done) return void stands.set(p, done);
    for (const s of shaders) {
      if (waits(s)) {
        own.shaderSource(s, text.get(s));
        own.compileShader(s);
      }
      own.attachShader(p, s);
    }
    own.linkProgram(p);
  };
  for (const n of TAKES_PROGRAM) {
    const plain = gl[n].bind(gl);
    gl[n] = (p, ...rest) => plain(stands.get(p) ?? p, ...rest);
  }
}

/// `tell` gets how many are done, and of how many.
export async function warmUp(canvas, tell) {
  // The same wishes as the game has, because it gets this very context.
  const gl = canvas.getContext("webgl2", { antialias: false });
  if (!gl) return;
  const asks = gl.getExtension("KHR_parallel_shader_compile");
  const { parts, programs } = await (await fetch("shaders.json")).json();
  const shader = (kind, text) => {
    const s = gl.createShader(kind);
    gl.shaderSource(s, text);
    gl.compileShader(s);
    return s;
  };
  const ready = new Map();
  const left = [...programs];
  let done = 0;
  const one = async () => {
    for (let next; (next = left.shift());) {
      const [vertex, fragment] = next.map((n) => parts[n]);
      const p = gl.createProgram();
      const both = [shader(gl.VERTEX_SHADER, vertex), shader(gl.FRAGMENT_SHADER, fragment)];
      both.forEach((s) => gl.attachShader(p, s));
      gl.linkProgram(p);
      do await new Promise((r) => setTimeout(r, 30));
      while (asks && !gl.isContextLost() && !gl.getProgramParameter(p, asks.COMPLETION_STATUS_KHR));
      if (gl.getProgramParameter(p, gl.LINK_STATUS)) ready.set(vertex + "\0" + fragment, p);
      both.forEach((s) => gl.deleteShader(s));
      tell(++done, programs.length);
    }
  };
  await Promise.all(Array.from({ length: asks ? AT_ONCE : 1 }, one));
  handOver(gl, ready);
}
