undefined

const levelMeta = {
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
  document.getElementById("topnav").innerHTML=m.tabs.map((x,i)=>'<button class="'+(i===0?'active':'')+'">'+x+'</button>').join("");
  document.getElementById("rail").innerHTML=m.rail.map((x,i)=>{const [a,b]=x.split("|");return '<button class="'+(i===0?'active':'')+'"><span class="rail-icon">'+a+'</span>'+b+'</button>'}).join("");
  document.getElementById("projectTitle").innerHTML=m.title+' <span>✎</span>';
  document.getElementById("projectSub").textContent=m.sub;
  document.getElementById("guideHeading").textContent=m.guide;
  document.getElementById("guideText").textContent=m.guideText;
  document.getElementById("footerText").textContent='Class '+level+' experience • Real SARAL WebAssembly runtime';
  document.body.dataset.level=level;
}
document.querySelectorAll(".level-strip button").forEach(b=>b.addEventListener("click",()=>applyLevel(b.dataset.level)));
document.getElementById("levelBtn").addEventListener("click",()=>document.getElementById("levelStrip").style.display=document.getElementById("levelStrip").style.display==="flex"?"none":"flex");
document.getElementById("playBtn2").onclick=()=>document.getElementById("playBtn").click();
document.getElementById("stopBtn").onclick=()=>{playing=false;gameStatus.textContent="Stopped";setStatus("Stopped");};
document.getElementById("stopGameBtn").onclick=()=>{playing=false;gameStatus.textContent="Stopped";};
document.getElementById("restartBtn").onclick=()=>{playing=false;execute(code.value);gameStatus.textContent="Ready";};
document.getElementById("restartGameBtn").onclick=()=>{playing=false;execute(code.value);gameStatus.textContent="Ready";};
applyLevel(7);
