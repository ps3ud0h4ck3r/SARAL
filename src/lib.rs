pub mod ast;
pub mod bytecode;
pub mod diagnostics;
pub mod ir;
pub mod lexer;
pub mod lower;
pub mod parser;

#[cfg(not(target_arch = "wasm32"))]
pub mod debugger;
#[cfg(not(target_arch = "wasm32"))]
pub mod graphics;
#[cfg(not(target_arch = "wasm32"))]
pub mod input;
#[cfg(not(target_arch = "wasm32"))]
pub mod runtime;
#[cfg(not(target_arch = "wasm32"))]
pub mod stdlib;
#[cfg(not(target_arch = "wasm32"))]
pub mod vm;
#[cfg(not(target_arch = "wasm32"))]
pub mod game2d;
#[cfg(not(target_arch = "wasm32"))]
pub mod media;
#[cfg(not(target_arch = "wasm32"))]
pub mod os_integration;

#[cfg(target_arch = "wasm32")]
pub mod wasm;

pub const VERSION: &str = "1.0.0";
