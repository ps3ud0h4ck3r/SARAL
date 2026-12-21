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
- `SOLVE` for linear equations
- `GRAPH` for plotting X/Y data lists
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
- `WHEN START:`
- `WHEN UPDATE:`
- `WHEN KEY PRESSED "key":`
- `WHEN entity TOUCHES entity:`
- `WHEN CLICKED:`
- `WHEN TIMER milliseconds:`
- `WHEN "event":` or `WHEN EVENT_NAME:`
- `EMIT "event"`
- `QUIZ "name":`
- `QUESTION "question"`
- `OPTIONS:`
- `ANSWER "expected answer"`
- `POINTS value`
- `TIMER milliseconds`
- `RANDOMIZE`
- `FLASHCARD "front" "back"`
- `LESSON "name":`
- `BOT "name":`
- `WHEN USER SAYS "phrase":`
- `REPLY "message"`
- `REMEMBER name = value`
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

### Phase 7, Events and interaction
- [x] `WHEN` event handlers
- [x] `START` event
- [x] `UPDATE` event loop
- [x] `KEY PRESSED` events
- [x] `TOUCHES` events
- [x] `CLICKED` events
- [x] Timer events
- [x] Custom events with `EMIT`
- [x] Source-order event priority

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


## Events

SARAL events use simple blocks:

```srl
WHEN START:
    SHOW "Game ready"

WHEN UPDATE:
    CLEAR SCREEN
    DRAW CIRCLE 30 AT 400 300
    WAIT 16

WHEN KEY PRESSED "SPACE":
    SCORE 10

WHEN hero TOUCHES star:
    SCORE 10

WHEN CLICKED:
    SHOW "Mouse clicked"

WHEN TIMER 1000:
    SHOW "One second event"

WHEN "LEVEL_UP":
    SHOW "Level up!"

EMIT "LEVEL_UP"
```

Event handlers are registered by the compiler and dispatched by the VM. `UPDATE` drives the frame loop, keyboard and mouse events are edge-triggered, collision events are checked against game entities, timers use milliseconds, and custom events are triggered with `EMIT`. Handlers are evaluated in source order, giving students a predictable event priority model.


## Educational programming

SARAL's educational features are designed to make classroom projects easy to write.

Quiz:

```srl
QUIZ "Science Challenge":
    QUESTION "Which planet is known as the Red Planet?"
    RANDOMIZE
    OPTIONS:
        "Earth"
        "Mars"
        "Jupiter"
        "Venus"
    ANSWER "Mars"
    POINTS 10
```

A quiz can contain multiple question blocks. `TIMER 30000` sets a 30-second limit for the next answer. Quiz scoring is accumulated automatically.

Flashcard:

```srl
FLASHCARD "What is 2 + 2?" "4"
```

Interactive lesson:

```srl
LESSON "Fractions":
    SHOW "A fraction represents a part of a whole."
    CALCULATE 1 + 1
```

Educational games and math challenges are built by combining these primitives with the existing `GAME`, graphics, input, random, and `CALCULATE` capabilities.

## Mathematics

Phase 10 adds a beginner-friendly mathematics library.

Advanced expressions:
```srl
CALCULATE (25 + 15) * 2
CALCULATE 2 ^ 8
```

Scientific functions:
```srl
CALCULATE SQRT(144)
CALCULATE SIN(PI() / 2)
CALCULATE LOG(100, 10)
CALCULATE DEGREES(PI())
```

Statistics:
```srl
SET marks = [78, 85, 91, 67, 88]
SHOW MEAN(marks)
SHOW MEDIAN(marks)
SHOW MODE(marks)
SHOW MIN(marks)
SHOW MAX(marks)
SHOW RANGE(marks)
SHOW SUM(marks)
```

Geometry:
```srl
SHOW AREA_CIRCLE(7)
SHOW AREA_RECTANGLE(10, 5)
SHOW DISTANCE(0, 0, 3, 4)
SHOW PYTHAGORAS(3, 4)
```

Linear equations:
```srl
SOLVE 3 * x + 2 = x + 10
SHOW x
```

Graphs use two equal-length data lists:
```srl
GRAPH [0, 1, 2, 3, 4] TO [0, 1, 4, 9]
```

Supported math utilities include `PI`, `SQRT`, `ABS`, `SIN`, `COS`, `TAN`, `ASIN`, `ACOS`, `ATAN`, `LN`, `LOG10`, `LOG`, `EXP`, `FLOOR`, `CEIL`, `ROUND`, `POW`, `SUM`, `MEAN`, `MEDIAN`, `MODE`, `MIN`, `MAX`, `RANGE`, `COUNT`, `AREA_CIRCLE`, `CIRCUMFERENCE_CIRCLE`, `AREA_RECTANGLE`, `PERIMETER_RECTANGLE`, `DISTANCE`, `PYTHAGORAS`, `DEGREES`, and `RADIANS`.

## Bots and AI-like programming

SARAL bots are intentionally rule-based and beginner-friendly. They do not require an AI service or an internet connection.

