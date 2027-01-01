// The music, and small sounds made on the spot.
import { settings, onChange } from "./settings.js";
import { TUNES } from "./music-list.js";

let ctx;
/// The pause menu stops every sound where it is, and lets it go on from there.
let quiet = false;
export function silence(on) {
  quiet = on;
  if (on) ctx?.suspend();
  else ctx?.resume();
}

export function wake() {
  ctx ??= new AudioContext();
  if (quiet) return;
  if (ctx.state === "suspended") ctx.resume();
  tune();
}

/// The tune that should play: a name from music-list.js, or none. A tune is loaded only
/// when it is first wanted, and goes over softly into the next one.
let wanted;
let now; // { name, level, source }
export function music(name) {
  wanted = TUNES[name] ? name : null;
  tune();
}

/// The music steps back, so that the player's own heart can be heard.
let hushed = false;
export function hush(on) {
  hushed = on;
  tune();
}

async function tune() {
  if (!ctx) return;
  const loud = document.hidden ? 0 : settings.music * (hushed ? 0.25 : 1);
  if (now?.name === wanted || !wanted) return now && (wanted ? fade(now, loud) : end());
  end();
  if (!loud) return;
  const mine = now = { name: wanted, level: ctx.createGain() };
  mine.level.gain.value = 0;
  mine.level.connect(ctx.destination);
  try {
    const file = await fetch(`music/${mine.name}.mp3`);
    if (!file.ok) throw new Error("No tune");
    const buffer = await ctx.decodeAudioData(await file.arrayBuffer());
    if (now !== mine) return;
    mine.source = ctx.createBufferSource();
    const [loopStart, loopEnd] = TUNES[mine.name];
    Object.assign(mine.source, { buffer, loop: true, loopStart, loopEnd });
    mine.source.connect(mine.level);
    mine.source.start();
    tune();
  } catch {
    // Silence is fine. The next change of place, or setting, tries again.
    if (now === mine) now = null;
  }
}

const fade = (t, loud) => t.level.gain.setTargetAtTime(loud, ctx.currentTime, 0.6);

function end() {
  if (!now) return;
  fade(now, 0);
  now.source?.stop(ctx.currentTime + 4);
  now = null;
}
onChange(tune);
document.addEventListener("visibilitychange", tune);

function tone(type, from, to, time, loud, wait = 0) {
  const t = ctx.currentTime + wait;
  const o = ctx.createOscillator();
  const g = ctx.createGain();
  o.type = type;
  o.frequency.setValueAtTime(from, t);
  o.frequency.exponentialRampToValueAtTime(to, t + time);
  g.gain.setValueAtTime(loud * settings.volume, t);
  g.gain.exponentialRampToValueAtTime(0.0001, t + time);
  o.connect(g).connect(ctx.destination);
  o.start(t);
  o.stop(t + time);
}

/// Water: noise that closes like a hand.
function splash(time, loud) {
  const t = ctx.currentTime;
  const noise = ctx.createBuffer(1, Math.ceil(ctx.sampleRate * time), ctx.sampleRate);
  noise.getChannelData(0).forEach((_, i, all) => { all[i] = Math.random() * 2 - 1; });
  const [s, f, g] = [ctx.createBufferSource(), ctx.createBiquadFilter(), ctx.createGain()];
  s.buffer = noise;
  f.type = "lowpass";
  f.frequency.setValueAtTime(1600, t);
  f.frequency.exponentialRampToValueAtTime(260, t + time);
  g.gain.setValueAtTime(loud * settings.volume, t);
  g.gain.exponentialRampToValueAtTime(0.0001, t + time);
  s.connect(f).connect(g).connect(ctx.destination);
  s.start(t);
}

