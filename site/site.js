// "Son basılan kazanır" kuralının küçük bir denemesi. Hiçbir şey saklanmaz, gönderilmez.
const demo = document.getElementById("demo");
const canvas = document.getElementById("lanes");
const sees = document.getElementById("sees");
const caps = [...demo.querySelectorAll("[data-key]")];
const colors = ["#2455C9", "#9C2C6B"];
const names = ["A", "D"];
const SPAN = 5000;
// Her tuş için [başlangıç, bitiş] aralıkları; bitişi olmayan hâlâ sürüyor.
let held = [[], []];
let out = [[], []];
let down = [false, false];
let last = 0;
let drawing = false;
let touched = false;

const winner = () => (down[0] && down[1] ? last : down[0] ? 0 : down[1] ? 1 : -1);
const open = (list) => list.length > 0 && list[list.length - 1][1] === null;
function mark(list, on, now) {
  if (on && !open(list)) list.push([now, null]);
  if (!on && open(list)) list[list.length - 1][1] = now;
}

function draw(now) {
  const ratio = devicePixelRatio || 1;
  const { width, height } = canvas.getBoundingClientRect();
  canvas.width = Math.round(width * ratio);
  canvas.height = Math.round(height * ratio);
  const c = canvas.getContext("2d");
  c.scale(ratio, ratio);
  const x = (time) => width - 2 - ((now - time) / SPAN) * (width - 4);
  for (const k of [0, 1]) {
    const middle = caps[k].offsetTop - caps[0].offsetTop + 36;
    c.strokeStyle = "#A9B5BE";
    c.lineWidth = 1;
    c.beginPath();
    c.moveTo(0, middle);
    c.lineTo(width, middle);
    c.stroke();
    c.fillStyle = c.strokeStyle = colors[k];
    c.lineWidth = 2;
    const bar = ([from, to], paint) => {
      const left = Math.max(1, x(from));
      const right = x(to ?? now);
      if (right > 1) paint(left, middle - 20, Math.max(1, right - left), 40);
    };
    for (const s of held[k]) bar(s, (...r) => c.strokeRect(...r));
    for (const s of out[k]) bar(s, (...r) => c.fillRect(...r));
  }
}

function frame() {
  const now = performance.now();
  for (const lanes of [held, out])
    for (const k of [0, 1]) lanes[k] = lanes[k].filter((s) => s[1] === null || now - s[1] < SPAN);
  draw(now);
  drawing = [...held, ...out].some((list) => list.length > 0);
  if (drawing) requestAnimationFrame(frame);
}

function set(key, on) {
  if (down[key] === on) return;
  const now = performance.now();
  if (!touched) {
    touched = true;
    held = [[], []];
    out = [[], []];
  }
  down[key] = on;
  if (on) last = key;
  const shown = winner();
  for (const k of [0, 1]) {
    mark(held[k], down[k], now);
    mark(out[k], shown === k, now);
    caps[k].classList.toggle("held", down[k]);
    caps[k].classList.toggle("out", shown === k);
  }
  sees.textContent = shown < 0 ? demo.dataset.none : names[shown];
  if (!drawing) {
    drawing = true;
    requestAnimationFrame(frame);
  }
}

const release = () => { set(0, false); set(1, false); };
const codes = { KeyA: 0, KeyD: 1 };
addEventListener("keydown", (e) => {
  if (e.code in codes && !e.ctrlKey && !e.altKey && !e.metaKey) set(codes[e.code], true);
});
addEventListener("keyup", (e) => { if (e.code in codes) set(codes[e.code], false); });
addEventListener("blur", release);
caps.forEach((cap, k) => {
  cap.addEventListener("pointerdown", (e) => { cap.setPointerCapture(e.pointerId); set(k, true); });
  for (const end of ["pointerup", "pointercancel", "lostpointercapture"]) cap.addEventListener(end, () => set(k, false));
  cap.addEventListener("contextmenu", (e) => e.preventDefault());
});

// İlk dokunuşa kadar hazır bir örnek durur.
function sample() {
  const now = performance.now();
  const at = (...pairs) => pairs.map(([a, b]) => [now - a, now - b]);
  held = [at([4400, 2900], [2400, 900]), at([3900, 3400], [1900, 1400])];
  out = [at([4400, 3900], [3400, 2900], [2400, 1900], [1400, 900]), at([3900, 3400], [1900, 1400])];
  draw(now);
}
sample();
addEventListener("resize", () => { if (!touched) sample(); else if (!drawing) draw(performance.now()); });
