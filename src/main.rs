mod ast;
mod bytecode;
mod diagnostics;\nmod debugger;
mod graphics;
mod ir;
mod lexer;
mod lower;
mod parser;
mod stdlib;
mod vm;

#[cfg(test)]
mod tests;

use std::{env, fs, process};

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 3 {
        print_usage();
        process::exit(1);
    }

    let source = match fs::read_to_string(&args[2]) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("Could not read {}: {}", args[2], error);
            process::exit(1);
        }
    };

    if let Err(error) = diagnostics::validate(&source) {
        eprintln!("{}", error);
        process::exit(1);
    }

    for warning in diagnostics::warnings(&source) {\n        eprintln!("{}", warning);\n    }\n\n    let tokens = lexer::lex(&source);
    let program = match parser::parse(&tokens) {
        Ok(program) => program,
        Err(error) => {
            eprintln!("Parse error: {}", error);
            process::exit(1);
        }
    };

    match args[1].as_str() {
        "run" => {
            let ir = lower::lower(&program);
            let bytecode = match bytecode::compile(&ir) {
                Ok(bytecode) => bytecode,
                Err(error) => {
                    eprintln!("Bytecode error: {}", error);
                    process::exit(1);
                }
            };
            let mut options = debugger::DebugOptions::default();\n            let mut i = 3;\n            while i < args.len() {\n                match args[i].as_str() {\n                    "--debug" | "--trace" => options.trace = true,\n                    "--inspect" => options.inspect = true,\n                    "--breakpoint" => {\n                        i += 1;\n                        if i >= args.len() { eprintln!("Missing breakpoint instruction number."); process::exit(1); }\n                        options.breakpoint = match args[i].parse::<usize>() { Ok(v) => Some(v), Err(_) => { eprintln!("Breakpoint must be a bytecode instruction number."); process::exit(1); } };\n                    }\n                    _ => { eprintln!("Unknown run option: {}", args[i]); process::exit(1); }\n                }\n                i += 1;\n            }\n            if let Err(error) = vm::run_with_options(&bytecode, options) {
                eprintln!("Runtime error: {}", error);
                process::exit(1);
            }
        }
        "ir" => {
            let ir = lower::lower(&program);
            for (index, instruction) in ir.instructions.iter().enumerate() {
                println!("{:04}  {}", index, instruction);
            }
        }
        "bytecode" => {
            let ir = lower::lower(&program);
            let bytecode = match bytecode::compile(&ir) {
                Ok(bytecode) => bytecode,
                Err(error) => {
                    eprintln!("Bytecode error: {}", error);
                    process::exit(1);
                }
            };
            for (index, instruction) in bytecode.instructions.iter().enumerate() {
                println!("{:04}  {}", index, instruction);
            }
        }
        _ => {
            print_usage();
            process::exit(1);
        }
    }
}

fn print_usage() {
    eprintln!("SARAL 0.2.0");
    eprintln!("Usage:");
    eprintln!("  saral run <file.srl>    Run a SARAL program\n  saral run <file.srl> --trace --inspect\n  saral run <file.srl> --breakpoint 12");
    eprintln!(
        "  saral ir <file.srl>     Show SARAL IR
  saral bytecode <file.srl> Show compiled bytecode"
    );
}
