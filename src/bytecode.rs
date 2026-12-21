use crate::ast::BinaryOperator;
use crate::ir::{Instruction, Operand, Program as IrProgram};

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
    Binary {
        destination: usize,
        left: Operand,
        operator: BinaryOperator,
        right: Operand,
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
    },
    Return,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Program {
    pub instructions: Vec<InstructionCode>,
}

pub fn compile(ir: &IrProgram) -> Result<Program, String> {
    let mut labels = std::collections::HashMap::new();
    let mut functions = std::collections::HashMap::new();
    let mut pc = 0usize;

    for instruction in &ir.instructions {
        if let Instruction::Label(label) = instruction {
            labels.insert(*label, pc);
        } else if let Instruction::FunctionStart { name } = instruction {
            functions.insert(name.clone(), pc + 1);
            pc += 1;
        } else {
            pc += 1;
        }
    }

    let mut instructions = Vec::new();

    for instruction in &ir.instructions {
        let bytecode = match instruction {
            Instruction::Load { destination, value } => InstructionCode::Load {
                destination: *destination,
                value: value.clone(),
            },
            Instruction::Store { name, value } => InstructionCode::Store {
                name: name.clone(),
                value: value.clone(),
            },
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
            Instruction::Call { name } => InstructionCode::Call {
                target: *functions
                    .get(name)
                    .ok_or_else(|| format!("Unknown function '{}'", name))?,
            },
            Instruction::Return => InstructionCode::Return,
            Instruction::Label(_) => continue,
        };

        instructions.push(bytecode);
    }

    Ok(Program { instructions })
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
            InstructionCode::Binary {
                destination,
                left,
                operator,
                right,
            } => write!(f, "%{} = {} {} {}", destination, left, operator, right),
            InstructionCode::Print(value) => write!(f, "PRINT {}", value),
            InstructionCode::Input { prompt, target } => {
                write!(f, "INPUT {} -> {}", prompt, target)
            }
            InstructionCode::Jump { target } => write!(f, "JUMP {}", target),
            InstructionCode::JumpIfFalse { condition, target } => {
                write!(f, "JUMP_IF_FALSE {} {}", condition, target)
            }
            InstructionCode::Call { target } => write!(f, "CALL {}", target),
            InstructionCode::Return => write!(f, "RETURN"),
        }
    }
}
