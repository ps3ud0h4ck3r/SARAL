use std::collections::HashMap;
use wasm_bindgen::prelude::*;

use crate::ast::BinaryOperator;
use crate::bytecode::{self, InstructionCode};
use crate::ir::{Operand, Value};
use crate::{diagnostics, lexer, lower, parser};

#[wasm_bindgen]
pub fn version() -> String { crate::VERSION.to_string() }

#[wasm_bindgen]
pub fn check_source(source: &str) -> String {
    match compile_internal(source) { Ok(_) => "OK".into(), Err(e) => diagnostics::enhance_parse_error(source, &e) }
}

#[wasm_bindgen]
pub fn compile_source(source: &str) -> String {
    match compile_internal(source) {
        Ok(program) => format!("OK, {} bytecode instructions", program.instructions.len()),
        Err(e) => diagnostics::enhance_parse_error(source, &e),
    }
}

#[wasm_bindgen]
pub fn run_source(source: &str) -> String {
    run_source_with_keys(source, "")
}

#[wasm_bindgen]
pub fn run_source_with_keys(source: &str, keys: &str) -> String {
    let pressed = keys.split(',').filter(|k| !k.is_empty()).map(|k| k.trim().to_ascii_uppercase()).collect::<std::collections::HashSet<_>>();
    match compile_internal(source).and_then(|p| execute(&p, &pressed)) {
        Ok(out) => out,
        Err(e) => format!("Runtime error: {}", e),
    }
}

fn compile_internal(source: &str) -> Result<bytecode::Program, String> {
    diagnostics::validate(source).map_err(|e| e.to_string())?;
    let tokens = lexer::lex(source);
    let program = parser::parse(&tokens).map_err(|e| format!("Parse error: {}", e))?;
    let ir = lower::lower(&program);
    bytecode::compile(&ir).map_err(|e| format!("Bytecode error: {}", e))
}

#[wasm_bindgen]
pub fn diagnostics(source: &str) -> String {
    let mut items = Vec::new();
    if let Err(error) = crate::diagnostics::validate(source) {
        items.push(serde_json::json!({
            "code": error.code,
            "severity": "error",
            "message": error.message,
            "line": error.line,
            "column": error.column,
            "source_line": error.source_line
        }));
    } else {
        for warning in crate::diagnostics::warnings(source) {
            items.push(serde_json::json!({
                "code": warning.code,
                "severity": "warning",
                "message": warning.message,
                "line": warning.line,
                "column": warning.column,
                "source_line": warning.source_line
            }));
        }
        if let Err(error) = parser::parse(&lexer::lex(source)) {
            items.push(serde_json::json!({
                "code": "S4001",
                "severity": "error",
                "message": error,
                "line": 1,
                "column": 1,
                "source_line": source.lines().next().unwrap_or("")
            }));
        }
    }
    serde_json::json!({"diagnostics": items}).to_string()
}

#[derive(Clone)]
struct GameObject {
    kind: String,
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    sprite: Option<String>,
}

#[derive(Clone)]
struct Vm {
    vars: HashMap<String, Value>,
    temps: HashMap<usize, Value>,
    calls: Vec<Frame>,
    objects: HashMap<String, GameObject>,
    output: String,
    rng: u64,
    score: f64,
    lives: f64,
}
#[derive(Clone)]
struct Frame { return_pc: usize, bindings: Vec<(String, Option<Value>)> }


