use std::collections::HashMap;
use std::io::{self, Write};
use std::time::{Duration, Instant};

use crate::ast::BinaryOperator;
use crate::bytecode::{EventKindCode, InstructionCode, Program};
use crate::ir::Value;

pub fn run(program: &Program) -> Result<(), String> {
    let mut vm = Vm {
        variables: HashMap::new(),
        temporaries: HashMap::new(),
        call_stack: Vec::new(),
        entities: HashMap::new(),
        game_name: None,
        score: 0.0,
        lives: 0.0,
        initial_lives: 0.0,
        initial_positions: HashMap::new(),
        game_over: false,
        rng_state: 0x9E3779B97F4A7C15,
        quiz_score: 0.0,
        quiz_correct: false,
        quiz_deadline: None,
        quiz_randomize: false,
        bot_active: false,
    };
    vm.execute(program)
}

#[derive(Debug, Clone, Copy)]
struct Entity {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    kind: EntityKind,
    bounds: Option<(f64, f64, f64, f64)>,
}

#[derive(Debug, Clone, Copy)]
enum EntityKind {
    Player,
    Object,
}

struct CallFrame {
    return_pc: usize,
    bindings: Vec<(String, Option<Value>)>,
}

struct Vm {
    variables: HashMap<String, Value>,
    temporaries: HashMap<usize, Value>,
    call_stack: Vec<CallFrame>,
    entities: HashMap<String, Entity>,
    game_name: Option<String>,
    score: f64,
    lives: f64,
    initial_lives: f64,
    initial_positions: HashMap<String, (f64, f64)>,
    game_over: bool,
    rng_state: u64,
    quiz_score: f64,
    quiz_correct: bool,
    quiz_deadline: Option<Instant>,
    quiz_randomize: bool,
    bot_active: bool,
}

