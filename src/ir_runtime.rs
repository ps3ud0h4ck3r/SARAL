use std::collections::HashMap;
use std::io::{self, Write};

use crate::ast::BinaryOperator;
use crate::ir::{Instruction, Operand, Program, Value};

pub fn run(program: &Program) -> Result<(), String> {
    let mut runtime = Runtime {
        variables: HashMap::new(),
        temporaries: HashMap::new(),
        labels: HashMap::new(),
    };

    runtime.index_labels(program);
    runtime.execute(program)
}

struct Runtime {
    variables: HashMap<String, Value>,
    temporaries: HashMap<usize, Value>,
    labels: HashMap<usize, usize>,
}

impl Runtime {
    fn index_labels(&mut self, program: &Program) {
        for (index, instruction) in program.instructions.iter().enumerate() {
            if let Instruction::Label(label) = instruction {
                self.labels.insert(*label, index);
            }
        }
    }

    fn execute(&mut self, program: &Program) -> Result<(), String> {
        let mut pc = 0usize;

        while pc < program.instructions.len() {
            match &program.instructions[pc] {
                Instruction::Load { destination, value } => {
                    let value = self.resolve(value)?;
                    self.temporaries.insert(*destination, value);
                    pc += 1;
                }
                Instruction::Store { name, value } => {
                    let value = self.resolve(value)?;
                    self.variables.insert(name.clone(), value);
                    pc += 1;
                }
                Instruction::Binary {
                    destination,
                    left,
                    operator,
                    right,
                } => {
                    let value = binary(self.resolve(left)?, *operator, self.resolve(right)?)?;
                    self.temporaries.insert(*destination, value);
                    pc += 1;
                }
                Instruction::Print(value) => {
                    println!("{}", self.resolve(value)?);
                    pc += 1;
                }
                Instruction::Input { prompt, target } => {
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
                Instruction::Jump { target } => {
                    pc = self.jump_to(*target)?;
                }
                Instruction::JumpIfFalse { condition, target } => {
                    match self.resolve(condition)? {
                        Value::Boolean(true) => pc += 1,
                        Value::Boolean(false) => pc = self.jump_to(*target)?,
                        _ => return Err("IF condition must be TRUE or FALSE".into()),
                    }
                }
                Instruction::Label(_) => pc += 1,
            }
        }

        Ok(())
    }

    fn resolve(&self, operand: &Operand) -> Result<Value, String> {
        match operand {
            Operand::Constant(value) => Ok(value.clone()),
            Operand::Variable(name) => self
                .variables
                .get(name)
                .cloned()
                .ok_or_else(|| format!("Unknown variable '{}'", name)),
            Operand::Temporary(id) => self
                .temporaries
                .get(id)
                .cloned()
                .ok_or_else(|| format!("Unknown temporary %{}", id)),
        }
    }

    fn jump_to(&self, label: usize) -> Result<usize, String> {
        self.labels
            .get(&label)
            .copied()
            .ok_or_else(|| format!("Unknown IR label L{}", label))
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
        _ => false,
    }
}

fn numbers(
    left: Value,
    right: Value,
    op: impl FnOnce(f64, f64) -> f64,
) -> Result<Value, String> {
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