fn step_vm(
    program: &bytecode::Program,
    vm: &mut Vm,
    pc: &mut usize,
    pressed_keys: &std::collections::HashSet<String>,
) -> Result<bool, String> {
    match &program.instructions[*pc] {
            InstructionCode::Load{destination,value} => { vm.temps.insert(*destination,vm.resolve(value)?); *pc+=1; }
            InstructionCode::Store{name,value} => { vm.vars.insert(name.clone(),vm.resolve(value)?); *pc+=1; }
            InstructionCode::Binary{destination,left,operator,right} => { let v=binary(vm.resolve(left)?,*operator,vm.resolve(right)?)?; vm.temps.insert(*destination,v); *pc+=1; }
            InstructionCode::MathCall{destination,name,arguments} => { let a=arguments.iter().map(|x|vm.resolve(x)).collect::<Result<Vec<_>,_>>()?; vm.temps.insert(*destination,math_call(name,a,&mut vm.rng)?); *pc+=1; }
            InstructionCode::MakeList{destination,items} => { let v=items.iter().map(|x|vm.resolve(x)).collect::<Result<Vec<_>,_>>()?; vm.temps.insert(*destination,Value::List(v)); *pc+=1; }
            InstructionCode::Index{destination,collection,index} => {
                let c=vm.resolve(collection)?; let i=number(vm.resolve(index)?,"INDEX")? as usize;
                let v=match c { Value::List(v)=>v.get(i).cloned().ok_or("INDEX is out of bounds")?, Value::String(v)=>v.chars().nth(i).map(|c|Value::String(c.to_string())).ok_or("INDEX is out of bounds")?, _=>return Err("INDEX requires a list or string".into()) };
                vm.temps.insert(*destination,v); *pc+=1;
            }
            InstructionCode::Length{destination,collection} => { let n=match vm.resolve(collection)? { Value::List(v)=>v.len(),Value::String(v)=>v.chars().count(),_=>return Err("LENGTH requires a list or string".into())}; vm.temps.insert(*destination,Value::Number(n as f64)); *pc+=1; }
            InstructionCode::Print(v) => { vm.output.push_str(&format!("{}\n",vm.resolve(v)?)); *pc+=1; }
            InstructionCode::Input{..} => return Err("INPUT needs the Web UI input bridge and is not enabled in this first WebAssembly runtime.".into()),
            InstructionCode::Jump{target} => *pc=*target,
            InstructionCode::JumpIfFalse{condition,target} => match vm.resolve(condition)? { Value::Boolean(true)=>*pc+=1,Value::Boolean(false)=>*pc=*target,_=>return Err("IF condition must be TRUE or FALSE".into()) },
            InstructionCode::Call{target,arguments,parameters} => {
                let vals=arguments.iter().map(|x|vm.resolve(x)).collect::<Result<Vec<_>,_>>()?;
                if vals.len()!=parameters.len(){return Err("Function argument count mismatch".into())}
                let bindings=parameters.iter().zip(vals).map(|(n,v)|(n.clone(),vm.vars.insert(n.clone(),v))).collect();
                vm.calls.push(Frame{return_pc:*pc+1,bindings}); *pc=*target;
            }
            InstructionCode::Return => {
                if let Some(f)=vm.calls.pop(){for (n,old) in f.bindings{match old{Some(v)=>{vm.vars.insert(n,v);},None=>{vm.vars.remove(&n);}}} *pc=f.return_pc;} else { return Ok(true) }
            }
            InstructionCode::ClearScreen => {vm.output.clear();*pc+=1;}
            InstructionCode::Solve{variable,a,b,c,d} => {let den=a-c;if den==0.0{return Err("Equation has no unique solution".into())}vm.vars.insert(variable.clone(),Value::Number((d-b)/den));*pc+=1;}
            InstructionCode::Score(v)=>{vm.score=number(vm.resolve(v)?,"SCORE")?;vm.vars.insert("SCORE".into(),Value::Number(vm.score));vm.output.push_str(&format!("@SCORE|{}\n",vm.score));*pc+=1;}
            InstructionCode::Lives(v)=>{vm.lives=number(vm.resolve(v)?,"LIVES")?;vm.vars.insert("LIVES".into(),Value::Number(vm.lives));vm.output.push_str(&format!("@LIVES|{}\n",vm.lives));*pc+=1;}
            InstructionCode::Random{destination,max}=>{let m=number(vm.resolve(max)?,"RANDOM")?;let v=if m<=0.0{0.0}else{(next_random(&mut vm.rng) as f64)%(m.floor()+1.0)};vm.temps.insert(*destination,Value::Number(v));*pc+=1;}
            InstructionCode::KeyPressed{destination,key}=>{
                let value = match vm.resolve(key)? {
                    Value::String(k) => pressed_keys.contains(&k.to_ascii_uppercase()),
                    Value::Number(n) => pressed_keys.contains(&n.to_string()),
                    _ => false,
                };
                vm.temps.insert(*destination,Value::Boolean(value)); *pc+=1;
            }
            InstructionCode::Touches{destination,..}=>{vm.temps.insert(*destination,Value::Boolean(false));*pc+=1;}
            InstructionCode::Graph{x,y}=>{vm.output.push_str(&format!("@GRAPH|{}|{}\n",vm.resolve(x)?,vm.resolve(y)?));*pc+=1;}
            InstructionCode::DrawCircle{radius,x,y}=>{vm.output.push_str(&format!("@CIRCLE|{}|{}|{}\n",vm.resolve(x)?,vm.resolve(y)?,vm.resolve(radius)?));*pc+=1;}
            InstructionCode::DrawRectangle{width,height,x,y}=>{vm.output.push_str(&format!("@RECT|{}|{}|{}|{}\n",vm.resolve(x)?,vm.resolve(y)?,vm.resolve(width)?,vm.resolve(height)?));*pc+=1;}
            InstructionCode::GameStart{name}=>{vm.output.push_str(&format!("@GAME|{}\n",vm.resolve(name)?));*pc+=1;}
            InstructionCode::CreatePlayer{name}=>{vm.objects.entry(name.clone()).or_insert(GameObject{kind:"player".into(),x:0.0,y:0.0,vx:0.0,vy:0.0,sprite:None});vm.output.push_str(&format!("@PLAYER|{}\n",name));*pc+=1;}
            InstructionCode::CreateObject{name}=>{vm.objects.entry(name.clone()).or_insert(GameObject{kind:"object".into(),x:0.0,y:0.0,vx:0.0,vy:0.0,sprite:None});vm.output.push_str(&format!("@OBJECT|{}\n",name));*pc+=1;}
            InstructionCode::Position{name,x,y}=>{let xv=number(vm.resolve(x)?,"POSITION")?;let yv=number(vm.resolve(y)?,"POSITION")?;let o=vm.objects.entry(name.clone()).or_insert(GameObject{kind:"object".into(),x:0.0,y:0.0,vx:0.0,vy:0.0,sprite:None});o.x=xv;o.y=yv;vm.output.push_str(&format!("@POSITION|{}|{}|{}\n",name,xv,yv));*pc+=1;}
            InstructionCode::Move{name,x,y}=>{let xv=number(vm.resolve(x)?,"MOVE")?;let yv=number(vm.resolve(y)?,"MOVE")?;let o=vm.objects.entry(name.clone()).or_insert(GameObject{kind:"object".into(),x:0.0,y:0.0,vx:0.0,vy:0.0,sprite:None});o.x=xv;o.y=yv;vm.output.push_str(&format!("@MOVE|{}|{}|{}\n",name,xv,yv));*pc+=1;}
            InstructionCode::Velocity{name,x,y}=>{let xv=number(vm.resolve(x)?,"VELOCITY")?;let yv=number(vm.resolve(y)?,"VELOCITY")?;let o=vm.objects.entry(name.clone()).or_insert(GameObject{kind:"object".into(),x:0.0,y:0.0,vx:0.0,vy:0.0,sprite:None});o.vx=xv;o.vy=yv;vm.output.push_str(&format!("@VELOCITY|{}|{}|{}\n",name,xv,yv));*pc+=1;}
            InstructionCode::Wait(_)=>{*pc+=1;}
            InstructionCode::Boundary{name,min_x,max_x,min_y,max_y}=>{vm.output.push_str(&format!("@BOUNDARY|{}|{}|{}|{}|{}\\n",name,vm.resolve(min_x)?,vm.resolve(max_x)?,vm.resolve(min_y)?,vm.resolve(max_y)?));*pc+=1;}
            InstructionCode::GameOver=>{vm.output.push_str("@GAME_OVER\\n");*pc+=1;}
            InstructionCode::Restart=>{vm.output.push_str("@RESTART\\n");*pc+=1;}
            
            InstructionCode::Sprite{name,path}=>{vm.output.push_str(&format!("@SPRITE|{}|{}\\n",name,vm.resolve(path)?));*pc+=1;}
            InstructionCode::Background{path}=>{vm.output.push_str(&format!("@BACKGROUND|{}\\n",vm.resolve(path)?));*pc+=1;}
            InstructionCode::Sound{path}=>{vm.output.push_str(&format!("@SOUND|{}\\n",vm.resolve(path)?));*pc+=1;}
            InstructionCode::Music{path}=>{vm.output.push_str(&format!("@MUSIC|{}\\n",vm.resolve(path)?));*pc+=1;}
            
            InstructionCode::StopMusic=>{vm.output.push_str("@STOP_MUSIC\\n");*pc+=1;}
            InstructionCode::SceneStart{name}=>{vm.output.push_str(&format!("@SCENE|{}\\n",name));*pc+=1;}
            InstructionCode::EventHandler{..}|InstructionCode::Emit(_)|
            InstructionCode::EventReturn|InstructionCode::QuizStart{..}|InstructionCode::QuizQuestion{..}|InstructionCode::QuizOptions{..}|
            InstructionCode::QuizAnswer{..}|InstructionCode::QuizScore{..}|InstructionCode::QuizTimer{..}|InstructionCode::QuizRandomize|
            InstructionCode::Flashcard{..}|InstructionCode::LessonStart{..}|InstructionCode::BotStart{..}|InstructionCode::UserSaysHandler{..}|
            InstructionCode::Reply(_)|InstructionCode::Remember{..} => {*pc+=1;}
        }

    Ok(false)
}

