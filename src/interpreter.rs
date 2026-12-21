use std::collections::HashMap;
use std::io::{self, Write};

use crate::ast::{BinaryOperator, Expr, Program, Statement};

#[derive(Debug, Clone)]
enum Value {
    String(String),
    Number(f64),
    Boolean(bool),
}

impl std::fmt::Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Value::String(v) => write!(f, "{}", v),
            Value::Number(v) if v.fract() == 0.0 => write!(f, "{:.0}", v),
            Value::Number(v) => write!(f, "{}", v),
            Value::Boolean(v) => write!(f, "{}", v),
        }
    }
}

pub fn run(program: &Program) -> Result<(), String> {
    let mut env = HashMap::new();
    execute(&program.statements, &mut env)
}

fn execute(statements: &[Statement], env: &mut HashMap<String, Value>) -> Result<(), String> {
    for statement in statements {
        match statement {
            Statement::Show(expr) => println!("{}", evaluate(expr, env)?),
            Statement::Set { name, value } => {
                let evaluated = evaluate(value, env)?;
                env.insert(name.clone(), evaluated);
            }
            Statement::Ask(prompt) => {
                print!("{}", evaluate(prompt, env)?);
                io::stdout()
                    .flush()
                    .map_err(|e| format!("Could not flush output: {}", e))?;
                let mut input = String::new();
                io::stdin()
                    .read_line(&mut input)
                    .map_err(|e| format!("Could not read input: {}", e))?;
                env.insert("ANSWER".into(), Value::String(input.trim_end().to_string()));
            }
            Statement::Calculate(expr) => println!("{}", evaluate(expr, env)?),
            Statement::Repeat { count, body } => {
                let times = match evaluate(count, env)? {
                    Value::Number(n) if n >= 0.0 && n.fract() == 0.0 => n as usize,
                    _ => return Err("REPEAT count must be a non-negative whole number".into()),
                };
                for _ in 0..times {
                    execute(body, env)?;
                }
            }
            Statement::If {
                condition,
                then_branch,
                else_branch,
            } => match evaluate(condition, env)? {
                Value::Boolean(true) => execute(then_branch, env)?,
                Value::Boolean(false) => execute(else_branch, env)?,
                _ => return Err("IF condition must be TRUE or FALSE".into()),
            },
        }
    }
    Ok(())
}

fn evaluate(expr: &Expr, env: &HashMap<String, Value>) -> Result<Value, String> {
    match expr {
        Expr::String(v) => Ok(Value::String(v.clone())),
        Expr::Number(v) => Ok(Value::Number(*v)),
        Expr::Boolean(v) => Ok(Value::Boolean(*v)),
        Expr::Identifier(name) => env
            .get(name)
            .cloned()
            .ok_or_else(|| format!("Unknown variable '{}'", name)),
        Expr::Binary {
            left,
            operator,
            right,
        } => binary(
            evaluate(left, env)?,
            *operator,
            evaluate(right, env)?,
        ),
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
            match (&left, &right) {
                (_, Value::Number(0.0)) => return Err("Cannot divide by zero".into()),
                _ => {}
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