impl Vm {
    fn execute(&mut self, program: &Program) -> Result<(), String> {
        let mut pc = 0usize;
        let mut graphics: Option<crate::graphics::Runtime> = None;
        let mut event_stack: Vec<usize> = Vec::new();
        let handlers = collect_event_handlers(program);
        let start_handler = handlers.iter().find(|(_, kind, _)| matches!(kind, EventKindCode::Start)).map(|(_, _, target)| *target);
        let recurring_events = handlers.iter().any(|(_, kind, _)| !matches!(kind, EventKindCode::Start | EventKindCode::Custom(_)));
        let mut start_fired = false;
        let mut timers: HashMap<usize, Instant> = HashMap::new();
        let bot_handlers = collect_bot_handlers(program);
        let mut bot_started = false;

        loop {
            if pc >= program.instructions.len() {
                if self.game_over {
                    break;
                }
                if !start_fired {
                    start_fired = true;
                    if let Some(target) = start_handler {
                        event_stack.push(program.instructions.len());
                        pc = target;
                        continue;
                    }
                }
                if !recurring_events && !bot_handlers.is_empty() {
                    if !bot_started {
                        bot_started = true;
                        self.bot_active = true;
                        println!("\nBot is ready. Type 'exit' to stop.");
                    }
                    print!("You: ");
                    io::stdout().flush().map_err(|e| format!("Could not flush output: {}", e))?;
                    let mut input = String::new();
                    io::stdin().read_line(&mut input).map_err(|e| format!("Could not read input: {}", e))?;
                    let input = input.trim().to_string();
                    self.variables.insert("ANSWER".into(), Value::String(input.clone()));
                    if input.eq_ignore_ascii_case("exit") {
                        break;
                    }
                    let mut matches = Vec::new();
                    for (_, phrase, target) in &bot_handlers {
                        let phrase = match self.resolve(phrase)? {
                            Value::String(v) => v,
                            _ => continue,
                        };
                        if bot_match(&input, &phrase) {
                            matches.push(*target);
                        }
                    }
                    if !matches.is_empty() {
                        self.rng_state = self.rng_state.wrapping_mul(6364136223846793005).wrapping_add(1);
                        let target = matches[(self.rng_state as usize) % matches.len()];
                        event_stack.push(program.instructions.len());
                        pc = target;
                        continue;
                    }
                    println!("Bot: I don't understand that yet.");
                    continue;
                }
                if !recurring_events {
                    break;
                }

                if graphics.is_none() {
                    graphics = Some(crate::graphics::Runtime::new()?);
                }
                graphics.as_mut().unwrap().poll()?;

                let mut fired: Option<usize> = None;
                for (id, kind, target) in &handlers {
                    let matches = match kind {
                        EventKindCode::Start | EventKindCode::Custom(_) => false,
                        EventKindCode::Update => true,
                        EventKindCode::KeyPressed(key) => {
                            let key = match self.resolve(key)? {
                                Value::String(v) => v,
                                _ => return Err("KEY PRESSED event requires a key name string".into()),
                            };
                            graphics.as_mut().unwrap().key_just_pressed(&key)?
                        }
                        EventKindCode::Touches { left, right } => self.touches(left, right)?,
                        EventKindCode::Clicked => graphics.as_ref().unwrap().mouse_clicked(),
                        EventKindCode::Timer(interval) => {
                            let interval = number(self.resolve(interval)?, "TIMER")?;
                            if interval < 0.0 {
                                return Err("TIMER interval cannot be negative".into());
                            }
                            let entry = timers.entry(*id).or_insert_with(Instant::now);
                            if entry.elapsed() >= Duration::from_millis(interval as u64) {
                                *entry = Instant::now();
                                true
                            } else {
                                false
                            }
                        }
                    };
                    if matches {
                        fired = Some(*target);
                        break;
                    }
                }

                self.tick_physics();
                if let Some(target) = fired {
                    event_stack.push(program.instructions.len());
                    pc = target;
                    continue;
                }
                std::thread::sleep(Duration::from_millis(16));
                continue;
            }

            match &program.instructions[pc] {
                InstructionCode::Load { destination, value } => {
                    let value = self.resolve(value)?;
                    self.temporaries.insert(*destination, value);
                    pc += 1;
                }
                InstructionCode::Store { name, value } => {
                    let value = self.resolve(value)?;
                    self.variables.insert(name.clone(), value);
                    pc += 1;
                }
                InstructionCode::MathCall { destination, name, arguments } => {
                    let values = arguments.iter().map(|a| self.resolve(a)).collect::<Result<Vec<_>, _>>()?;
                    let value = math_call(name, values)?;
                    self.temporaries.insert(*destination, value);
                    pc += 1;
                }
                InstructionCode::Solve { variable, a, b, c, d } => {
                    let denominator = a - c;
                    if denominator.abs() < 1e-12 {
                        if (b - d).abs() < 1e-12 {
                            return Err("SOLVE has infinitely many solutions".into());
                        }
                        return Err("SOLVE has no solution".into());
                    }
                    let answer = (d - b) / denominator;
                    self.variables.insert(variable.clone(), Value::Number(answer));
                    println!("{} = {}", variable, answer);
                    pc += 1;
                }
                InstructionCode::Graph { x, y } => {
                    let xs = match self.resolve(x)? { Value::List(v) => v, _ => return Err("GRAPH X values must be a list".into()) };
                    let ys = match self.resolve(y)? { Value::List(v) => v, _ => return Err("GRAPH Y values must be a list".into()) };
                    if xs.len() != ys.len() {
                        return Err("GRAPH requires X and Y lists of equal length".into());
                    }
                    if xs.is_empty() {
                        pc += 1;
                        continue;
                    }
                    let xs: Vec<f64> = xs.into_iter().map(|v| number(v, "GRAPH X") ).collect::<Result<_,_>>()?;
                    let ys: Vec<f64> = ys.into_iter().map(|v| number(v, "GRAPH Y") ).collect::<Result<_,_>>()?;
                    let min_x = xs.iter().copied().fold(f64::INFINITY, f64::min);
                    let max_x = xs.iter().copied().fold(f64::NEG_INFINITY, f64::max);
                    let min_y = ys.iter().copied().fold(f64::INFINITY, f64::min);
                    let max_y = ys.iter().copied().fold(f64::NEG_INFINITY, f64::max);
                    let sx = if (max_x-min_x).abs() < 1e-12 { 1.0 } else { 700.0/(max_x-min_x) };
                    let sy = if (max_y-min_y).abs() < 1e-12 { 1.0 } else { 500.0/(max_y-min_y) };
                    if graphics.is_none() { graphics = Some(crate::graphics::Runtime::new()?); }
                    for (xv, yv) in xs.iter().zip(ys.iter()) {
                        let px = ((xv-min_x)*sx + 50.0).clamp(0.0, 799.0) as usize;
                        let py = (550.0 - (yv-min_y)*sy).clamp(0.0, 599.0) as usize;
                        graphics.as_mut().unwrap().draw(crate::graphics::Command::Circle { radius: 3, x: px, y: py });
                    }
                    graphics.as_mut().unwrap().present()?;
                    pc += 1;
                }
                InstructionCode::Binary {
                    destination,
                    left,
                    operator,
                    right,
                } => {
                    let value = binary(self.resolve(left)?, *operator, self.resolve(right)?)?;
                    self.temporaries.insert(*destination, value);
                    pc += 1;
                }
                InstructionCode::KeyPressed { destination, key } => {
                    let key_name = match self.resolve(key)? {
                        Value::String(value) => value,
                        _ => return Err("KEY PRESSED requires a key name string".into()),
                    };
                    if graphics.is_none() {
                        graphics = Some(crate::graphics::Runtime::new()?);
                    }
                    let pressed = graphics.as_mut().unwrap().key_pressed(&key_name)?;
                    self.temporaries
                        .insert(*destination, Value::Boolean(pressed));
                    pc += 1;
                }
                InstructionCode::MakeList { destination, items } => {
                    let values = items
                        .iter()
                        .map(|item| self.resolve(item))
                        .collect::<Result<Vec<_>, _>>()?;
                    self.temporaries.insert(*destination, Value::List(values));
                    pc += 1;
                }
                InstructionCode::Index {
                    destination,
                    collection,
                    index,
                } => {
                    let collection = self.resolve(collection)?;
                    let index = self.resolve(index)?;
                    let value = match (collection, index) {
                        (Value::List(values), Value::Number(index))
                            if index.fract() == 0.0 && index >= 0.0 =>
                        {
                            values
                                .get(index as usize)
                                .cloned()
                                .ok_or_else(|| "List index out of bounds".to_string())?
                        }
                        (Value::List(_), Value::Number(_)) => {
                            return Err("List index must be a non-negative integer".into());
                        }
                        (Value::List(_), _) => return Err("List index must be a number".into()),
                        _ => return Err("Only lists can be indexed".into()),
                    };
                    self.temporaries.insert(*destination, value);
                    pc += 1;
                }
                InstructionCode::Length {
                    destination,
                    collection,
                } => {
                    let value = match self.resolve(collection)? {
                        Value::List(values) => Value::Number(values.len() as f64),
                        _ => return Err("LENGTH requires a list".into()),
                    };
                    self.temporaries.insert(*destination, value);
                    pc += 1;
                }
                InstructionCode::Print(value) => {
                    println!("{}", self.resolve(value)?);
                    pc += 1;
                }
                InstructionCode::Input { prompt, target } => {
                    print!("{}", self.resolve(prompt)?);
                    io::stdout()
                        .flush()
                        .map_err(|e| format!("Could not flush output: {}", e))?;

                    let mut input = String::new();
                    io::stdin()
                        .read_line(&mut input)
                        .map_err(|e| format!("Could not read input: {}", e))?;

                    self.variables
                        .insert(target.clone(), Value::String(input.trim_end().to_string()));
                    pc += 1;
                }
                InstructionCode::Jump { target } => {
                    pc = *target;
                }
                InstructionCode::Call {
                    target,
                    arguments,
                    parameters,
                } => {
                    let values: Vec<Value> = arguments
                        .iter()
                        .map(|argument| self.resolve(argument))
                        .collect::<Result<_, _>>()?;
                    let mut bindings = Vec::with_capacity(parameters.len());
                    for (name, value) in parameters.iter().zip(values) {
                        let previous = self.variables.insert(name.clone(), value);
                        bindings.push((name.clone(), previous));
                    }
                    self.call_stack.push(CallFrame {
                        return_pc: pc + 1,
                        bindings,
                    });
                    pc = *target;
                }
                InstructionCode::EventHandler { .. } => { pc += 1; }
                InstructionCode::UserSaysHandler { .. } => {
                    let mut cursor = pc + 1;
                    while cursor < program.instructions.len() {
                        if matches!(program.instructions[cursor], InstructionCode::EventReturn) {
                            pc = cursor + 1;
                            break;
                        }
                        cursor += 1;
                    }
                    if cursor >= program.instructions.len() {
                        return Err("Bot handler is missing EVENT RETURN".into());
                    }
                }
                InstructionCode::BotStart { name } => {
                    let name = match self.resolve(name)? {
                        Value::String(v) => v,
                        _ => return Err("BOT name must be a string".into()),
                    };
                    println!("\n=== Bot: {} ===", name);
                    self.bot_active = true;
                    pc += 1;
                }
                InstructionCode::Reply(value) => {
                    println!("Bot: {}", self.resolve(value)?);
                    pc += 1;
                }
                InstructionCode::Remember { name, value } => {
                    let value = self.resolve(value)?;
                    self.variables.insert(name.clone(), value);
                    pc += 1;
                }
                InstructionCode::Emit(value) => {
                    let name = match self.resolve(value)? {
                        Value::String(v) => v,
                        _ => return Err("EMIT requires an event name string".into()),
                    };
                    if let Some((_, _, target)) = handlers.iter().find(|(_, kind, _)| matches!(kind, EventKindCode::Custom(event) if event.eq_ignore_ascii_case(&name))) {
                        event_stack.push(pc + 1);
                        pc = *target;
                    } else {
                        pc += 1;
                    }
                }
                InstructionCode::EventReturn => {
                    pc = event_stack.pop().ok_or_else(|| "EVENT RETURN used outside an event handler".to_string())?;
                }
                InstructionCode::QuizStart { name } => {
                    let name = match self.resolve(name)? {
                        Value::String(v) => v,
                        _ => return Err("QUIZ name must be a string".into()),
                    };
                    println!("\n=== {} ===", name);
                    self.quiz_score = 0.0;
                    self.quiz_correct = false;
                    self.quiz_deadline = None;
                    self.quiz_randomize = false;
                    pc += 1;
                }
                InstructionCode::QuizQuestion { question } => {
                    println!("\n{}", self.resolve(question)?);
                    self.quiz_correct = false;
                    pc += 1;
                }
                InstructionCode::QuizOptions { options } => {
                    let mut values = options.iter()
                        .map(|option| self.resolve(option))
                        .collect::<Result<Vec<_>, _>>()?;
                    if self.quiz_randomize {
                        for i in (1..values.len()).rev() {
                            self.rng_state = self.rng_state.wrapping_mul(6364136223846793005).wrapping_add(1);
                            let j = (self.rng_state as usize) % (i + 1);
                            values.swap(i, j);
                        }
                        self.quiz_randomize = false;
                    }
                    for (index, value) in values.iter().enumerate() {
                        println!("{}. {}", index + 1, value);
                    }
                    pc += 1;
                }
                InstructionCode::QuizAnswer { answer } => {
                    let expected = self.resolve(answer)?;
                    if let Some(deadline) = self.quiz_deadline {
                        if Instant::now() >= deadline {
                            println!("Time's up!");
                            self.quiz_correct = false;
                            self.quiz_deadline = None;
                            pc += 1;
                            continue;
                        }
                    }
                    print!("Your answer: ");
                    io::stdout().flush().map_err(|e| format!("Could not flush output: {}", e))?;
                    let mut input = String::new();
                    io::stdin().read_line(&mut input).map_err(|e| format!("Could not read input: {}", e))?;
                    let actual = input.trim();
                    let expected = expected.to_string().trim_matches('"').to_string();
                    self.quiz_correct = actual.eq_ignore_ascii_case(&expected);
                    if self.quiz_correct {
                        println!("Correct!");
                    } else {
                        println!("Not quite. Correct answer: {}", expected);
                    }
                    pc += 1;
                }
                InstructionCode::QuizScore { points } => {
                    let points = number(self.resolve(points)?, "POINTS")?;
                    if points < 0.0 {
                        return Err("POINTS cannot be negative".into());
                    }
                    if self.quiz_correct {
                        self.quiz_score += points;
                    }
                    println!("Quiz Score: {}", self.quiz_score);
                    pc += 1;
                }
                InstructionCode::QuizTimer { milliseconds } => {
                    let milliseconds = number(self.resolve(milliseconds)?, "QUIZ TIMER")?;
                    if milliseconds < 0.0 {
                        return Err("QUIZ TIMER cannot be negative".into());
                    }
                    self.quiz_deadline = Some(Instant::now() + Duration::from_millis(milliseconds as u64));
                    println!("Time limit: {} ms", milliseconds as u64);
                    pc += 1;
                }
                InstructionCode::QuizRandomize => {
                    self.quiz_randomize = true;
                    pc += 1;
                }
                InstructionCode::Flashcard { front, back } => {
                    println!("\n{}", self.resolve(front)?);
                    print!("Press ENTER to reveal the answer...");
                    io::stdout().flush().map_err(|e| format!("Could not flush output: {}", e))?;
                    let mut input = String::new();
                    io::stdin().read_line(&mut input).map_err(|e| format!("Could not read input: {}", e))?;
                    println!("{}", self.resolve(back)?);
                    pc += 1;
                }
                InstructionCode::LessonStart { name } => {
                    println!("\n=== Lesson: {} ===", self.resolve(name)?);
                    pc += 1;
                }
                InstructionCode::GameStart { name } => {
                    let name = match self.resolve(name)? {
                        Value::String(value) => value,
                        _ => return Err("GAME name must be a string".into()),
                    };
                    self.game_name = Some(name);
                    pc += 1;
                }
                InstructionCode::CreatePlayer { name } => {
                    self.create_entity(name, EntityKind::Player)?;
                    pc += 1;
                }
                InstructionCode::CreateObject { name } => {
                    self.create_entity(name, EntityKind::Object)?;
                    pc += 1;
                }
                InstructionCode::Position { name, x, y } => {
                    self.set_position(name, self.resolve(x)?, self.resolve(y)?, "POSITION")?;
                    pc += 1;
                }
                InstructionCode::Move { name, x, y } => {
                    self.set_position(name, self.resolve(x)?, self.resolve(y)?, "MOVE")?;
                    pc += 1;
                }
                InstructionCode::Velocity { name, x, y } => {
                    let vx = number(self.resolve(x)?, "VELOCITY x")?; let vy = number(self.resolve(y)?, "VELOCITY y")?;
                    let e = self.entities.get_mut(name).ok_or_else(|| format!("Unknown entity '{}'", name))?;
                    e.vx = vx; e.vy = vy; pc += 1;
                }
                InstructionCode::Boundary { name, min_x, max_x, min_y, max_y } => {
                    let b = (number(self.resolve(min_x)?, "BOUNDARY min_x")?, number(self.resolve(max_x)?, "BOUNDARY max_x")?, number(self.resolve(min_y)?, "BOUNDARY min_y")?, number(self.resolve(max_y)?, "BOUNDARY max_y")?);
                    let e = self.entities.get_mut(name).ok_or_else(|| format!("Unknown entity '{}'", name))?;
                    e.bounds = Some(b); pc += 1;
                }
                InstructionCode::Score(value) => { self.score += number(self.resolve(value)?, "SCORE")?; pc += 1; }
                InstructionCode::Lives(value) => { self.lives = number(self.resolve(value)?, "LIVES")?; self.initial_lives = self.lives; pc += 1; }
                InstructionCode::GameOver => { self.game_over = true; pc = program.instructions.len(); }
                InstructionCode::Restart => { self.restart(); pc += 1; }
                InstructionCode::Random { destination, max } => {
                    let max = number(self.resolve(max)?, "RANDOM")?;
                    if max <= 0.0 { return Err("RANDOM maximum must be greater than 0".into()); }
                    self.rng_state = self.rng_state.wrapping_mul(6364136223846793005).wrapping_add(1);
                    let value = ((self.rng_state >> 33) as f64 / u32::MAX as f64 * max).floor();
                    self.temporaries.insert(*destination, Value::Number(value)); pc += 1;
                }
                InstructionCode::Touches { destination, left, right } => {
                    let hit = self.touches(left, right)?;
                    self.temporaries.insert(*destination, Value::Boolean(hit)); pc += 1;
                }
                InstructionCode::Sprite { name, path } => {
                    let path = match self.resolve(path)? { Value::String(v) => v, _ => return Err("SPRITE path must be a string".into()) };
                    if graphics.is_none() { graphics = Some(crate::graphics::Runtime::new()?); }
                    graphics.as_mut().unwrap().load_sprite(name, &path)?; pc += 1;
                }
                InstructionCode::Background { path } => {
                    let path = match self.resolve(path)? { Value::String(v) => v, _ => return Err("BACKGROUND path must be a string".into()) };
                    if graphics.is_none() { graphics = Some(crate::graphics::Runtime::new()?); }
                    graphics.as_mut().unwrap().set_background(&path)?; pc += 1;
                }
                InstructionCode::Sound { path } => {
                    let path = match self.resolve(path)? { Value::String(v) => v, _ => return Err("SOUND path must be a string".into()) };
                    let _ = path; pc += 1;
                }
                InstructionCode::Music { path } => {
                    let path = match self.resolve(path)? { Value::String(v) => v, _ => return Err("MUSIC path must be a string".into()) };
                    let _ = path; pc += 1;
                }
                InstructionCode::StopMusic => { pc += 1; }
                InstructionCode::SceneStart { name } => { let _ = name; pc += 1; }
                InstructionCode::ClearScreen => {
                    if graphics.is_none() {
                        graphics = Some(crate::graphics::Runtime::new()?);
                    }
                    graphics.as_mut().unwrap().clear();
                    pc += 1;
                }
                InstructionCode::Wait(value) => {
                    let milliseconds = match self.resolve(value)? {
                        Value::Number(value) if value >= 0.0 => value as u64,
                        Value::Number(_) => return Err("WAIT duration cannot be negative".into()),
                        _ => return Err("WAIT duration must be a number".into()),
                    };
                    if graphics.is_none() {
                        graphics = Some(crate::graphics::Runtime::new()?);
                    }
                    self.tick_physics();
                    graphics.as_mut().unwrap().wait(milliseconds)?;
                    pc += 1;
                }
                InstructionCode::DrawCircle { radius, x, y } => {
                    let radius = self.resolve(radius)?;
                    let x = self.resolve(x)?;
                    let y = self.resolve(y)?;
                    let radius = match radius {
                        Value::Number(value) if value >= 0.0 => value as usize,
                        Value::Number(_) => return Err("Circle radius cannot be negative".into()),
                        _ => return Err("CIRCLE radius must be a number".into()),
                    };
                    let (x, y) = point(x, y)?;
                    if graphics.is_none() {
                        graphics = Some(crate::graphics::Runtime::new()?);
                    }
                    graphics
                        .as_mut()
                        .unwrap()
                        .draw(crate::graphics::Command::Circle { radius, x, y });
                    pc += 1;
                }
                InstructionCode::DrawRectangle {
                    width,
                    height,
                    x,
                    y,
                } => {
                    let width = self.resolve(width)?;
                    let height = self.resolve(height)?;
                    let x = self.resolve(x)?;
                    let y = self.resolve(y)?;
                    let (width, height) = match (width, height) {
                        (Value::Number(w), Value::Number(h)) if w >= 0.0 && h >= 0.0 => {
                            (w as usize, h as usize)
                        }
                        (Value::Number(_), Value::Number(_)) => {
                            return Err("Rectangle size cannot be negative".into())
                        }
                        _ => return Err("RECTANGLE size must use numbers".into()),
                    };
                    let (x, y) = point(x, y)?;
                    if graphics.is_none() {
                        graphics = Some(crate::graphics::Runtime::new()?);
                    }
                    graphics
                        .as_mut()
                        .unwrap()
                        .draw(crate::graphics::Command::Rectangle {
                            width,
                            height,
                            x,
                            y,
                        });
                    pc += 1;
                }
                InstructionCode::Return => {
                    let frame = self
                        .call_stack
                        .pop()
                        .ok_or_else(|| "RETURN used outside a function".to_string())?;
                    for (name, previous) in frame.bindings {
                        match previous {
                            Some(value) => {
                                self.variables.insert(name, value);
                            }
                            None => {
                                self.variables.remove(&name);
                            }
                        }
                    }
                    pc = frame.return_pc;
                }
                InstructionCode::JumpIfFalse { condition, target } => {
                    match self.resolve(condition)? {
                        Value::Boolean(true) => pc += 1,
                        Value::Boolean(false) => pc = *target,
                        _ => return Err("IF condition must be TRUE or FALSE".into()),
                    }
                }
            }
        }

        if let Some(runtime) = graphics {
            runtime.finish()?;
        }
        Ok(())
    }

