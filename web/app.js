import init, { check_source, compile_source, run_source, run_source_with_keys, version, diagnostics } from "./pkg/saral.js?v=4377a114";

// Optional debugger exports are loaded defensively. If an older cached WASM bundle is
// ever served, the Studio must still boot and keep the main editor/game controls alive.
let debug_start = null;
let debug_step = null;
let debug_continue = null;
let debug_stop = null;
let debug_program = null;
let debug_step_over = null;
let debug_step_out = null;
let debug_run_to_pc = null;
let debug_reverse_step = null;
let debug_evaluate = null;
let debug_set_variable = null;
let debug_set_game_state = null;

async function loadOptionalDebuggerExports() {
  try {
    const mod = await import("./pkg/saral.js?v=4377a114");
    debug_start = mod.debug_start ?? null;
    debug_step = mod.debug_step ?? null;
    debug_continue = mod.debug_continue ?? null;
    debug_stop = mod.debug_stop ?? null;
    debug_program = mod.debug_program ?? null;
    debug_step_over = mod.debug_step_over ?? null;
    debug_step_out = mod.debug_step_out ?? null;
    debug_run_to_pc = mod.debug_run_to_pc ?? null;
    debug_reverse_step = mod.debug_reverse_step ?? null;
    debug_evaluate = mod.debug_evaluate ?? null;
    debug_set_variable = mod.debug_set_variable ?? null;
    debug_set_game_state = mod.debug_set_game_state ?? null;
  } catch (error) {
    console.warn("SARAL debugger exports unavailable:", error);
  }
}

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
const inlineValuesHost = () => document.getElementById("inlineValues");
code?.addEventListener("scroll",()=>{const host=inlineValuesHost();if(host)host.style.transform="translateY(-"+code.scrollTop+"px)";});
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
let wasmReady = false;
let wasmInitPromise = null;

function ensureWasm() {
  if (wasmReady) return Promise.resolve(true);
  if (!wasmInitPromise) {
    wasmInitPromise = init().then(async () => {
      await loadOptionalDebuggerExports();
      wasmReady = true;
      return true;
    }).catch(error => {
      wasmReady = false;
      wasmInitPromise = null;
      setStatus("WebAssembly failed to load");
      show("WebAssembly error: " + String(error));
      return false;
    });
  }
  return wasmInitPromise;
}


let debuggerState = {
  active: false,
  pc: 0,
  steps: 0,
  breakpoints: new Set(),
  pcBreakpoints: new Set(),
  executable: [],
  instructions: [],
  variables: {},
  temporaries: {},
  watches: [],
  watchResults: {},
  evaluationHistory: [],
  objects: {},
  memory: {},
  score: 0,
  lives: 0,
  breakpointConfigs: {},
  variableBaselines: {},
  breakOnExceptions: true,
  lastBreakpointEvent: null,
  stack: [],
  instruction: "<not started>",
  output: "",
  error: null,
  halted: false,
  history: [],
  diagnostics: [],
  physics: {},
  collisions: [],
  event: null,
  physicsFrames: 0,
  eventHits: 0,
  profiler: { steps: 0, totalMs: 0, lastMs: 0, maxMs: 0, minMs: Infinity },
  livePaused: false
};

function executableLines(source) {
  return source.split(/\r?\n/).map((line,i)=>({line,i,text:line.trim()}))
    .filter(x=>x.text && !x.text.startsWith("//") && !x.text.startsWith("#"));
}

function debugLineToPcs(line) {
  return debuggerState.instructions
    .filter(x => Number(x.line) === Number(line) + 1)
    .map(x => Number(x.pc))
    .filter(Number.isInteger);
}

function debugLineToPc(line) {
  return debugLineToPcs(line)[0] ?? null;
}

function debugPcToLine(pc) {
  const item = debuggerState.instructions.find(x => Number(x.pc) === Number(pc));
  return item ? Math.max(0, Number(item.line) - 1) : 0;
}

function applyDebugState(raw) {
  let state;
  try { state = typeof raw === "string" ? JSON.parse(raw) : raw; } catch { state = {error:"Invalid debugger response"}; }
  debuggerState.pc = Number(state.pc || 0);
  debuggerState.steps = Number(state.steps || 0);
  debuggerState.line = Math.max(0, Number(state.line || 1) - 1);
  debuggerState.variables = state.variables || {};
  debuggerState.temporaries = state.temporaries || {};
  debuggerState.stack = state.stack || [];
  debuggerState.instruction = state.instruction || "<halted>";
  debuggerState.output = state.output || "";
  debuggerState.objects = state.objects || {};
  debuggerState.physics = state.physics || {};
  debuggerState.collisions = state.collisions || [];
  debuggerState.event = state.event || null;
  debuggerState.physicsFrames = Number(state.physics_frames || 0);
  debuggerState.eventHits = Number(state.event_hits || 0);
  debuggerState.memory = state.memory || {};
  debuggerState.score = Number(state.score || 0);
  debuggerState.lives = Number(state.lives || 0);
  debuggerState.error = state.error || null;
  debuggerState.halted = !!state.halted;
  debuggerState.historyDepth = Number(state.history_depth || 0);
  if (Array.isArray(state.history)) debuggerState.vmHistory = state.history;
  if (debuggerState.active && !state.line) debuggerState.line = debugPcToLine(debuggerState.pc);
  if (debuggerState.output) {
    const parsed = parseCommands(debuggerState.output);
    show(parsed.text || "(program finished with no text output)");
    drawCommands(parsed.commands);
  }
  if (debuggerState.active) {
    const entry = {
      pc: debuggerState.pc,
      line: debuggerState.line,
      steps: debuggerState.steps,
      instruction: debuggerState.instruction,
      halted: debuggerState.halted,
      error: debuggerState.error
    };
    const last = debuggerState.history.at(-1);
    if (!last || last.pc !== entry.pc || last.steps !== entry.steps || last.error !== entry.error) {
      debuggerState.history = [...debuggerState.history, entry].slice(-300);
    }
  }
  return state;
}

function configureDebugBreakpoint(line) {
  const cfg=debugBreakpointConfig(line);
  openModal("Breakpoint • Line "+(line+1),
    '<label>Type<select id="bpType">'+
      '<option value="normal">Normal breakpoint</option>'+
      '<option value="conditional">Conditional breakpoint</option>'+
      '<option value="variable">Break when variable changes</option>'+
      '<option value="logpoint">Logpoint, do not pause</option>'+
      '<option value="object">Game-object breakpoint</option>'+
      '<option value="collision">Collision breakpoint</option>'+
      '<option value="event">Event breakpoint</option>'+
    '</select></label>'+
    '<label>Condition<input id="bpCondition" placeholder="score > 10" value="'+escapeHtml(cfg.condition)+'"></label>'+
    '<label>Variable<input id="bpVariable" placeholder="score" value="'+escapeHtml(cfg.variable)+'"></label>'+
    '<label>Object<input id="bpObject" placeholder="player" value="'+escapeHtml(cfg.objectName||"")+'"></label>'+
    '<label>Collision pair<input id="bpCollision" placeholder="player,star" value="'+escapeHtml(cfg.collision||"")+'"></label>'+
    '<label>Event kind<input id="bpEvent" placeholder="Touches, Start, Custom" value="'+escapeHtml(cfg.eventKind||"")+'"></label>'+
    '<label>Log message<input id="bpLog" placeholder="score = {score}" value="'+escapeHtml(cfg.logMessage)+'"></label>'+
    '<div class="modal-actions"><button class="btn play" id="saveBp">Save Breakpoint</button></div>');
  document.getElementById("bpType").value=cfg.type;
  document.getElementById("saveBp").onclick=()=>{
    debuggerState.breakpointConfigs[String(line)]={
      type:document.getElementById("bpType").value,
      condition:document.getElementById("bpCondition").value.trim(),
      variable:document.getElementById("bpVariable").value.trim(),
      objectName:document.getElementById("bpObject").value.trim(),
      collision:document.getElementById("bpCollision").value.trim(),
      eventKind:document.getElementById("bpEvent").value.trim(),
      logMessage:document.getElementById("bpLog").value.trim()
    };
    debuggerState.variableBaselines[String(line)]=debugSnapshotVariables();
    closeModal();
    renderDebugger();
  };
}

function editDebugVariable(name){
  if(!debuggerState.active || debuggerState.halted) return;
  const current=debuggerState.variables?.[name];
  const value=current?.value ?? current ?? "";
  openModal("Edit Variable • "+name,
    '<label>Variable<input id="editVarName" value="'+escapeHtml(name)+'" disabled></label>'+
    '<label>New value<input id="editVarValue" value="'+escapeHtml(String(value))+'" placeholder="42, true, \\"hello\\", etc."></label>'+
    '<small class="modal-hint">Enter a SARAL expression. The paused VM will be updated immediately.</small>'+
    '<div class="modal-actions"><button class="btn play" id="saveVar">Apply Value</button></div>');
  document.getElementById("saveVar").onclick=()=>{
    const expr=document.getElementById("editVarValue")?.value.trim();
    if(!expr) return;
    try{
      const state=JSON.parse(debug_set_variable(name,expr));
      if(state.error){
        setStatus("Variable edit failed: "+state.error);
        return;
      }
      applyDebugState(state);
      closeModal();
      evaluateDebugWatches();
      setStatus(name+" updated to "+String(state.edit?.value ?? ""));
      renderDebugger();
    }catch{
      setStatus("Variable edit failed");
    }
  };
}