fn execute(program: &bytecode::Program, pressed_keys: &std::collections::HashSet<String>) -> Result<String, String> {
    let mut vm = Vm { vars: HashMap::new(), temps: HashMap::new(), calls: Vec::new(), objects: HashMap::new(),
        output: String::new(), rng: 0x9E3779B97F4A7C15, score: 0.0, lives: 0.0 };
    let mut pc = 0usize;
    let mut steps = 0usize;
    while pc < program.instructions.len() {
        steps += 1;
        if steps > 2_000_000 {
            return Err("Execution stopped after 2,000,000 instructions. Check for an infinite loop.".into());
        }
        if step_vm(program, &mut vm, &mut pc, pressed_keys)? { break; }
    }
    Ok(vm.output.trim_end_matches('\n').to_string())
}


#[cfg(target_arch = "wasm32")]
#[derive(Clone)]
struct DebugSnapshot {
    vm: Vm,
    pc: usize,
    steps: usize,
    halted: bool,
    last_error: Option<String>,
}

#[cfg(target_arch = "wasm32")]
struct DebugSession {
    program: bytecode::Program,
    vm: Vm,
    pc: usize,
    steps: usize,
    pressed_keys: std::collections::HashSet<String>,
    source_lines: Vec<usize>,
    halted: bool,
    last_error: Option<String>,
    history: Vec<DebugSnapshot>,
    physics_frames: usize,
    event_hits: usize,
}

#[cfg(target_arch = "wasm32")]
thread_local! {
    static DEBUG_SESSION: std::cell::RefCell<Option<DebugSession>> = std::cell::RefCell::new(None);
}

#[cfg(target_arch = "wasm32")]
fn debug_source_map(_source: &str, program: &bytecode::Program) -> Vec<usize> {
    program.instruction_lines.clone()
}

#[cfg(target_arch = "wasm32")]
fn debug_checkpoint(session: &mut DebugSession) {
    const MAX_HISTORY: usize = 5000;
    if session.history.len() >= MAX_HISTORY {
        session.history.remove(0);
    }
    session.history.push(DebugSnapshot {
        vm: session.vm.clone(),
        pc: session.pc,
        steps: session.steps,
        halted: session.halted,
        last_error: session.last_error.clone(),
    });
}

