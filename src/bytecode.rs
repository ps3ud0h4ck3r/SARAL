use crate::ast::BinaryOperator;
use crate::ir::{EventKind, Instruction, Operand, Program as IrProgram};

#[derive(Debug, Clone, PartialEq)]
pub enum EventKindCode {
    Start,
    Update,
    KeyPressed(Operand),
    Touches { left: String, right: String },
    Clicked,
    Timer(Operand),
    Custom(String),
}

#[derive(Debug, Clone, PartialEq)]
pub enum InstructionCode {
    Load {
        destination: usize,
        value: Operand,
    },
    Store {
        name: String,
        value: Operand,
    },
    MathCall {
        destination: usize,
        name: String,
        arguments: Vec<Operand>,
    },
    Solve {
        variable: String,
        a: f64,
        b: f64,
        c: f64,
        d: f64,
    },
    Graph {
        x: Operand,
        y: Operand,
    },
    Binary {
        destination: usize,
        left: Operand,
        operator: BinaryOperator,
        right: Operand,
    },
    MakeList {
        destination: usize,
        items: Vec<Operand>,
    },
    KeyPressed {
        destination: usize,
        key: Operand,
    },
    Index {
        destination: usize,
        collection: Operand,
        index: Operand,
    },
    Length {
        destination: usize,
        collection: Operand,
    },
    Print(Operand),
    Input {
        prompt: Operand,
        target: String,
    },
    Jump {
        target: usize,
    },
    JumpIfFalse {
        condition: Operand,
        target: usize,
    },
    Call {
        target: usize,
        arguments: Vec<Operand>,
        parameters: Vec<String>,
    },
    ClearScreen,
    Wait(Operand),
    DrawCircle {
        radius: Operand,
        x: Operand,
        y: Operand,
    },
    DrawRectangle {
        width: Operand,
        height: Operand,
        x: Operand,
        y: Operand,
    },
    GameStart { name: Operand },
    CreatePlayer { name: String },
    CreateObject { name: String },
    Position { name: String, x: Operand, y: Operand },
    Move { name: String, x: Operand, y: Operand },
    Velocity { name: String, x: Operand, y: Operand },
    Boundary { name: String, min_x: Operand, max_x: Operand, min_y: Operand, max_y: Operand },
    Score(Operand),
    Lives(Operand),
    GameOver,
    Restart,
    Random { destination: usize, max: Operand },
    Touches { destination: usize, left: String, right: String },
    Sprite { name: String, path: Operand },
    Background { path: Operand },
    Sound { path: Operand },
    Music { path: Operand },
    StopMusic,
    SceneStart { name: String },
    EventHandler { id: usize, kind: EventKindCode },
    Emit(Operand),
    EventReturn,
    QuizStart { name: Operand },
    QuizQuestion { question: Operand },
    QuizOptions { options: Vec<Operand> },
    QuizAnswer { answer: Operand },
    QuizScore { points: Operand },
    QuizTimer { milliseconds: Operand },
    QuizRandomize,
    Flashcard { front: Operand, back: Operand },
    LessonStart { name: Operand },
    BotStart { name: Operand },
    UserSaysHandler { id: usize, phrase: Operand },
    Reply(Operand),
    Remember { name: String, value: Operand },
    Return,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Program {
    pub instructions: Vec<InstructionCode>,
    /// Source line for each emitted bytecode instruction.
    pub instruction_lines: Vec<usize>,
}

pub fn compile(ir: &IrProgram) -> Result<Program, String> {
    let mut labels = std::collections::HashMap::new();
    let mut functions = std::collections::HashMap::new();
    let mut pc = 0usize;

    for instruction in &ir.instructions {
        if let Instruction::Label(label) = instruction {
            labels.insert(*label, pc);
        } else if let Instruction::FunctionStart { name, parameters } = instruction {
            functions.insert(name.clone(), (pc + 1, parameters.clone()));
            pc += 1;
        } else {
            pc += 1;
        }
    }

    let mut instructions = Vec::new();

    let mut instruction_lines = Vec::new();

    for (ir_index, instruction) in ir.instructions.iter().enumerate() {
        let bytecode = match instruction {
            Instruction::Load { destination, value } => InstructionCode::Load {
                destination: *destination,
                value: value.clone(),
            },
            Instruction::Store { name, value } => InstructionCode::Store {
                name: name.clone(),
                value: value.clone(),
            },
            Instruction::MathCall { destination, name, arguments } => InstructionCode::MathCall {
                destination: *destination,
                name: name.clone(),
                arguments: arguments.clone(),
            },
            Instruction::Solve { variable, a, b, c, d } => InstructionCode::Solve {
                variable: variable.clone(),
                a: *a, b: *b, c: *c, d: *d,
            },
            Instruction::Graph { x, y } => InstructionCode::Graph { x: x.clone(), y: y.clone() },
            Instruction::Binary {
                destination,
                left,
                operator,
                right,
            } => InstructionCode::Binary {
                destination: *destination,
                left: left.clone(),
                operator: *operator,
                right: right.clone(),
            },
            Instruction::MakeList { destination, items } => InstructionCode::MakeList {
                destination: *destination,
                items: items.clone(),
            },
            Instruction::KeyPressed { destination, key } => InstructionCode::KeyPressed {
                destination: *destination,
                key: key.clone(),
            },
            Instruction::Index {
                destination,
                collection,
                index,
            } => InstructionCode::Index {
                destination: *destination,
                collection: collection.clone(),
                index: index.clone(),
            },
            Instruction::Length {
                destination,
                collection,
            } => InstructionCode::Length {
                destination: *destination,
                collection: collection.clone(),
            },
            Instruction::Print(value) => InstructionCode::Print(value.clone()),
            Instruction::Input { prompt, target } => InstructionCode::Input {
                prompt: prompt.clone(),
                target: target.clone(),
            },
            Instruction::Jump { target } => InstructionCode::Jump {
                target: *labels
                    .get(target)
                    .ok_or_else(|| format!("Unknown IR label L{}", target))?,
            },
            Instruction::JumpIfFalse { condition, target } => InstructionCode::JumpIfFalse {
                condition: condition.clone(),
                target: *labels
                    .get(target)
                    .ok_or_else(|| format!("Unknown IR label L{}", target))?,
            },
            Instruction::FunctionStart { .. } => continue,
            Instruction::Call { name, arguments } => {
                let (target, parameters) = match functions.get(name) {
                    Some(value) => value,
                    None => {
                        let suggestion = functions.keys()
                            .filter_map(|candidate| {
                                let distance = edit_distance(name, candidate);
                                if distance <= 3 { Some((distance, candidate)) } else { None }
                            })
                            .min_by_key(|(distance, _)| *distance)
                            .map(|(_, candidate)| format!(" Did you mean '{}'?", candidate))
                            .unwrap_or_default();
                        return Err(format!("Unknown function '{}'.{}", name, suggestion));
                    }
                };
                if arguments.len() != parameters.len() {
                    return Err(format!(
                        "Function '{}' expects {} argument(s), got {}",
                        name,
                        parameters.len(),
                        arguments.len()
                    ));
                }
                InstructionCode::Call {
                    target: *target,
                    arguments: arguments.clone(),
                    parameters: parameters.clone(),
                }
            }
            Instruction::ClearScreen => InstructionCode::ClearScreen,
            Instruction::Wait(value) => InstructionCode::Wait(value.clone()),
            Instruction::DrawCircle { radius, x, y } => InstructionCode::DrawCircle {
                radius: radius.clone(),
                x: x.clone(),
                y: y.clone(),
            },
            Instruction::DrawRectangle {
                width,
                height,
                x,
                y,
            } => InstructionCode::DrawRectangle {
                width: width.clone(),
                height: height.clone(),
                x: x.clone(),
                y: y.clone(),
            },
            Instruction::GameStart { name } => InstructionCode::GameStart { name: name.clone() },
            Instruction::CreatePlayer { name } => InstructionCode::CreatePlayer { name: name.clone() },
            Instruction::CreateObject { name } => InstructionCode::CreateObject { name: name.clone() },
            Instruction::Position { name, x, y } => InstructionCode::Position {
                name: name.clone(),
                x: x.clone(),
                y: y.clone(),
            },
            Instruction::Move { name, x, y } => InstructionCode::Move {
                name: name.clone(),
                x: x.clone(),
                y: y.clone(),
            },
            Instruction::Velocity { name, x, y } => InstructionCode::Velocity { name: name.clone(), x: x.clone(), y: y.clone() },
            Instruction::Boundary { name, min_x, max_x, min_y, max_y } => InstructionCode::Boundary { name: name.clone(), min_x: min_x.clone(), max_x: max_x.clone(), min_y: min_y.clone(), max_y: max_y.clone() },
            Instruction::Score(value) => InstructionCode::Score(value.clone()),
            Instruction::Lives(value) => InstructionCode::Lives(value.clone()),
            Instruction::GameOver => InstructionCode::GameOver,
            Instruction::Restart => InstructionCode::Restart,
            Instruction::Random { destination, max } => InstructionCode::Random { destination: *destination, max: max.clone() },
            Instruction::Touches { destination, left, right } => InstructionCode::Touches { destination: *destination, left: left.clone(), right: right.clone() },
            Instruction::Sprite { name, path } => InstructionCode::Sprite { name: name.clone(), path: path.clone() },
            Instruction::Background { path } => InstructionCode::Background { path: path.clone() },
            Instruction::Sound { path } => InstructionCode::Sound { path: path.clone() },
            Instruction::Music { path } => InstructionCode::Music { path: path.clone() },
            Instruction::StopMusic => InstructionCode::StopMusic,
            Instruction::SceneStart { name } => InstructionCode::SceneStart { name: name.clone() },
            Instruction::EventStart { id, kind } => {
                let kind = match kind {
                    EventKind::Start => EventKindCode::Start,
                    EventKind::Update => EventKindCode::Update,
                    EventKind::KeyPressed(key) => EventKindCode::KeyPressed(key.clone()),
                    EventKind::Touches { left, right } => EventKindCode::Touches { left: left.clone(), right: right.clone() },
                    EventKind::Clicked => EventKindCode::Clicked,
                    EventKind::Timer(interval) => EventKindCode::Timer(interval.clone()),
                    EventKind::Custom(name) => EventKindCode::Custom(name.clone()),
                };
                InstructionCode::EventHandler { id: *id, kind }
            },
            Instruction::Emit(value) => InstructionCode::Emit(value.clone()),
            Instruction::EventReturn => InstructionCode::EventReturn,
            Instruction::QuizStart { name } => InstructionCode::QuizStart { name: name.clone() },
            Instruction::QuizQuestion { question } => InstructionCode::QuizQuestion { question: question.clone() },
            Instruction::QuizOptions { options } => InstructionCode::QuizOptions { options: options.clone() },
            Instruction::QuizAnswer { answer } => InstructionCode::QuizAnswer { answer: answer.clone() },
            Instruction::QuizScore { points } => InstructionCode::QuizScore { points: points.clone() },
            Instruction::QuizTimer { milliseconds } => InstructionCode::QuizTimer { milliseconds: milliseconds.clone() },
            Instruction::QuizRandomize => InstructionCode::QuizRandomize,
            Instruction::Flashcard { front, back } => InstructionCode::Flashcard { front: front.clone(), back: back.clone() },
            Instruction::LessonStart { name } => InstructionCode::LessonStart { name: name.clone() },
            Instruction::BotStart { name } => InstructionCode::BotStart { name: name.clone() },
            Instruction::UserSaysHandler { id, phrase } => InstructionCode::UserSaysHandler { id: *id, phrase: phrase.clone() },
            Instruction::Reply(value) => InstructionCode::Reply(value.clone()),
            Instruction::Remember { name, value } => InstructionCode::Remember { name: name.clone(), value: value.clone() },
            Instruction::Return => InstructionCode::Return,
            Instruction::Label(_) => continue,
        };

        instructions.push(bytecode);
        instruction_lines.push(ir.instruction_lines.get(ir_index).copied().unwrap_or(1));
    }

    Ok(Program { instructions, instruction_lines })
}

fn edit_distance(a: &str, b: &str) -> usize {
    let mut prev: Vec<usize> = (0..=b.chars().count()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut curr=vec![i+1;b.chars().count()+1];
        for (j, cb) in b.chars().enumerate() {
            curr[j+1]=(prev[j+1]+1).min(curr[j]+1).min(prev[j]+usize::from(ca!=cb));
        }
        prev=curr;
    }
    *prev.last().unwrap_or(&0)
}

impl std::fmt::Display for InstructionCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            InstructionCode::Load { destination, value } => {
                write!(f, "%{} = LOAD {}", destination, value)
            }
            InstructionCode::Store { name, value } => {
                write!(f, "STORE {} <- {}", name, value)
            }
            InstructionCode::MathCall { destination, name, arguments } => {
                write!(f, "%{} = {}({})", destination, name, arguments.iter().map(|a| a.to_string()).collect::<Vec<_>>().join(", "))
            }
            InstructionCode::Solve { variable, a, b, c, d } => {
                write!(f, "SOLVE {}: {}x + {} = {}x + {}", variable, a, b, c, d)
            }
            InstructionCode::Graph { x, y } => write!(f, "GRAPH {} {}", x, y),
            InstructionCode::Binary {
                destination,
                left,
                operator,
                right,
            } => write!(f, "%{} = {} {} {}", destination, left, operator, right),
            InstructionCode::KeyPressed { destination, key } => {
                write!(f, "%{} = KEY PRESSED {}", destination, key)
            }
            InstructionCode::MakeList { destination, items } => {
                write!(
                    f,
                    "%{} = LIST {}",
                    destination,
                    items
                        .iter()
                        .map(|v| v.to_string())
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            }
            InstructionCode::Index {
                destination,
                collection,
                index,
            } => {
                write!(f, "%{} = INDEX {}[{}]", destination, collection, index)
            }
            InstructionCode::Length {
                destination,
                collection,
            } => {
                write!(f, "%{} = LENGTH {}", destination, collection)
            }
            InstructionCode::Print(value) => write!(f, "PRINT {}", value),
            InstructionCode::Input { prompt, target } => {
                write!(f, "INPUT {} -> {}", prompt, target)
            }
            InstructionCode::Jump { target } => write!(f, "JUMP {}", target),
            InstructionCode::JumpIfFalse { condition, target } => {
                write!(f, "JUMP_IF_FALSE {} {}", condition, target)
            }
            InstructionCode::Call {
                target, arguments, ..
            } => {
                write!(
                    f,
                    "CALL {}({})",
                    target,
                    arguments
                        .iter()
                        .map(|a| a.to_string())
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            }
            InstructionCode::ClearScreen => write!(f, "CLEAR SCREEN"),
            InstructionCode::Wait(value) => write!(f, "WAIT {}", value),
            InstructionCode::DrawCircle { radius, x, y } => {
                write!(f, "DRAW CIRCLE {} AT {} {}", radius, x, y)
            }
            InstructionCode::DrawRectangle {
                width,
                height,
                x,
                y,
            } => {
                write!(f, "DRAW RECTANGLE {} {} AT {} {}", width, height, x, y)
            }
            InstructionCode::GameStart { name } => write!(f, "GAME {}", name),
            InstructionCode::CreatePlayer { name } => write!(f, "PLAYER {}", name),
            InstructionCode::CreateObject { name } => write!(f, "OBJECT {}", name),
            InstructionCode::Position { name, x, y } => write!(f, "POSITION {} AT {} {}", name, x, y),
            InstructionCode::Move { name, x, y } => write!(f, "MOVE {} TO {} {}", name, x, y),
            InstructionCode::Velocity { name, x, y } => write!(f, "VELOCITY {} {} {}", name, x, y),
            InstructionCode::Boundary { name, min_x, max_x, min_y, max_y } => write!(f, "BOUNDARY {} {} {} {} {}", name, min_x, max_x, min_y, max_y),
            InstructionCode::Score(value) => write!(f, "SCORE {}", value),
            InstructionCode::Lives(value) => write!(f, "LIVES {}", value),
            InstructionCode::GameOver => write!(f, "GAME OVER"),
            InstructionCode::Restart => write!(f, "RESTART"),
            InstructionCode::Random { destination, max } => write!(f, "%{} = RANDOM {}", destination, max),
            InstructionCode::Touches { destination, left, right } => write!(f, "%{} = TOUCHES {} {}", destination, left, right),
            InstructionCode::Sprite { name, path } => write!(f, "SPRITE {} {}", name, path),
            InstructionCode::Background { path } => write!(f, "BACKGROUND {}", path),
            InstructionCode::Sound { path } => write!(f, "SOUND {}", path),
            InstructionCode::Music { path } => write!(f, "MUSIC {}", path),
            InstructionCode::StopMusic => write!(f, "STOP MUSIC"),
            InstructionCode::SceneStart { name } => write!(f, "SCENE {}", name),
            InstructionCode::EventHandler { id, kind } => write!(f, "EVENT_HANDLER {} {:?}", id, kind),
            InstructionCode::Emit(value) => write!(f, "EMIT {}", value),
            InstructionCode::EventReturn => write!(f, "EVENT RETURN"),
            InstructionCode::QuizStart { name } => write!(f, "QUIZ {}", name),
            InstructionCode::QuizQuestion { question } => write!(f, "QUESTION {}", question),
            InstructionCode::QuizOptions { options } => write!(f, "OPTIONS [{}]", options.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(", ")),
            InstructionCode::QuizAnswer { answer } => write!(f, "ANSWER {}", answer),
            InstructionCode::QuizScore { points } => write!(f, "POINTS {}", points),
            InstructionCode::QuizTimer { milliseconds } => write!(f, "QUIZ TIMER {}", milliseconds),
            InstructionCode::QuizRandomize => write!(f, "QUIZ RANDOMIZE"),
            InstructionCode::Flashcard { front, back } => write!(f, "FLASHCARD {} -> {}", front, back),
            InstructionCode::LessonStart { name } => write!(f, "LESSON {}", name),
            InstructionCode::BotStart { name } => write!(f, "BOT {}", name),
            InstructionCode::UserSaysHandler { id, phrase } => write!(f, "USER SAYS {} [H{}]", phrase, id),
            InstructionCode::Reply(value) => write!(f, "REPLY {}", value),
            InstructionCode::Remember { name, value } => write!(f, "REMEMBER {} <- {}", name, value),
            InstructionCode::Return => write!(f, "RETURN"),
        }
    }
}