function renderDebugger() {
  const panel=document.getElementById("debuggerPanel");
  if(!panel) return;
  panel.hidden=!debuggerState.active;
  const source=code.value;
  debuggerState.executable=executableLines(source);
  document.getElementById("debugLocation").textContent = debuggerState.active
    ? "PC "+debuggerState.pc+" • "+(debuggerState.halted ? "Halted" : "Paused")+" • "+debuggerState.steps+" steps"
    : "Ready to debug";
  const bp=[...debuggerState.breakpoints].sort((x,y)=>x-y);
  document.getElementById("breakpointList").innerHTML = bp.length
    ? bp.map(n=>{
    const pcs=debugLineToPcs(n);
    const cfg=debugBreakpointConfig(n);
    const badge=cfg.type==="normal"?"":' <small>['+cfg.type+']</small>';
    return '<div class="debug-row breakpoint-row"><button type="button" data-debug-line="'+n+'">● Line '+(n+1)+' → PC '+(pcs.length ? pcs.join(", ") : "?")+badge+'</button><button type="button" class="bp-config" data-config-line="'+n+'">⚙</button></div>';
  }).join("")
    : '<div class="debug-empty">Click a line number to add a breakpoint.</div>';
  const vars=Object.entries(debuggerState.variables||{});
  const temps=Object.entries(debuggerState.temporaries||{});
  document.getElementById("debugVariables").innerHTML =
    (vars.length ? vars.map(([k,v])=>'<div class="debug-row variable-inspect-row"><button type="button" class="inspect-variable" data-watch-expression="'+escapeHtml(k)+'"><b>'+escapeHtml(k)+'</b><span>'+escapeHtml(String(v.value ?? v))+'</span></button><button type="button" class="debug-edit-variable" data-edit-variable="'+escapeHtml(k)+'" title="Edit '+escapeHtml(k)+'">✎</button></div>').join("") :
    '<div class="debug-empty">No runtime variables yet.</div>') +
    (temps.length ? '<div class="debug-subtitle">Temporaries</div>'+temps.map(([k,v])=>'<div class="debug-row"><b>%'+escapeHtml(k)+'</b><span>'+escapeHtml(String(v.value ?? v))+'</span></div>').join("") : '') +
    '<div class="debug-subtitle">Watch</div><div class="watch-add"><input id="debugWatchInput" placeholder="e.g. score + 10" value=""><button id="debugWatchAdd">＋ Watch</button></div>' +
    (debuggerState.watches.length ? debuggerState.watches.map(expr=>'<div class="debug-row watch-row"><code>'+escapeHtml(expr)+'</code><span>'+escapeHtml(String(debuggerState.watchResults[expr] ?? "not evaluated"))+'</span><button type="button" data-remove-watch="'+escapeHtml(expr)+'">×</button></div>').join("") : '<div class="debug-empty">Add an expression to watch.</div>');
  document.getElementById("debugStack").innerHTML =
    (debuggerState.stack.length ? debuggerState.stack.map((f,i)=>{
      const locals=Object.entries(f.locals||{});
      return '<details class="debug-tree debug-frame" open><summary><span><b>Frame '+i+'</b></span><small>return PC '+f.return_pc+'</small></summary>'+
        '<div class="debug-tree-children">'+
        (locals.length ? locals.map(([name,v])=>'<button type="button" class="debug-tree-item" data-frame-watch="'+escapeHtml(name)+'"><span>'+escapeHtml(name)+'</span><code>'+escapeHtml(String(v?.value ?? v))+'</code></button>').join("") :
        '<div class="debug-empty">No locals captured.</div>')+
        '</div></details>';
    }).join("") :
    '<div class="debug-row"><span>main</span><small>PC '+debuggerState.pc+'</small></div>');
  document.querySelectorAll("[data-frame-watch]").forEach(b=>b.onclick=()=>addDebugWatch(b.dataset.frameWatch));
  document.querySelectorAll(".inspect-variable").forEach(b=>b.onclick=()=>addDebugWatch(b.dataset.watchExpression));
  document.querySelectorAll(".inspect-variable").forEach(b=>{ if(!b.title) b.title="Inspect "+(b.dataset.watchExpression||"value"); });
  document.querySelectorAll("[data-edit-variable]").forEach(b=>b.onclick=()=>editDebugVariable(b.dataset.editVariable));
  document.getElementById("debugWatchAdd")?.addEventListener("click",()=>{
    const input=document.getElementById("debugWatchInput");
    if(input?.value.trim()) addDebugWatch(input.value.trim());
  });
  document.querySelectorAll("[data-remove-watch]").forEach(b=>b.onclick=()=>{
    debuggerState.watches=debuggerState.watches.filter(x=>x!==b.dataset.removeWatch);
    delete debuggerState.watchResults[b.dataset.removeWatch];
    persistDebugWatches();
    renderDebugger();
  });
  const memoryHost=document.getElementById("debugMemory");
  if(memoryHost){
    const mem=debuggerState.memory||{};
    const vars=Object.entries(mem.variables||{});
    const temps=Object.entries(mem.temporaries||{});
    const objects=Object.entries(mem.objects||{});
    memoryHost.innerHTML=
      '<div class="debug-memory-summary"><span>Variables <b>'+vars.length+'</b></span><span>Temps <b>'+temps.length+'</b></span><span>Frames <b>'+((mem.call_frames||[]).length)+'</b></span><span>Objects <b>'+objects.length+'</b></span><span>Output <b>'+Number(mem.output_bytes||0)+' B</b></span></div>'+
      '<div class="debug-subtitle">VM Registers</div>'+
      '<div class="debug-memory-grid"><div>PC <b>'+debuggerState.pc+'</b></div><div>Steps <b>'+debuggerState.steps+'</b></div><div>Score <b>'+String(debuggerState.score??0)+'</b></div><div>Lives <b>'+String(debuggerState.lives??0)+'</b></div><div>RNG <b>'+String(mem.rng_state??0)+'</b></div></div>'+
      '<div class="debug-subtitle">Temporary Slots</div>'+
      (temps.length ? temps.map(([k,v])=>'<button type="button" class="debug-row inspect-variable" data-watch-expression="%'+escapeHtml(k)+'"><b>%'+escapeHtml(k)+'</b><span>'+escapeHtml(String(v?.value ?? v))+'</span></button>').join("") : '<div class="debug-empty">No temporary slots.</div>')+
      '<div class="debug-subtitle">Object Memory</div>'+
      (objects.length ? objects.map(([name,o])=>'<details class="debug-tree"><summary><b>'+escapeHtml(name)+'</b> <small>'+escapeHtml(String(o.kind||"object"))+'</small></summary><div class="debug-tree-children">'+Object.entries(o||{}).filter(([k])=>k!=="type"&&k!=="kind").map(([k,v])=>'<div class="debug-row"><span>'+escapeHtml(k)+'</span><code>'+escapeHtml(String(v))+'</code></div>').join("")+'</div></details>').join("") : '<div class="debug-empty">No object memory.</div>');
  }
  const live=document.getElementById("liveGameObjects");
  if(live){
    const objects=Object.entries(debuggerState.objects||{});
    live.innerHTML='<div class="live-debug-controls"><button type="button" id="livePauseBtn">'+(debuggerState.livePaused?"▶ Resume Game":"⏸ Pause Game")+'</button><button type="button" id="liveFrameBtn">⏭ Game Frame</button><button type="button" id="liveScoreBtn">🏆 Edit Score</button><button type="button" id="liveLivesBtn">❤ Edit Lives</button></div>'+ (objects.length?objects.map(([name,o])=>{const p=debuggerState.physics[name]||{};return '<details class="live-object" open><summary><b>'+escapeHtml(name)+'</b><small>'+escapeHtml(String(o.kind||"object"))+'</small></summary><div class="debug-memory-grid"><div>X <b>'+Number(o.x||0).toFixed(1)+'</b></div><div>Y <b>'+Number(o.y||0).toFixed(1)+'</b></div><div>VX <b>'+Number(o.vx||0).toFixed(1)+'</b></div><div>VY <b>'+Number(o.vy||0).toFixed(1)+'</b></div><div>Speed <b>'+Number(p.speed||0).toFixed(2)+'</b></div><div>Next <b>'+Number(p.next_x||0).toFixed(1)+', '+Number(p.next_y||0).toFixed(1)+'</b></div><div>Sprite <b>'+escapeHtml(String(o.sprite||"none"))+'</b></div><div>Collision <b>'+(debuggerState.collisions.some(x=>x.left===name||x.right===name)?"HIT":"clear")+'</b></div></div></details>}).join(""):'<div class="debug-empty">Start the game debugger to inspect live objects, velocity and collision state.</div>')+'<div class="debug-subtitle">Collision Debugger</div>'+ (debuggerState.collisions.length?debuggerState.collisions.map(x=>'<div class="debug-row collision-hit"><b>'+escapeHtml(x.left)+' ↔ '+escapeHtml(x.right)+'</b><span>active</span></div>').join(""):'<div class="debug-empty">No active object collisions.</div>')+'<div class="debug-subtitle">Event Debugger</div>'+ (debuggerState.event?'<div class="debug-row"><b>'+escapeHtml(String(debuggerState.event.kind))+'</b><span>PC '+debuggerState.event.pc+'</span></div>':'<div class="debug-empty">No event handler at current instruction.</div>')+'<div class="debug-subtitle">Physics Debugger</div><div class="debug-memory-grid"><div>Frames <b>'+debuggerState.physicsFrames+'</b></div><div>Events <b>'+debuggerState.eventHits+'</b></div><div>Objects <b>'+objects.length+'</b></div><div>Collisions <b>'+debuggerState.collisions.length+'</b></div></div>';
  }

  const outputFilter=document.getElementById("debugOutputFilter")?.value||"all";
  const outputLines=String(debuggerState.output||"").split("\n").filter(Boolean).filter(line=>outputFilter==="all"||(outputFilter==="text"&&!line.startsWith("@"))||(outputFilter==="events"&&line.startsWith("@"))||(outputFilter==="game"&&/^@(GAME|POSITION|MOVE|VELOCITY|SCORE|LIVES|PLAYER|OBJECT|GAME_OVER)/.test(line))||(outputFilter==="errors"&&!!debuggerState.error));
  document.getElementById("debugConsole").textContent =
    debuggerState.error ? (debuggerState.breakOnExceptions ? "Exception breakpoint: "+debuggerState.error : "Runtime error: "+debuggerState.error) :
    "PC "+debuggerState.pc+"\n"+debuggerState.instruction+(outputLines.length ? "\n\n"+outputLines.join("\n") : "")+
    ((debuggerState.debugLogs||[]).length ? "\n\n"+debuggerState.debugLogs.join("\n") : "")+
    "\n\nProfiler: last "+debuggerState.profiler.lastMs.toFixed(2)+" ms, avg "+(debuggerState.profiler.steps?debuggerState.profiler.totalMs/debuggerState.profiler.steps:0).toFixed(2)+" ms, max "+debuggerState.profiler.maxMs.toFixed(2)+" ms";
  document.getElementById("debugOutputFilter")?.addEventListener("change",()=>renderDebugger());
  document.querySelectorAll("#breakpointList [data-debug-line]").forEach(b=>b.onclick=()=>{
    const n=Number(b.dataset.debugLine);
    debuggerState.breakpoints.delete(n);
    for(const pc of debugLineToPcs(n)) debuggerState.pcBreakpoints.delete(pc);
    renderDebugger(); renderDebugGutter();
  });
  document.querySelectorAll("#breakpointList [data-config-line]").forEach(b=>b.onclick=(e)=>{
    e.stopPropagation();
    configureDebugBreakpoint(Number(b.dataset.configLine));
  });
  renderDebugGutter();
  renderAdvancedDebuggerInspector();
  renderInlineDebugValues();
  renderDebugTimeline();
}

function renderDebugGutter() {
  const source=code.value.split(/\r?\n/);
  lines.innerHTML=source.map((_,i)=>{
    const bp=debuggerState.breakpoints.has(i);
    const current=debuggerState.active && debuggerState.line===i;
    const d=(debuggerState.diagnostics||[]).find(x=>Number(x.line)===i+1);
    return '<button type="button" class="debug-line '+(bp?"has-breakpoint ":"")+(current?"current-line ":"")+(d?.severity==="error"?"diagnostic-error ":"")+(d?.severity==="warning"?"diagnostic-warning":"")+'" data-debug-line="'+i+'" aria-label="Line '+(i+1)+' breakpoint">'+(bp?"● ":d?.severity==="error"?"● ":d?.severity==="warning"?"▲ ":"")+(i+1)+'</button>';
  }).join("");
  lines.querySelectorAll(".debug-line").forEach(b=>b.onclick=()=>{
    const n=Number(b.dataset.debugLine);
    if(debuggerState.breakpoints.has(n)){
      debuggerState.breakpoints.delete(n);
      for(const pc of debugLineToPcs(n)) debuggerState.pcBreakpoints.delete(pc);
    } else {
      debuggerState.breakpoints.add(n);
      for(const pc of debugLineToPcs(n)) debuggerState.pcBreakpoints.add(pc);
    }
    renderDebugGutter(); renderDebugger();
  });
}

function renderAdvancedDebuggerInspector(){
  const variables=document.getElementById("debugVariables");
  if(!variables) return;
  let panel=document.getElementById("advancedInspect");
  if(!panel){
    panel=document.createElement("div");
    panel.id="advancedInspect";
    panel.className="advanced-inspect";
    variables.parentElement?.appendChild(panel);
  }
  const vars=debuggerState.variables||{};
  const lists=Object.entries(vars).filter(([k,v])=>v?.type==="list");
  const objects=Object.entries(debuggerState.objects||{});
  panel.innerHTML=
    '<div class="debug-subtitle">Expression Evaluator</div>'+
    '<div class="watch-add"><input id="advancedExpr" placeholder="score * 2 + 5, items[2], LENGTH(name)"><button id="advancedExprBtn">Evaluate</button></div>'+
    '<div id="advancedExprResult" class="debug-eval-result"></div>'+
    '<div class="debug-subtitle">Array / List Inspector</div>'+
    (lists.length ? lists.map(([name,v])=>'<details open class="debug-tree"><summary><b>'+escapeHtml(name)+'</b> <small>list</small></summary><div class="debug-tree-children">'+renderAdvancedList(name,v.value)+'</div></details>').join("") : '<div class="debug-empty">No lists in scope.</div>')+
    '<div class="debug-subtitle">Object Property Inspector</div>'+
    (objects.length ? objects.map(([name,obj])=>'<details open class="debug-tree"><summary><b>'+escapeHtml(name)+'</b> <small>object</small></summary><div class="debug-tree-children">'+Object.entries(obj||{}).map(([key,val])=>'<button type="button" class="debug-tree-item" data-advanced-watch="'+escapeHtml(name+"."+key)+'"><span>'+escapeHtml(key)+'</span><code>'+escapeHtml(String(val))+'</code></button>').join("")+'</div></details>').join("") : '<div class="debug-empty">No runtime objects yet.</div>');
  const input=document.getElementById("advancedExpr");
  const run=()=>{
    const expression=input?.value.trim();
    if(!expression) return;
    try{
      const result=JSON.parse(debug_evaluate(expression));
      document.getElementById("advancedExprResult").textContent=result.ok ? result.type+": "+result.value : "Error: "+result.error;
      debuggerState.evaluationHistory=[...(debuggerState.evaluationHistory||[]),{expression,...result}].slice(-20);
    }catch{
      document.getElementById("advancedExprResult").textContent="Evaluation failed";
    }
  };
  document.getElementById("advancedExprBtn")?.addEventListener("click",run);
  input?.addEventListener("keydown",e=>{if(e.key==="Enter")run();});
  panel.querySelectorAll("[data-advanced-watch]").forEach(b=>b.addEventListener("click",()=>addDebugWatch(b.dataset.advancedWatch)));
}
function renderAdvancedList(name,value){
  const items=Array.isArray(value)?value:[];
  if(!items.length) return '<div class="debug-empty">Empty list</div>';
  return items.map((value,index)=>{
    if(Array.isArray(value)) return '<details class="debug-tree"><summary>['+index+'] list</summary><div class="debug-tree-children">'+renderAdvancedList(name+"["+index+"]",value)+'</div></details>';
    return '<button type="button" class="debug-tree-item" data-advanced-watch="'+escapeHtml(name+"["+index+"]")+'"><span>['+index+']</span><code>'+escapeHtml(String(value))+'</code></button>';
  }).join("");
}
function renderInlineDebugValues(){
  const host=document.getElementById("inlineValues");
  if(!host) return;
  if(!debuggerState.active){host.innerHTML="";return;}
  const vars=Object.entries(debuggerState.variables||{});
  const source=code.value.split(/\r?\n/);
  host.innerHTML=source.map((line,index)=>{
    const hits=vars.filter(([name])=>line.includes(name));
    const values=hits.slice(0,3).map(([name,v])=>'<span class="inline-debug-value">'+escapeHtml(name)+' = '+escapeHtml(String(v.value??v))+'</span>').join(" ");
    return '<div class="inline-debug-row" style="top:'+((index*1.55)+0.25)+'em">'+values+'</div>';
  }).join("");
}
function debugStart() {
  debuggerState.active=true;
  debuggerState.executable=executableLines(code.value);
  debuggerState.line=debuggerState.executable[0]?.i || 0;
  debuggerState.lastRunOutput="";
  debuggerState.watchResults={};
  debuggerState.evaluationHistory=[];
  debuggerState.history=[];
  debuggerState.lastBreakpointEvent=null;
  debuggerState.debugLogs=[];
  try {
    const program=JSON.parse(debug_program(code.value));
    debuggerState.instructions=program.instructions || [];
  } catch {
    debuggerState.instructions=[];
  }
  debuggerState.pcBreakpoints=new Set(
    [...debuggerState.breakpoints].flatMap(debugLineToPcs)
  );
  const keys=[...new Set([...pressed,...touchKeys])].join(",");
  applyDebugState(debug_start(code.value, keys));
  setStatus(debuggerState.error ? "Debugger error" : "Debugger started at PC "+debuggerState.pc);
  renderDebugger();
}

function debugStop() {
  if(debuggerState.active) {
    try { debug_stop(); } catch {}
  }
  debuggerState.active=false;
  debuggerState.pc=0;
  debuggerState.steps=0;
  debuggerState.variables={};
  debuggerState.temporaries={};
  debuggerState.watchResults={};
  debuggerState.history=[];
  debuggerState.breakpointConfigs={};
  debuggerState.variableBaselines={};
  debuggerState.lastBreakpointEvent=null;
  debuggerState.debugLogs=[];
  debuggerState.stack=[];
  debuggerState.instruction="<stopped>";
  debuggerState.output="";
  debuggerState.error=null;
  debuggerState.halted=false;
  debuggerState.physics={}; debuggerState.collisions=[]; debuggerState.event=null;
  debuggerState.profiler={steps:0,totalMs:0,lastMs:0,maxMs:0,minMs:Infinity};
  debuggerState.livePaused=false;
  renderDebugger();
  lineNumbers();
  setStatus("Debugger stopped");
}

function persistDebugWatches(){
  localStorage.setItem("saral-debug-watches", JSON.stringify(debuggerState.watches || []));
}
function restoreDebugWatches(){
  try{
    const saved=JSON.parse(localStorage.getItem("saral-debug-watches") || "[]");
    debuggerState.watches=Array.isArray(saved) ? saved.filter(x=>typeof x==="string" && x.trim()).slice(0,100) : [];
  }catch{ debuggerState.watches=[]; }
}
function addDebugWatch(expression) {

  if(!debuggerState.watches.includes(expression)) debuggerState.watches.push(expression);
  persistDebugWatches();
  evaluateDebugWatches();
  renderDebugger();
}

function evaluateDebugWatches() {
  if(!debuggerState.active || debuggerState.halted) return;
  for(const expression of debuggerState.watches) {
    try {
      const result=JSON.parse(debug_evaluate(expression));
      debuggerState.watchResults[expression]=result.ok ? result.value : "Error: "+result.error;
    } catch {
      debuggerState.watchResults[expression]="Evaluation failed";
    }
  }
}

function debugGameFrame(){
  if(!debuggerState.active) debugStart();
  if(debuggerState.halted) return;
  const t=performance.now();
  applyDebugState(debug_step());
  const ms=performance.now()-t;
  debuggerState.profiler.steps++;
  debuggerState.profiler.lastMs=ms;
  debuggerState.profiler.totalMs+=ms;
  debuggerState.profiler.maxMs=Math.max(debuggerState.profiler.maxMs,ms);
  debuggerState.profiler.minMs=Math.min(debuggerState.profiler.minMs,ms);
  renderDebugger();
  setStatus(debuggerState.error ? "Runtime error" : "Game frame "+debuggerState.profiler.steps);
}
function editLiveGameState(field){
  if(!debuggerState.active || debuggerState.halted) return;
  const current=field==="score"?debuggerState.score:debuggerState.lives;
  openModal("Edit "+(field==="score"?"Score":"Lives"),'<label>Value<input id="liveStateValue" type="number" value="'+escapeHtml(String(current))+'"></label><div class="modal-actions"><button class="btn play" id="saveLiveState">Apply</button></div>');
  document.getElementById("saveLiveState")?.addEventListener("click",()=>{try{const state=JSON.parse(debug_set_game_state(field,document.getElementById("liveStateValue").value));if(state.error){setStatus(state.error);return}applyDebugState(state);closeModal();renderDebugger();setStatus((field==="score"?"Score":"Lives")+" updated")}catch{setStatus("Game state update failed")}});
}
function toggleLiveGamePause(){
  debuggerState.livePaused=!debuggerState.livePaused;
  if(!debuggerState.livePaused && debuggerState.active && !debuggerState.halted){ requestAnimationFrame(debugLiveLoop); }
  renderDebugger();
}
function debugLiveLoop(){
  if(!debuggerState.active || debuggerState.halted || debuggerState.livePaused) return;
  debugGameFrame();
  requestAnimationFrame(debugLiveLoop);
}
function startLiveDebuggerLoop(){debuggerState.livePaused=false;requestAnimationFrame(debugLiveLoop);}

function debugReverse(){
  if(!debuggerState.active) return;
  try{
    const state=JSON.parse(debug_reverse_step());
    applyDebugState(state);
    evaluateDebugWatches();
    setStatus(debuggerState.historyDepth>0 ? "Reverse step, PC "+debuggerState.pc : "At beginning of debug history");
    renderDebugger();
  }catch{
    setStatus("Reverse step failed");
  }
}

function renderDebugTimeline(){
  const host=document.getElementById("debugTimeline");
  if(!host) return;
  const history=debuggerState.history || [];
  if(!history.length){host.innerHTML='<div class="debug-empty">Execution history will appear here.</div>';return;}
  host.innerHTML=history.slice(-80).map((entry,index)=>{
    const active=index===history.slice(-80).length-1;
    return '<button type="button" class="debug-timeline-item '+(active?"active":"")+'" data-history-index="'+(history.length-80+index)+'">'+
      '<span>#'+escapeHtml(String(entry.steps))+'</span><b>PC '+escapeHtml(String(entry.pc))+'</b><small>Line '+escapeHtml(String((entry.line??0)+1))+'</small></button>';
  }).join("");
  host.querySelectorAll("[data-history-index]").forEach(b=>b.onclick=()=>{
    setStatus("Timeline entry selected. Use Reverse Step to move the VM back.");
  });
}

function debugStep() {
  if(!debuggerState.active) debugStart();
  if(debuggerState.halted) return;
  applyDebugState(debug_step());
  evaluateDebugWatches();
  setStatus(debuggerState.error ? "Runtime error" : debuggerState.halted ? "Program halted" : "Stepped to PC "+debuggerState.pc);
  renderDebugger();
}

function debugBreakpointConfig(line) {
  return debuggerState.breakpointConfigs[String(line)] || { type:"normal", condition:"", variable:"", objectName:"", collision:"", eventKind:"", logMessage:"" };
}

function debugSnapshotVariables() {
  return Object.fromEntries(Object.entries(debuggerState.variables || {}).map(([k,v]) => [k, String(v?.value ?? v)]));
}

function debugBreakpointMatches(line) {
  const cfg = debugBreakpointConfig(line);
  if (cfg.type === "conditional") {
    if (!cfg.condition.trim()) return true;
    try {
      const result = JSON.parse(debug_evaluate(cfg.condition));
      return !!result.ok && String(result.value).toLowerCase() === "true";
    } catch { return false; }
  }
  if (cfg.type === "variable") {
    if (!cfg.variable.trim()) return true;
    const now = debugSnapshotVariables(); const before = debuggerState.variableBaselines[String(line)] || {};
    const changed = now[cfg.variable] !== before[cfg.variable]; debuggerState.variableBaselines[String(line)] = now; return changed;
  }
  if (cfg.type === "object") {
    const name=cfg.objectName.trim(); if(!name) return Object.keys(debuggerState.objects||{}).length>0;
    return !!debuggerState.objects?.[name];
  }
  if (cfg.type === "collision") {
    const pair=cfg.collision.split(",").map(x=>x.trim()).filter(Boolean); if(pair.length<2) return debuggerState.collisions.length>0;
    return debuggerState.collisions.some(x=>(x.left===pair[0]&&x.right===pair[1])||(x.left===pair[1]&&x.right===pair[0]));
  }
  if (cfg.type === "event") {
    const kind=cfg.eventKind.trim().toLowerCase(); if(!kind) return !!debuggerState.event;
    return !!debuggerState.event && String(debuggerState.event.kind||"").toLowerCase().includes(kind);
  }
  return true;
}

function debugLogpoint(line) {
  const cfg = debugBreakpointConfig(line);
  if (cfg.type !== "logpoint") return;
  let message = cfg.logMessage || "Breakpoint at line " + (line + 1);
  message = message.replace(/\{([^}]+)\}/g, (_, expr) => {
    try {
      const result = JSON.parse(debug_evaluate(expr));
      return result.ok ? result.value : "<error>";
    } catch { return "<error>"; }
  });
  const stamp = "LOG Line " + (line + 1) + ": " + message;
  debuggerState.lastBreakpointEvent = stamp;
  debuggerState.debugLogs = [...(debuggerState.debugLogs || []), stamp].slice(-50);
}

function debugContinue() {
  if(!debuggerState.active) debugStart();
  if(debuggerState.halted) return;
  const pcs=[...debuggerState.pcBreakpoints].join(",");
  let guard=0;
  while(!debuggerState.halted && guard++ < 1000) {
    applyDebugState(debug_continue(pcs));
    evaluateDebugWatches();
    if (debuggerState.error) break;
    if (!debuggerState.pcBreakpoints.has(debuggerState.pc)) break;
    const line = debugPcToLine(debuggerState.pc);
    const cfg = debugBreakpointConfig(line);
    if (cfg.type === "logpoint") {
      debugLogpoint(line);
      applyDebugState(debug_step());
      continue;
    }
    if (["conditional","variable","object","collision","event"].includes(cfg.type)) {
      if (!debugBreakpointMatches(line)) {
        applyDebugState(debug_step());
        continue;
      }
    }
    debuggerState.lastBreakpointEvent = "Breakpoint at line " + (line + 1);
    break;
  }
  setStatus(debuggerState.error
    ? (debuggerState.lastBreakpointEvent || "Runtime error")
    : debuggerState.halted ? "Program completed"
    : debuggerState.lastBreakpointEvent || "Breakpoint at PC "+debuggerState.pc);
  renderDebugger();
}

function debugStepOver() {
  if(!debuggerState.active) debugStart();
  if(debuggerState.halted) return;
  applyDebugState(debug_step_over());
  evaluateDebugWatches();
  setStatus(debuggerState.error ? "Runtime error" : debuggerState.halted ? "Program halted" : "Step over");
  renderDebugger();
}

function debugStepOut() {
  if(!debuggerState.active) debugStart();
  if(debuggerState.halted) return;
  applyDebugState(debug_step_out());
  evaluateDebugWatches();
  setStatus(debuggerState.error ? "Runtime error" : debuggerState.halted ? "Program halted" : "Step out");
  renderDebugger();
}

function debugRunToCursor() {
  if(!debuggerState.active) debugStart();
  if(debuggerState.halted) return;
  const pc=debuggerState.instructions.find(x=>Number(x.line)===debuggerState.line+1)?.pc;
  if(pc==null){ setStatus("No executable instruction on cursor line"); return; }
  applyDebugState(debug_run_to_pc(Number(pc)));
  setStatus(debuggerState.error ? "Runtime error" : debuggerState.halted ? "Program halted" : "Run to cursor");
  renderDebugger();
}

document.getElementById("debugBreakExceptions")?.addEventListener("change", e => {
  debuggerState.breakOnExceptions = !!e.target.checked;
  renderDebugger();
});

function debugSource() {
  debuggerState.active=true;
  debuggerState.executable=executableLines(code.value);
  if(!debuggerState.executable.length){setStatus("No executable code");return;}
  debuggerState.line=debuggerState.executable[0].i;
  debuggerState.instructions=[];
  try {
    const program=JSON.parse(debug_program(code.value));
    debuggerState.instructions=program.instructions || [];
  } catch {}
  document.getElementById("debuggerPanel").hidden=false;
  setStatus("Loading VM debugger");
  debugStart();
  document.getElementById("debuggerPanel").scrollIntoView({behavior:"smooth",block:"nearest"});
}

function lineNumbers() {
  if(debuggerState.active){ renderDebugGutter(); return; }
  lines.innerHTML = code.value.split("\n").map((_, i) => {
    const d=(debuggerState.diagnostics||[]).find(x=>Number(x.line)===i+1);
    return '<span class="'+(d?.severity==="error"?"diagnostic-error ":"")+(d?.severity==="warning"?"diagnostic-warning":"")+'" title="'+escapeHtml(d ? d.code+": "+d.message : "")+'">'+(d?.severity==="error"?"● ":d?.severity==="warning"?"▲ ":"")+(i+1)+'</span>';
  }).join("");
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
  if (!wasmReady) {
    setStatus("SARAL is still loading");
    show("SARAL WebAssembly is still loading. Please wait a moment and try again.");
    return false;
  }
  try {
    lastSource = source;
    const keys = [...new Set([...pressed, ...touchKeys])].join(",");
    const result = run_source_with_keys(resolveProjectSource(source), keys);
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
  localStorage.setItem("saral-web-code", code.value); if(window.SaralProjectSystem && activeProjectFile) window.SaralProjectSystem.write(activeProjectFile,code.value);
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
    const ready = await ensureWasm();
    if (!ready) return;
    code.value = localStorage.getItem("saral-web-code") || starter;
    restoreDebugWatches();
    buildSemanticIndex();
    await refreshLanguageServer();
    refreshDiagnostics();
    renderSemanticOverlayAndFolds();
    setStatus(`SARAL ${version()} WebAssembly ready`);
    gameStatus.textContent = "Ready";
    show("Real SARAL compiler, bytecode compiler, and Web runtime loaded.\nPress Run or Play.");
    clearCanvas();
  } catch (error) {
    setStatus("WebAssembly failed to load");
    show(String(error));
  }
}


const SARAL_KEYWORDS = [
  "SHOW","SET","ASK","CALCULATE","SOLVE","GRAPH","CLEAR","WAIT","SPRITE","BACKGROUND","SOUND","MUSIC",
  "STOP","QUIZ","QUESTION","OPTIONS","ANSWER","POINTS","TIMER","RANDOMIZE","FLASHCARD","BOT","USER",
  "SAYS","REPLY","REMEMBER","LESSON","WHEN","START","UPDATE","CLICKED","EMIT","SCENE","DRAW","CIRCLE",
  "RECTANGLE","GAME","PLAYER","OBJECT","POSITION","VELOCITY","BOUNDARY","SCORE","LIVES","GAMEOVER",
  "RESTART","MOVE","CALL","FUNCTION","REPEAT","TIMES","IF","ELSE","TRUE","FALSE","IN","FOR"
];
const SARAL_CONTEXT = {
  DRAW:["CIRCLE","RECTANGLE"],
  POSITION:["AT"],
  MOVE:["TO"],
  VELOCITY:["AT"],
  BOUNDARY:["MIN_X","MAX_X","MIN_Y","MAX_Y"],
  KEY:["PRESSED"],
  WHEN:["START","UPDATE","CLICKED","TIMER","USER"],
  USER:["SAYS"],
  STOP:["MUSIC"],
  CLEAR:["SCREEN"],
  GAME:["OVER"],
  IF:["TRUE","FALSE"],
  REPEAT:["TIMES"],
  FUNCTION:["RETURN"],
  SCENE:["WITH"]
};
let autocompleteIndex=0;
let autocompleteItems=[];

const languageServer = typeof Worker!=="undefined" ? new Worker("./saral-language-server.js") : null;
let languageServerRequestId=0;
const languageServerPending=new Map();
const languageServerState={analysis:null,folds:[],ready:false};
if(languageServer){
  languageServer.onmessage=e=>{const p=languageServerPending.get(e.data.id);if(!p)return;languageServerPending.delete(e.data.id);p(e.data.result);};
  languageServer.postMessage({id:++languageServerRequestId,method:"initialize",source:""});
}
function languageRequest(method,payload={}){
  return new Promise(resolve=>{
    if(!languageServer){resolve(null);return;}
    const id=++languageServerRequestId;languageServerPending.set(id,resolve);languageServer.postMessage({id,method,...payload});
  });
}
async function refreshLanguageServer(){
  const result=await languageRequest("analyze",{source:code.value});
  if(!result)return;
  languageServerState.analysis=result;languageServerState.ready=true;
  const folds=await languageRequest("folding",{source:code.value});
  languageServerState.folds=folds?.ranges||[];
  renderSemanticOverlay();lineNumbers();
}
const semanticState = {
  definitions: new Map(),
  functions: new Map(),
  references: new Map(),
  hover: null,
  signature: null
};

function buildSemanticIndex(){
  semanticState.definitions.clear();
  semanticState.functions.clear();
  semanticState.references.clear();
  const source=code.value;
  const rows=source.split(/\r?\n/);
  const definitionPatterns=[
    /^\s*FUNCTION\s+([A-Za-z_][A-Za-z0-9_]*)(?:\s*\(([^)]*)\))?\s*:/i,
    /^\s*([A-Za-z_][A-Za-z0-9_]*)\s*=\s*(?!=)/,
    /^\s*(?:FOR)\s+([A-Za-z_][A-Za-z0-9_]*)\s+IN\b/i
  ];
  rows.forEach((line,index)=>{
    let m=line.match(definitionPatterns[0]);
    if(m){
      const name=m[1], params=(m[2]||"").split(",").map(x=>x.trim()).filter(Boolean);
      semanticState.definitions.set(name,{name,line:index,column:Math.max(0,line.indexOf(name)),kind:"function",params});
      semanticState.functions.set(name,{name,line:index,column:Math.max(0,line.indexOf(name)),params});
      params.forEach(p=>{const clean=p.replace(/=.*/,"").trim(); if(clean) semanticState.definitions.set(clean,{name:clean,line:index,column:Math.max(0,line.indexOf(clean)),kind:"parameter"});});
      return;
    }
    m=line.match(definitionPatterns[1]);
    if(m){
      const name=m[1];
      if(!SARAL_KEYWORDS.includes(name.toUpperCase())) semanticState.definitions.set(name,{name,line:index,column:Math.max(0,line.indexOf(name)),kind:"variable"});
      return;
    }
    m=line.match(definitionPatterns[2]);
    if(m && !SARAL_KEYWORDS.includes(m[1].toUpperCase())) semanticState.definitions.set(m[1],{name:m[1],line:index,column:Math.max(0,line.indexOf(m[1])),kind:"variable"});
  });
  const word=/[A-Za-z_][A-Za-z0-9_]*/g;
  rows.forEach((line,index)=>{
    let m;
    while((m=word.exec(line))){
      const name=m[0];
      if(SARAL_KEYWORDS.includes(name.toUpperCase())) continue;
      const def=semanticState.definitions.get(name);
      const isDefinition=def && def.line===index && def.column===m.index;
      if(!isDefinition){
        if(!semanticState.references.has(name)) semanticState.references.set(name,[]);
        semanticState.references.get(name).push({line:index,column:m.index});
      }
    }
  });
  semanticState.references.forEach((refs,name)=>{
    if(semanticState.definitions.has(name)) refs.unshift({line:semanticState.definitions.get(name).line,column:semanticState.definitions.get(name).column,definition:true});
  });
}

function semanticTokenAtCursor(){
  const cursor=code.selectionStart||0;
  const before=code.value.slice(0,cursor);
  const lineStart=before.lastIndexOf("\n")+1;
  const after=code.value.slice(cursor);
  const left=before.slice(lineStart).match(/[A-Za-z_][A-Za-z0-9_]*$/);
  const right=after.match(/^[A-Za-z0-9_]*/);
  if(!left) return null;
  const name=left[0]+(right?.[0]||"");
  const start=cursor-left[0].length;
  return {name,start,end:start+name.length,line:code.value.slice(0,start).split(/\r?\n/).length-1};
}

function currentCallSignature(){
  const cursor=code.selectionStart||0;
  const before=code.value.slice(0,cursor);
  const m=before.match(/([A-Za-z_][A-Za-z0-9_]*)\s*\(([^()]*)$/);
  if(!m) return null;
  const fn=semanticState.functions.get(m[1]);
  if(!fn) return null;
  const args=m[2].trim() ? m[2].split(",").length : 0;
  return {name:fn.name,params:fn.params,index:Math.max(0,args-1)};
}

function renderSignatureHint(){
  const panel=document.getElementById("signatureHint");
  if(!panel) return;
  const sig=currentCallSignature();
  semanticState.signature=sig;
  if(!sig){panel.hidden=true;return;}
  const body=sig.params.length ? sig.params.map((p,i)=>i===sig.index ? "<b>"+escapeHtml(p)+"</b>" : escapeHtml(p)).join(", ") : "no parameters";
  panel.innerHTML="<b>"+escapeHtml(sig.name)+"</b>("+body+")";
  panel.hidden=false;
}

function semanticNavigate(kind){
  buildSemanticIndex();
  const token=semanticTokenAtCursor();
  if(!token) return false;
  const name=token.name;
  if(kind==="definition"){
    const def=semanticState.definitions.get(name);
    if(!def){setStatus("No definition found for "+name);return false;}
    const pos=code.value.split(/\r?\n/).slice(0,def.line).join("\n").length+(def.line?1:0)+def.column;
    code.focus(); code.setSelectionRange(pos,pos+name.length); code.scrollTop=Math.max(0,def.line*22-80);
    setStatus("Definition: "+name+" • Line "+(def.line+1));
    return true;
  }
  const refs=semanticState.references.get(name)||[];
  if(!refs.length){setStatus("No references found for "+name);return false;}
  const list=refs.map(r=>"Line "+(r.line+1)+(r.definition?" • definition":"")).join(", ");
  openModal("References • "+name,'<p><b>'+escapeHtml(name)+"</b> is used "+refs.length+" time"+(refs.length===1?"":"s")+" in this file.</p><div class=\"reference-list\">"+refs.map((r,i)=>'<button type="button" class="reference-item" data-ref-index="'+i+'">Line '+(r.line+1)+' <small>'+ (r.definition?"definition":"reference")+'</small></button>').join("")+"</div>");
  document.querySelectorAll("[data-ref-index]").forEach(b=>b.onclick=()=>{
    const r=refs[Number(b.dataset.refIndex)];
    closeModal();
    const pos=code.value.split(/\r?\n/).slice(0,r.line).join("\n").length+(r.line?1:0)+r.column;
    code.focus();code.setSelectionRange(pos,pos+name.length);code.scrollTop=Math.max(0,r.line*22-80);
  });
  setStatus(list);
  return true;
}

function currentFoldedSource(){
  const collapsed=new Set(JSON.parse(localStorage.getItem("saral-folded-lines")||"[]"));
  const hidden=new Set();
  for(const f of languageServerState.folds){if(collapsed.has(f.start))for(let i=f.start+1;i<=f.end;i++)hidden.add(i);}
  return {hidden};
}
function toggleFold(line){
  const collapsed=new Set(JSON.parse(localStorage.getItem("saral-folded-lines")||"[]"));
  collapsed.has(line)?collapsed.delete(line):collapsed.add(line);
  localStorage.setItem("saral-folded-lines",JSON.stringify([...collapsed]));
  renderSemanticOverlay();lineNumbers();
}
function highlightSaral(source){
  const parts=escapeHtml(source).split(/(\b[A-Za-z_][A-Za-z0-9_]*\b|"(?:[^"\\]|\\.)*"|\b\d+(?:\.\d+)?\b|\/\/.*|#.*)/g);
  return parts.map(t=>{
    if(/^\/\//.test(t)||/^#/.test(t))return '<span class="tok-comment">'+t+'</span>';
    if(/^"/.test(t))return '<span class="tok-string">'+t+'</span>';
    if(/^\d/.test(t))return '<span class="tok-number">'+t+'</span>';
    if(/^[A-Za-z_]/.test(t)){
      const u=t.toUpperCase();
      if(SARAL_KEYWORDS.includes(u))return '<span class="tok-keyword">'+t+'</span>';
      if(semanticState.functions.has(t))return '<span class="tok-function">'+t+'</span>';
      if(semanticState.definitions.has(t))return '<span class="tok-variable">'+t+'</span>';
    }
    return t;
  }).join("");
}
function renderSemanticOverlay(){
  const host=document.getElementById("codeHighlight");if(!host)return;
  const {hidden}=currentFoldedSource();
  const rows=code.value.split(/\r?\n/);
  host.innerHTML=rows.map((line,i)=>hidden.has(i)?'<span class="folded-placeholder">…</span>':highlightSaral(line)).join("\n")+"\n";
}
function renderFoldControls(){
  const host=document.getElementById("foldControls");if(!host)return;
  const collapsed=new Set(JSON.parse(localStorage.getItem("saral-folded-lines")||"[]"));
  host.innerHTML=(languageServerState.folds||[]).map(f=>'<button type="button" class="fold-control '+(collapsed.has(f.start)?"collapsed":"")+'" data-fold-line="'+f.start+'" style="top:'+(f.start*23+14)+'px">'+(collapsed.has(f.start)?"▸":"▾")+'</button>').join("");
  host.querySelectorAll("[data-fold-line]").forEach(b=>b.onclick=()=>toggleFold(Number(b.dataset.foldLine)));
}
function renderSemanticOverlayAndFolds(){renderSemanticOverlay();renderFoldControls();}
async function renameSymbol(){
  buildSemanticIndex();const token=semanticTokenAtCursor();if(!token)return;
  const oldName=token.name;if(!semanticState.definitions.has(oldName)){setStatus("No definition found for "+oldName);return;}
  openModal("Rename Symbol • "+oldName,'<label>New name<input id="renameSymbolInput" value="'+escapeHtml(oldName)+'" spellcheck="false"></label><div class="modal-actions"><button class="btn play" id="renameApply">Rename</button></div>');
  document.getElementById("renameApply").onclick=async()=>{
    const newName=document.getElementById("renameSymbolInput")?.value.trim(),result=await languageRequest("rename",{source:code.value,oldName,newName});
    if(!result?.ok){setStatus(result?.error||"Rename failed");return;}
    code.value=result.source;localStorage.setItem("saral-web-code",code.value);closeModal();buildSemanticIndex();await refreshLanguageServer();refreshDiagnostics();lineNumbers();setStatus("Renamed "+oldName+" to "+newName);
  };
}
async function formatSourceInEditor(){
  const result=await languageRequest("formatting",{source:code.value});if(!result?.source)return;
  const pos=code.selectionStart||0;code.value=result.source;code.selectionStart=code.selectionEnd=Math.min(pos,code.value.length);
  localStorage.setItem("saral-web-code",code.value);buildSemanticIndex();await refreshLanguageServer();refreshDiagnostics();lineNumbers();setStatus("Formatted SARAL");
}
function matchBracket(){
  const pos=code.selectionStart||0,src=code.value;
  let p=pos-1;if(!"()[]".includes(src[p]))p=pos;
  const pair={"(" : ")",")":"(","[":"]","]":"["};const open="([{".includes(src[p]),close=pair[src[p]];
  if(!close)return;
  let depth=0,step=open?1:-1;
  for(let i=p;open?i<src.length:i>=0;i+=step){
    const ch=src[i];if(ch===src[p])depth++;else if(ch===close){depth--;if(depth===0){code.focus();code.setSelectionRange(p,i+1);setStatus("Matching bracket at position "+(i+1));return;}}
  }
  setStatus("No matching bracket");
}
function renderBracketMatch(){
  const src=code.value,pos=code.selectionStart||0,host=document.getElementById("bracketMarker");if(!host)return;
  const ch=src[pos]||src[pos-1],pairs={"(" : ")",")":"(","[":"]","]":"["};if(!pairs[ch]){host.hidden=true;return;}
  host.hidden=false;host.textContent="Bracket: "+ch+" ↔ "+pairs[ch];
}
function renderSemanticHover(){
  const tip=document.getElementById("semanticHover");
  if(!tip) return;
  buildSemanticIndex();
  const token=semanticTokenAtCursor();
  const sig=currentCallSignature();
  if(sig){
    tip.innerHTML="<b>"+escapeHtml(sig.name)+"</b><br>"+escapeHtml(sig.params.length?"Parameters: "+sig.params.join(", "):"No parameters");
    tip.hidden=false; return;
  }
  if(token && semanticState.definitions.has(token.name)){
    const d=semanticState.definitions.get(token.name);
    tip.innerHTML="<b>"+escapeHtml(token.name)+"</b><br>"+escapeHtml(d.kind)+" • defined on line "+(d.line+1);
    tip.hidden=false; return;
  }
  tip.hidden=true;
}

function editorContext(){
  buildSemanticIndex();
  const cursor=code.selectionStart||0;
  const before=code.value.slice(0,cursor);
  const line=before.split(/\r?\n/).pop() || "";
  const trimmed=line.trim();
  const token=(line.match(/[A-Za-z_][A-Za-z0-9_]*$/)||[""])[0];
  const prefix=token.toUpperCase();
  const previous=(trimmed.slice(0,Math.max(0,trimmed.length-token.length)).trim().split(/\s+/).pop()||"").toUpperCase();
  const identifiers=new Set([...semanticState.definitions.keys(),...semanticState.functions.keys()]);
  const objectNames=(projectState?.things||[]).map(x=>x.id).filter(Boolean);
  const candidates=[];
  if(!trimmed || /^\s*[A-Za-z_]*$/.test(line)) candidates.push(...SARAL_KEYWORDS);
  const contextList=SARAL_CONTEXT[previous] || SARAL_CONTEXT[trimmed.split(/\s+/)[0]?.toUpperCase()];
  if(contextList) candidates.push(...contextList);
  if(/\b(DRAW)\s+[A-Za-z_]*$/i.test(line)) candidates.push("CIRCLE","RECTANGLE");
  if(/\b(POSITION|MOVE|VELOCITY|BOUNDARY)\s+[A-Za-z_]*$/i.test(line)) candidates.push(...objectNames,...identifiers);
  if(/\b(WHEN|TOUCHES|PLAYER|OBJECT)\s+[A-Za-z_]*$/i.test(line)) candidates.push(...objectNames,...identifiers);
  if(/\b(CALL)\s+[A-Za-z_]*$/i.test(line)) candidates.push(...semanticState.functions.keys());
  candidates.push(...identifiers);
  return {cursor,line,trimmed,prefix,token,candidates:[...new Set(candidates)]};
}
function renderAutocomplete(){
  const panel=document.getElementById("autocompletePanel");
  if(!panel) return;
  const ctx=editorContext();
  const filtered=ctx.candidates.filter(x=>!ctx.prefix || x.toUpperCase().startsWith(ctx.prefix)).sort((a,b)=>{
    const rank=x=>SARAL_KEYWORDS.includes(x.toUpperCase())?0:(semanticState.functions.has(x)?1:(semanticState.definitions.has(x)?2:3));
    return rank(a)-rank(b) || a.localeCompare(b);
  }).slice(0,12);
  autocompleteItems=filtered;
  autocompleteIndex=Math.min(autocompleteIndex,Math.max(0,filtered.length-1));
  if(!filtered.length || document.activeElement!==code){panel.hidden=true;return;}
  panel.innerHTML=filtered.map((item,i)=>{
    const kind=SARAL_KEYWORDS.includes(item.toUpperCase())?"keyword":(semanticState.functions.has(item)?"function":(semanticState.definitions.has(item)?"variable":((projectState?.things||[]).some(x=>x.id===item)?"object":"symbol")));
    return '<button type="button" class="autocomplete-item '+(i===autocompleteIndex?"active":"")+'" data-ac-index="'+i+'"><b>'+escapeHtml(item)+'</b><small>'+kind+'</small></button>';
  }).join("");
  panel.hidden=false;
  panel.querySelectorAll("[data-ac-index]").forEach(b=>b.onclick=()=>{
    insertAutocomplete(autocompleteItems[Number(b.dataset.acIndex)]);
  });
}

function insertAutocomplete(value){
  const ctx=editorContext();
  if(!value) return;
  const start=ctx.cursor-ctx.token.length;
  code.value=code.value.slice(0,start)+value+code.value.slice(ctx.cursor);
  code.selectionStart=code.selectionEnd=start+value.length;
  localStorage.setItem("saral-web-code",code.value);
  refreshDiagnostics();
  renderAutocomplete();
  code.focus();
}

function handleAutocompleteKey(e){
  if(document.getElementById("autocompletePanel")?.hidden) return false;
  if(e.key==="ArrowDown"){e.preventDefault();autocompleteIndex=(autocompleteIndex+1)%autocompleteItems.length;renderAutocomplete();return true;}
  if(e.key==="ArrowUp"){e.preventDefault();autocompleteIndex=(autocompleteIndex-1+autocompleteItems.length)%autocompleteItems.length;renderAutocomplete();return true;}
  if(e.key==="Enter" || e.key==="Tab"){
    if(autocompleteItems.length){e.preventDefault();insertAutocomplete(autocompleteItems[autocompleteIndex]);return true;}
  }
  if(e.key==="Escape"){document.getElementById("autocompletePanel").hidden=true;return true;}
  return false;
}

function diagnosticQuickFix(d){
  const lineIndex=Math.max(0,Number(d.line||1)-1);
  const sourceLines=code.value.split(/\r?\n/);
  const line=sourceLines[lineIndex]??"";
  let fixed=null;
  if(d.code==="S1001"){
    const content=line.trimStart();
    const indent=(line.length-content.length);
    const target=Math.round(indent/4)*4;
    fixed=" ".repeat(target)+content;
  } else if(d.code==="S1002"){
    fixed=line.replace(/\t/g,"    ");
  } else if(d.code==="S2001" && !line.trimEnd().endsWith('"')){
    fixed=line+'"';
  } else if(d.code==="S2002"){
    fixed=line.replace(/(\d+)\\.\d+\\./g,"$1.");
  } else if(d.code==="S2003"){
    const col=Math.max(0,Number(d.column||1)-1);
    fixed=line.slice(0,col)+line.slice(col+1);
  }
  return fixed===null?null:()=>{sourceLines[lineIndex]=fixed;code.value=sourceLines.join("\n");localStorage.setItem("saral-web-code",code.value);refreshDiagnostics();lineNumbers();code.focus();};
}

function refreshDiagnostics(){
  try{
    const result=JSON.parse(diagnostics(code.value));
    debuggerState.diagnostics=Array.isArray(result.diagnostics)?result.diagnostics:[];
  }catch{
    debuggerState.diagnostics=[];
  }
  lineNumbers();
  renderDiagnosticPanel();
}
function renderDiagnosticPanel(){
  const host=document.getElementById("diagnosticPanel");
  if(!host) return;
  const items=debuggerState.diagnostics||[];
  host.hidden=!items.length;
  host.innerHTML=items.map((d,i)=>{
    const fix=diagnosticQuickFix(d);
    return '<div class="diagnostic-item '+escapeHtml(d.severity||"error")+'"><button type="button" class="diagnostic-main" data-diagnostic-line="'+Number(d.line)+'"><b>'+escapeHtml(d.severity==="warning"?"Warning":"Error")+' '+escapeHtml(d.code||"")+'</b><span>Line '+Number(d.line)+', column '+Number(d.column)+'</span><small>'+escapeHtml(d.message||"")+'</small></button>'+(fix?'<button type="button" class="diagnostic-fix" data-fix-index="'+i+'">Quick Fix</button>':"")+'</div>';
  }).join("");
  host.querySelectorAll("[data-fix-index]").forEach(b=>b.onclick=e=>{e.stopPropagation();const d=items[Number(b.dataset.fixIndex)];const fix=diagnosticQuickFix(d);if(fix)fix();});
  host.querySelectorAll("[data-diagnostic-line]").forEach(b=>b.onclick=()=>{
    const line=Number(b.dataset.diagnosticLine)-1;
    const text=code.value.split(/\r?\n/).slice(0,line).join("\n");
    const start=text.length+(line>0?1:0);
    code.focus(); code.setSelectionRange(start,start);
    code.scrollTop=Math.max(0,line*20-100);
  });
}
function resolveProjectSource(source) { const system=window.SaralProjectSystem; if(!system)return source; return system.rewriteAssets(system.resolve(source)||source); }

function check() {
  try {
    const result = check_source(resolveProjectSource(code.value));
    refreshDiagnostics(); show(result);
    setStatus(result === "OK" ? "Valid SARAL" : "Needs attention");
  } catch(error) { show(String(error.message||error)); setStatus("Project error"); }
}

function compile() {
  try {
    const result = compile_source(resolveProjectSource(code.value));
    show(result); setStatus(result.startsWith("OK") ? "Compiled" : "Compile error");
  } catch(error) { show(String(error.message||error)); setStatus("Project error"); }
}

code.addEventListener("input", () => {
  localStorage.setItem("saral-web-code", code.value);
  if(window.SaralProjectSystem && activeProjectFile) window.SaralProjectSystem.write(activeProjectFile,code.value);
  if(debuggerState.active){ debuggerState.executable=executableLines(code.value); }
  refreshDiagnostics(); refreshLanguageServer(); buildSemanticIndex(); renderSemanticOverlayAndFolds();
});
code.addEventListener("input",()=>{buildSemanticIndex();autocompleteIndex=0;renderAutocomplete();renderSignatureHint();renderSemanticHover();});
code.addEventListener("click",()=>renderAutocomplete());
code.addEventListener("keydown",e=>{if(handleAutocompleteKey(e))return;});
code.addEventListener("blur",()=>setTimeout(()=>{const p=document.getElementById("autocompletePanel");if(p)p.hidden=true;},150));
code.addEventListener("keyup",()=>{renderSignatureHint();renderSemanticHover();renderBracketMatch();});
code.addEventListener("click",()=>renderBracketMatch());
code.addEventListener("scroll",()=>{const h=document.getElementById("codeHighlight");if(h)h.scrollTop=code.scrollTop;const fc=document.getElementById("foldControls");if(fc)fc.style.transform="translateY(-"+code.scrollTop+"px)";});
code.addEventListener("mouseup",()=>{renderSignatureHint();renderSemanticHover();});
code.addEventListener("mousemove",()=>renderSemanticHover());
code.addEventListener("keydown",e=>{
  if(e.key==="F12"){e.preventDefault();semanticNavigate("definition");}
  else if((e.shiftKey && e.key==="F12")){e.preventDefault();semanticNavigate("references");}
  else if((e.ctrlKey||e.metaKey) && e.key==="F2"){e.preventDefault();renameSymbol();}
  else if(e.key==="F7"){e.preventDefault();formatSourceInEditor();}
  else if(e.key==="F9"){e.preventDefault();matchBracket();}
  else if((e.ctrlKey||e.metaKey) && e.key==="Enter" && e.shiftKey){e.preventDefault();semanticNavigate("references");}
});
code.addEventListener("dblclick",()=>{semanticNavigate("definition");});



code.addEventListener("keydown", event => {
  if (event.key === "Tab") {
    event.preventDefault();
    const a = code.selectionStart;
    const b = code.selectionEnd;
    code.value = code.value.slice(0, a) + "  " + code.value.slice(b);
    code.selectionStart = code.selectionEnd = a + 2;
    lineNumbers();
    renderSemanticOverlay();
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

document.getElementById("goDefinitionBtn")?.addEventListener("click",()=>semanticNavigate("definition"));
document.getElementById("findReferencesBtn")?.addEventListener("click",()=>semanticNavigate("references"));
document.getElementById("renameSymbolBtn")?.addEventListener("click",renameSymbol);
document.getElementById("formatBtn")?.addEventListener("click",formatSourceInEditor);
document.getElementById("bracketBtn")?.addEventListener("click",matchBracket);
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
document.getElementById("debugBtn")?.addEventListener("click", debugSource);
document.getElementById("debugStart")?.addEventListener("click", debugStart);
document.getElementById("debugStep")?.addEventListener("click", debugStep);
document.getElementById("debugReverse")?.addEventListener("click", debugReverse);
document.getElementById("debugStepOver")?.addEventListener("click", debugStepOver);
document.getElementById("debugStepOut")?.addEventListener("click", debugStepOut);
document.getElementById("debugRunCursor")?.addEventListener("click", debugRunToCursor);
document.getElementById("debugContinue")?.addEventListener("click", debugContinue);
document.getElementById("debugStop")?.addEventListener("click", debugStop);
document.getElementById("liveGameInspector")?.addEventListener("click",e=>{if(e.target.id==="livePauseBtn")toggleLiveGamePause();if(e.target.id==="liveFrameBtn")debugGameFrame();if(e.target.id==="liveScoreBtn")editLiveGameState("score");if(e.target.id==="liveLivesBtn")editLiveGameState("lives");});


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

window.SaralBuildAPI={
  getSource:()=>code.value,
  check:()=>check_source(resolveProjectSource(code.value)),
  compile:()=>compile_source(resolveProjectSource(code.value)),
  run:()=>execute(code.value),
  getFiles:()=>window.SaralProjectSystem?.list?.().reduce((o,p)=>(o[p]=window.SaralProjectSystem.read(p),o),{})||{},
  writeFile:(p,v)=>window.SaralProjectSystem?.write?.(p,v),
  version:()=>version()
};
window.dispatchEvent(new CustomEvent("saral:build-api-ready"));
initSceneSystemUI();
initProjectSystemUI();
window.SaralLearningSystem?.mount(document.getElementById("learningSystemHost"));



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
let activeProjectFile = "main.srl";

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
    "GAME " + quote(projectState.name) + ":",
    '    BACKGROUND "assets/background.png"'
  ];

  if (player) {
    lines.push("    PLAYER " + player.id);
    lines.push("    POSITION " + player.id + " AT " + player.x + " " + player.y);
  }

  for (const obj of objects) {
    lines.push("    OBJECT " + obj.id);
    lines.push("    POSITION " + obj.id + " AT " + obj.x + " " + obj.y);
  }

  lines.push("    SCORE " + projectState.scoreStart);

  lines.push("    WHEN START:");
  if (player) lines.push("        POSITION " + player.id + " AT " + player.x + " " + player.y);
  lines.push("        SCORE " + projectState.scoreStart);

  if (player && star) {
    lines.push("    WHEN " + player.id + " TOUCHES " + star.id + ":");
    lines.push("        SCORE SCORE + " + projectState.touchScore);
    if (projectState.moveStar) lines.push("        POSITION " + star.id + " AT 500 120");
    if (projectState.playSound) lines.push('        SOUND "assets/collect.wav"');
  }

  for (const rule of projectState.extraRules) {
    const eventName = String(rule.name || "Custom Event").replace(/[^A-Za-z0-9_ ]/g, "").trim() || "Custom Event";
    lines.push("    WHEN " + quote(eventName) + ":");
    lines.push("        SHOW " + quote(rule.message || "Show a message"));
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
    '<label>Role<input id="thingRoleInput" value="' + String(thing.role||"Game Object").replace(/"/g, "&quot;") + '"></label>' +
    '<label>X<input id="thingXInput" type="number" value="' + thing.x + '"></label>' +
    '<label>Y<input id="thingYInput" type="number" value="' + thing.y + '"></label>' +
    '<label>Icon<input id="thingIconInput" value="' + String(thing.icon||"✨").replace(/"/g, "&quot;") + '"></label>' +
    '</div>' +
    '<div class="modal-actions"><button class="btn light" id="duplicateThingBtn">Duplicate</button><button class="btn light" id="deleteThingBtn">Delete</button><button class="btn play" id="saveThingBtn">Save</button></div>');
  document.getElementById("saveThingBtn").onclick = () => {
    thing.label = document.getElementById("thingNameInput").value.trim() || thing.label;
    thing.role = document.getElementById("thingRoleInput").value.trim() || thing.role;
    thing.icon = document.getElementById("thingIconInput").value.trim() || thing.icon;
    thing.x = Number(document.getElementById("thingXInput").value) || 0;
    thing.y = Number(document.getElementById("thingYInput").value) || 0;
    closeModal(); renderThings(); renderRules(); syncProjectToCode({run:true});
  };
  document.getElementById("duplicateThingBtn").onclick = () => { closeModal(); duplicateThing(id); };
  document.getElementById("deleteThingBtn").onclick = () => {
    if (projectState.things.length <= 1) return;
    projectState.things = projectState.things.filter(t => t.id !== id);
    closeModal(); renderThings(); renderRules(); syncProjectToCode({run:true});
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

function sceneEditorHtml() {
  return '<div class="scene-editor">' +
    '<div class="scene-toolbar"><button class="btn light" id="sceneGridBtn">▦ Grid</button><button class="btn light" id="sceneResetBtn">↺ Reset</button><button class="btn play" id="sceneDoneBtn">Done</button></div>' +
    '<canvas id="sceneCanvas" width="720" height="400"></canvas>' +
    '<p class="scene-hint">Drag an object to move it. Changes are written back to the real project and SARAL source.</p>' +
  '</div>';
}

function openSceneEditor() {
  openModal("Scene Editor", sceneEditorHtml());
  const scene = document.getElementById("sceneCanvas");
  const sctx = scene.getContext("2d");
  let grid = true;
  let dragging = null;

  function drawScene() {
    sctx.clearRect(0,0,scene.width,scene.height);
    sctx.fillStyle = "#08111f";
    sctx.fillRect(0,0,scene.width,scene.height);
    if (grid) {
      sctx.strokeStyle = "#ffffff12";
      for(let x=0;x<scene.width;x+=40){sctx.beginPath();sctx.moveTo(x,0);sctx.lineTo(x,scene.height);sctx.stroke();}
      for(let y=0;y<scene.height;y+=40){sctx.beginPath();sctx.moveTo(0,y);sctx.lineTo(scene.width,y);sctx.stroke();}
    }
    for (const t of projectState.things) {
      const x=Math.max(0,Math.min(scene.width-64,Number(t.x)||0));
      const y=Math.max(0,Math.min(scene.height-64,Number(t.y)||0));
      sctx.fillStyle=t.type==="PLAYER"?"#ffcf5a":"#7653ff";
      sctx.fillRect(x,y,58,58);
      sctx.font="24px system-ui"; sctx.fillText(t.icon||"✨",x+16,y+30);
      sctx.fillStyle="#fff"; sctx.font="bold 11px system-ui"; sctx.fillText(t.label,x+4,y+52);
    }
  }

  function hit(x,y) {
    return [...projectState.things].reverse().find(t => {
      const tx=Number(t.x)||0, ty=Number(t.y)||0;
      return x>=tx && x<=tx+64 && y>=ty && y<=ty+64;
    });
  }

  scene.addEventListener("pointerdown", e => {
    const r=scene.getBoundingClientRect();
    const x=(e.clientX-r.left)*(scene.width/r.width);
    const y=(e.clientY-r.top)*(scene.height/r.height);
    dragging=hit(x,y);
    if(dragging) scene.setPointerCapture(e.pointerId);
  });
  scene.addEventListener("pointermove", e => {
    if(!dragging)return;
    const r=scene.getBoundingClientRect();
    dragging.x=Math.max(0,Math.min(scene.width-64,Math.round((e.clientX-r.left)*(scene.width/r.width)-29)));
    dragging.y=Math.max(0,Math.min(scene.height-64,Math.round((e.clientY-r.top)*(scene.height/r.height)-29)));
    drawScene();
  });
  scene.addEventListener("pointerup", () => { if(dragging){syncProjectToCode();renderThings();renderRules();} dragging=null; });
  document.getElementById("sceneGridBtn").onclick=()=>{grid=!grid;drawScene();};
  document.getElementById("sceneResetBtn").onclick=()=>{projectState.things.forEach(t=>{if(t.id==="player"){t.x=120;t.y=220;}else if(t.id==="star"){t.x=420;t.y=180;}else if(t.id==="coin"){t.x=560;t.y=260;}else if(t.id==="ground"){t.x=120;t.y=360;}});drawScene();};
  document.getElementById("sceneDoneBtn").onclick=()=>{syncProjectToCode({run:true});closeModal();};
  drawScene();
}

function duplicateThing(id) {
  const source=projectState.things.find(t=>t.id===id);
  if(!source)return;
  const n={...source,id:id+"_"+Date.now().toString(36).slice(-4),label:source.label+" Copy",x:(Number(source.x)||0)+40,y:(Number(source.y)||0)+40};
  projectState.things.push(n);
  renderThings(); renderRules(); syncProjectToCode({run:true});
}

function addCodeSnippet(label, snippet) {
  code.value = code.value.replace(/\\s+$/,"") + "\\n\\n" + snippet.trim() + "\\n";
  localStorage.setItem("saral-web-code",code.value);
  lineNumbers();
  setStatus(label);
}

function localArtifact(name, data) {
  const key="saral-artifact-"+name;
  localStorage.setItem(key,JSON.stringify({...data,updatedAt:new Date().toISOString()}));
  return key;
}


const blockLibrary = {
  event: [
    {type:"start", label:"When Game Starts", icon:"🚩", color:"green"},
    {type:"touch", label:"When Player Touches Object", icon:"🤝", color:"orange"}
  ],
  action: [
    {type:"score", label:"Change Score", icon:"🏆", color:"purple"},
    {type:"move", label:"Move Object", icon:"✦", color:"blue"},
    {type:"show", label:"Show Message", icon:"💬", color:"pink"}
  ],
  logic: [
    {type:"if", label:"If Condition", icon:"🔀", color:"cyan"}
  ]
};

let blockState = [];

function escapeHtml(value) {
  return String(value ?? "").replace(/&/g,"&amp;").replace(/</g,"&lt;").replace(/>/g,"&gt;").replace(/"/g,"&quot;");
}

function sourceToBlocks(source) {
  const blocks = [];
  const lines = source.split(/\r?\n/);
  for (const raw of lines) {
    const line = raw.trim();
    const indent = raw.match(/^\s*/)?.[0].length || 0;
    let m;
    if (/^WHEN START:?$/i.test(line)) blocks.push({type:"start"});
    else if ((m=line.match(/^WHEN\s+(.+?)\s+TOUCHES\s+(.+?):?$/i))) blocks.push({type:"touch",player:m[1],object:m[2]});
    else if (indent >= 8 && (m=line.match(/^SCORE\s+SCORE\s*\+\s*(-?\d+(?:\.\d+)?)$/i))) blocks.push({type:"score",amount:m[1]});
    else if (indent >= 8 && (m=line.match(/^POSITION\s+(\w+)\s+AT\s+(-?\d+)\s+(-?\d+)$/i))) blocks.push({type:"move",object:m[1],x:m[2],y:m[3]});
    else if (indent >= 8 && (m=line.match(/^SHOW\s+"([\s\S]*)"$/i))) blocks.push({type:"show",message:m[1]});
    else if (indent >= 8 && (m=line.match(/^IF\s+(.+?):$/i))) blocks.push({type:"if",condition:m[1]});
  }
  if (!blocks.length) blocks.push({type:"start"});
  return blocks;
}

function blocksToSource(blocks) {
  const player = projectState.things.find(t => t.type === "PLAYER") || projectState.things[0];
  const star = projectState.things.find(t => t.id === "star") || projectState.things.find(t => t.type === "OBJECT");
  const lines = [
    "GAME " + quote(projectState.name) + ":",
    '    BACKGROUND "assets/background.png"'
  ];
  if (player) {
    lines.push("    PLAYER " + player.id);
    lines.push("    POSITION " + player.id + " AT " + (player.x||0) + " " + (player.y||0));
  }
  for (const obj of projectState.things.filter(t => t.type === "OBJECT")) {
    lines.push("    OBJECT " + obj.id);
    lines.push("    POSITION " + obj.id + " AT " + (obj.x||0) + " " + (obj.y||0));
  }
  lines.push("    SCORE " + (projectState.scoreStart||0));
  for (const b of blocks) {
    if (b.type === "start") {
      lines.push("    WHEN START:");
      if (player) lines.push("        POSITION " + player.id + " AT " + (player.x||0) + " " + (player.y||0));
      lines.push("        SCORE " + (projectState.scoreStart||0));
    }
    if (b.type === "touch") {
      lines.push("    WHEN " + (b.player || player?.id || "player") + " TOUCHES " + (b.object || star?.id || "star") + ":");
    }
    if (b.type === "score") lines.push("        SCORE SCORE + " + (Number(b.amount)||0));
    if (b.type === "move") lines.push("        POSITION " + (b.object || star?.id || "star") + " AT " + (Number(b.x)||0) + " " + (Number(b.y)||0));
    if (b.type === "show") lines.push('        SHOW ' + quote(b.message || "Hello from SARAL"));
    if (b.type === "if") lines.push("        IF " + (b.condition || "SCORE > 0") + ":");
  }
  return lines.join("\n") + "\n";
}

function blockLabel(block) {
  if (block.type==="start") return "When Game Starts";
  if (block.type==="touch") return "When " + (block.player||"player") + " touches " + (block.object||"star");
  if (block.type==="score") return "Change Score by " + (block.amount||1);
  if (block.type==="move") return "Move " + (block.object||"star") + " to " + (block.x||0) + ", " + (block.y||0);
  if (block.type==="show") return "Show: " + (block.message||"Hello from SARAL");
  if (block.type==="if") return "If " + (block.condition||"SCORE > 0");
  return "SARAL Block";
}

function renderBlockWorkspace() {
  const host = document.getElementById("blockWorkspace");
  if (!host) return;
  const things = projectState.things;
  host.innerHTML = '<div class="block-toolbar"><div><b>Blocks</b><small>Drag blocks into the workspace. They become real SARAL code.</small></div><button class="btn light" id="syncBlocksBtn">↻ Sync from Code</button></div>' +
    '<div class="block-layout"><div class="block-palette"><b>Build</b>' +
    Object.entries(blockLibrary).map(([group,items]) =>
      '<div class="block-group"><small>'+group.toUpperCase()+'</small>'+items.map(item =>
        '<button class="palette-block '+item.color+'" draggable="true" data-block-type="'+item.type+'">'+item.icon+' '+item.label+'</button>'
      ).join("")+'</div>'
    ).join("") +
    '</div><div class="block-canvas" id="blockCanvas"></div></div>';
  const canvasEl=document.getElementById("blockCanvas");
  blockState.forEach((block,index)=>{
    const el=document.createElement("div");
    el.className="saral-block "+(block.type==="start"||block.type==="touch"?"event-block":"action-block");
    el.dataset.index=index;
    el.draggable=true;
    el.innerHTML='<span class="block-grip">⋮⋮</span><span class="block-icon">'+
      (block.type==="start"?"🚩":block.type==="touch"?"🤝":block.type==="score"?"🏆":block.type==="move"?"✦":block.type==="show"?"💬":"🔀")+
      '</span><div class="block-content"><b>'+escapeHtml(blockLabel(block))+'</b><div class="block-fields">'+
      (block.type==="touch" ? '<select data-field="player">'+things.map(t=>'<option value="'+escapeHtml(t.id)+'" '+(t.id===(block.player||"player")?"selected":"")+'>'+escapeHtml(t.label)+'</option>').join("")+'</select><span>touches</span><select data-field="object">'+things.filter(t=>t.type==="OBJECT").map(t=>'<option value="'+escapeHtml(t.id)+'" '+(t.id===(block.object||"star")?"selected":"")+'>'+escapeHtml(t.label)+'</option>').join("")+'</select>' : "")+
      (block.type==="score" ? '<input data-field="amount" type="number" value="'+escapeHtml(block.amount||1)+'" aria-label="score amount">' : "")+
      (block.type==="move" ? '<select data-field="object">'+things.map(t=>'<option value="'+escapeHtml(t.id)+'" '+(t.id===(block.object||"star")?"selected":"")+'>'+escapeHtml(t.label)+'</option>').join("")+'</select><input data-field="x" type="number" value="'+escapeHtml(block.x||0)+'"><input data-field="y" type="number" value="'+escapeHtml(block.y||0)+'">' : "")+
      (block.type==="show" ? '<input data-field="message" value="'+escapeHtml(block.message||"Hello from SARAL")+'" aria-label="message">' : "")+
      (block.type==="if" ? '<input data-field="condition" value="'+escapeHtml(block.condition||"SCORE > 0")+'" aria-label="condition">' : "")+
      '</div></div><button class="block-delete" title="Delete block">×</button>';
    el.addEventListener("dragstart",e=>{e.dataTransfer.setData("text/plain",String(index));el.classList.add("dragging");});
    el.addEventListener("dragend",()=>el.classList.remove("dragging"));
    el.querySelectorAll("[data-field]").forEach(input=>input.addEventListener("input",()=>{
      block[input.dataset.field]=input.value;
      syncBlocksToCode();
    }));
    el.querySelector(".block-delete").onclick=()=>{blockState.splice(index,1);renderBlockWorkspace();syncBlocksToCode();};
    canvasEl.appendChild(el);
  });
  canvasEl.addEventListener("dragover",e=>{e.preventDefault();canvasEl.classList.add("drop-ready");});
  canvasEl.addEventListener("dragleave",()=>canvasEl.classList.remove("drop-ready"));
  canvasEl.addEventListener("drop",e=>{
    e.preventDefault();canvasEl.classList.remove("drop-ready");
    const paletteType=e.dataTransfer.getData("block-type");
    const existing=e.dataTransfer.getData("text/plain");
    if(paletteType){blockState.push({type:paletteType});}
    else if(existing!==""){const from=Number(existing);const [moved]=blockState.splice(from,1);blockState.push(moved);}
    renderBlockWorkspace();syncBlocksToCode();
  });
  host.querySelectorAll(".palette-block").forEach(btn=>btn.addEventListener("dragstart",e=>e.dataTransfer.setData("block-type",btn.dataset.blockType)));
  document.getElementById("syncBlocksBtn").onclick=()=>{blockState=sourceToBlocks(code.value);renderBlockWorkspace();setStatus("Blocks synced from SARAL code");};
}

function syncBlocksToCode() {
  const source=blocksToSource(blockState);
  code.value=source;
  lastSource=source;
  localStorage.setItem("saral-web-code",source);
  lineNumbers();
  saveProjectState();
  execute(source);
  setStatus("Blocks → SARAL code");
}

function openBlocksMode() {
  blockState=sourceToBlocks(code.value);
  const mini=document.querySelector(".code-mini");
  mini.style.display="none";
  document.querySelector(".block-workspace")?.remove();
  const host=document.createElement("div");
  host.id="blockWorkspace";
  host.className="block-workspace";
  mini.parentElement.appendChild(host);
  renderBlockWorkspace();
}

function openCodeMode() {
  document.querySelector(".block-workspace")?.remove();
  document.querySelector(".code-mini").style.display="block";
  code.focus();
  setStatus("SARAL code editor");
}

function openWorkspacePanel(title) {
  const level=Number(localStorage.getItem("saral-class")||7);
  const actions = {
    "My Game": {title:"My Game", body:'<p>Your live game is backed by the real project model.</p><button class="btn play" id="sceneOpenBtn">Open Scene Editor</button> <button class="btn light" id="playPanelBtn">Play</button>'},
    "Things": {title:"Things", body:'<p>Add, duplicate, edit and position real game objects.</p><button class="btn play" id="addThingPanelBtn">＋ Add Thing</button> <button class="btn light" id="sceneOpenBtn">Open Scene</button>'},
    "Scenes": {title:"Scenes", body:'<p>Arrange objects visually on the scene canvas.</p><button class="btn play" id="sceneOpenBtn">Open Scene Editor</button> <button class="btn light" id="sceneResetQuickBtn">Reset Positions</button>'},
    "Sounds": {title:"Sounds", body:'<p>Toggle the collectible sound in the game rule and persist the choice.</p><button class="btn play" id="soundPanelBtn">Toggle Collect Sound</button>'},
    "Looks": {title:"Looks", body:'<p>Change the visual identity of the selected object.</p><label>Object<select id="lookThingSelect">'+projectState.things.map(t=>'<option value="'+t.id+'">'+t.label+'</option>').join("")+'</select></label><label>Icon<input id="lookIcon" value="✨"></label><button class="btn play" id="saveLookBtn">Apply Look</button>'},
    "Guide": {title:"Guide", body:'<p>SARAL projects are built from objects, events, actions and source. Try changing an object in Things, then inspect the generated code.</p><button class="btn play" id="guideSceneBtn">Open Scene Editor</button>'},
    "Create": {title:"Create", body:'<p>Choose what you want to create.</p><button class="btn play" id="createThingBtn">Game Object</button> <button class="btn light" id="createRuleBtn">Game Rule</button>'},
    "Code": {title:"Code", body:'<p>Edit the real <b>main.srl</b> source. Changes are executed by the SARAL WebAssembly runtime.</p><button class="btn play" id="focusCodeBtn">Focus Code</button>'},
    "Build": {title:"Build", body:'<p>Compile the current program into SARAL bytecode.</p><button class="btn play" id="panelBuildBtn">Build Project</button>'},
    "Run": {title:"Run", body:'<p>Run the current SARAL program in the live preview.</p><button class="btn play" id="panelRunBtn">Run Project</button>'},
    "Debug": {title:"Debug", body:'<p>Inspect syntax and runtime output.</p><button class="btn play" id="panelDebugBtn">Run Diagnostics</button>'},
    "Test": {title:"Test", body:'<p>Create a local test record and validate the current source.</p><button class="btn play" id="panelTestBtn">Run Test</button>'},
    "Assets": {title:"Assets", body:'<p>SARAL assets include sprites, backgrounds, sounds and music.</p><button class="btn play" id="assetBtn">Toggle Collect Sound</button>'},
    "Blocks": {title:"Blocks", body:'<p>The visual rules are the project model. Change a rule and the SARAL source updates immediately.</p><button class="btn play" id="sceneOpenBtn">Open Scene</button>'},
    "Logic": {title:"Logic", body:'<p>Add a real conditional to the source.</p><button class="btn play" id="logicBtn">Add IF Example</button>'},
    "Math": {title:"Math", body:'<p>Add a real SARAL math expression.</p><button class="btn play" id="mathBtn">Add Math Example</button>'},
    "Variables": {title:"Variables", body:'<p>Add a named value to your SARAL program.</p><button class="btn play" id="varsBtn">Add Variable</button>'},
    "Data": {title:"Data", body:'<p>Create a local project dataset and add a list example to SARAL.</p><button class="btn play" id="dataBtn">Create Dataset</button>'},
    "Packages": {title:"Packages", body:'<p>Manage the project package manifest locally.</p><button class="btn play" id="packageBtn">Create package.json</button>'},
    "AI Lab": {title:"AI Lab", body:'<p>Create an AI project configuration and keep the prompt in the project workspace.</p><label>Goal<input id="aiGoal" value="Recognize useful patterns"></label><button class="btn play" id="aiBtn">Create AI Config</button>'},
    "AI Assistant": {title:"AI Assistant", body:'<p>Save a debugging request as a project task.</p><label>Task<textarea id="assistantTask">Explain the current SARAL program and find likely errors.</textarea></label><button class="btn play" id="assistantBtn">Create Task</button>'},
    "Search": {title:"Search", body:'<p>Search inside the current source.</p><input id="searchInput" placeholder="Search code"><button class="btn play" id="searchNow">Search</button>'},
    "Git": {title:"Git", body:'<p>Create a local source snapshot. This gives the project a real version point.</p><button class="btn play" id="snapshotBtn">Create Snapshot</button>'},
    "Source Control": {title:"Source Control", body:'<p>Create a source snapshot with the current project name and source hash.</p><button class="btn play" id="snapshotBtn">Snapshot Changes</button>'},
    "Extensions": {title:"Extensions", body:'<p>Register a local extension manifest for this project.</p><button class="btn play" id="extensionBtn">Add Extension</button>'},
    "Help": {title:"Help", body:'<p>SARAL Studio uses the same project state for Blocks, Scene and Code. Start with Things, then Rules, then Code.</p>'},
    "Database": {title:"Database", body:'<p>Create a local table schema for the project.</p><button class="btn play" id="dbBtn">Create Scores Table</button>'},
    "API": {title:"API", body:'<p>Create a local API endpoint definition for the project.</p><button class="btn play" id="apiBtn">Create /score Endpoint</button>'},
    "Simulator": {title:"Simulator", body:'<p>Run the current game repeatedly as a local simulation.</p><button class="btn play" id="simBtn">Simulate 10 Runs</button>'},
    "Deploy": {title:"Deploy", body:'<p>Create a deployment manifest from the current source.</p><button class="btn play" id="deployBtn">Create Deploy Manifest</button>'},
    "Settings": {title:"Settings", body:'<p>Studio settings are stored locally in this browser.</p><button class="btn play" id="settingsBtn">Save Studio Settings</button>'},
    "Notebooks": {title:"Notebooks", body:'<p>Create a notebook cell from the current source.</p><button class="btn play" id="notebookBtn">Create Notebook</button>'},
    "Datasets": {title:"Datasets", body:'<p>Create a sample dataset for a Class 11 project.</p><button class="btn play" id="datasetBtn">Create Dataset</button>'},
    "Models": {title:"Models", body:'<p>Create a model configuration tied to the project dataset.</p><button class="btn play" id="modelBtn">Create Model Config</button>'},
    "Hardware": {title:"Hardware", body:'<p>Create an IoT device definition.</p><button class="btn play" id="hardwareBtn">Add Sensor</button>'},
    "Simulations": {title:"Simulations", body:'<p>Create a simulation configuration for the project.</p><button class="btn play" id="simulationBtn">Create Simulation</button>'},
    "Web": {title:"Web", body:'<p>Create a web route definition for the project.</p><button class="btn play" id="webBtn">Create /home Route</button>'},
    "Design": {title:"Design", body:'<p>Create a semantic UI screen definition.</p><button class="btn play" id="designBtn">Create Home Screen</button>'},
    "Backend": {title:"Backend", body:'<p>Create a backend service definition.</p><button class="btn play" id="backendBtn">Create Service</button>'},
    "Cloud": {title:"Cloud", body:'<p>Create a cloud deployment configuration.</p><button class="btn play" id="cloudBtn">Create Cloud Config</button>'},
    "DevOps": {title:"DevOps", body:'<p>Create a CI pipeline definition for the project.</p><button class="btn play" id="devopsBtn">Create Pipeline</button>'},
    "Monitoring": {title:"Monitoring", body:'<p>Create a monitoring configuration.</p><button class="btn play" id="monitorBtn">Create Monitor</button>'},
    "Issues": {title:"Issues", body:'<p>Create an issue from the current project status.</p><button class="btn play" id="issueBtn">Create Issue</button>'},
    "Challenges": {title:"Challenge", body:'<p>Increase the touch score and add a collectible.</p><button class="btn play" id="challengePanelBtn">Apply Challenge</button>'},
    "Projects": {title:"Projects", body:'<p>The current project is stored locally in this browser.</p><button class="btn play" id="newProjectBtn">New Project</button>'},
    "My Projects": {title:"Projects", body:'<p>The current project is stored locally in this browser.</p><button class="btn play" id="newProjectBtn">New Project</button>'}
  };
  const item=actions[title] || {title,body:'<p>This workspace capability is available at Class '+level+'.</p>'};
  openModal(item.title,item.body);
  setTimeout(() => {
    document.getElementById("sceneOpenBtn")?.addEventListener("click",openSceneEditor);\n    document.getElementById("sceneResetQuickBtn")?.addEventListener("click",()=>{projectState.things.forEach(t=>{if(t.id==="player"){t.x=120;t.y=220;}else if(t.id==="star"){t.x=420;t.y=180;}else if(t.id==="coin"){t.x=560;t.y=260;}else if(t.id==="ground"){t.x=120;t.y=360;}});renderThings();syncProjectToCode({run:true});closeModal();});
    document.getElementById("guideSceneBtn")?.addEventListener("click",openSceneEditor);
    document.getElementById("addThingPanelBtn")?.addEventListener("click",()=>{closeModal();addThing();});
    document.getElementById("createThingBtn")?.addEventListener("click",()=>{closeModal();addThing();});
    document.getElementById("createRuleBtn")?.addEventListener("click",()=>{closeModal();addRule();});
    document.getElementById("playPanelBtn")?.addEventListener("click",()=>{closeModal();run();});
    document.getElementById("focusCodeBtn")?.addEventListener("click",()=>{closeModal();code.focus();});
    document.getElementById("panelBuildBtn")?.addEventListener("click",()=>{closeModal();compile();});
    document.getElementById("panelRunBtn")?.addEventListener("click",()=>{closeModal();run();});
    document.getElementById("panelDebugBtn")?.addEventListener("click",()=>{closeModal();check();});
    document.getElementById("panelTestBtn")?.addEventListener("click",()=>{const ok=check_source(code.value)==="OK";localArtifact("tests",{name:"main.srl",passed:ok,source:code.value});closeModal();setStatus(ok?"Test passed":"Test failed");show(ok?"TEST PASS\\nmain.srl is syntactically valid.":"TEST FAIL\\nCheck the Console for syntax errors.");});
    document.getElementById("soundPanelBtn")?.addEventListener("click",()=>{projectState.playSound=!projectState.playSound;renderRules();syncProjectToCode({run:true});closeModal();});
    document.getElementById("assetBtn")?.addEventListener("click",()=>{projectState.playSound=!projectState.playSound;renderRules();syncProjectToCode({run:true});closeModal();});
    document.getElementById("logicBtn")?.addEventListener("click",()=>{addCodeSnippet("IF example added",'IF SCORE > 0:\\n    SHOW "Logic works in SARAL."');closeModal();});
    document.getElementById("mathBtn")?.addEventListener("click",()=>{addCodeSnippet("Math example added",'value = SQRT(81)\\nSHOW value');closeModal();});
    document.getElementById("varsBtn")?.addEventListener("click",()=>{addCodeSnippet("Variable example added",'SET points = 10\\nSHOW points');closeModal();});
    document.getElementById("dataBtn")?.addEventListener("click",()=>{localArtifact("dataset",{name:"prizes",rows:[[10],[20],[30]],columns:["score"]});addCodeSnippet("Dataset created",'SET prizes = [10, 20, 30]\\nSHOW LENGTH(prizes)');closeModal();});
    document.getElementById("packageBtn")?.addEventListener("click",()=>{localArtifact("package",{name:projectState.name,dependencies:[]});closeModal();setStatus("Package manifest created");});
    document.getElementById("aiBtn")?.addEventListener("click",()=>{localArtifact("ai",{goal:document.getElementById("aiGoal").value,provider:"SARAL semantic AI"});closeModal();setStatus("AI config created");});
    document.getElementById("assistantBtn")?.addEventListener("click",()=>{localArtifact("assistant",{task:document.getElementById("assistantTask").value,source:code.value});closeModal();setStatus("AI task created");});
    document.getElementById("snapshotBtn")?.addEventListener("click",()=>{localArtifact("snapshot",{project:projectState.name,source:code.value,things:projectState.things});closeModal();setStatus("Source snapshot created");});
    document.getElementById("extensionBtn")?.addEventListener("click",()=>{localArtifact("extension",{name:"saral-extension",enabled:true});closeModal();setStatus("Extension registered");});
    document.getElementById("dbBtn")?.addEventListener("click",()=>{localArtifact("database",{tables:[{name:"scores",columns:["player","score"]}]});closeModal();setStatus("Scores table created");});
    document.getElementById("apiBtn")?.addEventListener("click",()=>{localArtifact("api",{routes:[{method:"GET",path:"/score",returns:"score"}]});closeModal();setStatus("API endpoint created");});
    document.getElementById("simBtn")?.addEventListener("click",()=>{let passed=0;for(let i=0;i<10;i++)if(check_source(code.value)==="OK")passed++;localArtifact("simulation",{runs:10,passed});closeModal();setStatus("Simulation: "+passed+"/10 passed");});
    document.getElementById("deployBtn")?.addEventListener("click",()=>{localArtifact("deploy",{entry:"main.srl",target:"saral-web"});closeModal();setStatus("Deploy manifest created");});
    document.getElementById("settingsBtn")?.addEventListener("click",()=>{localArtifact("settings",{level,theme:"dark",autosave:true});closeModal();setStatus("Settings saved");});
    document.getElementById("notebookBtn")?.addEventListener("click",()=>{localArtifact("notebook",{cells:[{type:"code",source:code.value}]});closeModal();setStatus("Notebook created");});
    document.getElementById("datasetBtn")?.addEventListener("click",()=>{localArtifact("dataset",{name:"training-data",rows:[[1,2],[2,4],[3,6]],columns:["x","y"]});closeModal();setStatus("Dataset created");});
    document.getElementById("modelBtn")?.addEventListener("click",()=>{localArtifact("model",{name:"saral-model",type:"classifier",dataset:"training-data"});closeModal();setStatus("Model config created");});
    document.getElementById("hardwareBtn")?.addEventListener("click",()=>{localArtifact("hardware",{devices:[{name:"Light Sensor",type:"sensor",pin:1}]});closeModal();setStatus("Sensor added");});
    document.getElementById("simulationBtn")?.addEventListener("click",()=>{localArtifact("simulation",{name:"IoT simulation",steps:100});closeModal();setStatus("Simulation created");});
    document.getElementById("webBtn")?.addEventListener("click",()=>{localArtifact("web",{routes:[{path:"/home",method:"GET"}]});closeModal();setStatus("Web route created");});
    document.getElementById("designBtn")?.addEventListener("click",()=>{localArtifact("design",{screens:[{name:"Home",nodes:["Title","Button"]}]});closeModal();setStatus("Home screen created");});
    document.getElementById("backendBtn")?.addEventListener("click",()=>{localArtifact("backend",{services:[{name:"main",runtime:"saral"}]});closeModal();setStatus("Backend service created");});
    document.getElementById("cloudBtn")?.addEventListener("click",()=>{localArtifact("cloud",{provider:"cloudflare",entry:"main.srl"});closeModal();setStatus("Cloud config created");});
    document.getElementById("devopsBtn")?.addEventListener("click",()=>{localArtifact("devops",{steps:["check","build","test","deploy"]});closeModal();setStatus("Pipeline created");});
    document.getElementById("monitorBtn")?.addEventListener("click",()=>{localArtifact("monitoring",{metrics:["runtime","errors","builds"]});closeModal();setStatus("Monitor created");});
    document.getElementById("issueBtn")?.addEventListener("click",()=>{localArtifact("issues",{items:[{title:"Review current SARAL project",status:"open"}]});closeModal();setStatus("Issue created");});
    document.getElementById("challengePanelBtn")?.addEventListener("click",()=>{projectState.touchScore+=1;const id="thing"+Date.now().toString(36).slice(-5);projectState.things.push({id,label:"Bonus Star",icon:"⭐",role:"Collectible",type:"OBJECT",x:600,y:120});renderThings();renderRules();syncProjectToCode({run:true});closeModal();setStatus("Challenge applied");});
    document.getElementById("newProjectBtn")?.addEventListener("click",()=>{closeModal();projectState=structuredClone(defaultProject);projectState.name="New SARAL Project";syncProjectToCode({run:true});renderThings();renderRules();});
    document.getElementById("searchNow")?.addEventListener("click",()=>{const q=document.getElementById("searchInput").value;const pos=code.value.toLowerCase().indexOf(q.toLowerCase());closeModal();code.focus();code.setSelectionRange(Math.max(0,pos),Math.max(0,pos)+q.length);setStatus(pos>=0?'Found "'+q+'"':'"'+q+'" not found');});
    document.getElementById("saveLookBtn")?.addEventListener("click",()=>{const t=projectState.things.find(x=>x.id===document.getElementById("lookThingSelect").value);if(t){t.icon=document.getElementById("lookIcon").value||"✨";renderThings();syncProjectToCode({run:true});}closeModal();});
  },0);
}


function initSceneSystemUI() {
  const host=document.getElementById("sceneEditorHost");
  if(host && window.SaralSceneSystem) window.SaralSceneSystem.mount(host);
  window.addEventListener("saral:scene-preview",e=>{
    const s=e.detail?.scene;
    if(!s)return;
    const commands=[["@GAME",e.detail.name]];
    (s.background?[["@BACKGROUND",s.background]]:[]).forEach(x=>commands.push(...x));
    s.objects.forEach(o=>{commands.push([o.kind==="player"?"@PLAYER":"@OBJECT",o.id]);commands.push(["@POSITION",o.id,String(o.x),String(o.y)]);if(o.sprite)commands.push(["@SPRITE",o.id,o.sprite]);});
    drawCommands(commands);setStatus("Previewing scene "+e.detail.name);
  });
}
function initProjectSystemUI() {
  const host=document.getElementById("projectFilesHost");
  if(host && window.SaralProjectSystem) window.SaralProjectSystem.mount(host);
  document.getElementById("filesBtn")?.addEventListener("click",()=>document.getElementById("projectFilesCard")?.scrollIntoView({behavior:"smooth",block:"center"}));
  document.getElementById("assetsBtn")?.addEventListener("click",()=>window.SaralProjectSystem?.showAssets());
  window.addEventListener("saral:file-open",e=>{ if(e.detail?.path){ activeProjectFile=e.detail.path; setStatus("Editing "+e.detail.path); } });
}

function initMotionSystem() {
  const content = document.querySelector(".content");
  const hero = document.querySelector(".project-head");
  if (!content) return;

  document.body.classList.add("motion-ready");

  const layers = [".topbar", ".project-head", ".things-card", ".preview-card", ".rules-card", ".guide-card", ".editor-card"];
  layers.forEach((selector, index) => {
    document.querySelectorAll(selector).forEach(el => {
      el.dataset.parallaxDepth = String((index % 4) + 1);
    });
  });

  function reveal() {
    const viewport = content.getBoundingClientRect();
    document.querySelectorAll(".card, .project-head, .project-actions").forEach((el, index) => {
      const r = el.getBoundingClientRect();
      if (r.top < viewport.bottom - 35 && r.bottom > viewport.top + 20) {
        el.classList.add("scroll-revealed");
        el.style.setProperty("--reveal-index", String(index % 8));
      }
    });
  }

  function parallax() {
    const scrollTop = content.scrollTop;
    document.querySelectorAll("[data-parallax-depth]").forEach(el => {
      const depth = Number(el.dataset.parallaxDepth) || 1;
      const r = el.getBoundingClientRect();
      const center = r.top + r.height / 2;
      const viewportCenter = window.innerHeight / 2;
      const offset = Math.max(-18, Math.min(18, (viewportCenter - center) * depth * 0.012));
      el.style.setProperty("--parallax-y", offset.toFixed(2) + "px");
    });
    document.documentElement.style.setProperty("--scroll-progress",
      Math.min(1, scrollTop / Math.max(1, content.scrollHeight - content.clientHeight)).toFixed(3));
    reveal();
  }

  content.addEventListener("scroll", parallax, {passive:true});
  window.addEventListener("resize", reveal);
  requestAnimationFrame(() => { reveal(); parallax(); });

  document.querySelectorAll(".card, .btn, .add, .another, .thing, .action").forEach(el => {
    el.addEventListener("pointermove", e => {
      const r = el.getBoundingClientRect();
      const x = ((e.clientX - r.left) / Math.max(1, r.width)) * 100;
      const y = ((e.clientY - r.top) / Math.max(1, r.height)) * 100;
      el.style.setProperty("--mx", x.toFixed(1) + "%");
      el.style.setProperty("--my", y.toFixed(1) + "%");
    });
    el.addEventListener("pointerleave", () => {
      el.style.removeProperty("--mx");
      el.style.removeProperty("--my");
    });
  });

  const title = document.getElementById("projectTitle");
  if (title) {
    const button = title.querySelector("#renameBtn");
    const text = title.dataset.kineticText || title.textContent.replace("✎", "").trim() || "SARAL";
    title.dataset.kineticText = text;
    title.querySelectorAll(".kinetic-char").forEach(n => n.remove());
    [...title.childNodes].forEach(n => {
      if (n !== button) n.remove();
    });
    const frag = document.createDocumentFragment();
    [...text].forEach((char, i) => {
      const span = document.createElement("span");
      span.className = "kinetic-char";
      span.textContent = char === " " ? "\\u00a0" : char;
      span.style.setProperty("--char-index", i);
      frag.appendChild(span);
    });
    title.insertBefore(frag, button || null);
  }

  if (hero && !hero.dataset.liquid) {
    hero.dataset.liquid = "1";
    const blob = document.createElement("div");
    blob.className = "liquid-blob";
    blob.setAttribute("aria-hidden", "true");
    hero.appendChild(blob);
  }
}

function triggerSpatialTransition(target, direction = "forward") {
  if (!target) return;
  target.classList.remove("spatial-enter", "spatial-back");
  void target.offsetWidth;
  target.classList.add(direction === "back" ? "spatial-back" : "spatial-enter");
}

const originalOpenModal = openModal;
openModal = function(title, html) {
  originalOpenModal(title, html);
  triggerSpatialTransition(document.querySelector(".modal"), "forward");
};

const originalCloseModal = closeModal;
closeModal = function() {
  const modal = document.querySelector(".modal");
  if (modal) {
    modal.classList.add("spatial-exit");
    setTimeout(() => originalCloseModal(), 180);
  } else {
    originalCloseModal();
  }
};

const originalApplyLevel = applyLevel;
applyLevel = function(level) {
  originalApplyLevel(level);
  triggerSpatialTransition(document.querySelector(".dashboard"), "forward");
  requestAnimationFrame(initMotionSystem);
};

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
  const searchButton = document.getElementById("searchBtn"); if (searchButton) { searchButton.type = "button"; searchButton.setAttribute("aria-label", "Search"); searchButton.title = "Search"; searchButton.onclick = event => { event.preventDefault(); event.stopPropagation(); openWorkspacePanel("Search"); }; }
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
 document.getElementById("projectTitle").childNodes[0].textContent=m.title+" "; document.getElementById("projectName").textContent=m.title.toUpperCase();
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
document.getElementById("codeTab").addEventListener("click",()=>{document.querySelector(".mode-tabs .active")?.classList.remove("active");document.getElementById("codeTab").classList.add("active");openCodeMode();});
document.getElementById("blocksTab").addEventListener("click",()=>{document.querySelector(".mode-tabs .active")?.classList.remove("active");document.getElementById("blocksTab").classList.add("active");openBlocksMode();});
document.getElementById("topnav").addEventListener("click",e=>{const b=e.target.closest("button");if(!b)return;document.querySelectorAll("#topnav button").forEach(x=>x.classList.remove("active"));b.classList.add("active");openWorkspacePanel(b.dataset.tab);});
document.getElementById("rail").addEventListener("click",e=>{const b=e.target.closest("button");if(!b)return;document.querySelectorAll("#rail button").forEach(x=>x.classList.remove("active"));b.classList.add("active");openWorkspacePanel(b.dataset.rail);});
document.getElementById("challengeBtn")?.addEventListener("click",()=>openWorkspacePanel("Challenges"));
wireStudioControls();
applyLevel(Number(localStorage.getItem("saral-class")||7));
applyProjectStateToTitle();
buildSemanticIndex();
renderSignatureHint();
boot();