#[cfg(target_arch = "wasm32")]
fn debug_history_json(session: &DebugSession) -> Vec<serde_json::Value> {
    session.history.iter().enumerate().rev().take(100).map(|(index, snapshot)| {
        serde_json::json!({
            "index": index,
            "pc": snapshot.pc,
            "line": session.source_lines.get(snapshot.pc).copied().unwrap_or(0),
            "steps": snapshot.steps,
            "halted": snapshot.halted,
            "error": snapshot.last_error
        })
    }).collect()
}

#[cfg(target_arch = "wasm32")]
fn debug_state_json(session: &DebugSession, breakpoint_hit: bool) -> String {
    let instruction = session.program.instructions.get(session.pc).map(|i| i.to_string()).unwrap_or_else(|| "<halted>".into());
    let physics = session.vm.objects.iter().map(|(name,o)| {
        (name.clone(), serde_json::json!({
            "x": o.x, "y": o.y, "vx": o.vx, "vy": o.vy,
            "next_x": o.x + o.vx, "next_y": o.y + o.vy,
            "speed": (o.vx * o.vx + o.vy * o.vy).sqrt()
        }))
    }).collect::<std::collections::HashMap<_,_>>();
    let mut collisions = Vec::new();
    let source_line = session.source_lines.get(session.pc).copied().unwrap_or(0);
    let object_names: Vec<String> = session.vm.objects.keys().cloned().collect();
    for i in 0..object_names.len() {
        for j in (i + 1)..object_names.len() {
            let a = &session.vm.objects[&object_names[i]];
            let b = &session.vm.objects[&object_names[j]];
            let hit = a.x < b.x + 52.0 && a.x + 52.0 > b.x && a.y < b.y + 52.0 && a.y + 52.0 > b.y;
            if hit {
                collisions.push(serde_json::json!({"left":object_names[i],"right":object_names[j],"type":"aabb","active":true}));
            }
        }
    }
    let event = session.program.instructions.get(session.pc).and_then(|i| match i {
        InstructionCode::EventHandler { id, kind } => Some(serde_json::json!({"id":id,"kind":format!("{:?}",kind),"pc":session.pc,"line":source_line})),
        _ => None,
    });
    let stack = session.vm.calls.iter().rev().enumerate().map(|(index,f)| {
        let locals = f.bindings.iter().map(|(name,value)| {
            (name.clone(), value.as_ref().map(debug_value_json).unwrap_or_else(|| serde_json::json!({"type":"unbound","value":"<unbound>"})))
        }).collect::<std::collections::HashMap<_,_>>();
        serde_json::json!({"index": index, "return_pc": f.return_pc, "locals": locals})
    }).collect::<Vec<_>>();
    let temporaries = session.vm.temps.iter().map(|(k,v)| (k.to_string(), debug_value_json(v))).collect::<std::collections::HashMap<_,_>>();
    let variables = session.vm.vars.iter().map(|(k,v)| (k.clone(), debug_value_json(v))).collect::<std::collections::HashMap<_,_>>();
    let objects = session.vm.objects.iter().map(|(name,o)| (name.clone(), serde_json::json!({"type":"object","kind":o.kind,"x":o.x,"y":o.y,"vx":o.vx,"vy":o.vy,"sprite":o.sprite}))).collect::<std::collections::HashMap<_,_>>();
    let memory = serde_json::json!({
        "variables": variables,
        "temporaries": temporaries,
        "call_frames": stack,
        "objects": objects,
        "physics": physics,
        "collisions": collisions,
        "event": event,
        "physics_frames": session.physics_frames,
        "event_hits": session.event_hits,
        "score": session.vm.score,
        "lives": session.vm.lives,
        "output_bytes": session.vm.output.len(),
        "rng_state": session.vm.rng,
        "history_depth": session.history.len()
    });
    serde_json::json!({
        "pc": session.pc,
        "line": source_line,
        "instruction": instruction,
        "halted": session.halted || session.pc >= session.program.instructions.len(),
        "paused": !session.halted && session.pc < session.program.instructions.len(),
        "steps": session.steps,
        "variables": variables,
        "temporaries": temporaries,
        "stack": stack,
        "memory": memory,
        "output": session.vm.output,
        "score": session.vm.score,
        "lives": session.vm.lives,
        "objects": objects,
        "physics": physics,
        "collisions": collisions,
        "event": event,
        "history_depth": session.history.len(),
        "history": debug_history_json(session),
        "breakpoint_hit": breakpoint_hit,
        "error": session.last_error
    }).to_string()
}

#[wasm_bindgen]
pub fn debug_start(source: &str, keys: &str) -> String {
    let pressed = keys.split(',').filter(|k| !k.is_empty()).map(|k| k.trim().to_ascii_uppercase()).collect::<std::collections::HashSet<_>>();
    match compile_internal(source) {
        Ok(program) => {
            let source_lines = debug_source_map(source, &program);
            let session = DebugSession {
                program,
                vm: Vm { vars: HashMap::new(), temps: HashMap::new(), calls: Vec::new(), objects: HashMap::new(),
                    output: String::new(), rng: 0x9E3779B97F4A7C15, score: 0.0, lives: 0.0 },
                pc: 0,
                steps: 0,
                pressed_keys: pressed,
                source_lines,
                halted: false,
                last_error: None,
                history: Vec::new(),
                physics_frames: 0,
                event_hits: 0,
            };
            DEBUG_SESSION.with(|slot| {
                *slot.borrow_mut() = Some(session);
                let slot = slot.borrow();
                debug_state_json(slot.as_ref().unwrap(), false)
            })
        }
        Err(e) => serde_json::json!({"halted":true,"paused":false,"error":e}).to_string()
    }
}

