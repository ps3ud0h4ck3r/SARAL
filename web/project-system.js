/* SARAL Project System, Items 42-60 */
(function(){
  const KEY="saral-project-files-v1",ASSET_KEY="saral-project-assets-v1",PKG_KEY="saral-packages-v1";
  const stdlib={
    math:{version:"1.0.0",kind:"standard",api:["ABS(x)","MIN(a,b)","MAX(a,b)","ROUND(x)","FLOOR(x)","CEIL(x)","SQRT(x)","POWER(a,b)","RANDOM(n)"]},
    graphics:{version:"1.0.0",kind:"standard",api:["DRAW CIRCLE","DRAW RECTANGLE","CLEAR SCREEN","GRAPH"]},
    game:{version:"1.0.0",kind:"standard",api:["GAME","PLAYER","OBJECT","POSITION","MOVE","VELOCITY","BOUNDARY","SCORE","LIVES","GAME OVER","RESTART","WHEN"]},
    ai:{version:"1.0.0",kind:"standard",api:["BOT","USER SAYS","REPLY","REMEMBER"]},
    input:{version:"1.0.0",kind:"standard",api:["KEY PRESSED","ASK"]},
    audio:{version:"1.0.0",kind:"standard",api:["SOUND","MUSIC","STOP MUSIC"]},
    data:{version:"1.0.0",kind:"standard",api:["LIST","INDEX","LENGTH"]}
  };
  const defaults={"main.srl":"GAME \"Star Catcher\":\n    BACKGROUND \"assets/background.png\"\n    PLAYER player\n    POSITION player AT 120 220\n    SCORE 0\n","README.saral":"# SARAL Project\n\nmain.srl is the project entry point.\n","saral.project.json":JSON.stringify({name:"Star Catcher",version:"1.0.0",entry:"main.srl",packages:{}},null,2)};
  function load(k,f){try{return JSON.parse(localStorage.getItem(k)||"null")||f()}catch{return f()}}
  let files=load(KEY,()=>defaults),packages=load(PKG_KEY,()=>({})),assets=load(ASSET_KEY,()=>({}));
  function save(){localStorage.setItem(KEY,JSON.stringify(files));localStorage.setItem(PKG_KEY,JSON.stringify(packages));localStorage.setItem(ASSET_KEY,JSON.stringify(assets))}
  function normalize(p){return String(p||"").replace(/^\.\//,"").replace(/^\//,"").replace(/\\/g,"/")}
  function list(){return Object.keys(files).sort((a,b)=>a.localeCompare(b))}
  function create(path,content=""){path=normalize(path);if(!path||files[path]!==undefined)return false;files[path]=content;save();return true}
  function write(path,content){files[normalize(path)]=String(content);save()}
  function remove(path){path=normalize(path);Object.keys(files).filter(x=>x===path||x.startsWith(path+"/")).forEach(x=>delete files[x]);save()}
  function rename(oldPath,newPath){oldPath=normalize(oldPath);newPath=normalize(newPath);list().filter(x=>x===oldPath||x.startsWith(oldPath+"/")).forEach(x=>{const n=newPath+x.slice(oldPath.length);files[n]=files[x];delete files[x]});save()}
  function read(path){return files[normalize(path)]??null}
  function resolve(source){
    const seen=new Set(["main.srl"]);
    function expand(text){
      return text.split(/\r?\n/).map(line=>{
        const m=line.match(/^\s*USE\s+(?:"([^"]+)"|([A-Za-z_][\w./-]*))(?:\s+AS\s+[A-Za-z_]\w*)?\s*$/i);
        if(!m)return line;
        const name=normalize(m[1]||m[2]),std=stdlib[name.toLowerCase()];
        if(std)return "# USE "+name+" (standard library)\n";
        const candidates=[name,name.endsWith(".srl")?name:name+".srl","lib/"+name,name.startsWith("lib/")?name:"lib/"+name+".srl"];
        const target=candidates.find(p=>files[p]!==undefined);
        if(!target)throw new Error("Module '"+name+"' not found. Create "+candidates[1]+" or install a package.");
        if(seen.has(target))throw new Error("Circular module import: "+target);
        seen.add(target);return "# USE "+target+"\n"+expand(files[target]);
      }).join("\n");
    }
    return expand(source);
  }
  function installPackage(name,source,version="1.0.0"){packages[name]={version,source};files["packages/"+name+"/main.srl"]=source;save();return true}
  async function importAsset(file){return new Promise((resolve,reject)=>{const r=new FileReader();r.onload=()=>{assets["assets/"+file.name]={name:file.name,type:file.type,data:r.result,size:file.size,updatedAt:Date.now()};save();resolve(assets["assets/"+file.name])};r.onerror=reject;r.readAsDataURL(file)})}
  function assetData(path){return assets[normalize(path)]?.data||null}
  function assetInfo(path){return assets[normalize(path)]||null}
  function assetPaths(kind){return Object.keys(assets).filter(p=>{const t=(assets[p].type||"").toLowerCase();return !kind||kind==="image"?/^image\//.test(t):kind==="audio"?/^audio\//.test(t):kind==="font"?/font|ttf|otf|woff/.test(t):true})}
  function assetUrl(path){return assetData(path)||path}
  function rewriteAssets(source){return source.replace(/(["'])(assets\/[^"']+)\1/g,(all,q,p)=>{const d=assetData(p);return d?q+d+q:all})}
  function mount(host){
    if(!host)return;
    host.innerHTML='<div class="project-system-head"><div><b>PROJECT FILESYSTEM</b><small>main.srl entry</small></div><div class="project-system-actions"><button id="psNewFile">＋ File</button><button id="psNewFolder">＋ Folder</button><button id="psAsset">＋ Asset</button><button id="psPackage">Packages</button></div></div><div id="psTree" class="project-tree"></div><input id="psAssetInput" type="file" accept="image/*,audio/*,.json,.txt,.ttf,.otf,.woff,.woff2" multiple hidden>';
    const tree=host.querySelector("#psTree"),input=host.querySelector("#psAssetInput");
    function render(){tree.innerHTML=list().map(p=>'<button draggable="true" class="ps-file" data-path="'+escapeHtml(p)+'">'+(p==="main.srl"?"◆ ":"◇ ")+escapeHtml(p)+'</button>').join("");tree.querySelectorAll(".ps-file").forEach(b=>b.onclick=()=>openFile(b.dataset.path))}
    host.querySelector("#psNewFile").onclick=()=>{const p=prompt("New SARAL file path","lib/helpers.srl");if(p&&create(p,"# SARAL module\n")){render();openFile(p)}};
    host.querySelector("#psNewFolder").onclick=()=>{const p=prompt("Folder name","lib");if(p){create(normalize(p)+"/.keep","");render();setStatus?.("Folder created: "+p)}};
    host.querySelector("#psAsset").onclick=()=>input.click();
    input.onchange=async()=>{for(const f of input.files||[])await importAsset(f);render();setStatus?.("Assets imported")};
    host.querySelector("#psPackage").onclick=showPackages;render();
  }
  function openFile(path){const content=read(path);if(content===null)return;const code=document.getElementById("code");if(code){code.value=content;localStorage.setItem("saral-web-code",content);window.dispatchEvent(new CustomEvent("saral:file-open",{detail:{path}}));code.dispatchEvent(new Event("input",{bubbles:true}));setStatus?.("Opened "+path)}}
  function showPackages(){const rows=Object.entries(stdlib).map(([n,v])=>'<div class="pkg-row"><b>'+n+'</b><span>standard '+v.version+'</span><small>'+v.api.slice(0,4).join(" · ")+'</small><button data-pkg="'+n+'">USE</button></div>').join("");openModal?.("SARAL Packages",'<div class="package-list">'+rows+'</div><div class="modal-actions"><button class="btn light" id="pkgDone">Done</button></div>');document.querySelectorAll("[data-pkg]").forEach(b=>b.onclick=()=>{const n=b.dataset.pkg;code.value="USE "+n+"\n"+code.value;code.dispatchEvent(new Event("input",{bubbles:true}));setStatus?.("Added USE "+n)});document.getElementById("pkgDone")?.addEventListener("click",()=>closeModal?.())}
  function showAssets(){
    const rows=Object.entries(assets).map(([path,a])=>{
      const visual=/^image\//.test(a.type||"")?'<img class="asset-thumb" src="'+a.data+'" alt="">':/^audio\//.test(a.type||"")?'<audio class="asset-audio" controls src="'+a.data+'"></audio>':'';
      return '<div class="pkg-row asset-row">'+visual+'<b>'+escapeHtml(a.name)+'</b><span>'+escapeHtml(a.type||"asset")+'</span><small>'+Math.round((a.size||0)/1024)+' KB • '+new Date(a.updatedAt||Date.now()).toLocaleDateString()+'</small><button data-remove-asset="'+escapeHtml(path)+'">Remove</button></div>'
    }).join("")||'<div class="debug-empty">No assets imported yet.</div>';
    openModal?.("SARAL Assets",'<div class="package-list">'+rows+'</div><div class="modal-actions"><button class="btn play" id="assetUploadNow">＋ Import Asset</button><button class="btn light" id="assetDone">Done</button></div>');
    document.getElementById("assetUploadNow")?.addEventListener("click",()=>document.getElementById("psAssetInput")?.click());
    document.querySelectorAll("[data-remove-asset]").forEach(b=>b.onclick=()=>{delete assets[b.dataset.removeAsset];save();showAssets()});
    document.getElementById("assetDone")?.addEventListener("click",()=>closeModal?.());
  }
  window.SaralProjectSystem={files,list,create,write,remove,rename,read,resolve,stdlib,installPackage,importAsset,assetData,assetInfo,assetPaths,assetUrl,rewriteAssets,mount,openFile,showPackages,showAssets,save};
})();