// A character's own introduction, shown once, right after the character is created.
//   const intro = await introduction(host, "path/");
//   intro.progress(0);                 the town starts loading (leave out when it is loaded already)
//   await intro.show("courier");       resolves when the player enters the first town
//   intro.progress(0..1);              while it loads
// The bar follows the words: it fills exactly as far as the text has appeared. If the town needs longer than
// the story, the last line waits for it. "Enter" comes only when every word is there and the bar is full.
// side: where the figure stands. h: its height in the picture. x: moves it sideways. air: what moves in front.
// tone: the light of the scene on the figure.
const LOOK = {
  fighter: { grass: "brightness(.6)", side: "left", air: "dust", tone: "brightness(.84) saturate(.85)" }, helper: { grass: "saturate(.12) brightness(1.5)", side: "left", air: "snow", tone: "brightness(1.02) saturate(.8)" }, traveller: { side: "left", air: "dust" },
  warden: { grass: "sepia(.75) brightness(.62) hue-rotate(-22deg)", side: "right", air: "leaf", tone: "sepia(.25) brightness(.88)" }, linkbearer: { grass: "sepia(.45)", side: "left", h: 86, x: -3, air: "dust" }, reckoner: { grass: "sepia(.45) brightness(.95)", side: "left", h: 80, air: "leaf" },
  smith: { grass: "sepia(.7) brightness(.72) hue-rotate(-8deg)", side: "left", h: 80, air: "spark", tone: "sepia(.25) brightness(.93)" }, mender: { grass: "brightness(.6) hue-rotate(20deg)", side: "left", h: 80, air: "rain", tone: "brightness(.8) saturate(.85)" }, hearthkeeper: { grass: "sepia(.4) brightness(.6)", side: "left", h: 78, air: "spark", tone: "sepia(.3) brightness(.88)" },
  bellringer: { grass: "sepia(.4)", side: "left", h: 74, x: -1, air: "ring" }, storyteller: { side: "right", h: 91, low: 1, air: "eyes", tone: "brightness(.86)" }, courier: { grass: "saturate(.7)", side: "right", h: 76, x: -1, air: "rain", tone: "brightness(.86) saturate(.82)" },
};
const COUNT = { dust: 14, snow: 40, leaf: 9, spark: 18, rain: 34, ring: 4, eyes: 6 };
export async function introduction(host, base = "") {
  const data = await (await fetch(base + "introductions.json")).json();
  const el = document.createElement("section");
  el.className = "in";
  host.append(el);
  let frame, loaded = 1;
  const api = {
    data,
    progress(p) { loaded = Math.max(0, Math.min(1, p)); },
    show(id) {
      const who = data.characters.find(c => c.id === id), look = LOOK[id], town = data.firstTown.name;
      cancelAnimationFrame(frame);
      el.className = `in on ${look.side}`;
      el.style.cssText = `--h:${look.h ?? 84};--x:${look.x ?? 0};--low:${look.low ? 1 : 0};--tone:${look.tone ?? "brightness(1)"};--grass:${look.grass ?? "brightness(1)"}`;
      el.setAttribute("aria-label", `${who.name}, introduction`);
      const air = `<div class="in-air ${look.air}">${Array.from({ length: COUNT[look.air] }, (_, i) => { const r = k => ((Math.sin((i + 1) * k) * 9973) % 1 + 1) % 1; return `<i style="--a:${r(12.9).toFixed(3)};--b:${r(78.2).toFixed(3)};--c:${r(37.7).toFixed(3)}"></i>`; }).join("")}</div>`;
      el.innerHTML = `<img decoding="sync" class="in-scene" src="${base}scenes/${id}.webp" alt="">
        ${look.air === "eyes" ? air : ""}<div class="in-shade"></div>
        ${who.drawn === false ? "" : `<div class="in-who"><img decoding="sync" src="${base}people/${id}.webp" alt=""></div>`}
        ${look.air === "eyes" ? "" : air}
        ${look.low ? "" : [-4, 38, 68].map((x, i) => `<img decoding="sync" class="in-grass" style="left:${x}%;${i % 2 ? "scale:-1 1" : ""}" src="${base}art/grass.webp" alt="">`).join("")}
        <div class="in-border"></div>
        <div class="in-page"><h1></h1><div class="in-lines" aria-live="polite"></div><div class="in-go"><button type="button" class="in-next">Next</button></div></div>
        <div class="in-bar" role="progressbar" aria-label="Loading" aria-valuemin="0" aria-valuemax="100"><div></div></div>
        <button type="button" class="in-skip">Skip</button>`;
      const $ = q => el.querySelector(q), lines = $(".in-lines"), button = $(".in-next");
      $("h1").textContent = who.name;
      // Every word is laid out at once and only revealed, so the page never jumps.
      const pace = 42, pause = 850, words = [], starts = [];
      let clock = 0, sum = 0;
      for (const t of who.lines) {
        const p = document.createElement("p");
        p.ariaHidden = "true";
        starts.push({ p, at: clock });
        for (const w of t.replace(/[‘’]/g, "'").split(" ")) {
          const s = document.createElement("span");
          s.textContent = w;
          p.append(s, " ");
          words.push({ s, at: clock, from: sum, size: w.length });
          clock += w.length * pace + 45;
          sum += w.length;
        }
        starts.at(-1).end = clock;
        clock += pause;
        lines.append(p);
      }
      const end = starts.at(-1).end, last = starts.at(-1).at;
      return new Promise(enter => {
        let now = -700, before = performance.now(), full = 0;
        const close = () => { cancelAnimationFrame(frame); el.removeEventListener("click", tap); el.classList.remove("on"); enter(); };
        const draw = () => {
          let done = 0;
          for (const w of words) {
            if (now < w.at) break;
            w.s.classList.add("in-seen");
            done = w.from + w.size * Math.min(1, (now - w.at) / (w.size * pace));
          }
          for (const l of starts) if (now >= l.at) l.p.ariaHidden = null;
          el.style.setProperty("--p", done / sum);
          $(".in-bar").setAttribute("aria-valuenow", Math.round(done / sum * 100));
          if (now >= end && !full) {
            full = performance.now();
            el.classList.add("full");
            button.textContent = `Enter ${town}`;
          }
        };
        const step = t => {
          now += Math.min(100, t - before);
          before = t;
          if (loaded < 1) now = Math.min(now, last - 1);
          draw();
          if (!full) frame = requestAnimationFrame(step);
        };
        // Finishes the line that is being told, or starts the next one.
        const next = () => {
          const l = starts.find(l => now < l.end);
          if (l) now = now < l.at ? l.at : l.end;
        };
        const tap = e => { if (!e.target.closest("button")) next(); };
        el.addEventListener("click", tap);
        // A quick tap meant for the last line must not enter the town by mistake.
        button.onclick = () => { if (!full) next(); else if (performance.now() - full > 450) close(); };
        $(".in-skip").onclick = () => { if (loaded === 1) close(); else now = last - 1; };
        frame = requestAnimationFrame(t => { before = t; step(t); });
        button.focus({ preventScroll: true });
      });
    },
    hide() { cancelAnimationFrame(frame); el.classList.remove("on"); },
  };
  return api;
}
