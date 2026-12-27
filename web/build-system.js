/* SARAL Build System, Items 107-120 */
(function(){
  const KEY="saral-build-artifacts-v1";
  const templates={
    "Starter Game":{
      "main.srl":'GAME "My First Game"\nPLAYER player\nPOSITION player AT 120 220\nOBJECT star\nPOSITION star AT 420 160\nSCORE 0\n',
      "README.saral":"# Starter Game\nBuild your first SARAL game.\n"
    },
    "Starter Bot":{
      "main.srl":'BOT "My Bot"\nUSER SAYS "hello":\n    REPLY "Hello from SARAL!"\n',
      "README.saral":"# Starter Bot\nCreate a simple conversational bot.\n"
    },
    "Math Project":{
      "main.srl":'a = 12\nb = 8\ntotal = a + b\nSHOW "Total = " + total\n',
      "README.saral":"# Math Project\nSolve and display mathematical results.\n"
    },
    "AI Project":{
      "main.srl":'BOT "Study Bot"\nUSER SAYS "help":\n    REPLY "Let us solve it together."\n',
      "README.saral":"# AI Project\nStarter project for AI and bot experiments.\n"
    },
    "Classroom":{
      "main.srl":'SHOW "Welcome to the SARAL classroom!"\nscore = 0\nSHOW "Start coding."\n',
      "README.saral":"# Classroom Template\nTeacher-friendly starter project.\n"
    }
  };
  function load(){try{return JSON.parse(localStorage.getItem(KEY)||"[]")}catch{return[]}}
  let artifacts=load();
  function save(){localStorage.setItem(KEY,JSON.stringify(artifacts.slice(-30)))}
  function esc(x){return String(x??"").replace(/[&<>"']/g,m=>({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;","'":"&#39;"}[m]))}
  function crc32(bytes){let c=0xffffffff;for(const b of bytes){c^=b;for(let k=0;k<8;k++)c=(c>>>1)^((c&1)?0xedb88320:0)}return (c^0xffffffff)>>>0}
  function u16(n){return[new Uint8Array([n&255,(n>>>8)&255])][0]}
  function u32(n){return new Uint8Array([n&255,(n>>>8)&255,(n>>>16)&255,(n>>>24)&255])}
  function zip(files){const enc=new TextEncoder(),chunks=[],central=[];let offset=0;for(const [name,text] of Object.entries(files)){const nb=enc.encode(name),data=enc.encode(String(text)),head=new Uint8Array(30+nb.length);new DataView(head.buffer).setUint32(0,0x04034b50,true);new DataView(head.buffer).setUint16(4,20,true);new DataView(head.buffer).setUint16(8,0,true);new DataView(head.buffer).setUint32(18,crc32(data),true);new DataView(head.buffer).setUint32(22,data.length,true);new DataView(head.buffer).setUint32(26,data.length,true);new DataView(head.buffer).setUint16(28,nb.length,true);head.set(nb,30);chunks.push(head,data);const ch=new Uint8Array(46+nb.length);const dv=new DataView(ch.buffer);dv.setUint32(0,0x02014b50,true);dv.setUint16(4,20,true);dv.setUint16(6,20,true);dv.setUint16(10,0,true);dv.setUint32(16,crc32(data),true);dv.setUint32(20,data.length,true);dv.setUint32(24,data.length,true);dv.setUint16(28,nb.length,true);dv.setUint32(42,offset,true);ch.set(nb,46);central.push(ch);offset+=head.length+data.length}const size=central.reduce((n,x)=>n+x.length,0),end=new Uint8Array(22);const dv=new DataView(end.buffer);dv.setUint32(0,0x06054b50,true);dv.setUint16(8,central.length,true);dv.setUint16(10,central.length,true);dv.setUint32(12,size,true);dv.setUint32(16,offset,true);return new Blob([...chunks,...central,end],{type:"application/zip"})}
  function download(blob,name){const a=document.createElement("a");a.href=URL.createObjectURL(blob);a.download=name;a.click();setTimeout(()=>URL.revokeObjectURL(a.href),1000)}
  function files(){return window.SaralBuildAPI?.getFiles?.()||{"main.srl":window.SaralBuildAPI?.getSource?.()||""}}
  function record(kind,status,details){artifacts.push({id:Date.now(),kind,status,details,time:new Date().toISOString()});save()}
  async function build(kind){const api=window.SaralBuildAPI;if(!api){setStatus?.("Build API is still loading");return}const bar=document.getElementById("buildProgress");const msg=document.getElementById("buildStatus");const set=(p,t)=>{if(bar)bar.value=p;if(msg)msg.textContent=t};set(10,"Resolving project files");await new Promise(r=>setTimeout(r,40));set(30,"Checking compiler diagnostics");const check=api.check();if(check!=="OK"){set(100,"Build failed");record(kind,"failed",check);showBuildResult("Build failed",check);return}set(55,"Compiling SARAL bytecode");const compile=api.compile();set(72,compile);const project=files();project["saral.build.json"]=JSON.stringify({format:"saral-build-v1",version:api.version(),entry:"main.srl",kind,createdAt:new Date().toISOString(),compiler:compile},null,2);if(kind==="wasm")project["runtime/README.txt"]="SARAL WebAssembly runtime package. Use the generated web/pkg runtime from the Studio deployment build.";if(kind==="native")project["runtime/native-runtime.txt"]="SARAL native runtime package manifest. Build with the SARAL Rust native target.";if(kind==="linux")project["run-linux.sh"]="#!/usr/bin/env bash\nset -e\n./saral main.srl\n";if(kind==="windows")project["run-windows.ps1"]="& .\\saral.exe main.srl\n";if(kind==="web"||kind==="game"){project["index.html"]='<!doctype html><meta charset="utf-8"><title>SARAL Export</title><script>const SARAL_SOURCE='+JSON.stringify(project["main.srl"]||api.getSource())+';document.body.innerHTML="<h1>SARAL Export</h1><pre>"+SARAL_SOURCE.replaceAll("<","&lt;")+"</pre>";</script>'}set(90,"Packaging build artifacts");const blob=zip(project);const name="saral-"+kind+"-"+Date.now()+".zip";download(blob,name);set(100,"Build complete");record(kind,"success",compile);showBuildResult("Build complete",compile+" • "+Object.keys(project).length+" files • "+name)}
  function showBuildResult(title,body){const el=document.getElementById("buildResult");if(el)el.innerHTML="<b>"+esc(title)+"</b><span>"+esc(body)+"</span>"}
  function template(name){const t=templates[name];if(!t)return;for(const [p,v] of Object.entries(t))window.SaralBuildAPI?.writeFile?.(p,v);window.SaralProjectSystem?.openFile?.("main.srl");showBuildResult("Template applied",name+" is now the active project");}
  function mount(host){if(!host)return;host.innerHTML='<div class="build-head"><div><b>BUILD & EXPORT</b><small>Compiler-backed project pipeline</small></div><span id="buildStatus">Ready</span></div><div class="build-actions"><button data-build="check">Check</button><button data-build="wasm">WASM Package</button><button data-build="native">Native Package</button><button data-build="linux">Linux App</button><button data-build="windows">Windows App</button><button data-build="web">Web Export</button><button data-build="game">Standalone Game</button><button id="projectZipBtn">Project ZIP</button><button id="projectImportBtn">Import ZIP</button><button id="templateBtn">Templates</button></div><progress id="buildProgress" value="0" max="100"></progress><div id="buildResult" class="build-result">Build artifacts and compiler results will appear here.</div><input id="projectImportInput" type="file" accept=".zip" hidden><div class="artifact-history" id="artifactHistory"></div>';
    host.querySelectorAll("[data-build]").forEach(b=>b.onclick=()=>b.dataset.build==="check"?showBuildResult("Compiler check",window.SaralBuildAPI?.check?.()||"Loading"):build(b.dataset.build));
    host.querySelector("#projectZipBtn").onclick=()=>{const f=files();f["saral.project.json"]=JSON.stringify({name:"SARAL Project",entry:"main.srl",version:"1.0.0"},null,2);download(zip(f),"saral-project.zip");record("project-zip","success","Project exported")};
    host.querySelector("#projectImportBtn").onclick=()=>host.querySelector("#projectImportInput").click();
    host.querySelector("#projectImportInput").onchange=async e=>{const file=e.target.files?.[0];if(!file)return;const buf=await file.arrayBuffer();const bytes=new Uint8Array(buf);const dec=new TextDecoder();const names=[];let pos=0;while(pos<bytes.length-4){const sig=new DataView(bytes.buffer).getUint32(pos,true);if(sig===0x04034b50){const dv=new DataView(bytes.buffer);const nl=dv.getUint16(pos+26,true),el=dv.getUint16(pos+28,true),size=dv.getUint32(pos+22,true);const name=dec.decode(bytes.slice(pos+30,pos+30+nl));const data=dec.decode(bytes.slice(pos+30+nl+el,pos+30+nl+el+size));if(!name.endsWith("/")){window.SaralBuildAPI?.writeFile?.(name,data);names.push(name)}pos+=30+nl+el+size}else pos++;}window.SaralProjectSystem?.openFile?.("main.srl");showBuildResult("Project imported",names.length+" files restored")};
    host.querySelector("#templateBtn").onclick=()=>openModal?.("Project Templates",Object.keys(templates).map(n=>'<button class="template-choice" data-template="'+esc(n)+'">'+esc(n)+'</button>').join("")+'<div class="modal-actions"><button class="btn light" id="templateDone">Done</button></div>');document.addEventListener("click",e=>{const b=e.target.closest("[data-template]");if(b){template(b.dataset.template);closeModal?.()}});
    renderHistory();
  }
  function renderHistory(){const h=document.getElementById("artifactHistory");if(!h)return;h.innerHTML=artifacts.slice().reverse().slice(0,8).map(a=>'<div><b>'+esc(a.kind)+'</b><span>'+esc(a.status)+'</span><small>'+esc(a.details||"")+'</small></div>').join("")||'<div class="debug-empty">No builds yet.</div>'}
  window.SaralBuildSystem={mount,build,templates};
  window.addEventListener("saral:build-api-ready",()=>{document.querySelectorAll("[data-build-host]").forEach(mount)});
})();