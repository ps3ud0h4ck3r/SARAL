mod ast;
mod bytecode;
mod diagnostics;
mod debugger;
mod graphics;
mod ir;
mod lexer;
mod lower;
mod parser;
mod runtime;
mod input;
mod stdlib;
mod vm;

#[cfg(test)]
mod tests;

use std::{env, fs, path::Path, process};

const VERSION: &str = "1.0.0";

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    if args.is_empty() {
        print_help();
        process::exit(1);
    }

    if matches!(args[0].as_str(), "--help" | "-h" | "help") {
        print_help();
        return;
    }

    if matches!(args[0].as_str(), "--version" | "-V" | "version") {
        println!("SARAL {}", VERSION);
        return;
    }

    let command = args[0].as_str();
    let source_commands = ["run", "check", "build", "debug", "ir", "bytecode"];
    if !source_commands.contains(&command) {
        eprintln!("Unknown command '{}'.", command);
        eprintln!("Run 'saral help' to see available commands.");
        process::exit(1);
    }

    if args.len() < 2 {
        eprintln!("Missing SARAL source file.");
        eprintln!("Usage: saral {} <file.srl>", command);
        process::exit(1);
    }

    let path = &args[1];
    validate_source_path(path);

    let source = match fs::read_to_string(path) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("Could not read {}: {}", path, error);
            process::exit(1);
        }
    };

    if let Err(error) = diagnostics::validate(&source) {
        eprintln!("{}", error);
        process::exit(1);
    }

    for warning in diagnostics::warnings(&source) {
        eprintln!("{}", warning);
    }

    let tokens = lexer::lex(&source);
    let program = match parser::parse(&tokens) {
        Ok(program) => program,
        Err(error) => {
            eprintln!("Parse error: {}", error);
            process::exit(1);
        }
    };

    match command {
        "check" => {
            println!("OK {}", path);
        }
        "build" => {
            let ir = lower::lower(&program);
            if let Err(error) = bytecode::compile(&ir) {
                eprintln!("Bytecode error: {}", error);
                process::exit(1);
            }
            println!("Build succeeded: {}", path);
        }
        "run" | "debug" => {
            let ir = lower::lower(&program);
            let bytecode = match bytecode::compile(&ir) {
                Ok(bytecode) => bytecode,
                Err(error) => {
                    eprintln!("Bytecode error: {}", error);
                    process::exit(1);
                }
            };

            let mut options = debugger::DebugOptions::default();
            let mut i = 2;
            if command == "debug" {
                options.trace = true;
            }

            while i < args.len() {
                match args[i].as_str() {
                    "--debug" | "--trace" => options.trace = true,
                    "--inspect" => options.inspect = true,
                    "--breakpoint" => {
                        i += 1;
                        if i >= args.len() {
                            eprintln!("Missing breakpoint instruction number.");
                            process::exit(1);
                        }
                        options.breakpoint = match args[i].parse::<usize>() {
                            Ok(value) => Some(value),
                            Err(_) => {
                                eprintln!("Breakpoint must be a bytecode instruction number.");
                                process::exit(1);
                            }
                        };
                    }
                    _ => {
                        eprintln!("Unknown {} option: {}", command, args[i]);
                        process::exit(1);
                    }
                }
                i += 1;
            }

            if let Err(error) = vm::run_with_options(&bytecode, options) {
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
        _ => unreachable!(),
    }
}

fn validate_source_path(path: &str) {
    let path_ref = Path::new(path);
    if path_ref.extension().and_then(|ext| ext.to_str()) != Some("srl") {
        eprintln!("SARAL source files must use the .srl extension.");
        eprintln!("Received: {}", path);
        process::exit(1);
    }
}

fn print_help() {
    eprintln!("SARAL {}", VERSION);
    eprintln!();
    eprintln!("Usage:");
    eprintln!("  saral run <file.srl>              Run a SARAL program");
    eprintln!("  saral check <file.srl>            Validate and parse a program");
    eprintln!("  saral build <file.srl>            Compile a program to SARAL bytecode");
    eprintln!("  saral debug <file.srl>            Run with instruction tracing");
    eprintln!("  saral ir <file.srl>               Show SARAL IR");
    eprintln!("  saral bytecode <file.srl>         Show compiled bytecode");
    eprintln!();
    eprintln!("Run options:");
    eprintln!("  --trace                            Trace bytecode execution");
    eprintln!("  --inspect                          Show runtime variables");
    eprintln!("  --breakpoint <number>              Pause at a bytecode instruction");
    eprintln!();
    eprintln!("Other:");
    eprintln!("  saral --version                   Show SARAL version");
    eprintln!("  saral --help                      Show this help");
}

mod game2d;
mod media;
mod os_integration;
