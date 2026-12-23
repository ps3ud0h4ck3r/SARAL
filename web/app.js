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
document.getElementById("newBtn")?.addEventListener("click", () => {
  code.value = starter;
  localStorage.setItem("saral-web-code", code.value);
  lineNumbers();
  setStatus("New project");
});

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



const defaultProject = {
  name: "Star Catcher",
  things: [
    { id: "player", label: "Cat", icon: "🐱", role: "Player", type: "PLAYER", x: 120, y: 220 },
    { id: "star", label: "Star", icon: "⭐", role: "Collectible", type: "OBJECT", x: 420, y: 180 },
    { id: "coin", label: "Coin", icon: "🪙", role: "Points", type: "OBJECT", x: 560, y: 260 },
    { id: "ground", label: "Ground", icon: "🌳", role: "Platform", type: "OBJECT", x: 120, y: 360 }
  ],
  scoreStart: 0,
  touchScore: 1,
  moveStar: true,
  playSound: false,
  extraRules: []
};

let projectState = JSON.parse(localStorage.getItem("saral-project-state") || "null") || structuredClone(defaultProject);

function saveProjectState() {
  localStorage.setItem("saral-project-state", JSON.stringify(projectState));
}

function quote(value) {
  return '"' + String(value).replace(/\\/g, "\\\\").replace(/"/g, '\\"') + '"';
}

function buildProjectSource() {
  const player = projectState.things.find(t => t.type === "PLAYER") || projectState.things[0];
  const objects = projectState.things.filter(t => t.type === "OBJECT");
  const star = projectState.things.find(t => t.id === "star") || objects[0];

  const lines = [
    'GAME ' + quote(projectState.name),
    'BACKGROUND "assets/background.png"'
  ];

  if (player) {
    lines.push('PLAYER ' + player.id);
    lines.push('POSITION ' + player.id + ' AT ' + player.x + ' ' + player.y);
  }

  for (const obj of objects) {
    lines.push('OBJECT ' + obj.id);
    lines.push('POSITION ' + obj.id + ' AT ' + obj.x + ' ' + obj.y);
  }

  lines.push('SCORE ' + projectState.scoreStart);
  lines.push('WHEN START:');
  if (player) lines.push('    POSITION ' + player.id + ' AT ' + player.x + ' ' + player.y);
  lines.push('    SCORE ' + projectState.scoreStart);

  if (player && star) {
    lines.push('WHEN ' + player.id + ' TOUCHES ' + star.id + ':');
    lines.push('    SCORE ' + projectState.touchScore);
    if (projectState.moveStar) lines.push('    POSITION ' + star.id + ' AT 500 120');
    if (projectState.playSound) lines.push('    SOUND "assets/collect.wav"');
  }

  return lines.join("\n") + "\n";
}

function syncProjectToCode({run = false} = {}) {
  const source = buildProjectSource();
  code.value = source;
  lastSource = source;
  localStorage.setItem("saral-web-code", source);
  lineNumbers();
  saveProjectState();
  if (run) {
    execute(source);
    setStatus("Project updated and ran");
  } else {
    setStatus("Project updated");
  }
}

function renderThings() {
  const card = document.getElementById("thingsCard");
  const character = card.querySelector(".character-card");
  card.querySelectorAll(".thing").forEach(n => n.remove());

  for (const thing of projectState.things) {
    const n = document.createElement("div");
    n.className = "thing";
    n.dataset.thing = thing.id;
    n.innerHTML = '<span class="thing-icon">' + thing.icon + '</span><div><b>' + thing.label + '</b><small>' + thing.role + '</small></div><button class="thing-more" aria-label="' + thing.label + ' options">•••</button>';

    n.addEventListener("click", event => {
      if (event.target.closest(".thing-more")) {
        openThingEditor(thing.id);
        return;
      }
      card.querySelectorAll(".thing").forEach(x => x.classList.remove("selected"));
      n.classList.add("selected");
      document.getElementById("guideHeading").textContent = thing.label + " selected";
      document.getElementById("guideText").textContent = "This object is part of your SARAL project. Use its options to change its position.";
      setStatus(thing.label + " selected");
    });
    card.insertBefore(n, character);
  }
}

function renderRules() {
  const list = document.getElementById("rulesList");
  const player = projectState.things.find(t => t.type === "PLAYER");
  const star = projectState.things.find(t => t.id === "star") || projectState.things.find(t => t.type === "OBJECT");

  list.innerHTML = "";

  const start = document.createElement("div");
  start.className = "rule";
  start.innerHTML =
    '<div class="rule-head green">When <span>🚩 Game Starts</span></div>' +
    '<button class="action action-player" data-action="place-player">🐱 Put ' + (player ? player.label : "Player") + ' at start</button>' +
    '<button class="action" data-action="score-zero">⭐ Set Score to ' + projectState.scoreStart + '</button>';
  list.appendChild(start);

  const touch = document.createElement("div");
  touch.className = "rule";
  touch.innerHTML =
    '<div class="rule-head orange">When <span>' + (player ? player.icon : "🐱") + ' ' + (player ? player.label : "Player") + ' touches ' + (star ? star.icon : "⭐") + ' ' + (star ? star.label : "Star") + '</span></div>' +
    '<button class="action purple" data-action="score-plus">🏆 Add ' + projectState.touchScore + ' to Score</button>' +
    '<button class="action blue" data-action="move-star">' + (projectState.moveStar ? "✦ Move Star to a new place" : "✦ Move Star is OFF") + '</button>' +
    '<button class="action pink" data-action="sound">🔊 Play sound ' + (projectState.playSound ? "ON" : "OFF") + '</button>';
  list.appendChild(touch);

  list.querySelectorAll("[data-action]").forEach(button => {
    button.addEventListener("click", () => {
      const action = button.dataset.action;
      if (action === "score-zero") projectState.scoreStart = projectState.scoreStart === 0 ? 5 : 0;
      if (action === "score-plus") projectState.touchScore = projectState.touchScore >= 10 ? 1 : projectState.touchScore + 1;
      if (action === "move-star") projectState.moveStar = !projectState.moveStar;
      if (action === "sound") projectState.playSound = !projectState.playSound;
      if (action === "place-player" && player) { player.x = 120; player.y = 220; }
      renderThings();
      renderRules();
      syncProjectToCode({run: true});
    });
  });
}

function openThingEditor(id) {
  const thing = projectState.things.find(t => t.id === id);
  if (!thing) return;
  openModal("Edit " + thing.label,
    '<div class="form-grid">' +
    '<label>Name<input id="thingNameInput" value="' + thing.label.replace(/"/g, "&quot;") + '"></label>' +
    '<label>X<input id="thingXInput" type="number" value="' + thing.x + '"></label>' +
    '<label>Y<input id="thingYInput" type="number" value="' + thing.y + '"></label>' +
    '</div>' +
    '<div class="modal-actions"><button class="btn light" id="deleteThingBtn">Delete</button><button class="btn play" id="saveThingBtn">Save</button></div>');
  document.getElementById("saveThingBtn").onclick = () => {
    thing.label = document.getElementById("thingNameInput").value.trim() || thing.label;
    thing.x = Number(document.getElementById("thingXInput").value) || 0;
    thing.y = Number(document.getElementById("thingYInput").value) || 0;
    closeModal();
    renderThings();
    renderRules();
    syncProjectToCode({run: true});
  };
  document.getElementById("deleteThingBtn").onclick = () => {
    if (projectState.things.length <= 1) return;
    projectState.things = projectState.things.filter(t => t.id !== id);
    closeModal();
    renderThings();
    renderRules();
    syncProjectToCode({run: true});
  };
}

function addThing() {
  const id = "thing" + Date.now().toString(36).slice(-5);
  projectState.things.push({id, label: "New Thing", icon: "✨", role: "Game Object", type: "OBJECT", x: 300, y: 180});
  renderThings();
  syncProjectToCode({run: true});
  openThingEditor(id);
}

function addRule() {
  projectState.extraRules.push({name: "Custom Event " + (projectState.extraRules.length + 1), message: "Show a message"});
  renderRules();
  syncProjectToCode({run: true});
  openModal("New Rule",
    '<label>Event name<input id="ruleNameInput" value="' + projectState.extraRules.at(-1).name + '"></label>' +
    '<label>Message<textarea id="ruleMessageInput">Show a message</textarea></label>' +
    '<div class="modal-actions"><button class="btn play" id="saveRuleBtn">Save Rule</button></div>');
  document.getElementById("saveRuleBtn").onclick = () => {
    const rule = projectState.extraRules.at(-1);
    rule.name = document.getElementById("ruleNameInput").value.trim() || rule.name;
    rule.message = document.getElementById("ruleMessageInput").value.trim() || rule.message;
    closeModal();
    syncProjectToCode({run: true});
  };
}

function openModal(title, html) {
  document.getElementById("modalTitle").textContent = title;
  document.getElementById("modalBody").innerHTML = html;
  document.getElementById("modalBackdrop").hidden = false;
}

function closeModal() {
  document.getElementById("modalBackdrop").hidden = true;
}

function openWorkspacePanel(title) {
  const content = {
    "Code": '<p>Edit the real <b>main.srl</b> source below. Changes are executed by the SARAL WebAssembly runtime.</p><button class="btn play" id="focusCodeBtn">Focus Code</button>',
    "Build": '<p>Compile the current program into SARAL bytecode.</p><button class="btn play" id="panelBuildBtn">Build Project</button>',
    "Run": '<p>Run the current SARAL program in the live preview.</p><button class="btn play" id="panelRunBtn">Run Project</button>',
    "Debug": '<p>Run the browser diagnostics for the current program.</p><button class="btn play" id="panelDebugBtn">Run Diagnostics</button>',
    "Test": '<p>Validate syntax and bytecode generation.</p><button class="btn play" id="panelTestBtn">Check Program</button>',
    "Assets": '<p>SARAL supports SPRITE, BACKGROUND, SOUND and MUSIC statements.</p><button class="btn play" id="assetBtn">Toggle Collect Sound</button>',
    "Logic": '<p>Insert an IF statement into the current source.</p><button class="btn play" id="logicBtn">Insert IF Example</button>',
    "Math": '<p>Insert a real SARAL math function.</p><button class="btn play" id="mathBtn">Insert Math Example</button>',
    "Variables": '<p>Insert a SET variable and execute it.</p><button class="btn play" id="varsBtn">Insert Variable Example</button>',
    "Data": '<p>Insert a list and use LENGTH.</p><button class="btn play" id="dataBtn">Insert List Example</button>',
    "AI Lab": '<p>The SARAL core contains an AI semantic engine. This panel is the learner-facing entry point.</p><button class="btn play" id="aiBtn">Open AI Panel</button>',
    "API": '<p>API modeling belongs to the SARAL web engine. This panel exposes the concept for the current project.</p>',
    "Database": '<p>Database is represented in the professional surface, but browser persistence is not connected yet.</p>',
    "Deploy": '<p>Deployment controls are part of the professional surface and will be connected to build artifacts later.</p>',
    "Projects": '<p>The current project is stored locally in this browser.</p><button class="btn play" id="newProjectBtn">New Project</button>',
    "My Projects": '<p>The current project is stored locally in this browser.</p><button class="btn play" id="newProjectBtn">New Project</button>',
    "Challenges": '<p>Challenge: increase the touch score and add a collectible.</p><button class="btn play" id="challengePanelBtn">Apply Challenge Hint</button>',
    "Search": '<p>Search inside the current source.</p><input id="searchInput" placeholder="Search code"><button class="btn play" id="searchNow">Search</button>',
    "Web": '<p>The SARAL web engine already models routes, UI nodes, APIs and data stores.</p>',
    "Design": '<p>Design is a semantic UI authoring surface.</p>'
  };
  openModal(title, content[title] || ('<p>' + title + ' is available in the SARAL Studio navigation.</p>'));
  setTimeout(() => {
    document.getElementById("focusCodeBtn")?.addEventListener("click", () => { closeModal(); code.focus(); });
    document.getElementById("panelBuildBtn")?.addEventListener("click", () => { closeModal(); compile(); });
    document.getElementById("panelRunBtn")?.addEventListener("click", () => { closeModal(); run(); });
    document.getElementById("panelDebugBtn")?.addEventListener("click", () => { closeModal(); check(); });
    document.getElementById("panelTestBtn")?.addEventListener("click", () => { closeModal(); check(); });
    document.getElementById("assetBtn")?.addEventListener("click", () => { projectState.playSound = !projectState.playSound; closeModal(); renderRules(); syncProjectToCode({run:true}); });
    document.getElementById("logicBtn")?.addEventListener("click", () => { code.value += '\nIF SCORE > 0:\n    SHOW "Logic works in SARAL."\n'; lineNumbers(); localStorage.setItem("saral-web-code", code.value); closeModal(); setStatus("IF example inserted"); });
    document.getElementById("mathBtn")?.addEventListener("click", () => { code.value += '\nvalue = SQRT(81)\nSHOW value\n'; lineNumbers(); localStorage.setItem("saral-web-code", code.value); closeModal(); setStatus("Math example inserted"); });
    document.getElementById("varsBtn")?.addEventListener("click", () => { code.value += '\nSET points = 10\nSHOW points\n'; lineNumbers(); localStorage.setItem("saral-web-code", code.value); closeModal(); setStatus("Variable example inserted"); });
    document.getElementById("dataBtn")?.addEventListener("click", () => { code.value += '\nSET prizes = [10, 20, 30]\nSHOW LENGTH(prizes)\n'; lineNumbers(); localStorage.setItem("saral-web-code", code.value); closeModal(); setStatus("List example inserted"); });
    document.getElementById("aiBtn")?.addEventListener("click", () => openModal("AI Lab", '<p>SARAL semantic AI engine is available in the core. The learner-facing proposal UI comes next.</p>'));
    document.getElementById("newProjectBtn")?.addEventListener("click", () => { closeModal(); projectState = structuredClone(defaultProject); projectState.name = "New SARAL Project"; syncProjectToCode({run:true}); renderThings(); renderRules(); });
    document.getElementById("challengePanelBtn")?.addEventListener("click", () => { closeModal(); projectState.touchScore += 1; syncProjectToCode({run:true}); renderRules(); });
    document.getElementById("searchNow")?.addEventListener("click", () => { const q = document.getElementById("searchInput").value; closeModal(); const pos = code.value.toLowerCase().indexOf(q.toLowerCase()); code.focus(); code.setSelectionRange(Math.max(0,pos), Math.max(0,pos)+q.length); setStatus(pos>=0 ? 'Found "' + q + '"' : '"' + q + '" not found'); });
  }, 0);
}

function wireStudioControls() {
  document.getElementById("addThingBtn")?.addEventListener("click", addThing);
  document.getElementById("addRuleBtn")?.addEventListener("click", addRule);
  document.getElementById("ruleHelpBtn")?.addEventListener("click", () => openModal("Game Rules", '<p>These rules regenerate actual SARAL source. The code and block surfaces share the same project state.</p>'));
  document.getElementById("renameBtn")?.addEventListener("click", () => {
    openModal("Rename Project",
      '<label>Project name<input id="projectNameInput" value="' + projectState.name.replace(/"/g, "&quot;") + '"></label>' +
      '<div class="modal-actions"><button class="btn play" id="saveProjectName">Save</button></div>');
    document.getElementById("saveProjectName").onclick = () => {
      projectState.name = document.getElementById("projectNameInput").value.trim() || projectState.name;
      closeModal();
      document.getElementById("projectTitle").childNodes[0].textContent = projectState.name + " ";
      document.getElementById("projectName").textContent = projectState.name.toUpperCase();
      syncProjectToCode({run:true});
    };
  });
  document.getElementById("projectMenuBtn")?.addEventListener("click", () => openWorkspacePanel("Projects"));
  document.getElementById("searchBtn")?.addEventListener("click", () => openWorkspacePanel("Search"));
  document.getElementById("shareBtn")?.addEventListener("click", () => openModal("Share Project", '<p>Copy the current SARAL source.</p><textarea class="share-box" readonly>' + code.value.replace(/</g, "&lt;") + '</textarea><button class="btn play" id="copyShareBtn">Copy Source</button>'));
  document.getElementById("modalBody")?.addEventListener("click", async e => { if (e.target.id === "copyShareBtn") { await navigator.clipboard?.writeText(code.value); setStatus("Source copied"); } });
  document.getElementById("profileBtn")?.addEventListener("click", () => openModal("Profile", '<p><b>Aarav</b><br>Current level: Class ' + (localStorage.getItem("saral-class") || 7) + '</p>'));
  document.getElementById("avatarBtn")?.addEventListener("click", () => openWorkspacePanel("Projects"));
  document.getElementById("fullscreenBtn")?.addEventListener("click", () => canvas.requestFullscreen?.());
  document.getElementById("modalClose")?.addEventListener("click", closeModal);
  document.getElementById("modalBackdrop")?.addEventListener("click", e => { if (e.target.id === "modalBackdrop") closeModal(); });
}

function applyProjectStateToTitle() {
  document.getElementById("projectTitle").childNodes[0].textContent = projectState.name + " ";
  document.getElementById("projectName").textContent = projectState.name.toUpperCase();
  renderThings();
  renderRules();
}
const levelMeta={
5:{name:"Explorer",tabs:["Create","Learn","My Projects","Challenges"],rail:["🏠|My Game","🧊|Things","🖼️|Scenes","🎵|Sounds","🎨|Looks","💡|Guide"],title:"Let's Make a Game! 🎮",sub:"Make your first game by choosing things and telling them what to do.",guide:"Great! 👏",guideText:"You just created a rule. Rules tell your game what to do."},
6:{name:"Creator",tabs:["Create","Code","Learn","Projects","Challenges"],rail:["🎮|Create","🧊|Things","🖼️|Scenes","🎵|Sounds","🎨|Looks","📊|Data","💡|Guide"],title:"Let's Create Something! ✨",sub:"Build games, stories and animations with SARAL.",guide:"You're creating! 🚀",guideText:"Events connect what happens to the actions your project should take."},
7:{name:"Builder",tabs:["Create","Code","Assets","Learn","Projects"],rail:["🎮|Project","🧩|Blocks","</>|Code","🔢|Logic","➗|Math","▣|Variables"],title:"Star Catcher",sub:"Build a game, learn events, and turn ideas into working programs.",guide:"Great work! 🎉",guideText:"You've added an event and actions. That's how programs become interactive."},
8:{name:"Maker",tabs:["Create","Code","Build","Learn","Projects","Tools"],rail:["📁|Project","🖼️|Assets","⌘|Logic","🗄️|Data","📦|Packages","✨|AI Lab","⚙️|Settings"],title:"Star Catcher",sub:"Make a complete project with code, assets, data and reusable parts.",guide:"Let's Understand This",guideText:"You're using objects, events, variables and actions together."},
9:{name:"Developer",tabs:["Code","Build","Run","Learn","Projects"],rail:["📁|Explorer","⌕|Search","⌘|Git","🧩|Extensions","✨|AI Assistant","?|Help"],title:"Space Runner",sub:"Build and run a real SARAL game with objects, events and variables.",guide:"SARAL Assistant",guideText:"Your project uses objects, events, variables and actions."},
10:{name:"Engineer",tabs:["Code","Build","Run","Debug","Test","Git","Packages"],rail:["📁|Explorer","⌕|Search","⌘|Source Control","🗄️|Database","🔌|API","✨|AI Assistant","📱|Simulator","☁️|Deploy","⚙️|Settings"],title:"Space Runner",sub:"Engineer your project with debugging, tests, inspection and builds.",guide:"Inspector",guideText:"Inspect objects, debug execution, test your code and ship builds."},
11:{name:"Technologist",tabs:["Code","Data","AI/ML","Web","API","IoT","Simulations","Tools"],rail:["📁|Projects","▦|Notebooks","🗄️|Datasets","⬡|Models","⌁|APIs","🗄️|Database","⚙️|Hardware","◌|Simulations","☁️|Deploy","🧩|Extensions"],title:"EcoVision AI",sub:"Build AI, data, web, API and IoT projects in one professional workspace.",guide:"AI Assistant ✨",guideText:"Your project structure is ready. Load data, train models and ship useful tools."},
12:{name:"Professional",tabs:["Code","Design","AI/ML","Data","Backend","Web","Cloud","DevOps","Build","Deploy"],rail:["📁|Projects","⌘|Git","⌘|Source Control","⚙️|Issues","🗄️|Database","🔌|API","✨|AI Assistant","☁️|Cloud","◌|Monitoring","⚙️|Settings"],title:"EduviaAI",sub:"Design, build, test and deploy production-ready software with SARAL.",guide:"SARAL AI Assistant ✨",guideText:"I can help with code, debugging, architecture, optimization, testing and deployment."}
};
function applyLevel(level){
 const m=levelMeta[level]||levelMeta[7];
 document.getElementById("levelBtn").textContent="✦ Class "+level+" • "+m.name;
 document.querySelectorAll(".level-strip button").forEach(b=>b.classList.toggle("active",b.dataset.level===String(level)));
 document.getElementById("topnav").innerHTML=m.tabs.map((x,i)=>'<button type="button" class="'+(i===0?"active":"")+'" data-tab="'+x+'">'+x+'</button>').join("");
 document.getElementById("rail").innerHTML=m.rail.map((x,i)=>{const[a,b]=x.split("|");return '<button type="button" class="'+(i===0?"active":"")+'" data-rail="'+b+'"><span class="rail-icon">'+a+"</span>"+b+"</button>"}).join("");
 document.getElementById("projectTitle").innerHTML=m.title+" <span>✎</span>";
 document.getElementById("projectSub").textContent=m.sub;
 document.getElementById("guideHeading").textContent=m.guide;
 document.getElementById("guideText").textContent=m.guideText;
 document.getElementById("footerText").textContent="Class "+level+" experience • Real SARAL WebAssembly runtime";
 document.body.dataset.level=level;
 localStorage.setItem("saral-class",String(level));
}
function notice(msg){setStatus(msg);show(msg);}
document.querySelectorAll(".level-strip button").forEach(b=>b.addEventListener("click",()=>applyLevel(b.dataset.level)));
document.getElementById("levelBtn").addEventListener("click",()=>{const s=document.getElementById("levelStrip");s.style.display=s.style.display==="flex"?"none":"flex";});
document.getElementById("playBtn2").addEventListener("click",()=>document.getElementById("playBtn").click());
document.getElementById("stopBtn").addEventListener("click",()=>{playing=false;gameStatus.textContent="Stopped";setStatus("Stopped");});
document.getElementById("stopGameBtn").addEventListener("click",()=>{playing=false;gameStatus.textContent="Stopped";setStatus("Stopped");});
document.getElementById("restartBtn").addEventListener("click",()=>{playing=false;execute(code.value);gameStatus.textContent="Ready";setStatus("Restarted");});
document.getElementById("restartGameBtn").addEventListener("click",()=>{playing=false;execute(code.value);gameStatus.textContent="Ready";setStatus("Restarted");});
document.getElementById("codeTab").addEventListener("click",()=>{document.querySelector(".mode-tabs .active")?.classList.remove("active");document.getElementById("codeTab").classList.add("active");document.querySelector(".code-mini").style.display="block";code.focus();});
document.querySelector(".mode-tabs button:not(#codeTab)").addEventListener("click",e=>{document.getElementById("codeTab").classList.remove("active");e.currentTarget.classList.add("active");document.querySelector(".code-mini").style.display="none";});
document.getElementById("topnav").addEventListener("click",e=>{const b=e.target.closest("button");if(!b)return;document.querySelectorAll("#topnav button").forEach(x=>x.classList.remove("active"));b.classList.add("active");notice(b.dataset.tab+" opened");});
document.getElementById("rail").addEventListener("click",e=>{const b=e.target.closest("button");if(!b)return;document.querySelectorAll("#rail button").forEach(x=>x.classList.remove("active"));b.classList.add("active");notice(b.dataset.rail+" selected");});
document.querySelectorAll(".thing").forEach(t=>t.addEventListener("click",()=>{document.querySelectorAll(".thing").forEach(x=>x.classList.remove("selected"));t.classList.add("selected");notice(t.querySelector("b")?.textContent+" selected");}));
document.querySelector(".add").addEventListener("click",()=>{const card=document.getElementById("thingsCard"),n=document.createElement("div");n.className="thing";n.innerHTML='<span class="thing-icon">✨</span><div><b>New Thing</b><small>Game Object</small></div><span>•••</span>';card.insertBefore(n,card.querySelector(".character-card"));n.onclick=()=>{document.querySelectorAll(".thing").forEach(x=>x.classList.remove("selected"));n.classList.add("selected");notice("New Thing selected");};notice("New Thing added");});
document.querySelector(".another").addEventListener("click",()=>{notice("New rule ready. Edit the SARAL code below.");code.focus();});
document.querySelector(".guide-card .next").addEventListener("click",()=>notice("Challenge opened: add more stars and make the game harder."));
document.querySelector(".project-actions .ghost").addEventListener("click",()=>notice("Project actions opened"));
applyLevel(Number(localStorage.getItem("saral-class")||7));