```srl
BOT "Study Buddy":
    WHEN USER SAYS "hello":
        REPLY "Hello! How can I help?"

    WHEN USER SAYS "math":
        REPLY "I can help with a math problem."

    WHEN USER SAYS "remember":
        REMEMBER student = ANSWER
        REPLY "Got it, I will remember that."
```

The bot runtime performs simple intent matching by checking the user's message against phrases declared with `WHEN USER SAYS`. Matching is case-insensitive and supports phrases contained inside a longer message.

Multiple matching handlers can be defined. SARAL selects among matching handlers, allowing simple response variation. A handler can contain normal SARAL conditions, calculations, functions, and other statements.

`REMEMBER` stores information in the normal SARAL variable environment, so bot memory can be reused by later handlers.

The bot loop is interactive at the terminal. Type `exit` to stop it.


## Phase 10, Mathematics

- [x] CALCULATE
- [x] SOLVE
- [x] Advanced mathematical expressions
- [x] Variables in linear equations
- [x] Geometry utilities
- [x] Statistics
- [x] Graph plotting
- [x] Scientific functions
- [x] Math utilities

## Phase 11, Standard Library

Phase 11 adds a reusable standard library while keeping SARAL's beginner-friendly function-call syntax.

### String utilities

```srl
SHOW LENGTH("SARAL")
SHOW UPPER("saral")
SHOW LOWER("SARAL")
SHOW TRIM("  hello  ")
SHOW CONTAINS("hello saral", "saral")
SHOW REPLACE("hello", "hello", "SARAL")
SHOW SUBSTRING("SARAL", 0, 3)
SHOW SPLIT("red,green,blue", ",")
SHOW JOIN(["red", "green", "blue"], "-")
```

### List utilities

List helpers return a new list, so students can write:

```srl
SET marks = [78, 55, 91, 84]
SHOW SORT(marks)
SHOW REVERSE(marks)
SHOW ADD(marks, 100)
SHOW REMOVE(marks, 1)
SHOW CONTAINS(marks, 91)
SHOW LENGTH(marks)
```

### Random utilities

```srl
SHOW RANDOM_INT(1, 100)
SHOW CHOICE(["Rock", "Paper", "Scissors"])
SHOW RANDOM_ITEM(["A", "B", "C"])
SHOW SHUFFLE([1, 2, 3, 4, 5])
```

`RANDOM_INT` is inclusive at both ends.

### Time and date

```srl
SHOW TIME()
SHOW DATE()
SHOW NOW()
SHOW YEAR()
SHOW MONTH()
SHOW DAY()
```

### File operations

```srl
WRITE_FILE("notes.txt", "Hello from SARAL")
APPEND_FILE("notes.txt", " More text.")
SHOW FILE_EXISTS("notes.txt")
SHOW READ_FILE("notes.txt")
```

### Data utilities

```srl
SHOW TO_NUMBER("42.5")
SHOW TO_STRING(42)
SHOW TO_BOOL("true")
SHOW TYPE_OF([1, 2, 3])
```

### JSON

SARAL supports simple JSON conversion and dot-separated object lookup:

```srl
SET data = JSON_PARSE("{\"name\":\"Riya\",\"class\":7}")
SHOW JSON_STRINGIFY(data)
SHOW JSON_GET("{\"student\":{\"name\":\"Riya\"}}", "student.name")
```

### Basic networking

For simple connected projects:

```srl
SHOW HTTP_GET("https://example.com")
SHOW HTTP_POST("https://example.com/api", "{\"hello\":\"saral\"}")
```

Networking is synchronous and intended for simple educational examples. Programs need an internet connection for these functions.

### Phase 11 checklist

- [x] String utilities
- [x] List utilities
- [x] Math library
- [x] Random library
- [x] Time and date
- [x] File operations
- [x] Data utilities
- [x] JSON support
- [x] Basic networking

## Phase 12, Developer Experience

Phase 12 makes SARAL easier to learn, debug, and teach.

### Error codes and locations

Diagnostics now include a stable error code, line, column, source line, and caret location.

### Warnings

SARAL can report beginner-friendly warnings before execution, such as suspicious `WAIT 0` loops and unusually long `SHOW` statements.

### Debug tracing

Run a program with:

```bash
saral run examples/core.srl --trace
```

The VM prints the current bytecode instruction and visible variables before each instruction.

### Variable inspector

```bash
saral run examples/core.srl --inspect
```

The VM prints the final variable state after execution.

### Breakpoints

Break at a bytecode instruction number:

```bash
saral run examples/core.srl --breakpoint 12
```

SARAL pauses before that instruction and waits for ENTER.

Tracing, inspection, and breakpoints are intentionally simple in Phase 12. SARAL Studio will later provide source-level breakpoints, step controls, and a graphical variable inspector.

### Phase 12 checklist

- [x] Improved diagnostics
- [x] Error codes
- [x] Line and column locations
- [x] Warnings
- [x] Debug mode
- [x] Variable inspector
- [x] Execution tracing
- [x] Bytecode breakpoints
- [ ] Source-level breakpoints
- [ ] Step-by-step execution in SARAL Studio
