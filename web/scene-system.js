/* SARAL Scene + Game Studio, Items 61-90 */
(function(){
  const KEY="saral-scenes-v2";
  const seed={
    "Main":{id:"main",background:"",camera:{x:0,y:0,zoom:1},objects:[
      {id:"player",name:"Player",kind:"player",x:120,y:220,w:56,h:56,rotation:0,scaleX:1,scaleY:1,sprite:"",collision:{shape:"box",x:0,y:0,w:56,h:56},physics:{mass:1,gravity:0,bounce:0.2,friction:0.1},animation:{frames:[],fps:8,playing:false},visible:true},
      {id:"star",name:"Star",kind:"object",x:320,y:180,w:48,h:48,rotation:0,scaleX:1,scaleY:1,sprite:"",collision:{shape:"circle",x:0,y:0,w:48,h:48},physics:{mass:1,gravity:0,bounce:0,friction:0},animation:{frames:[],fps:8,playing:false},visible:true}
    ],tilemap:{width:16,height:9,tileSize:50,tiles:[],collision:[]},particles:{enabled:false,count:40,life:1,speed:80},lighting:{enabled:false,ambient:1,lights:[]}}
  };
  function load(){try{return JSON.parse(localStorage.getItem(KEY)||"null")||structuredClone(seed)}catch{return structuredClone(seed)}}
  let scenes=load(), active="Main", selected=null, drag=null;
  const clone=x=>JSON.parse(JSON.stringify(x));
  function save(){localStorage.setItem(KEY,JSON.stringify(scenes));try{for(const [name,s] of Object.entries(scenes)){window.SaralProjectSystem?.write("scenes/"+s.id+".scene.json",JSON.stringify({name,...s},null,2))}}catch{}window.dispatchEvent(new CustomEvent("saral:scene-change"))}
  function scene(){return scenes[active]}
  function id(){return "o_"+Date.now().toString(36)+"_"+Math.random().toString(36).slice(2,7)}
  function ensure(){if(!scenes[active])active=Object.keys(scenes)[0]||"Main";if(!scenes[active])scenes.Main=clone(seed.Main)}
  function esc(x){return String(x??"").replace(/[&<>"']/g,m=>({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;","'":"&#39;"}[m]))}
  function mount(host){
    if(!host)return;
    host.innerHTML='<div class="scene-head"><div><b>SCENE EDITOR</b><small id="sceneMeta">Live project scene</small></div><div class="scene-actions"><select id="sceneSelect"></select><button id="sceneAdd">＋ Scene</button><button id="sceneDup">Duplicate</button><button id="sceneDelete">Delete</button><button id="scenePlay">▶ Preview</button></div></div><div class="scene-toolbar"><button data-tool="select" class="active">↖ Select</button><button data-tool="move">✥ Move</button><button data-tool="tile">▦ Tilemap</button><button data-tool="collision">◇ Collision</button><button data-tool="animation">▶ Animation</button><button data-tool="particles">✦ Particles</button><button data-tool="lighting">☼ Lighting</button><button id="sceneCamera">Camera</button></div><div class="scene-layout"><aside class="scene-hierarchy"><h4>Hierarchy</h4><div id="sceneObjects"></div><button id="sceneAddObject" class="scene-add-object">＋ Add Object</button></aside><div class="scene-viewport-wrap"><div id="sceneViewport" class="scene-viewport"><canvas id="sceneCanvas" width="800" height="450"></canvas><div id="sceneGrid" class="scene-grid"></div><div id="sceneGizmo" hidden></div></div></div><aside class="scene-inspector"><h4>Inspector</h4><div id="sceneInspector"></div></aside></div>';
    bind(host);render();
  }
  function bind(host){
    host.querySelector("#sceneSelect").onchange=e=>{active=e.target.value;selected=null;render()};
    host.querySelector("#sceneAdd").onclick=()=>{let n=prompt("Scene name","Level "+(Object.keys(scenes).length+1));if(!n||scenes[n])return;scenes[n]=clone(seed.Main);scenes[n].id=n.toLowerCase().replace(/\W+/g,"-");active=n;selected=null;save();render()};
    host.querySelector("#sceneDup").onclick=()=>{const n=prompt("New scene name",active+" Copy");if(!n||scenes[n])return;scenes[n]=clone(scene());scenes[n].id=n.toLowerCase().replace(/\W+/g,"-");active=n;save();render()};
    host.querySelector("#sceneDelete").onclick=()=>{if(Object.keys(scenes).length<2)return;delete scenes[active];active=Object.keys(scenes)[0];selected=null;save();render()};
    host.querySelector("#scenePlay").onclick=()=>window.dispatchEvent(new CustomEvent("saral:scene-preview",{detail:{scene:clone(scene()),name:active}}));
    host.querySelector("#sceneAddObject").onclick=()=>{const o={id:id(),name:"Object "+(scene().objects.length+1),kind:"object",x:150,y:120,w:50,h:50,rotation:0,scaleX:1,scaleY:1,sprite:"",collision:{shape:"box",x:0,y:0,w:50,h:50},physics:{mass:1,gravity:0,bounce:0,friction:0},animation:{frames:[],fps:8,playing:false},visible:true};scene().objects.push(o);selected=o.id;save();render()};
    host.querySelectorAll("[data-tool]").forEach(b=>b.onclick=()=>{
      host.querySelectorAll("[data-tool]").forEach(x=>x.classList.remove("active"));b.classList.add("active");host.dataset.tool=b.dataset.tool;
      if(b.dataset.tool==="tile") editTilemap(); else if(b.dataset.tool==="animation") editAnimation(); else if(b.dataset.tool==="particles") editParticles(); else if(b.dataset.tool==="lighting") editLighting(); else if(b.dataset.tool==="collision") editCollision(); else renderViewport();
    });
    host.querySelector("#sceneCamera").onclick=()=>editCamera();
    const canvas=host.querySelector("#sceneCanvas");
    canvas.addEventListener("pointerdown",e=>{const p=point(e,canvas);const o=scene().objects.slice().reverse().find(x=>p.x>=x.x&&p.x<=x.x+x.w*x.scaleX&&p.y>=x.y&&p.y<=x.y+x.h*x.scaleY);if(o){selected=o.id;drag={x:p.x-o.x,y:p.y-o.y};canvas.setPointerCapture(e.pointerId);render()}});
    canvas.addEventListener("dblclick",e=>{const p=point(e,canvas);const o={id:id(),name:"Object "+(scene().objects.length+1),kind:"object",x:Math.round(p.x),y:Math.round(p.y),w:50,h:50,rotation:0,scaleX:1,scaleY:1,sprite:"",collision:{shape:"box",x:0,y:0,w:50,h:50},physics:{mass:1,gravity:0,bounce:0,friction:0},animation:{frames:[],fps:8,playing:false},visible:true};scene().objects.push(o);selected=o.id;save();render()});
    canvas.addEventListener("dragover",e=>e.preventDefault());
    canvas.addEventListener("drop",e=>{e.preventDefault();const p=point(e,canvas),path=e.dataTransfer.getData("text/saral-path");if(path){const o={id:id(),name:path.split("/").at(-1).split(".")[0],kind:"object",x:Math.round(p.x),y:Math.round(p.y),w:64,h:64,rotation:0,scaleX:1,scaleY:1,sprite:path,collision:{shape:"box",x:0,y:0,w:64,h:64},physics:{mass:1,gravity:0,bounce:0,friction:0},animation:{frames:[],fps:8,playing:false},visible:true};scene().objects.push(o);selected=o.id;save();render()}});
    canvas.addEventListener("pointermove",e=>{if(!drag||!selected)return;const p=point(e,canvas),o=scene().objects.find(x=>x.id===selected);if(o){o.x=Math.round(p.x-drag.x);o.y=Math.round(p.y-drag.y);renderViewport();renderInspector(false)}});
    canvas.addEventListener("pointerup",()=>{if(drag){drag=null;save();render()}});
  }
  function point(e,c){const r=c.getBoundingClientRect();return{x:(e.clientX-r.left)*c.width/r.width,y:(e.clientY-r.top)*c.height/r.height}}
  function render(){
    ensure();
    const sel=document.getElementById("sceneSelect");if(sel)sel.innerHTML=Object.keys(scenes).map(n=>'<option>'+esc(n)+'</option>').join("");if(sel)sel.value=active;
    const list=document.getElementById("sceneObjects");if(list)list.innerHTML=scene().objects.map(o=>'<button class="scene-node '+(o.id===selected?"selected":"")+'" data-object="'+esc(o.id)+'"><span>◈</span>'+esc(o.name)+'<small>'+esc(o.kind)+'</small></button>').join("");
    list?.querySelectorAll("[data-object]").forEach(b=>b.onclick=()=>{selected=b.dataset.object;render()});
    renderInspector(true);renderViewport();
    const meta=document.getElementById("sceneMeta");if(meta)meta.textContent=Object.keys(scenes).length+" scene(s) • "+scene().objects.length+" object(s)";
  }
  function field(label,key,value,type="text"){return '<label class="ins-field"><span>'+label+'</span><input data-prop="'+key+'" type="'+type+'" value="'+esc(value)+'"></label>'}
  function renderInspector(bind=true){
    const host=document.getElementById("sceneInspector");if(!host)return;
    const o=scene().objects.find(x=>x.id===selected);
    if(!o){host.innerHTML='<div class="ins-empty">Select an object to edit its properties.</div>'+cameraBlock();return}
    const tool=document.getElementById("sceneViewport")?.parentElement?.parentElement?.parentElement?.dataset.tool||"select";
    host.innerHTML='<div class="ins-object-title"><b>'+esc(o.name)+'</b><button id="deleteObject">Delete</button></div>'+
      field("Name","name",o.name)+field("X","x",o.x,"number")+field("Y","y",o.y,"number")+field("Width","w",o.w,"number")+field("Height","h",o.h,"number")+field("Rotation","rotation",o.rotation,"number")+field("Scale X","scaleX",o.scaleX,"number")+field("Scale Y","scaleY",o.scaleY,"number")+
      '<label class="ins-field"><span>Sprite</span><select data-prop="sprite"><option value="">None</option>'+assetOptions(o.sprite)+'</select></label>'+
      '<h5>Collision Shape</h5><label class="ins-field"><span>Shape</span><select data-prop="collision.shape"><option>box</option><option>circle</option><option>polygon</option><option>none</option></select></label>'+
      '<div class="ins-grid">'+field("Offset X","collision.x",o.collision.x,"number")+field("Offset Y","collision.y",o.collision.y,"number")+field("C Width","collision.w",o.collision.w,"number")+field("C Height","collision.h",o.collision.h,"number")+'</div>'+
      '<h5>Physics</h5><div class="ins-grid">'+field("Mass","physics.mass",o.physics.mass,"number")+field("Gravity","physics.gravity",o.physics.gravity,"number")+field("Bounce","physics.bounce",o.physics.bounce,"number")+field("Friction","physics.friction",o.physics.friction,"number")+'</div>'+
      '<h5>Animation</h5><label class="ins-field"><span>FPS</span><input data-prop="animation.fps" type="number" value="'+o.animation.fps+'"></label><label class="ins-check"><input data-prop="animation.playing" type="checkbox" '+(o.animation.playing?"checked":"")+'> Playing</label>'+
      '<button id="addFrame" class="ins-wide">＋ Add animation frame from asset</button>'+
      '<h5>Visibility</h5><label class="ins-check"><input data-prop="visible" type="checkbox" '+(o.visible!==false?"checked":"")+'> Visible</label>'+
      '<div class="tool-note">Active editor tool: '+esc(tool)+'</div>';
    const shape=host.querySelector('[data-prop="collision.shape"]');if(shape)shape.value=o.collision.shape;
    bindInspector(host,o);
  }
  function cameraBlock(){return '<h5>Camera</h5>'+field("X","camera.x",scene().camera.x,"number")+field("Y","camera.y",scene().camera.y,"number")+field("Zoom","camera.zoom",scene().camera.zoom,"number")}
  function assetOptions(current){try{return Object.entries(window.SaralProjectSystem?.files||{}).filter(([p])=>/\.(png|jpg|jpeg|webp|gif|svg)$/i.test(p)).map(([p])=>'<option value="'+esc(p)+'" '+(p===current?"selected":"")+'>'+esc(p)+'</option>').join("")}catch{return""}}
  function setPath(obj,path,value){const a=path.split(".");let t=obj;for(let i=0;i<a.length-1;i++)t=t[a[i]]??(t[a[i]]={});const k=a.at(-1);t[k]=typeof value==="number"?value:value}
  function bindInspector(host,o){
    host.querySelectorAll("[data-prop]").forEach(el=>{el.onchange=()=>{const p=el.dataset.prop;let v=el.type==="checkbox"?el.checked:el.value;if(el.type==="number")v=Number(v);setPath(o,p,v);save();renderViewport();}});
    host.querySelector("#deleteObject")?.addEventListener("click",()=>{scene().objects=scene().objects.filter(x=>x.id!==o.id);selected=null;save();render()});
    host.querySelector("#addFrame")?.addEventListener("click",()=>{const files=Object.keys(window.SaralProjectSystem?.files||{}).filter(p=>/\.(png|jpg|jpeg|webp|gif)$/i.test(p));const p=prompt("Asset path for frame",files[0]||"assets/frame.png");if(p){o.animation.frames.push(p);save();renderInspector()}});
  }
  function editTilemap(){
    const t=scene().tilemap;
    openModal?.("Tilemap Editor",'<div class="tool-editor"><label>Width<input id="tmW" type="number" value="'+t.width+'"></label><label>Height<input id="tmH" type="number" value="'+t.height+'"></label><label>Tile Size<input id="tmS" type="number" value="'+t.tileSize+'"></label><label>Collision Tiles<input id="tmC" placeholder="0,1,2,3" value="'+t.collision.join(",")+'"></label><small>Tile coordinates and collision data are stored in the scene. The visual grid is ready for tile painting.</small></div><div class="modal-actions"><button class="btn play" id="saveTile">Save Tilemap</button></div>');
    document.getElementById("saveTile")?.addEventListener("click",()=>{t.width=Number(tmW.value);t.height=Number(tmH.value);t.tileSize=Number(tmS.value);t.collision=String(tmC.value).split(",").map(Number).filter(Number.isFinite);save();closeModal?.();renderViewport()});
  }
  function editAnimation(){
    const o=scene().objects.find(x=>x.id===selected);if(!o){setStatus?.("Select an object first");return}
    openModal?.("Animation Editor",'<label>FPS<input id="animFps" type="number" value="'+o.animation.fps+'"></label><label>Frames, one asset path per line<textarea id="animFrames" rows="7">'+esc(o.animation.frames.join("\\n"))+'</textarea></label><label><input id="animPlaying" type="checkbox" '+(o.animation.playing?"checked":"")+'> Play animation</label><div class="modal-actions"><button class="btn play" id="saveAnim">Save Animation</button></div>');
    document.getElementById("saveAnim")?.addEventListener("click",()=>{o.animation.fps=Number(animFps.value);o.animation.frames=animFrames.value.split(/\\r?\\n/).map(x=>x.trim()).filter(Boolean);o.animation.playing=animPlaying.checked;save();closeModal?.();renderInspector()});
  }
  function editParticles(){
    const p=scene().particles;
    openModal?.("Particle Effects",'<label><input id="partEnabled" type="checkbox" '+(p.enabled?"checked":"")+'> Enabled</label><label>Count<input id="partCount" type="number" value="'+p.count+'"></label><label>Lifetime<input id="partLife" type="number" step=".1" value="'+p.life+'"></label><label>Speed<input id="partSpeed" type="number" value="'+p.speed+'"></label><div class="modal-actions"><button class="btn play" id="savePart">Save Particles</button></div>');
    document.getElementById("savePart")?.addEventListener("click",()=>{p.enabled=partEnabled.checked;p.count=Number(partCount.value);p.life=Number(partLife.value);p.speed=Number(partSpeed.value);save();closeModal?.();renderViewport()});
  }
  function editLighting(){
    const l=scene().lighting;
    openModal?.("Lighting & VFX",'<label><input id="lightEnabled" type="checkbox" '+(l.enabled?"checked":"")+'> Enable lighting</label><label>Ambient light<input id="ambient" type="number" min="0" max="1" step=".05" value="'+l.ambient+'"></label><label>Lights JSON<textarea id="lightsJson" rows="6">'+esc(JSON.stringify(l.lights,null,2))+'</textarea></label><div class="modal-actions"><button class="btn play" id="saveLight">Save Lighting</button></div>');
    document.getElementById("saveLight")?.addEventListener("click",()=>{try{l.enabled=lightEnabled.checked;l.ambient=Number(ambient.value);l.lights=JSON.parse(lightsJson.value||"[]");save();closeModal?.();renderViewport()}catch{setStatus?.("Invalid light JSON")}});
  }
  function editCollision(){
    const o=scene().objects.find(x=>x.id===selected);if(!o){setStatus?.("Select an object first");return}
    openModal?.("Collision Shape Editor",'<label>Shape<select id="colShape"><option>box</option><option>circle</option><option>polygon</option><option>none</option></select></label><div class="ins-grid"><label>Offset X<input id="cx" type="number" value="'+o.collision.x+'"></label><label>Offset Y<input id="cy" type="number" value="'+o.collision.y+'"></label><label>Width<input id="cw" type="number" value="'+o.collision.w+'"></label><label>Height<input id="ch" type="number" value="'+o.collision.h+'"></label></div><small>Collision data is stored with the object and used by the game debugger.</small><div class="modal-actions"><button class="btn play" id="saveCollision">Save Collision</button></div>');
    document.getElementById("colShape").value=o.collision.shape;
    document.getElementById("saveCollision")?.addEventListener("click",()=>{o.collision.shape=colShape.value;o.collision.x=Number(cx.value);o.collision.y=Number(cy.value);o.collision.w=Number(cw.value);o.collision.h=Number(ch.value);save();closeModal?.();renderInspector()});
  }
  function editCamera(){const c=scene().camera;openModal?.("Scene Camera",field("X","x",c.x,"number")+field("Y","y",c.y,"number")+field("Zoom","zoom",c.zoom,"number")+'<div class="modal-actions"><button class="btn play" id="saveCamera">Save</button></div>');document.getElementById("saveCamera")?.addEventListener("click",()=>{c.x=Number(document.querySelector('[data-prop="x"]')?.value||0);c.y=Number(document.querySelector('[data-prop="y"]')?.value||0);c.zoom=Number(document.querySelector('[data-prop="zoom"]')?.value||1);save();closeModal?.();renderViewport()})}
  function renderViewport(){
    const c=document.getElementById("sceneCanvas");if(!c)return;const x=c.getContext("2d"),s=scene();x.clearRect(0,0,c.width,c.height);x.save();x.translate(c.width/2-s.camera.x*s.camera.zoom,c.height/2-s.camera.y*s.camera.zoom);x.scale(s.camera.zoom,s.camera.zoom);
    x.strokeStyle="rgba(120,150,190,.14)";for(let i=-800;i<1200;i+=50){x.beginPath();x.moveTo(i,-600);x.lineTo(i,800);x.stroke()}for(let i=-600;i<800;i+=50){x.beginPath();x.moveTo(-800,i);x.lineTo(1200,i);x.stroke()}
    s.objects.forEach(o=>{if(o.visible===false)return;x.save();x.translate(o.x+o.w/2,o.y+o.h/2);x.rotate((o.rotation||0)*Math.PI/180);x.scale(o.scaleX||1,o.scaleY||1);if(o.sprite&&window.SaralProjectSystem?.assetData(o.sprite)){const img=new Image();img.onload=()=>{x.drawImage(img,-o.w/2,-o.h/2,o.w,o.h)};img.src=window.SaralProjectSystem.assetData(o.sprite)}else{x.fillStyle=o.kind==="player"?"#5dd6c0":"#6d5dfc";x.fillRect(-o.w/2,-o.h/2,o.w,o.h)}if(o.id===selected){x.strokeStyle="#fff";x.lineWidth=2;x.strokeRect(-o.w/2-4,-o.h/2-4,o.w+8,o.h+8)}if(document.getElementById("sceneViewport")?.parentElement?.parentElement?.parentElement?.dataset.tool==="collision"&&o.collision.shape!=="none"){x.strokeStyle="rgba(255,120,120,.9)";x.setLineDash([5,4]);x.strokeRect(o.collision.x-o.w/2,o.collision.y-o.h/2,o.collision.w,o.collision.h);x.setLineDash([])}x.restore()});
    x.restore();
  }
  window.SaralSceneSystem={mount,save,getScenes:()=>scenes,getActive:()=>active,getScene:()=>scene(),select:id=>{selected=id;render()},render};
})();