#[cfg(target_arch = "wasm32")]
fn debug_value_json(value: &Value) -> serde_json::Value {
    match value {
        Value::String(v) => serde_json::json!({"type":"string","value":v}),
        Value::Number(v) => serde_json::json!({"type":"number","value":v}),
        Value::Boolean(v) => serde_json::json!({"type":"boolean","value":v}),
        Value::List(values) => serde_json::json!({"type":"list","value":values.iter().map(debug_value_json).collect::<Vec<_>>()})
    }
}

#[cfg(target_arch = "wasm32")]
fn debug_objects_from_output(output: &str) -> std::collections::HashMap<String, serde_json::Value> {
    let mut objects = std::collections::HashMap::new();
    for line in output.lines() {
        let parts: Vec<&str> = line.split('|').collect();
        match parts.first().copied().unwrap_or("") {
            "@PLAYER" | "@OBJECT" => if let Some(name)=parts.get(1) {
                let e=objects.entry((*name).to_string()).or_insert_with(|| serde_json::json!({}));
                if let Some(m)=e.as_object_mut() { m.insert("kind".into(), serde_json::json!(if parts[0]=="@PLAYER" {"player"} else {"object"})); }
            },
            "@POSITION" | "@MOVE" => if parts.len()>=4 {
                let e=objects.entry(parts[1].to_string()).or_insert_with(|| serde_json::json!({}));
                if let Some(m)=e.as_object_mut() {
                    m.insert("x".into(),serde_json::json!(parts[2].parse::<f64>().unwrap_or(0.0)));
                    m.insert("y".into(),serde_json::json!(parts[3].parse::<f64>().unwrap_or(0.0)));
                }
            },
            "@VELOCITY" => if parts.len()>=4 {
                let e=objects.entry(parts[1].to_string()).or_insert_with(|| serde_json::json!({}));
                if let Some(m)=e.as_object_mut() {
                    m.insert("vx".into(),serde_json::json!(parts[2].parse::<f64>().unwrap_or(0.0)));
                    m.insert("vy".into(),serde_json::json!(parts[3].parse::<f64>().unwrap_or(0.0)));
                }
            },
            "@SPRITE" => if parts.len()>=3 {
                let e=objects.entry(parts[1].to_string()).or_insert_with(|| serde_json::json!({}));
                if let Some(m)=e.as_object_mut() { m.insert("sprite".into(),serde_json::json!(parts[2])); }
            },
            _ => {}
        }
    }
    objects
}

#[cfg(target_arch = "wasm32")]
fn debug_value_type(value: &Value) -> &'static str {
    match value {
        Value::String(_) => "string",
        Value::Number(_) => "number",
        Value::Boolean(_) => "boolean",
        Value::List(_) => "list",
    }
}

#[cfg(target_arch = "wasm32")]
fn debug_error(message: impl Into<String>) -> String {
    serde_json::json!({"ok":false,"error":message.into()}).to_string()
}

#[wasm_bindgen]
pub fn debug_evaluate(expression: &str) -> String {
    DEBUG_SESSION.with(|slot| {
        let mut slot = slot.borrow_mut();
        let Some(session) = slot.as_mut() else {
            return debug_error("No active debug session.");
        };
        if session.halted {
            return debug_error("The debug session is halted.");
        }
        let source = format!("__SARAL_DEBUG_WATCH = {}", expression.trim());
        let Ok(program) = compile_internal(&source) else {
            return debug_error("Could not parse that expression.");
        };
        let mut local_pc = 0usize;
        let mut eval_vm = session.vm.clone();
        let before = eval_vm.vars.remove("__SARAL_DEBUG_WATCH");
        let result = loop {
            if local_pc >= program.instructions.len() {
                break eval_vm.vars.get("__SARAL_DEBUG_WATCH").cloned();
            }
            match step_vm(&program, &mut eval_vm, &mut local_pc, &session.pressed_keys) {
                Ok(true) => break eval_vm.vars.get("__SARAL_DEBUG_WATCH").cloned(),
                Ok(false) => continue,
                Err(e) => break {
                    eval_vm.vars.remove("__SARAL_DEBUG_WATCH");
                    return debug_error(e);
                }
            }
        };
        let value = result;
        eval_vm.vars.remove("__SARAL_DEBUG_WATCH");
        if let Some(old) = before {
            eval_vm.vars.insert("__SARAL_DEBUG_WATCH".into(), old);
        }
        match value {
            Some(v) => serde_json::json!({"ok":true,"expression":expression,"type":debug_value_type(&v),"value":v.to_string()}).to_string(),
            None => debug_error("Expression produced no value."),
        }
    })
}