const sounds = {
  swing: () => tone("sine", 420, 180, 0.09, 0.12),
  heavy: () => tone("sine", 300, 80, 0.2, 0.3),
  round: () => tone("sine", 260, 620, 0.16, 0.22),
  jump: () => tone("sine", 240, 430, 0.13, 0.12),
  land: () => tone("sine", 130, 70, 0.08, 0.16),
  dash: () => tone("sine", 700, 160, 0.16, 0.2),
  flow: () => [660, 880, 1320].forEach((f, i) => tone("sine", f, f, 0.16, 0.14, i * 0.05)),
  crash: () => { tone("square", 120, 45, 0.2, 0.25); tone("triangle", 90, 40, 0.3, 0.4); },
  toll: () => { tone("sine", 196, 190, 1.4, 0.22); tone("sine", 523, 515, 0.9, 0.07); },
  caw: () => { tone("sawtooth", 620, 430, 0.12, 0.1); tone("sawtooth", 600, 400, 0.14, 0.1, 0.16); },
  stole: () => tone("sawtooth", 500, 900, 0.18, 0.12),
  struck: () => { tone("triangle", 190, 70, 0.16, 0.4); tone("sine", 520, 300, 0.2, 0.08, 0.05); },
  hit: () => tone("triangle", 220, 90, 0.1, 0.35),
  hurt: () => tone("sawtooth", 160, 60, 0.22, 0.25),
  block: () => tone("square", 180, 140, 0.08, 0.12),
  parry: () => { tone("triangle", 1250, 1900, 0.25, 0.3); tone("sine", 620, 950, 0.35, 0.3); },
  release: () => { tone("sine", 140, 720, 0.3, 0.4); tone("triangle", 280, 1100, 0.35, 0.2, 0.04); },
  slam: () => tone("sine", 110, 35, 0.35, 0.5),
  burst: () => { tone("triangle", 260, 620, 0.1, 0.25); tone("square", 900, 300, 0.06, 0.06, 0.03); },
  clue: () => [440, 587].forEach((f, i) => tone("sine", f, f, 0.35, 0.13, i * 0.12)),
  late: () => [330, 262].forEach((f, i) => tone("sine", f, f * 0.97, 0.4, 0.16, i * 0.16)),
  died: () => tone("triangle", 300, 70, 0.3, 0.25),
  got: () => tone("sine", 700, 1050, 0.1, 0.2),
  eat: () => tone("sine", 400, 520, 0.15, 0.2),
  level: () => [523, 659, 784, 1046].forEach((f, i) => tone("triangle", f, f, 0.3, 0.25, i * 0.09)),
  rest: () => [392, 523, 659].forEach((f, i) => tone("sine", f, f, 0.5, 0.2, i * 0.12)),
  cast: () => { tone("triangle", 330, 660, 0.2, 0.22); tone("sine", 495, 990, 0.25, 0.14, 0.05); },
  wait: () => tone("sine", 170, 150, 0.09, 0.2),
  ready: () => tone("sine", 880, 1100, 0.18, 0.08),
  beat: () => { tone("sine", 70, 42, 0.14, 0.5); tone("sine", 62, 38, 0.16, 0.35, 0.2); },
  lifted: () => [330, 440, 660].forEach((f, i) => tone("sine", f, f, 0.6, 0.18, i * 0.15)),
  healerHurt: () => tone("triangle", 420, 190, 0.3, 0.22),
  lost: () => [392, 311, 233].forEach((f, i) => tone("sine", f, f * 0.97, 0.9, 0.2, i * 0.22)),
  over: () => [220, 165, 110].forEach((f, i) => tone("sine", f, f * 0.94, 1.4, 0.3, i * 0.4)),
  learned: () => [523, 784].forEach((f, i) => tone("sine", f, f, 0.4, 0.16, i * 0.14)),
  began: () => [330, 440].forEach((f, i) => tone("sine", f, f, 0.6, 0.18, i * 0.15)),
  wade: () => splash(0.25, 0.12),
  deep: () => splash(0.6, 0.3),
  nailed: () => [0, 0.16, 0.32].forEach((t) => { tone("square", 1900, 700, 0.03, 0.1, t); tone("sine", 210, 120, 0.1, 0.22, t); }),
  torn: () => { tone("sawtooth", 2600, 900, 0.16, 0.05); tone("sawtooth", 1500, 500, 0.2, 0.04, 0.05); },
  law: () => tone("triangle", 392, 330, 0.3, 0.1),
  obeyed: () => { tone("triangle", 587, 440, 0.14, 0.14); },
  fishCast: () => { tone("sine", 900, 300, 0.25, 0.05); splash(0.25, 0.1); },
  fishNod: () => tone("sine", 520, 430, 0.07, 0.08),
  fishBite: () => { splash(0.35, 0.22); tone("sine", 330, 160, 0.16, 0.25); },
  fishTug: () => splash(0.3, 0.12),
  fishRight: () => tone("triangle", 440, 620, 0.12, 0.16),
  fishSnapped: () => { tone("square", 1400, 500, 0.05, 0.12); tone("sine", 260, 120, 0.3, 0.12, 0.05); },
  fishGone: () => tone("sine", 300, 180, 0.25, 0.12),
  fishLanded: () => { splash(0.5, 0.25); [523, 659, 784].forEach((f, i) => tone("sine", f, f, 0.25, 0.16, 0.1 + i * 0.09)); },
  fell: () => tone("sine", 300, 50, 0.8, 0.4),
};

export function play(name) {
  if (ctx?.state === "running" && settings.volume > 0) sounds[name]?.();
}