    fn set_position(&mut self, name: &str, x: Value, y: Value, command: &str) -> Result<(), String> {
        let x = number(x, &format!("{} x", command))?;
        let y = number(y, &format!("{} y", command))?;
        {
            let entity = self.entities.get_mut(name)
                .ok_or_else(|| format!("Unknown entity '{}'", name))?;
            entity.x = x;
            entity.y = y;
        }
        self.initial_positions.entry(name.to_string()).or_insert((x, y));
        Ok(())
    }

    fn create_entity(&mut self, name: &str, kind: EntityKind) -> Result<(), String> {
        if self.entities.contains_key(name) { return Err(format!("Entity '{}' already exists", name)); }
        self.entities.insert(name.to_string(), Entity { x: 0.0, y: 0.0, vx: 0.0, vy: 0.0, kind, bounds: None });
        Ok(())
    }

    fn restart(&mut self) {
        for (name, (x, y)) in &self.initial_positions {
            if let Some(e) = self.entities.get_mut(name) { e.x = *x; e.y = *y; e.vx = 0.0; e.vy = 0.0; }
        }
        self.score = 0.0; self.lives = self.initial_lives; self.game_over = false;
    }

    fn tick_physics(&mut self) {
        for e in self.entities.values_mut() {
            e.x += e.vx; e.y += e.vy;
            if let Some((min_x, max_x, min_y, max_y)) = e.bounds {
                if e.x < min_x { e.x = min_x; e.vx = e.vx.abs(); }
                if e.x > max_x { e.x = max_x; e.vx = -e.vx.abs(); }
                if e.y < min_y { e.y = min_y; e.vy = e.vy.abs(); }
                if e.y > max_y { e.y = max_y; e.vy = -e.vy.abs(); }
            }
        }
    }