#[wasm_bindgen]
pub fn debug_set_variable(name: &str, expression: &str) -> String {
    let name = name.trim();
    let expression = expression.trim();
    if name.is_empty() || expression.is_empty() {
        return debug_error("Variable name and value are required.");
    }
    if !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return debug_error("Only simple variable names can be edited.");
    }
    DEBUG_SESSION.with(|slot| {
        let mut slot = slot.borrow_mut();
        let Some(session) = slot.as_mut() else {
            return debug_error("No active debug session.");
        };
        if session.halted || session.pc >= session.program.instructions.len() {
            return debug_error("The debug session is not paused.");
        }
        let source = format!("{} = {}", name, expression);
        let Ok(program) = compile_internal(&source) else {
            return debug_error("Could not parse that value.");
        };
        let mut pc = 0usize;
        loop {
            if pc >= program.instructions.len() {
                break;
            }
            match step_vm(&program, &mut session.vm, &mut pc, &session.pressed_keys) {
                Ok(true) => break,
                Ok(false) => continue,
                Err(e) => return debug_error(e),
            }
        }
        match session.vm.vars.get(name) {
            Some(value) => {
                let mut state: serde_json::Value = serde_json::from_str(&debug_state_json(session, false)).unwrap_or_else(|_| serde_json::json!({}));
                if let Some(obj) = state.as_object_mut() {
                    obj.insert("edit".into(), serde_json::json!({
                        "ok": true,
                        "name": name,
                        "type": debug_value_type(value),
                        "value": value.to_string()
                    }));
                }
                state.to_string()
            }
            None => debug_error("Variable was not created or could not be assigned.")
        }
    })
}

#[wasm_bindgen]
pub fn debug_step() -> String {
    DEBUG_SESSION.with(|slot| {
        let mut slot = slot.borrow_mut();
        let Some(session) = slot.as_mut() else {
            return serde_json::json!({"halted":true,"paused":false,"error":"No active debug session."}).to_string();
        };
        if session.halted || session.pc >= session.program.instructions.len() {
            session.halted = true;
            return debug_state_json(session, false);
        }
        if session.steps >= 2_000_000 {
            session.halted = true;
            session.last_error = Some("Execution stopped after 2,000,000 instructions. Check for an infinite loop.".into());
            return debug_state_json(session, false);
        }
        debug_checkpoint(session);
        match step_vm(&session.program, &mut session.vm, &mut session.pc, &session.pressed_keys) {
            Ok(halted) => {
                session.steps += 1;
                session.physics_frames += 1;
                if matches!(session.program.instructions.get(session.pc), Some(InstructionCode::EventHandler { .. })) { session.event_hits += 1; }
                session.halted = halted || session.pc >= session.program.instructions.len();
            }
            Err(e) => {
                session.last_error = Some(e);
                session.halted = true;
            }
        }
        debug_state_json(session, false)
    })
}

