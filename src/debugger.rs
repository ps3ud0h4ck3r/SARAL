use std::collections::HashMap;
use crate::bytecode::InstructionCode;
use crate::ir::Value;

#[derive(Debug, Clone, Copy, Default)]
pub struct DebugOptions {
    pub trace: bool,
    pub inspect: bool,
    pub breakpoint: Option<usize>,
}

pub fn trace(pc: usize, instruction: &InstructionCode, variables: &HashMap<String, Value>) {
    println!("[TRACE] pc={:04}  {}  vars={:?}", pc, instruction, variables);
}

pub fn breakpoint(pc: usize, instruction: &InstructionCode) {
    println!("[BREAKPOINT] pc={:04}  {}", pc, instruction);
    println!("Press ENTER to continue...");
    let mut input = String::new();
    let _ = std::io::stdin().read_line(&mut input);
}

pub fn inspect(variables: &HashMap<String, Value>) {
    println!("\n=== Variables ===");
    if variables.is_empty() { println!("(none)"); return; }
    let mut names: Vec<_> = variables.keys().collect();
    names.sort();
    for name in names {
        if let Some(value) = variables.get(name) { println!("{} = {}", name, value); }
    }
}
