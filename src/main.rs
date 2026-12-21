mod ast;
mod interpreter;
mod lexer;
mod parser;

#[cfg(test)]
mod tests;

use std::{env, fs, process};

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 3 || args[1] != "run" {
        eprintln!("SARAL 0.1.0");
        eprintln!("Usage: saral run <file.srl>");
        process::exit(1);
    }

    let source = match fs::read_to_string(&args[2]) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("Could not read {}: {}", args[2], error);
            process::exit(1);
        }
    };

    let tokens = lexer::lex(&source);
    let program = match parser::parse(&tokens) {
        Ok(program) => program,
        Err(error) => {
            eprintln!("Parse error: {}", error);
            process::exit(1);
        }
    };

    if let Err(error) = interpreter::run(&program) {
        eprintln!("Runtime error: {}", error);
        process::exit(1);
    }
}
