use crate::{bytecode, ir, lexer, lower, parser};

#[test]
fn lexes_core_keywords() {
    let tokens = lexer::lex("SHOW 10\nASK \"Name\"\nREPEAT 3 TIMES:\n    SHOW \"x\"\n");
    assert!(tokens.iter().any(|t| matches!(t, lexer::Token::Show)));
    assert!(tokens.iter().any(|t| matches!(t, lexer::Token::Ask)));
    assert!(tokens.iter().any(|t| matches!(t, lexer::Token::Repeat)));
    assert!(tokens.iter().any(|t| matches!(t, lexer::Token::Indent)));
    assert!(tokens.iter().any(|t| matches!(t, lexer::Token::Dedent)));
}

#[test]
fn parses_repeat_block() {
    let tokens = lexer::lex("REPEAT 3 TIMES:\n    SHOW \"SARAL\"\n");
    let program = parser::parse(&tokens).expect("program should parse");
    assert_eq!(program.statements.len(), 1);
}

#[test]
fn parses_if_else() {
    let source =
        "SET marks = 87\nIF marks >= 75:\n    SHOW \"Good\"\nELSE:\n    SHOW \"Practice\"\n";
    let tokens = lexer::lex(source);
    let program = parser::parse(&tokens).expect("if/else should parse");
    assert_eq!(program.statements.len(), 2);
}

#[test]
fn comments_are_ignored() {
    let tokens = lexer::lex("# comment\nSHOW \"hello\" # inline comment\n");
    assert_eq!(
        tokens
            .iter()
            .filter(|t| matches!(t, lexer::Token::Show))
            .count(),
        1
    );
}

#[test]
fn lowers_basic_program() {
    let source = "SET marks = 87\nSHOW marks\n";
    let ast = parser::parse(&lexer::lex(source)).expect("program should parse");
    let ir = lower::lower(&ast);

    assert!(matches!(ir.instructions[0], ir::Instruction::Store { .. }));
    assert!(matches!(
        ir.instructions[1],
        ir::Instruction::Print(ir::Operand::Variable(ref name)) if name == "marks"
    ));
}

#[test]
fn lowers_if_and_repeat_to_control_flow() {
    let source = "REPEAT 2 TIMES:\n    IF TRUE:\n        SHOW \"x\"\n";
    let ast = parser::parse(&lexer::lex(source)).expect("program should parse");
    let ir = lower::lower(&ast);

    assert!(ir
        .instructions
        .iter()
        .any(|i| matches!(i, ir::Instruction::Jump { .. })));
    assert!(ir
        .instructions
        .iter()
        .any(|i| matches!(i, ir::Instruction::JumpIfFalse { .. })));
    assert!(ir
        .instructions
        .iter()
        .any(|i| matches!(i, ir::Instruction::Label(_))));
}

#[test]
fn lowers_expression_into_binary_instruction() {
    let source = "CALCULATE 25 + 15 * 2\n";
    let ast = parser::parse(&lexer::lex(source)).expect("program should parse");
    let ir = lower::lower(&ast);

    assert!(ir.instructions.iter().any(|i| matches!(
        i,
        ir::Instruction::Binary {
            operator: crate::ast::BinaryOperator::Multiply,
            ..
        }
    )));
    assert!(ir.instructions.iter().any(|i| matches!(
        i,
        ir::Instruction::Binary {
            operator: crate::ast::BinaryOperator::Add,
            ..
        }
    )));
}

#[test]
fn compiles_ir_to_bytecode_without_labels() {
    let source = "REPEAT 2 TIMES:\n    SHOW \"SARAL\"\n";
    let ast = parser::parse(&lexer::lex(source)).expect("program should parse");
    let ir = lower::lower(&ast);
    let bytecode = bytecode::compile(&ir).expect("IR should compile to bytecode");

    assert!(!bytecode.instructions.is_empty());
    assert!(bytecode.instructions.iter().all(|instruction| {
        !matches!(instruction, bytecode::InstructionCode::Jump { target } if *target >= bytecode.instructions.len())
            && !matches!(
                instruction,
                bytecode::InstructionCode::JumpIfFalse { target, .. } if *target >= bytecode.instructions.len()
            )
    }));
}