#[cfg(target_arch = "wasm32")]
fn debug_run_until<F>(session: &mut DebugSession, mut stop: F) -> bool
where
    F: FnMut(&DebugSession) -> bool,
{
    if session.halted || session.pc >= session.program.instructions.len() {
        session.halted = true;
        return false;
    }
    loop {
        if stop(session) {
            return true;
        }
        if session.steps >= 2_000_000 {
            session.halted = true;
            session.last_error = Some("Execution stopped after 2,000,000 instructions. Check for an infinite loop.".into());
            return false;
        }
        debug_checkpoint(session);
        match step_vm(&session.program, &mut session.vm, &mut session.pc, &session.pressed_keys) {
            Ok(halted) => {
                session.steps += 1;
                session.halted = halted || session.pc >= session.program.instructions.len();
                if session.halted {
                    return false;
                }
            }
            Err(e) => {
                session.last_error = Some(e);
                session.halted = true;
                return false;
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn debug_step_mode(mode: &str) -> String {
    DEBUG_SESSION.with(|slot| {
        let mut slot = slot.borrow_mut();
        let Some(session) = slot.as_mut() else {
            return serde_json::json!({"halted":true,"paused":false,"error":"No active debug session."}).to_string();
        };
        let result = match mode {
            "over" => {
                let depth = session.vm.calls.len();
                let start_pc = session.pc;
                if session.halted || session.pc >= session.program.instructions.len() {
                    session.halted = true;
                    false
                } else if matches!(session.program.instructions.get(session.pc), Some(InstructionCode::Call { .. })) {
                    debug_run_until(session, |s| s.halted || s.pc >= s.program.instructions.len() ||
                        (s.vm.calls.len() <= depth && s.pc != start_pc))
                } else {
                    debug_checkpoint(session);
                    match step_vm(&session.program, &mut session.vm, &mut session.pc, &session.pressed_keys) {
                        Ok(halted) => {
                            session.steps += 1;
                            session.physics_frames += 1;
                            if matches!(session.program.instructions.get(session.pc), Some(InstructionCode::EventHandler { .. })) { session.event_hits += 1; }
                            session.halted = halted || session.pc >= session.program.instructions.len();
                            true
                        }
                        Err(e) => {
                            session.last_error = Some(e);
                            session.halted = true;
                            false
                        }
                    }
                }
            }
            "out" => {
                if session.vm.calls.is_empty() {
                    session.halted = true;
                    false
                } else {
                    let depth = session.vm.calls.len();
                    debug_run_until(session, |s| s.halted || s.pc >= s.program.instructions.len() || s.vm.calls.len() < depth)
                }
            }
            _ => false,
        };
        debug_state_json(session, result && !session.halted)
    })
}

#[wasm_bindgen]
pub fn debug_step_over() -> String {
    debug_step_mode("over")
}

#[wasm_bindgen]
pub fn debug_step_out() -> String {
    debug_step_mode("out")
}

#[wasm_bindgen]
pub fn debug_run_to_pc(target_pc: usize) -> String {
    DEBUG_SESSION.with(|slot| {
        let mut slot = slot.borrow_mut();
        let Some(session) = slot.as_mut() else {
            return serde_json::json!({"halted":true,"paused":false,"error":"No active debug session."}).to_string();
        };
        let hit = debug_run_until(session, |s| s.pc == target_pc);
        debug_state_json(session, hit && !session.halted)
    })
}

#[wasm_bindgen]
pub fn debug_continue(breakpoints: &str) -> String {
    let pcs = breakpoints.split(',').filter_map(|s| s.trim().parse::<usize>().ok()).collect::<std::collections::HashSet<_>>();
    DEBUG_SESSION.with(|slot| {
        let mut slot = slot.borrow_mut();
        let Some(session) = slot.as_mut() else {
            return serde_json::json!({"halted":true,"paused":false,"error":"No active debug session."}).to_string();
        };
        let mut hit = false;
        let mut first_check = true;
        while !session.halted && session.pc < session.program.instructions.len() {
            if pcs.contains(&session.pc) && session.steps > 0 && !first_check {
                hit = true;
                break;
            }
            first_check = false;
            if session.steps >= 2_000_000 {
                session.halted = true;
                session.last_error = Some("Execution stopped after 2,000,000 instructions. Check for an infinite loop.".into());
                break;
            }
            debug_checkpoint(session);
            match step_vm(&session.program, &mut session.vm, &mut session.pc, &session.pressed_keys) {
                Ok(halted) => {
                    session.steps += 1;
                    session.physics_frames += 1;
                    if matches!(session.program.instructions.get(session.pc), Some(InstructionCode::EventHandler { .. })) { session.event_hits += 1; }
                    session.halted = halted || session.pc >= session.program.instructions.len();
                }
                Err(e) => {
                    session.last_error = Some(e);
                    session.halted = true;
                }
            }
        }
        debug_state_json(session, hit)
    })
}

#[wasm_bindgen]
pub fn debug_reverse_step() -> String {
    DEBUG_SESSION.with(|slot| {
        let mut slot = slot.borrow_mut();
        let Some(session) = slot.as_mut() else {
            return serde_json::json!({"halted":true,"paused":false,"error":"No active debug session."}).to_string();
        };
        match session.history.pop() {
            Some(snapshot) => {
                session.vm = snapshot.vm;
                session.pc = snapshot.pc;
                session.steps = snapshot.steps;
                session.halted = false;
                session.last_error = snapshot.last_error;
                debug_state_json(session, false)
            }
            None => debug_state_json(session, false)
        }
    })
}

#[wasm_bindgen]
pub fn debug_set_game_state(field: &str, value: &str) -> String {
    DEBUG_SESSION.with(|slot| {
        let mut slot = slot.borrow_mut();
        let Some(session) = slot.as_mut() else { return debug_error("No active debug session."); };
        if session.halted || session.pc >= session.program.instructions.len() { return debug_error("The debug session is not paused."); }
        let n = match value.trim().parse::<f64>() { Ok(v) => v, Err(_) => return debug_error("Game state value must be numeric.") };
        match field.trim().to_ascii_lowercase().as_str() {
            "score" => { session.vm.score = n; session.vm.vars.insert("SCORE".into(), Value::Number(n)); }
            "lives" => { session.vm.lives = n; session.vm.vars.insert("LIVES".into(), Value::Number(n)); }
            _ => return debug_error("Supported game state fields are score and lives."),
        }
        debug_state_json(session, false)
    })
}

#[wasm_bindgen]
pub fn debug_stop() -> String {
    DEBUG_SESSION.with(|slot| *slot.borrow_mut() = None);
    serde_json::json!({"halted":true,"paused":false,"stopped":true}).to_string()
}

#[wasm_bindgen]
pub fn debug_program(source: &str) -> String {
    match compile_internal(source) {
        Ok(program) => {
            let source_lines = debug_source_map(source, &program);
            let instructions = program.instructions.iter().enumerate().map(|(pc,i)| serde_json::json!({
                "pc":pc,
                "line":source_lines.get(pc).copied().unwrap_or(0),
                "instruction":i.to_string()
            })).collect::<Vec<_>>();
            serde_json::json!({"instructions":instructions}).to_string()
        }
        Err(e) => serde_json::json!({"error":e}).to_string()
    }
}


impl Vm {
    fn resolve(&self,o:&Operand)->Result<Value,String>{match o{Operand::Constant(v)=>Ok(v.clone()),Operand::Variable(n)=>self.vars.get(n).cloned().ok_or_else(||format!("Unknown variable '{}'",n)),Operand::Temporary(i)=>self.temps.get(i).cloned().ok_or_else(||format!("Unknown temporary %{}",i))}}
}

fn number(v:Value,n:&str)->Result<f64,String>{match v{Value::Number(v)=>Ok(v),_=>
Err(format!("{} requires a number",n))}}
fn next_random(s:&mut u64)->u64{*s=s.wrapping_mul(6364136223846793005).wrapping_add(1);*s}

fn math_call(name:&str,args:Vec<Value>,rng:&mut u64)->Result<Value,String>{
 let n=name.to_ascii_uppercase();
 match n.as_str(){
  "RANDOM_INT"=>match args.as_slice(){[Value::Number(a),Value::Number(b)] if a.fract()==0.0&&b.fract()==0.0&&a<=b=>{let span=(*b as i64-*a as i64+1)as u64;Ok(Value::Number(*a+(next_random(rng)%span)as f64))},_=>Err("RANDOM_INT expects integer min and max".into())},
  "LENGTH"=>match args.as_slice(){[Value::String(v)]=>Ok(Value::Number(v.chars().count()as f64)),[Value::List(v)]=>Ok(Value::Number(v.len()as f64)),_=>
Err("LENGTH expects a string or list".into())},
  "UPPER"=>string_one(args,"UPPER",|v|v.to_uppercase()),"LOWER"=>string_one(args,"LOWER",|v|v.to_lowercase()),"TRIM"=>string_one(args,"TRIM",|v|v.trim().to_string()),
  "TO_NUMBER"=>match args.as_slice(){[Value::Number(v)]=>Ok(Value::Number(*v)),[Value::String(v)]=>v.trim().parse().map(Value::Number).map_err(|_|"TO_NUMBER could not convert the string".into()),_=>
Err("TO_NUMBER expects a number or numeric string".into())},
  "TO_STRING"=>match args.as_slice(){[v]=>Ok(Value::String(v.to_string())),_=>
Err("TO_STRING expects 1 argument".into())},
  "TO_BOOL"=>match args.as_slice(){[Value::Boolean(v)]=>Ok(Value::Boolean(*v)),[Value::Number(v)]=>Ok(Value::Boolean(*v!=0.0)),[Value::String(v)]=>match v.trim().to_ascii_lowercase().as_str(){"true"|"yes"|"1"=>Ok(Value::Boolean(true)),"false"|"no"|"0"=>Ok(Value::Boolean(false)),_=>
Err("TO_BOOL could not convert the string".into())},_=>
Err("TO_BOOL expects a boolean, number, or string".into())},
  "ABS"=>one_num(args,"ABS",f64::abs),"SQRT"=>one_num(args,"SQRT",f64::sqrt),"SIN"=>one_num(args,"SIN",f64::sin),"COS"=>one_num(args,"COS",f64::cos),
  "TAN"=>one_num(args,"TAN",f64::tan),"FLOOR"=>one_num(args,"FLOOR",f64::floor),"CEIL"=>one_num(args,"CEIL",f64::ceil),"ROUND"=>one_num(args,"ROUND",f64::round),
  _=>Err(format!("Web runtime does not support function '{}' yet",n))
 }
}
fn string_one(a:Vec<Value>,n:&str,f:impl FnOnce(String)->String)->Result<Value,String>{match a.as_slice(){[Value::String(v)]=>Ok(Value::String(f(v.clone()))),_=>
Err(format!("{} expects a string",n))}}
fn one_num(a:Vec<Value>,n:&str,f:fn(f64)->f64)->Result<Value,String>{match a.as_slice(){[Value::Number(v)]=>Ok(Value::Number(f(*v))),_=>
Err(format!("{} expects 1 number",n))}}

fn binary(a:Value,op:BinaryOperator,b:Value)->Result<Value,String>{
 use BinaryOperator::*;
 match op{
  Add=>match(a,b){(Value::Number(x),Value::Number(y))=>Ok(Value::Number(x+y)),(Value::String(x),Value::String(y))=>Ok(Value::String(x+&y)),(Value::String(x),y)=>Ok(Value::String(x+&y.to_string())),(x,Value::String(y))=>Ok(Value::String(x.to_string()+&y)),_=>
Err("Cannot use + with these values".into())},
  Subtract=>nums(a,b,|x,y|x-y),Multiply=>nums(a,b,|x,y|x*y),
  Divide=>{if matches!(b,Value::Number(0.0)){return Err("Cannot divide by zero".into())}nums(a,b,|x,y|x/y)},
  Modulo=>nums(a,b,|x,y|x%y),Equal=>Ok(Value::Boolean(a==b)),NotEqual=>Ok(Value::Boolean(a!=b)),
  Greater=>cmp(a,b,|x,y|x>y),GreaterEqual=>cmp(a,b,|x,y|x>=y),Less=>cmp(a,b,|x,y|x<y),LessEqual=>cmp(a,b,|x,y|x<=y),Power=>nums(a,b,|x,y|x.powf(y))
 }
}
fn nums(a:Value,b:Value,f:impl FnOnce(f64,f64)->f64)->Result<Value,String>{match(a,b){(Value::Number(x),Value::Number(y))=>Ok(Value::Number(f(x,y))),_=>
Err("This operator requires numbers".into())}}
fn cmp(a:Value,b:Value,f:impl FnOnce(f64,f64)->bool)->Result<Value,String>{match(a,b){(Value::Number(x),Value::Number(y))=>Ok(Value::Boolean(f(x,y))),_=>
Err("Comparison requires numbers".into())}}