    fn touches(&self, left: &str, right: &str) -> Result<bool, String> {
        let a = self.entities.get(left).ok_or_else(|| format!("Unknown entity '{}'", left))?;
        let b = self.entities.get(right).ok_or_else(|| format!("Unknown entity '{}'", right))?;
        let dx = a.x - b.x; let dy = a.y - b.y;
        Ok(dx * dx + dy * dy <= 40.0 * 40.0)
    }

    fn resolve(&self, operand: &crate::ir::Operand) -> Result<Value, String> {
        match operand {
            crate::ir::Operand::Constant(value) => Ok(value.clone()),
            crate::ir::Operand::Variable(name) => match name.as_str() {
                "SCORE" => Ok(Value::Number(self.score)),
                "LIVES" => Ok(Value::Number(self.lives)),
                _ => self.variables.get(name).cloned().ok_or_else(|| format!("Unknown variable '{}'", name)),
            },
            crate::ir::Operand::Temporary(id) => self
                .temporaries
                .get(id)
                .cloned()
                .ok_or_else(|| format!("Unknown temporary %{}", id)),
        }
    }
}

fn collect_event_handlers(program: &Program) -> Vec<(usize, EventKindCode, usize)> {
    let mut handlers = Vec::new();
    for (index, instruction) in program.instructions.iter().enumerate() {
        if let InstructionCode::EventHandler { id, kind } = instruction {
            handlers.push((*id, kind.clone(), index + 1));
        }
    }
    handlers
}

