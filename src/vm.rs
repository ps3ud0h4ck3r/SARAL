use std::collections::HashMap;
use std::io::{self, Write};

use crate::ast::BinaryOperator;
use crate::bytecode::{InstructionCode, Program};
use crate::ir::Value;

pub fn run(program: &Program) -> Result<(), String> {
    let mut vm = Vm {
        variables: HashMap::new(),
        temporaries: HashMap::new(),
        call_stack: Vec::new(),
        entities: HashMap::new(),
        game_name: None,
    };
    vm.execute(program)
}

#[derive(Debug, Clone, Copy)]
struct Entity {
    x: f64,
    y: f64,
    kind: EntityKind,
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
}

impl Vm {
    fn execute(&mut self, program: &Program) -> Result<(), String> {
        let mut pc = 0usize;
        let mut graphics: Option<crate::graphics::Runtime> = None;

        while pc < program.instructions.len() {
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

    fn create_entity(&mut self, name: &str, kind: EntityKind) -> Result<(), String> {
        if self.entities.contains_key(name) {
            return Err(format!("Entity '{}' already exists", name));
        }
        self.entities.insert(name.to_string(), Entity { x: 0.0, y: 0.0, kind });
        Ok(())
    }

    fn set_position(&mut self, name: &str, x: Value, y: Value, command: &str) -> Result<(), String> {
        let x = number(x, &format!("{} x", command))?;
        let y = number(y, &format!("{} y", command))?;
        let entity = self.entities.get_mut(name)
            .ok_or_else(|| format!("Unknown entity '{}'", name))?;
        entity.x = x;
        entity.y = y;
        Ok(())
    }

    fn resolve(&self, operand: &crate::ir::Operand) -> Result<Value, String> {
        match operand {
            crate::ir::Operand::Constant(value) => Ok(value.clone()),
            crate::ir::Operand::Variable(name) => self
                .variables
                .get(name)
                .cloned()
                .ok_or_else(|| format!("Unknown variable '{}'", name)),
            crate::ir::Operand::Temporary(id) => self
                .temporaries
                .get(id)
                .cloned()
                .ok_or_else(|| format!("Unknown temporary %{}", id)),
        }
    }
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
