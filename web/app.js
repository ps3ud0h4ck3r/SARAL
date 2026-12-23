import init, { check_source, compile_source, run_source, run_source_with_keys, version } from "./pkg/saral.js";

const starter = `GAME "SARAL Web"
BACKGROUND "assets/background.png"
PLAYER player
POSITION player AT 120 220
DRAW RECTANGLE 60 60 AT 120 220
SHOW "Use Play to run the SARAL program."
`;

const examples = {
  hello: `SHOW "Hello from the real SARAL WebAssembly runtime!"
name = "SARAL"
score = 100
SHOW "Name: " + name
SHOW "Score: " + score
`,
  math: `a = 12
b = 8
total = a + b
SHOW "Total = " + total
`,
  loop: `repeat 5:
    SHOW "SARAL says hello!"
`,
  game: `GAME "Keyboard Demo"
PLAYER player
POSITION player AT 350 200
if KEY PRESSED "ARROWLEFT":
    MOVE player TO 300 200
if KEY PRESSED "ARROWRIGHT":
    MOVE player TO 400 200
DRAW RECTANGLE 60 60 AT 350 200
SCORE 10
`
};

const code = document.getElementById("code");
const out = document.getElementById("output");
const status = document.getElementById("status");
const lines = document.getElementById("lines");
const canvas = document.getElementById("gameCanvas");
const ctx = canvas.getContext("2d");
const gameStatus = document.getElementById("gameStatus");
const pressed = new Set();
let playing = false;
let frame = 0;
let lastFrame = 0;
let images = new Map();
let touchKeys = new Set();
let lastSource = "";
let audio = new Map();

function lineNumbers() {
  lines.innerHTML = code.value.split("\n").map((_, i) => `<span>${i + 1}</span>`).join("");
}

function setStatus(value) { status.textContent = value; }
function show(value) { out.textContent = value; }

function keyName(event) {
  const codeName = event.code.toUpperCase();
  if (codeName === "SPACE") return "SPACE";
  if (codeName.startsWith("ARROW")) return codeName;
  if (codeName === "ENTER") return "ENTER";
  if (codeName === "ESCAPE") return "ESCAPE";
  if (codeName.startsWith("KEY")) return codeName.slice(3);
  if (codeName.startsWith("DIGIT")) return codeName.slice(5);
  return codeName;
}

function clearCanvas() {
  ctx.clearRect(0, 0, canvas.width, canvas.height);
  ctx.fillStyle = "#08111f";
  ctx.fillRect(0, 0, canvas.width, canvas.height);
}

function number(value) {
  const n = Number(value);
  return Number.isFinite(n) ? n : 0;
}

function parseCommands(raw) {
  const text = [];
  const commands = [];
  for (const line of raw.split("\n")) {
    if (!line.startsWith("@")) {
      if (line) text.push(line);
      continue;
    }
    const parts = line.split("|");
    commands.push(parts);
  }
  return { text: text.join("\n"), commands };
}

function drawCommands(commands) {
  clearCanvas();
  const objects = new Map();
  let background = null;
  let score = null;
  let lives = null;
  let gameName = null;

  for (const p of commands) {
    switch (p[0]) {
      case "@GAME": gameName = p[1] || "SARAL Game"; break;
      case "@BACKGROUND": background = p.slice(1).join("|"); break;
      case "@POSITION": objects.set(p[1], { x: number(p[2]), y: number(p[3]), kind: "object" }); break;
      case "@MOVE": objects.set(p[1], { ...(objects.get(p[1]) || {}), x: number(p[2]), y: number(p[3]) }); break;
      case "@VELOCITY": {
        const o = objects.get(p[1]) || { x: 0, y: 0 };
        o.vx = number(p[2]); o.vy = number(p[3]); objects.set(p[1], o); break;
      }
      case "@PLAYER": {
        const o = objects.get(p[1]) || { x: 80, y: 80 };
        o.kind = "player"; objects.set(p[1], o); break;
      }
      case "@OBJECT": {
        const o = objects.get(p[1]) || { x: 80, y: 80 };
        o.kind = "object"; objects.set(p[1], o); break;
      }
      case "@CIRCLE":
        ctx.beginPath();
        ctx.arc(number(p[1]), number(p[2]), number(p[3]), 0, Math.PI * 2);
        ctx.fillStyle = "#6d5dfc";
        ctx.fill();
        break;
      case "@RECT":
        ctx.fillStyle = "#5dd6c0";
        ctx.fillRect(number(p[1]), number(p[2]), number(p[3]), number(p[4]));
        break;
      case "@SCORE": score = number(p[1]); break;
      case "@LIVES": lives = number(p[1]); break;
      case "@SPRITE": {
        const path = p.slice(2).join("|");
        if (!images.has(path)) {
          const image = new Image();
          image.src = path;
          images.set(path, image);
        }
        const o = objects.get(p[1]) || { x: 80, y: 80 };
        o.sprite = path; objects.set(p[1], o); break;
      }
      case "@SOUND": {
        const path = p.slice(1).join("|");
        if (!audio.has(path)) audio.set(path, new Audio(path));
        break;
      }
      case "@MUSIC": {
        const path = p.slice(1).join("|");
        if (!audio.has(path)) {
          const a = new Audio(path); a.loop = true; audio.set(path, a);
        }
        const a = audio.get(path);
        a.play().catch(() => {});
        break;
      }
      case "@STOP_MUSIC":
        for (const a of audio.values()) { a.pause(); a.currentTime = 0; }
        break;
      case "@GAME_OVER":
        playing = false; gameStatus.textContent = "Game Over"; break;
      case "@RESTART":
        break;
    }
  }

  if (background) {
    const image = images.get(background);
    if (image && image.complete && image.naturalWidth) {
      ctx.drawImage(image, 0, 0, canvas.width, canvas.height);
    }
  }

  for (const [name, o] of objects) {
    const x = o.x || 0;
    const y = o.y || 0;
    if (o.sprite) {
      const image = images.get(o.sprite);
      if (image && image.complete && image.naturalWidth) {
        ctx.drawImage(image, x, y, 64, 64);
        continue;
      }
    }
    ctx.fillStyle = o.kind === "player" ? "#ffcf5a" : "#6d5dfc";
    ctx.fillRect(x, y, 52, 52);
    ctx.fillStyle = "#08111f";
    ctx.font = "12px system-ui";
    ctx.fillText(name, x + 5, y + 30);
  }

  if (gameName || score !== null || lives !== null) {
    ctx.fillStyle = "rgba(8,17,31,.82)";
    ctx.fillRect(0, 0, canvas.width, 42);
    ctx.fillStyle = "#ffffff";
    ctx.font = "bold 16px system-ui";
    ctx.fillText(gameName || "SARAL", 16, 26);
    if (score !== null) ctx.fillText(`Score: ${score}`, 260, 26);
    if (lives !== null) ctx.fillText(`Lives: ${lives}`, 390, 26);
  }
}