fn binary(left: Value, operator: BinaryOperator, right: Value) -> Result<Value, String> {
    use BinaryOperator::*;

    match operator {
        Add => match (left, right) {
            (Value::Number(a), Value::Number(b)) => Ok(Value::Number(a + b)),
            (Value::String(a), Value::String(b)) => Ok(Value::String(a + &b)),
            (Value::String(a), b) => Ok(Value::String(a + &b.to_string())),
            (a, Value::String(b)) => Ok(Value::String(a.to_string() + &b)),
            _ => Err("Cannot use + with these values".into()),
        },
        Subtract => numbers(left, right, |a, b| a - b),
        Multiply => numbers(left, right, |a, b| a * b),
        Divide => {
            if matches!(right, Value::Number(0.0)) {
                return Err("Cannot divide by zero".into());
            }
            numbers(left, right, |a, b| a / b)
        }
        Modulo => numbers(left, right, |a, b| a % b),
        Power => numbers(left, right, |a, b| a.powf(b)),
        Equal => Ok(Value::Boolean(values_equal(&left, &right))),
        NotEqual => Ok(Value::Boolean(!values_equal(&left, &right))),
        Greater => compare_numbers(left, right, |a, b| a > b),
        GreaterEqual => compare_numbers(left, right, |a, b| a >= b),
        Less => compare_numbers(left, right, |a, b| a < b),
        LessEqual => compare_numbers(left, right, |a, b| a <= b),
    }
}

