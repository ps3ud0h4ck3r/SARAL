use crate::ast::BinaryOperator;

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    String(String),
    Number(f64),
    Boolean(bool),
    List(Vec<Value>),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Operand {
    Constant(Value),
    Variable(String),
    Temporary(usize),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Instruction {
    Load {
        destination: usize,
        value: Operand,
    },
    Store {
        name: String,
        value: Operand,
    },
    Binary {
        destination: usize,
        left: Operand,
        operator: BinaryOperator,
        right: Operand,
    },
    KeyPressed {
        destination: usize,
        key: Operand,
    },
    MakeList {
        destination: usize,
        items: Vec<Operand>,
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
    Label(usize),
    FunctionStart {
        name: String,
        parameters: Vec<String>,
    },
    Call {
        name: String,
        arguments: Vec<Operand>,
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
    Return,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Program {
    pub instructions: Vec<Instruction>,
}

impl std::fmt::Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Value::String(v) => write!(f, "\"{}\"", v),
            Value::Number(v) => write!(f, "{}", v),
            Value::Boolean(v) => write!(f, "{}", v),
            Value::List(values) => write!(
                f,
                "[{}]",
                values
                    .iter()
                    .map(|v| v.to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        }
    }
}

impl std::fmt::Display for Operand {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Operand::Constant(value) => write!(f, "{}", value),
            Operand::Variable(name) => write!(f, "{}{}", "$", name),
            Operand::Temporary(id) => write!(f, "%{}", id),
        }
    }
}

impl std::fmt::Display for Instruction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Instruction::Load { destination, value } => {
                write!(f, "%{} = LOAD {}", destination, value)
            }
            Instruction::Store { name, value } => {
                write!(f, "STORE {} <- {}", name, value)
            }
            Instruction::Binary {
                destination,
                left,
                operator,
                right,
            } => write!(f, "%{} = {} {} {}", destination, left, operator, right),
            Instruction::KeyPressed { destination, key } => {
                write!(f, "%{} = KEY PRESSED {}", destination, key)
            }
            Instruction::MakeList { destination, items } => {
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
            Instruction::Index {
                destination,
                collection,
                index,
            } => {
                write!(f, "%{} = INDEX {}[{}]", destination, collection, index)
            }
            Instruction::Length {
                destination,
                collection,
            } => {
                write!(f, "%{} = LENGTH {}", destination, collection)
            }
            Instruction::Print(value) => write!(f, "PRINT {}", value),
            Instruction::Input { prompt, target } => {
                write!(f, "INPUT {} -> {}", prompt, target)
            }
            Instruction::Jump { target } => write!(f, "JUMP L{}", target),
            Instruction::JumpIfFalse { condition, target } => {
                write!(f, "JUMP_IF_FALSE {} L{}", condition, target)
            }
            Instruction::Label(label) => write!(f, "L{}:", label),
            Instruction::FunctionStart { name, parameters } => {
                write!(f, "FUNCTION {}({}):", name, parameters.join(", "))
            }
            Instruction::Call { name, arguments } => {
                write!(
                    f,
                    "CALL {}({})",
                    name,
                    arguments
                        .iter()
                        .map(|a| a.to_string())
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            }
            Instruction::ClearScreen => write!(f, "CLEAR SCREEN"),
            Instruction::Wait(value) => write!(f, "WAIT {}", value),
            Instruction::DrawCircle { radius, x, y } => {
                write!(f, "DRAW CIRCLE {} AT {} {}", radius, x, y)
            }
            Instruction::DrawRectangle {
                width,
                height,
                x,
                y,
            } => {
                write!(f, "DRAW RECTANGLE {} {} AT {} {}", width, height, x, y)
            }
            Instruction::GameStart { name } => write!(f, "GAME {}", name),
            Instruction::CreatePlayer { name } => write!(f, "PLAYER {}", name),
            Instruction::CreateObject { name } => write!(f, "OBJECT {}", name),
            Instruction::Position { name, x, y } => write!(f, "POSITION {} AT {} {}", name, x, y),
            Instruction::Move { name, x, y } => write!(f, "MOVE {} TO {} {}", name, x, y),
            Instruction::Return => write!(f, "RETURN"),
        }
    }
}

impl std::fmt::Display for BinaryOperator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use BinaryOperator::*;

        let text = match self {
            Add => "+",
            Subtract => "-",
            Multiply => "*",
            Divide => "/",
            Modulo => "%",
            Equal => "==",
            NotEqual => "!=",
            Greater => ">",
            GreaterEqual => ">=",
            Less => "<",
            LessEqual => "<=",
        };

        write!(f, "{}", text)
    }
}
