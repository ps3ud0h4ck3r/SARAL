# SARAL

SARAL is a beginner-first programming language designed to make real programming feel simple.

The goal is to give students a language that is approachable like SQL while still being powerful enough to create games, bots, quizzes, mathematical projects, animations, calculators, and interactive applications.

Source files use the .srl extension.

## Vision

.srl -> Lexer -> Parser -> AST -> SARAL IR -> Live Runtime / Native Compiler -> Preview / .exe

The same SARAL program should ultimately power both the live preview in SARAL Studio and standalone Windows executables.

## Current status

SARAL 0.1 contains the first compiler foundation:

- Lexer
- Parser
- AST
- Interpreter
- SHOW
- SET
- IF / ELSE
- Arithmetic
- Comparisons
- Strings
- Numbers
- Booleans

## Run

Install Rust, then run:

    cargo run -- run examples/hello.srl

Expected output:

    Hello, SARAL!
    Welcome, Student

## Roadmap

Phase 1:
- Lexer
- Parser
- AST
- Interpreter
- Variables
- Conditions
- ASK / input
- REPEAT
- CALCULATE
- Better diagnostics

Phase 2:
- Functions
- Lists
- Better type system
- SARAL IR
- Bytecode runtime

Phase 3:
- Live runtime
- Graphics
- Games
- Animation
- Bots
- Quizzes

Phase 4:
- SARAL Studio
- Hot reload
- Debugger
- Native Windows .exe builds

## License

MIT