function execute(source) {
  try {
    lastSource = source;
    const keys = [...new Set([...pressed, ...touchKeys])].join(",");
    const result = run_source_with_keys(source, keys);
    const parsed = parseCommands(result);
    show(parsed.text || "(program finished with no text output)");
    drawCommands(parsed.commands);
    return !result.startsWith("Runtime error:");
  } catch (error) {
    show(String(error));
    return false;
  }
}

function run() {
  const ok = execute(code.value);
  setStatus(ok ? "Ran successfully" : "Run failed");
  localStorage.setItem("saral-web-code", code.value);
}

function play(timestamp = 0) {
  if (!playing) return;
  if (timestamp - lastFrame >= 33) {
    execute(code.value);
    frame++;
    lastFrame = timestamp;
  }
  requestAnimationFrame(play);
}

function togglePlay() {
  playing = !playing;
  if (playing) {
    gameStatus.textContent = "Playing";
    setStatus("Game running");
    lastFrame = 0;
    requestAnimationFrame(play);
  } else {
    gameStatus.textContent = "Paused";
    setStatus("Game paused");
  }
}

async function boot() {
  try {
    await init();
    code.value = localStorage.getItem("saral-web-code") || starter;
    lineNumbers();
    setStatus(`SARAL ${version()} WebAssembly ready`);
    gameStatus.textContent = "Ready";
    show("Real SARAL compiler, bytecode compiler, and Web runtime loaded.\nPress Run or Play.");
    clearCanvas();
  } catch (error) {
    setStatus("WebAssembly failed to load");
    show(String(error));
  }
}

function check() {
  const result = check_source(code.value);
  show(result);
  setStatus(result === "OK" ? "Valid SARAL" : "Needs attention");
}

function compile() {
  const result = compile_source(code.value);
  show(result);
  setStatus(result.startsWith("OK") ? "Compiled" : "Compile error");
}

code.addEventListener("input", () => {
  localStorage.setItem("saral-web-code", code.value);
  lineNumbers();
});

code.addEventListener("keydown", event => {
  if (event.key === "Tab") {
    event.preventDefault();
    const a = code.selectionStart;
    const b = code.selectionEnd;
    code.value = code.value.slice(0, a) + "  " + code.value.slice(b);
    code.selectionStart = code.selectionEnd = a + 2;
    lineNumbers();
  }
  if ((event.ctrlKey || event.metaKey) && event.key === "Enter") {
    event.preventDefault();
    run();
  }
});

window.addEventListener("keydown", event => {
  pressed.add(keyName(event));
  if (playing) event.preventDefault();
});
window.addEventListener("keyup", event => pressed.delete(keyName(event)));

document.getElementById("runBtn").onclick = run;
document.getElementById("playBtn").onclick = togglePlay;
document.getElementById("checkBtn").onclick = check;
document.getElementById("clearBtn").onclick = () => show("");
document.getElementById("newBtn").onclick = () => {
  code.value = starter;
  localStorage.setItem("saral-web-code", code.value);
  lineNumbers();
  setStatus("New project");
};

document.querySelectorAll("[data-example]").forEach(button => {
  button.onclick = () => {
    code.value = examples[button.dataset.example];
    localStorage.setItem("saral-web-code", code.value);
    lineNumbers();
    setStatus("Example loaded");
    execute(code.value);
  };
});

document.getElementById("compileBtn")?.addEventListener("click", compile);

document.querySelectorAll("[data-key]").forEach(button => {
  const key = button.dataset.key;
  const press = event => {
    event.preventDefault();
    touchKeys.add(key);
    if (!playing) run();
  };
  const release = event => {
    event.preventDefault();
    touchKeys.delete(key);
  };
  button.addEventListener("pointerdown", press);
  button.addEventListener("pointerup", release);
  button.addEventListener("pointercancel", release);
  button.addEventListener("pointerleave", release);
});

window.addEventListener("blur", () => {
  pressed.clear();
  touchKeys.clear();
});

boot();
