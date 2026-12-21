# SARAL

**SARAL** is a beginner-first programming language designed to make programming feel simple.

Source files use the **`.srl`** extension.

## Vision

SARAL is designed for students in Classes 6 to 8, while still being capable of building real projects such as calculators, quizzes, animations, games, bots, and educational applications.

The long-term architecture is:

```text
.srl source
   |
 Lexer
   |
 Parser
   |
 AST
   |
 SARAL IR
   |
 SARAL IR
   |
 Bytecode / VM
   |
 Live Runtime / Native Compiler
   |
 Preview / .exe
```

The same SARAL program should ultimately power both the live preview in SARAL Studio and standalone Windows executables.

## Current language features

SARAL v0.1 supports:

- `SHOW`
- `SET`
- `ASK`
- `ANSWER`
- `CALCULATE`
- `IF / ELSE`
- `REPEAT n TIMES`\n- `DRAW CIRCLE radius AT x y`\n- `DRAW RECTANGLE width height AT x y`
- `CLEAR SCREEN`
- `WAIT milliseconds`
- `KEY PRESSED "key"`
- `GAME "name"`
- `PLAYER name`
- `OBJECT name`
- `POSITION name AT x y`
- `MOVE name TO x y`
- `SPRITE name "path/to/image.png"`
- `BACKGROUND "path/to/image.png"`
- `SOUND "path/to/sound.wav"`
- `MUSIC "path/to/music.ogg"`
- `STOP MUSIC`
- `SCENE name:`
- numbers, strings, and booleans
- arithmetic and comparison operators
- variables
- Python-like indentation for blocks
- `#` comments
- typed equality

Example:

```srl
SHOW "Hello, SARAL!"

SET marks = 87

IF marks >= 75:
    SHOW "Very Good"
ELSE:
    SHOW "Keep Practicing"

REPEAT 3 TIMES:
    SHOW "Learning SARAL"

CALCULATE 25 + 15 * 2
```

Input:

```srl
ASK "What is your name? "
SET name = ANSWER
SHOW "Hello, " + name
```

## Run

Install Rust, then run:

```bash
cargo run -- run examples/hello.srl
cargo run -- run examples/core.srl
```

Build the CLI:

```bash
cargo build --release
```

## Roadmap

### Phase 1, Core language
- [x] Lexer
- [x] Parser
- [x] AST
- [x] Interpreter
- [x] Variables
- [x] Conditions
- [x] Arithmetic
- [x] Input
- [x] Repeat loops
- [x] Indentation-based blocks
- [x] Comments
- [x] Functions
- [x] Lists
- [x] Better diagnostics
- [ ] Automated test suite

### Phase 2, SARAL runtime
- [x] SARAL IR
- [x] Bytecode / VM
- [ ] Debugger
- [ ] Live execution API
- [ ] Hot reload

### Phase 3, Creative programming
- [x] Graphics
- [x] Drawing
- [x] Animation
- [x] Keyboard input
- [x] Game primitives
- [ ] Quizzes
- [ ] Bot primitives

### Phase 4, SARAL Studio
- [ ] Code editor
- [ ] Live runtime preview
- [ ] Console
- [ ] Variables panel
- [ ] Error panel
- [ ] Debugger
- [ ] Build EXE button

### Phase 6, Game assets
- [x] Sprite asset loading
- [x] PNG / JPEG / BMP / WebP image decoding
- [x] Sprite rendering
- [x] Background images
- [x] Sound asset references
- [x] Music asset references
- [x] Scene blocks
- [x] Asset pipeline through AST, IR, bytecode, and VM

### Phase 5, Native compilation
- [ ] Shared SARAL IR
- [ ] Native Windows executable output
- [ ] Bundled runtime
- [ ] Linux support
- [ ] Web target

## Philosophy

**SARAL should make the first programming experience feel obvious.**

Students should spend their time thinking about what they want to build, not fighting punctuation and boilerplate.

## License

MIT
