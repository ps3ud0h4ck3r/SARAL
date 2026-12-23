import init, { check_source, compile_source, run_source, version } from "./pkg/saral.js";

const starter = `SHOW "Hello from real SARAL WebAssembly!\\n"
name = "SARAL"
score = 100
SHOW "Name: " + name
SHOW "Score: " + score
`;

const examples = {
  hello: starter,
  math: `a = 12
b = 8
total = a + b
SHOW "Total = " + total
`,
  loop: `repeat 5:
    SHOW "SARAL says hello!"
`,
  game: `score = 0
repeat 3:
    score = score + 10
SHOW "Game score: " + score
`
};

const code = document.getElementById("code");
const out = document.getElementById("output");
const status = document.getElementById("status");
const lines = document.getElementById("lines");

function lineNumbers() {
  lines.innerHTML = code.value.split("\n").map((_, i) => `<span>${i + 1}</span>`).join("");
}

function setStatus(value) {
  status.textContent = value;
}

function show(value) {
  out.textContent = value;
}

async function boot() {
  try {
    await init();
    code.value = localStorage.getItem("saral-web-code") || starter;
    lineNumbers();
    setStatus(`SARAL ${version()} WebAssembly ready`);
    show("Real SARAL compiler + bytecode runtime loaded.\nPress Run.");
  } catch (error) {
    setStatus("WebAssembly failed to load");
    show(String(error));
  }
}

function check() {
  try {
    const result = check_source(code.value);
    show(result);
    setStatus(result === "OK" ? "Valid SARAL" : "Needs attention");
  } catch (error) {
    show(String(error));
    setStatus("Check failed");
  }
}

function compile() {
  try {
    const result = compile_source(code.value);
    show(result);
    setStatus(result.startsWith("OK") ? "Compiled" : "Compile error");
  } catch (error) {
    show(String(error));
    setStatus("Compile failed");
  }
}

function run() {
  try {
    const result = run_source(code.value);
    show(result || "(program finished with no output)");
    setStatus(result.startsWith("Runtime error:") ? "Runtime error" : "Ran successfully");
    localStorage.setItem("saral-web-code", code.value);
  } catch (error) {
    show(String(error));
    setStatus("Run failed");
  }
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

document.getElementById("runBtn").onclick = run;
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
  };
});

document.getElementById("compileBtn")?.addEventListener("click", compile);

boot();
