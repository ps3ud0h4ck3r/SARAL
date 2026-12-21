use std::collections::HashMap;
use crate::ast::{BinaryOperator, Expr, Program, Statement};

#[derive(Debug, Clone)]
enum Value { String(String), Number(f64), Boolean(bool) }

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
    execute(&program.statements, &mut HashMap::new())
}

fn execute(statements: &[Statement], env: &mut HashMap<String, Value>) -> Result<(), String> {
    for statement in statements {
        match statement {
            Statement::Show(expr) => println!("{}", evaluate(expr, env)?),
            Statement::Set { name, value } => { env.insert(name.clone(), evaluate(value, env)?); }
            Statement::If { condition, then_branch, else_branch } => match evaluate(condition, env)? {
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
        Expr::Identifier(name) => env.get(name).cloned().ok_or_else(|| format!("Unknown variable '{}'", name)),
        Expr::Binary { left, operator, right } => binary(evaluate(left, env)?, *operator, evaluate(right, env)?),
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
        Subtract => numbers(left, right, |a,b| a-b),
        Multiply => numbers(left, right, |a,b| a*b),
        Divide => numbers(left, right, |a,b| a/b),
        Modulo => numbers(left, right, |a,b| a%b),
        Equal => Ok(Value::Boolean(left.to_string() == right.to_string())),
        NotEqual => Ok(Value::Boolean(left.to_string() != right.to_string())),
        Greater => compare_numbers(left, right, |a,b| a>b),
        GreaterEqual => compare_numbers(left, right, |a,b| a>=b),
        Less => compare_numbers(left, right, |a,b| a<b),
        LessEqual => compare_numbers(left, right, |a,b| a<=b),
    }
}

fn numbers(left: Value, right: Value, op: impl FnOnce(f64, f64) -> f64) -> Result<Value, String> {
    match (left, right) {
        (Value::Number(a), Value::Number(b)) => Ok(Value::Number(op(a,b))),
        _ => Err("This operator requires numbers".into()),
    }
}

fn compare_numbers(left: Value, right: Value, op: impl FnOnce(f64, f64) -> bool) -> Result<Value, String> {
    match (left, right) {
        (Value::Number(a), Value::Number(b)) => Ok(Value::Boolean(op(a,b))),
        _ => Err("Comparison requires numbers".into()),
    }
}