fn values_equal(left: &Value, right: &Value) -> bool {
    match (left, right) {
        (Value::String(a), Value::String(b)) => a == b,
        (Value::Number(a), Value::Number(b)) => a == b,
        (Value::Boolean(a), Value::Boolean(b)) => a == b,
        (Value::List(a), Value::List(b)) => a == b,
        _ => false,
    }
}

fn numbers(left: Value, right: Value, op: impl FnOnce(f64, f64) -> f64) -> Result<Value, String> {
    match (left, right) {
        (Value::Number(a), Value::Number(b)) => Ok(Value::Number(op(a, b))),
        _ => Err("This operator requires numbers".into()),
    }
}

fn compare_numbers(
    left: Value,
    right: Value,
    op: impl FnOnce(f64, f64) -> bool,
) -> Result<Value, String> {
    match (left, right) {
        (Value::Number(a), Value::Number(b)) => Ok(Value::Boolean(op(a, b))),
        _ => Err("Comparison requires numbers".into()),
    }
}

fn number(value: Value, label: &str) -> Result<f64, String> {
    match value {
        Value::Number(value) => Ok(value),
        _ => Err(format!("{} must be a number", label)),
    }
}

fn point(x: Value, y: Value) -> Result<(usize, usize), String> {
    match (x, y) {
        (Value::Number(x), Value::Number(y)) if x >= 0.0 && y >= 0.0 => {
            Ok((x as usize, y as usize))
        }
        (Value::Number(_), Value::Number(_)) => {
            Err("Graphics coordinates cannot be negative".into())
        }
        _ => Err("Graphics coordinates must be numbers".into()),
    }
}


