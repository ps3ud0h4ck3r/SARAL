const starter=`SHOW "Hello from SARAL Web!\\n"
name = "SARAL"
score = 100
SHOW "Name: " + name
SHOW "Score: " + score
`;
const examples={
hello:starter,
math:`a = 12
b = 8
total = a + b
SHOW "Total = " + total
`,
loop:`repeat 5:
    SHOW "SARAL says hello!"
`,
game:`score = 0
repeat 3:
    score = score + 10
SHOW "Game score: " + score
`
};
const code=document.getElementById("code"),out=document.getElementById("output"),status=document.getElementById("status"),lines=document.getElementById("lines");
code.value=localStorage.getItem("saral-web-code")||starter;
function lineNumbers(){lines.innerHTML=code.value.split("\n").map((_,i)=>`<span>${i+1}</span>`).join("")}
function setStatus(t){status.textContent=t}
function print(v){out.textContent+=String(v)+"\n"}
function check(){
  const src=code.value; const ls=src.split("\n"); const errors=[];
  ls.forEach((raw,i)=>{const s=raw.trim(); if(!s)return;
    if(s.endsWith(":") && !/^((repeat|if|function)\\b.*|when .+):$/.test(s)) errors.push(`Line ${i+1}: I don't understand this rule yet.`);
    if((s.match(/"/g)||[]).length%2) errors.push(`Line ${i+1}: Check your quotes.`);
  });
  if(errors.length){out.textContent="";errors.forEach(print);setStatus("Needs attention");return false}
  out.textContent="";print("✓ SARAL code looks good.");setStatus("Ready");return true
}
function evalExpr(x,env){
  x=x.trim();
  if(/^".*"$/.test(x)) return x.slice(1,-1).replaceAll("\\n","\n");
  if(/^[-+]?\\d+(?:\\.\\d+)?$/.test(x)) return Number(x);
  const plus=x.split("+").map(s=>s.trim()); if(plus.length>1)return plus.map(s=>evalExpr(s,env)).reduce((a,b)=>typeof a==="number"&&typeof b==="number"?a+b:String(a)+String(b));
  if(Object.prototype.hasOwnProperty.call(env,x))return env[x];
  return x;
}
function run(){
  if(!check())return;
  out.textContent="";
  const env={}; const ls=code.value.split("\n");
  for(let i=0;i<ls.length;i++){
    const raw=ls[i],s=raw.trim(); if(!s)continue;
    if(/^SHOW\\s+/.test(s)){print(evalExpr(s.replace(/^SHOW\\s+/,""),env));continue}
    const m=s.match(/^([A-Za-z_][A-Za-z0-9_]*)\\s*=\\s*(.+)$/);
    if(m){env[m[1]]=evalExpr(m[2],env);continue}
    const r=s.match(/^repeat\\s+(\\d+)\\s*:\\s*$/);
    if(r){let j=i+1;const body=[];while(j<ls.length && (/^\\s+/.test(ls[j])||!ls[j].trim())){if(ls[j].trim())body.push(ls[j].trim());j++}for(let n=0;n<Number(r[1]);n++)for(const b of body){if(/^SHOW\\s+/.test(b))print(evalExpr(b.replace(/^SHOW\\s+/,""),env));}i=j-1;continue}
  }
  setStatus("Ran successfully");
}
code.addEventListener("input",()=>{localStorage.setItem("saral-web-code",code.value);lineNumbers()});
code.addEventListener("keydown",e=>{if(e.key==="Tab"){e.preventDefault();const a=code.selectionStart,b=code.selectionEnd;code.value=code.value.slice(0,a)+"  "+code.value.slice(b);code.selectionStart=code.selectionEnd=a+2;lineNumbers()}if((e.ctrlKey||e.metaKey)&&e.key==="Enter"){e.preventDefault();run()}});
document.getElementById("runBtn").onclick=run;
document.getElementById("checkBtn").onclick=check;
document.getElementById("clearBtn").onclick=()=>out.textContent="";
document.getElementById("newBtn").onclick=()=>{code.value=starter;localStorage.setItem("saral-web-code",code.value);lineNumbers();setStatus("New project")};
document.querySelectorAll("[data-example]").forEach(b=>b.onclick=()=>{code.value=examples[b.dataset.example];localStorage.setItem("saral-web-code",code.value);lineNumbers();setStatus("Example loaded")});
lineNumbers();