fn collect_bot_handlers(program: &Program) -> Vec<(usize, crate::ir::Operand, usize)> {
    let mut handlers = Vec::new();
    for (index, instruction) in program.instructions.iter().enumerate() {
        if let InstructionCode::UserSaysHandler { id, phrase } = instruction {
            handlers.push((*id, phrase.clone(), index + 1));
        }
    }
    handlers
}

fn bot_match(input: &str, phrase: &str) -> bool {
    let input = input.trim().to_ascii_lowercase();
    let phrase = phrase.trim().to_ascii_lowercase();
    !phrase.is_empty() && (input == phrase || input.contains(&phrase) || phrase.contains(&input))
}


fn math_call(name: &str, args: Vec<Value>) -> Result<Value, String> {
    let name = name.to_ascii_uppercase();
    let mut nums = Vec::new();
    for arg in args {
        match arg {
            Value::Number(v) => nums.push(v),
            Value::List(values) => {
                for value in values {
                    nums.push(number(value, &name)?);
                }
            }
            _ => return Err(format!("{} expects numbers or a list of numbers", name)),
        }
    }

    let one = |f: fn(f64) -> f64, label: &str, nums: &[f64]| -> Result<Value, String> {
        if nums.len() != 1 { return Err(format!("{} expects 1 argument", label)); }
        Ok(Value::Number(f(nums[0])))
    };

    let result = match name.as_str() {
        "PI" => {
            if !nums.is_empty() { return Err("PI expects no arguments".into()); }
            std::f64::consts::PI
        }
        "SQRT" => return one(|x| x.sqrt(), "SQRT", &nums),
        "ABS" => return one(|x| x.abs(), "ABS", &nums),
        "SIN" => return one(|x| x.sin(), "SIN", &nums),
        "COS" => return one(|x| x.cos(), "COS", &nums),
        "TAN" => return one(|x| x.tan(), "TAN", &nums),
        "ASIN" => return one(|x| x.asin(), "ASIN", &nums),
        "ACOS" => return one(|x| x.acos(), "ACOS", &nums),
        "ATAN" => return one(|x| x.atan(), "ATAN", &nums),
        "LN" => return one(|x| x.ln(), "LN", &nums),
        "LOG10" => return one(|x| x.log10(), "LOG10", &nums),
        "EXP" => return one(|x| x.exp(), "EXP", &nums),
        "FLOOR" => return one(|x| x.floor(), "FLOOR", &nums),
        "CEIL" => return one(|x| x.ceil(), "CEIL", &nums),
        "ROUND" => return one(|x| x.round(), "ROUND", &nums),
        "SUM" => nums.iter().sum(),
        "MEAN" => {
            if nums.is_empty() { return Err("MEAN needs at least one value".into()); }
            nums.iter().sum::<f64>() / nums.len() as f64
        }
        "MEDIAN" => {
            if nums.is_empty() { return Err("MEDIAN needs at least one value".into()); }
            let mut v = nums.clone(); v.sort_by(|a,b| a.partial_cmp(b).unwrap());
            if v.len() % 2 == 0 { (v[v.len()/2-1]+v[v.len()/2])/2.0 } else { v[v.len()/2] }
        }
        "MODE" => {
            if nums.is_empty() { return Err("MODE needs at least one value".into()); }
            let mut best = nums[0]; let mut best_count = 0usize;
            for candidate in &nums {
                let count = nums.iter().filter(|v| (**v-*candidate).abs() < 1e-12).count();
                if count > best_count { best_count=count; best=*candidate; }
            }
            best
        }
        "MIN" => *nums.iter().min_by(|a,b| a.partial_cmp(b).unwrap()).ok_or("MIN needs at least one value")?,
        "MAX" => *nums.iter().max_by(|a,b| a.partial_cmp(b).unwrap()).ok_or("MAX needs at least one value")?,
        "RANGE" => {
            if nums.is_empty() { return Err("RANGE needs at least one value".into()); }
            nums.iter().fold(f64::NEG_INFINITY, |a,&b| a.max(b)) - nums.iter().fold(f64::INFINITY, |a,&b| a.min(b))
        }
        "COUNT" => nums.len() as f64,
        "AREA_CIRCLE" => {
            if nums.len()!=1 { return Err("AREA_CIRCLE expects radius".into()); }
            std::f64::consts::PI * nums[0] * nums[0]
        }
        "CIRCUMFERENCE_CIRCLE" => {
            if nums.len()!=1 { return Err("CIRCUMFERENCE_CIRCLE expects radius".into()); }
            2.0 * std::f64::consts::PI * nums[0]
        }
        "AREA_RECTANGLE" => {
            if nums.len()!=2 { return Err("AREA_RECTANGLE expects width and height".into()); }
            nums[0]*nums[1]
        }
        "PERIMETER_RECTANGLE" => {
            if nums.len()!=2 { return Err("PERIMETER_RECTANGLE expects width and height".into()); }
            2.0*(nums[0]+nums[1])
        }
        "DISTANCE" => {
            if nums.len()!=4 { return Err("DISTANCE expects x1, y1, x2, y2".into()); }
            ((nums[2]-nums[0]).powi(2)+(nums[3]-nums[1]).powi(2)).sqrt()
        }
        "PYTHAGORAS" => {
            if nums.len()!=2 { return Err("PYTHAGORAS expects two sides".into()); }
            (nums[0].powi(2)+nums[1].powi(2)).sqrt()
        }
        "DEGREES" => {
            if nums.len()!=1 { return Err("DEGREES expects radians".into()); }
            nums[0].to_degrees()
        }
        "RADIANS" => {
            if nums.len()!=1 { return Err("RADIANS expects degrees".into()); }
            nums[0].to_radians()
        }
        "POW" => {
            if nums.len()!=2 { return Err("POW expects base and exponent".into()); }
            nums[0].powf(nums[1])
        }
        "LOG" => {
            if nums.len()!=2 { return Err("LOG expects value and base".into()); }
            nums[0].log(nums[1])
        }
        _ => return Err(format!("Unknown math function '{}'", name)),
    };
    if !result.is_finite() { return Err(format!("{} produced a non-finite result", name)); }
    Ok(Value::Number(result))
}
