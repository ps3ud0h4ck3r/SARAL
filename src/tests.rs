use crate::{bytecode, debugger, diagnostics, ir, lexer, lower, parser, stdlib};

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
        !matches!(instruction, bytecode::InstructionCode::Jump { target } if *target > bytecode.instructions.len())
            && !matches!(
                instruction,
                bytecode::InstructionCode::JumpIfFalse { target, .. } if *target > bytecode.instructions.len()
            )
    }));
}

#[test]
fn parses_function_definition_and_call() {
    let source = "FUNCTION greet(name):\n    SHOW \"Hello \" + name\nCALL greet(\"Akash\")\n";
    let program = parser::parse(&lexer::lex(source)).expect("function program should parse");
    assert_eq!(program.statements.len(), 2);
    assert!(matches!(
        program.statements[0],
        crate::ast::Statement::Function { .. }
    ));
    assert!(matches!(
        program.statements[1],
        crate::ast::Statement::Call { .. }
    ));
}

#[test]
fn lowers_function_call() {
    let source = "FUNCTION greet(name):\n    SHOW \"Hello \" + name\nCALL greet(\"Akash\")\n";
    let ast = parser::parse(&lexer::lex(source)).expect("program should parse");
    let ir = lower::lower(&ast);
    assert!(ir
        .instructions
        .iter()
        .any(|i| matches!(i, ir::Instruction::FunctionStart { .. })));
    assert!(ir
        .instructions
        .iter()
        .any(|i| matches!(i, ir::Instruction::Call { .. })));
    assert!(ir
        .instructions
        .iter()
        .any(|i| matches!(i, ir::Instruction::Return)));
}

#[test]
fn compiles_function_call_to_bytecode() {
    let source = "FUNCTION greet:\n    SHOW \"Hello\"\nCALL greet\n";
    let ast = parser::parse(&lexer::lex(source)).expect("program should parse");
    let ir = lower::lower(&ast);
    let bytecode = bytecode::compile(&ir).expect("function should compile");
    assert!(bytecode
        .instructions
        .iter()
        .any(|i| matches!(i, bytecode::InstructionCode::Call { .. })));
    assert!(bytecode
        .instructions
        .iter()
        .any(|i| matches!(i, bytecode::InstructionCode::Return)));
}

#[test]
fn rejects_wrong_function_argument_count() {
    let source = "FUNCTION greet(name):\n    SHOW name\nCALL greet\n";
    let ast = parser::parse(&lexer::lex(source)).expect("program should parse");
    let ir = lower::lower(&ast);
    let error = bytecode::compile(&ir).expect_err("argument mismatch should fail");
    assert!(error.contains("expects 1 argument(s), got 0"));
}

#[test]
fn parses_list_and_for_loop() {
    let source =
        "SET students = [\"Riya\", \"Aman\"]\nFOR student IN students:\n    SHOW student\n";
    let program = parser::parse(&lexer::lex(source)).expect("list and FOR should parse");
    assert!(matches!(
        program.statements[0],
        crate::ast::Statement::Set { .. }
    ));
    assert!(matches!(
        program.statements[1],
        crate::ast::Statement::For { .. }
    ));
}

#[test]
fn lowers_list_operations() {
    let source = "SET students = [\"Riya\", \"Aman\"]\nSHOW students[0]\n";
    let ast = parser::parse(&lexer::lex(source)).expect("list should parse");
    let ir = lower::lower(&ast);
    assert!(ir
        .instructions
        .iter()
        .any(|i| matches!(i, ir::Instruction::MakeList { .. })));
    assert!(ir
        .instructions
        .iter()
        .any(|i| matches!(i, ir::Instruction::Index { .. })));
}

#[test]
fn compiles_list_operations_to_bytecode() {
    let source =
        "SET students = [\"Riya\", \"Aman\"]\nFOR student IN students:\n    SHOW student\n";
    let ast = parser::parse(&lexer::lex(source)).expect("list loop should parse");
    let ir = lower::lower(&ast);
    let bytecode = bytecode::compile(&ir).expect("list loop should compile");
    assert!(bytecode
        .instructions
        .iter()
        .any(|i| matches!(i, bytecode::InstructionCode::MakeList { .. })));
    assert!(bytecode
        .instructions
        .iter()
        .any(|i| matches!(i, bytecode::InstructionCode::Index { .. })));
    assert!(bytecode
        .instructions
        .iter()
        .any(|i| matches!(i, bytecode::InstructionCode::Length { .. })));
}

#[test]
fn diagnostics_catch_unclosed_string() {
    let error = diagnostics::validate("SHOW \"Hello\n").expect_err("should reject unclosed string");
    assert_eq!(error.line, 1);
    assert!(error.message.contains("Unclosed string"));
}

#[test]
fn diagnostics_catch_bad_indentation() {
    let error = diagnostics::validate("IF TRUE:\n   SHOW \"x\"\n")
        .expect_err("should reject invalid indentation");
    assert_eq!(error.line, 2);
    assert!(error.message.contains("multiples of 4"));
}

#[test]
fn diagnostics_catch_unknown_character() {
    let error = diagnostics::validate("SHOW @\n").expect_err("should reject unknown character");
    assert_eq!(error.column, 6);
    assert!(error.message.contains("Unknown character"));
}

#[test]
fn parses_and_compiles_drawing() {
    let source = "DRAW CIRCLE 100 AT 100 120\nDRAW RECTANGLE 200 120 AT 300 240\n";
    let ast = parser::parse(&lexer::lex(source)).expect("drawing should parse");
    assert!(matches!(
        ast.statements[0],
        crate::ast::Statement::DrawCircle { .. }
    ));
    assert!(matches!(
        ast.statements[1],
        crate::ast::Statement::DrawRectangle { .. }
    ));

    let ir = lower::lower(&ast);
    assert!(ir
        .instructions
        .iter()
        .any(|i| matches!(i, ir::Instruction::DrawCircle { .. })));
    assert!(ir
        .instructions
        .iter()
        .any(|i| matches!(i, ir::Instruction::DrawRectangle { .. })));

    let bytecode = bytecode::compile(&ir).expect("drawing should compile");
    assert!(bytecode
        .instructions
        .iter()
        .any(|i| matches!(i, bytecode::InstructionCode::DrawCircle { .. })));
    assert!(bytecode
        .instructions
        .iter()
        .any(|i| matches!(i, bytecode::InstructionCode::DrawRectangle { .. })));
}

#[test]
fn parses_and_compiles_animation_controls() {
    let source = "REPEAT 3 TIMES:\n    CLEAR SCREEN\n    DRAW CIRCLE 30 AT 100 200\n    WAIT 16\n";
    let ast = parser::parse(&lexer::lex(source)).expect("animation should parse");
    let ir = lower::lower(&ast);
    assert!(ir
        .instructions
        .iter()
        .any(|i| matches!(i, ir::Instruction::ClearScreen)));
    assert!(ir
        .instructions
        .iter()
        .any(|i| matches!(i, ir::Instruction::Wait(_))));
    let bytecode = bytecode::compile(&ir).expect("animation should compile");
    assert!(bytecode
        .instructions
        .iter()
        .any(|i| matches!(i, bytecode::InstructionCode::ClearScreen)));
    assert!(bytecode
        .instructions
        .iter()
        .any(|i| matches!(i, bytecode::InstructionCode::Wait(_))));
}

#[test]
fn parses_and_compiles_keyboard_input() {
    let source = "REPEAT 2 TIMES:\n    IF KEY PRESSED \"RIGHT\":\n        SHOW \"right\"\n";
    let ast = parser::parse(&lexer::lex(source)).expect("keyboard input should parse");
    assert!(matches!(
        ast.statements[0],
        crate::ast::Statement::Repeat { .. }
    ));
    let ir = lower::lower(&ast);
    assert!(ir
        .instructions
        .iter()
        .any(|i| matches!(i, ir::Instruction::KeyPressed { .. })));
    let bytecode = bytecode::compile(&ir).expect("keyboard input should compile");
    assert!(bytecode
        .instructions
        .iter()
        .any(|i| matches!(i, bytecode::InstructionCode::KeyPressed { .. })));
}


#[test]
fn parses_and_compiles_game_primitives() {
    let source = "GAME \"Catch Star\":\n    PLAYER hero\n    OBJECT star\n    POSITION hero AT 100 200\n    MOVE star TO 300 250\n";
    let ast = parser::parse(&lexer::lex(source)).expect("game should parse");
    let ir = lower::lower(&ast);
    assert!(ir.instructions.iter().any(|i| matches!(i, crate::ir::Instruction::GameStart { .. })));
    assert!(ir.instructions.iter().any(|i| matches!(i, crate::ir::Instruction::CreatePlayer { .. })));
    assert!(ir.instructions.iter().any(|i| matches!(i, crate::ir::Instruction::CreateObject { .. })));
    assert!(ir.instructions.iter().any(|i| matches!(i, crate::ir::Instruction::Position { .. })));
    assert!(ir.instructions.iter().any(|i| matches!(i, crate::ir::Instruction::Move { .. })));
    let bytecode = bytecode::compile(&ir).expect("game should compile");
    assert!(bytecode.instructions.iter().any(|i| matches!(i, bytecode::InstructionCode::Move { .. })));
}


#[test]
fn parses_complete_game_mechanics() {
    let source = "GAME \"Runner\":\n    PLAYER hero\n    OBJECT star\n    POSITION hero AT 100 100\n    POSITION star AT 140 100\n    VELOCITY star 2 0\n    BOUNDARY star 0 800 0 600\n    LIVES 3\n    SCORE 10\n    IF hero TOUCHES star:\n        SCORE 10\n        GAME OVER\n    RESTART\n";
    let ast = parser::parse(&lexer::lex(source)).expect("game mechanics should parse");
    let ir = lower::lower(&ast);
    assert!(ir.instructions.iter().any(|i| matches!(i, ir::Instruction::Touches { .. })));
    assert!(ir.instructions.iter().any(|i| matches!(i, ir::Instruction::Velocity { .. })));
    assert!(ir.instructions.iter().any(|i| matches!(i, ir::Instruction::Boundary { .. })));
    assert!(ir.instructions.iter().any(|i| matches!(i, ir::Instruction::Score(_))));
    assert!(ir.instructions.iter().any(|i| matches!(i, ir::Instruction::Lives(_))));
    assert!(ir.instructions.iter().any(|i| matches!(i, ir::Instruction::GameOver)));
    assert!(ir.instructions.iter().any(|i| matches!(i, ir::Instruction::Restart)));
    assert!(ir.instructions.iter().any(|i| matches!(i, ir::Instruction::Random { .. })) == false);
    bytecode::compile(&ir).expect("complete game should compile");
}

#[test]
fn parses_random_expression() {
    let ast = parser::parse(&lexer::lex("SET x = RANDOM 800\n")).expect("random should parse");
    let ir = lower::lower(&ast);
    assert!(ir.instructions.iter().any(|i| matches!(i, ir::Instruction::Random { .. })));
}


#[test]
fn parses_and_compiles_phase6_assets() {
    let source = "SPRITE hero \"assets/hero.png\"\nBACKGROUND \"assets/bg.png\"\nSOUND \"assets/hit.wav\"\nMUSIC \"assets/theme.ogg\"\nSTOP MUSIC\nSCENE Main:\n    SHOW \"ready\"\n";
    let ast = parser::parse(&lexer::lex(source)).expect("assets should parse");
    let ir = lower::lower(&ast);
    assert!(ir.instructions.iter().any(|i| matches!(i, ir::Instruction::Sprite { .. })));
    assert!(ir.instructions.iter().any(|i| matches!(i, ir::Instruction::Background { .. })));
    assert!(ir.instructions.iter().any(|i| matches!(i, ir::Instruction::Sound { .. })));
    assert!(ir.instructions.iter().any(|i| matches!(i, ir::Instruction::Music { .. })));
    assert!(ir.instructions.iter().any(|i| matches!(i, ir::Instruction::StopMusic)));
    assert!(ir.instructions.iter().any(|i| matches!(i, ir::Instruction::SceneStart { .. })));
    bytecode::compile(&ir).expect("assets should compile");
}


#[test]
fn parses_and_compiles_phase7_events() {
    let source = "WHEN START:\n    SHOW \"started\"\n\nWHEN UPDATE:\n    SHOW \"tick\"\n\nWHEN KEY PRESSED \"SPACE\":\n    SHOW \"jump\"\n\nWHEN hero TOUCHES star:\n    SCORE 10\n\nWHEN CLICKED:\n    SHOW \"click\"\n\nWHEN TIMER 1000:\n    SHOW \"timer\"\n\nWHEN \"LEVEL_UP\":\n    SHOW \"custom\"\n\nEMIT \"LEVEL_UP\"\n";
    let ast = parser::parse(&lexer::lex(source)).expect("events should parse");
    let ir = lower::lower(&ast);
    assert!(ir.instructions.iter().any(|i| matches!(i, ir::Instruction::EventStart { .. })));
    assert!(ir.instructions.iter().any(|i| matches!(i, ir::Instruction::Emit(_))));
    let bytecode = bytecode::compile(&ir).expect("events should compile");
    assert!(bytecode.instructions.iter().any(|i| matches!(i, bytecode::InstructionCode::EventHandler { .. })));
    assert!(bytecode.instructions.iter().any(|i| matches!(i, bytecode::InstructionCode::EventReturn)));
}

#[test]
fn parses_custom_event_identifier() {
    let source = "WHEN LEVEL_UP:\n    SHOW \"level up\"\n";
    let ast = parser::parse(&lexer::lex(source)).expect("custom event should parse");
    assert!(matches!(ast.statements[0], crate::ast::Statement::When { .. }));
}


#[test]
fn parses_and_compiles_phase8_quiz() {
    let source = r#"QUIZ "Science Challenge":
    QUESTION "Which planet is known as the Red Planet?"
    RANDOMIZE
    OPTIONS:
        "Earth"
        "Mars"
        "Jupiter"
        "Venus"
    ANSWER "Mars"
    POINTS 10
    TIMER 30000
"#;
    let ast = parser::parse(&lexer::lex(source)).expect("quiz should parse");
    let ir = lower::lower(&ast);
    assert!(ir.instructions.iter().any(|i| matches!(i, ir::Instruction::QuizStart { .. })));
    assert!(ir.instructions.iter().any(|i| matches!(i, ir::Instruction::QuizQuestion { .. })));
    assert!(ir.instructions.iter().any(|i| matches!(i, ir::Instruction::QuizOptions { .. })));
    assert!(ir.instructions.iter().any(|i| matches!(i, ir::Instruction::QuizAnswer { .. })));
    assert!(ir.instructions.iter().any(|i| matches!(i, ir::Instruction::QuizScore { .. })));
    assert!(ir.instructions.iter().any(|i| matches!(i, ir::Instruction::QuizTimer { .. })));
    assert!(ir.instructions.iter().any(|i| matches!(i, ir::Instruction::QuizRandomize)));
    let bytecode = bytecode::compile(&ir).expect("quiz should compile");
    assert!(bytecode.instructions.iter().any(|i| matches!(i, bytecode::InstructionCode::QuizOptions { .. })));
}

#[test]
fn parses_and_compiles_phase8_flashcard_and_lesson() {
    let source = r#"LESSON "Fractions":
    SHOW "A fraction represents a part of a whole."
FLASHCARD "What is 1/2?" "One half."
"#;
    let ast = parser::parse(&lexer::lex(source)).expect("lesson and flashcard should parse");
    let ir = lower::lower(&ast);
    assert!(ir.instructions.iter().any(|i| matches!(i, ir::Instruction::LessonStart { .. })));
    assert!(ir.instructions.iter().any(|i| matches!(i, ir::Instruction::Flashcard { .. })));
    bytecode::compile(&ir).expect("lesson and flashcard should compile");
}


#[test]
fn parses_and_compiles_phase9_bot() {
    let source = r#"BOT "Study Buddy":
    WHEN USER SAYS "hello":
        REPLY "Hello! How can I help?"
    WHEN USER SAYS "name":
        REPLY "I am Study Buddy."
    WHEN USER SAYS "remember":
        REMEMBER student = ANSWER
        REPLY "I will remember that."

"#;
    let ast = parser::parse(&lexer::lex(source)).expect("bot should parse");
    let ir = lower::lower(&ast);
    assert!(ir.instructions.iter().any(|i| matches!(i, ir::Instruction::BotStart { .. })));
    assert!(ir.instructions.iter().any(|i| matches!(i, ir::Instruction::UserSaysHandler { .. })));
    assert!(ir.instructions.iter().any(|i| matches!(i, ir::Instruction::Reply(_))));
    assert!(ir.instructions.iter().any(|i| matches!(i, ir::Instruction::Remember { .. })));
    let bytecode = bytecode::compile(&ir).expect("bot should compile");
    assert!(bytecode.instructions.iter().any(|i| matches!(i, bytecode::InstructionCode::UserSaysHandler { .. })));
}

#[test]
fn parses_bot_conditions_and_multiple_replies() {
    let source = r#"BOT "Tutor":
    WHEN USER SAYS "hello":
        IF TRUE:
            REPLY "Hi!"
            REPLY "Welcome!"
"#;
    let ast = parser::parse(&lexer::lex(source)).expect("conditional bot should parse");
    let ir = lower::lower(&ast);
    assert!(ir.instructions.iter().filter(|i| matches!(i, ir::Instruction::Reply(_))).count() == 2);
    bytecode::compile(&ir).expect("conditional bot should compile");
}


#[test]
fn parses_and_compiles_phase10_math() {
    let source = r#"SET x = 2
CALCULATE 2 + 3 * 4
CALCULATE (2 + 3) * 4
CALCULATE 2 ^ 3
CALCULATE SQRT(81)
CALCULATE SIN(PI() / 2)
CALCULATE MEAN([10, 20, 30])
CALCULATE AREA_CIRCLE(5)
"#;
    let ast = parser::parse(&lexer::lex(source)).expect("math should parse");
    let ir = lower::lower(&ast);
    assert!(ir.instructions.iter().any(|i| matches!(i, ir::Instruction::MathCall { name, .. } if name == "SQRT")));
    assert!(ir.instructions.iter().any(|i| matches!(i, ir::Instruction::MathCall { name, .. } if name == "MEAN")));
    assert!(ir.instructions.iter().any(|i| matches!(i, ir::Instruction::Binary { operator: crate::ast::BinaryOperator::Power, .. })));
    bytecode::compile(&ir).expect("math should compile");
}

#[test]
fn parses_and_compiles_phase10_solve_and_graph() {
    let source = r#"SOLVE 2 * x + 5 = 17
GRAPH [0, 1, 2, 3] TO [0, 1, 4, 9]
"#;
    let ast = parser::parse(&lexer::lex(source)).expect("solve and graph should parse");
    assert!(matches!(ast.statements[0], crate::ast::Statement::Solve { .. }));
    let ir = lower::lower(&ast);
    assert!(ir.instructions.iter().any(|i| matches!(i, ir::Instruction::Solve { variable, .. } if variable == "x")));
    assert!(ir.instructions.iter().any(|i| matches!(i, ir::Instruction::Graph { .. })));
    bytecode::compile(&ir).expect("solve and graph should compile");
}

#[test]
fn parses_variable_equation() {
    let ast = parser::parse(&lexer::lex("SOLVE 3 * x + 2 = x + 10\n")).expect("equation should parse");
    match &ast.statements[0] {
        crate::ast::Statement::Solve { variable, a, b, c, d } => {
            assert_eq!(variable, "x");
            assert!((*a - 3.0).abs() < 1e-9);
            assert!((*b - 2.0).abs() < 1e-9);
            assert!((*c - 1.0).abs() < 1e-9);
            assert!((*d - 10.0).abs() < 1e-9);
        }
        _ => panic!("expected SOLVE"),
    }
}


#[test]
fn phase11_standard_library_parses() {
    let source = r#"SET text = "  Saral  "
SHOW LENGTH(text)
SHOW UPPER(text)
SHOW LOWER(text)
SHOW TRIM(text)
SHOW CONTAINS(text, "Sar")
SHOW REPLACE(text, "Saral", "SARAL")
SHOW SUBSTRING(text, 2, 7)
SHOW SPLIT("a,b,c", ",")
SHOW JOIN(["a", "b", "c"], "-")
SHOW SORT([3, 1, 2])
SHOW REVERSE([1, 2, 3])
SHOW ADD([1, 2], 3)
SHOW REMOVE([1, 2, 3], 1)
SHOW CHOICE(["a", "b"])
SHOW RANDOM_ITEM(["a", "b"])
SHOW RANDOM_INT(1, 10)
SHOW TIME()
SHOW DATE()
SHOW NOW()
SHOW YEAR()
SHOW MONTH()
SHOW DAY()
SHOW TO_NUMBER("42")
SHOW TO_STRING(42)
SHOW TO_BOOL("true")
SHOW TYPE_OF([1, 2])
SHOW JSON_PARSE("[1, 2, 3]")
SHOW JSON_STRINGIFY([1, 2, 3])
SHOW JSON_GET("{\"student\":{\"name\":\"Riya\"}}", "student.name")
"#;
    let ast = parser::parse(&lexer::lex(source)).expect("standard library should parse");
    let ir = lower::lower(&ast);
    assert!(ir.instructions.iter().filter(|i| matches!(i, ir::Instruction::MathCall { .. })).count() >= 20);
    bytecode::compile(&ir).expect("standard library should compile");
}

#[test]
fn phase11_standard_library_executes_core_helpers() {
    assert_eq!(stdlib::call("LENGTH", vec![ir::Value::String("SARAL".into())], &mut 1).unwrap(), ir::Value::Number(5.0));
    assert_eq!(stdlib::call("UPPER", vec![ir::Value::String("saral".into())], &mut 1).unwrap(), ir::Value::String("SARAL".into()));
    assert_eq!(stdlib::call("CONTAINS", vec![ir::Value::String("hello saral".into()), ir::Value::String("saral".into())], &mut 1).unwrap(), ir::Value::Boolean(true));
    assert_eq!(stdlib::call("ADD", vec![ir::Value::List(vec![ir::Value::Number(1.0)]), ir::Value::Number(2.0)], &mut 1).unwrap(), ir::Value::List(vec![ir::Value::Number(1.0), ir::Value::Number(2.0)]));
    assert_eq!(stdlib::call("JSON_GET", vec![ir::Value::String("{\"name\":\"Riya\"}".into()), ir::Value::String("name".into())], &mut 1).unwrap(), ir::Value::String("Riya".into()));
    assert_eq!(stdlib::call("TO_BOOL", vec![ir::Value::String("true".into())], &mut 1).unwrap(), ir::Value::Boolean(true));
}

#[test]
fn phase11_file_helpers_work() {
    let path = std::env::temp_dir().join("saral_phase11_test.txt");
    let path = path.to_string_lossy().to_string();
    assert_eq!(stdlib::call("WRITE_FILE", vec![ir::Value::String(path.clone()), ir::Value::String("Hello".into())], &mut 1).unwrap(), ir::Value::Boolean(true));
    assert_eq!(stdlib::call("FILE_EXISTS", vec![ir::Value::String(path.clone())], &mut 1).unwrap(), ir::Value::Boolean(true));
    assert_eq!(stdlib::call("READ_FILE", vec![ir::Value::String(path.clone())], &mut 1).unwrap(), ir::Value::String("Hello".into()));
    assert_eq!(stdlib::call("APPEND_FILE", vec![ir::Value::String(path.clone()), ir::Value::String(" SARAL".into())], &mut 1).unwrap(), ir::Value::Boolean(true));
    assert_eq!(stdlib::call("READ_FILE", vec![ir::Value::String(path.clone())], &mut 1).unwrap(), ir::Value::String("Hello SARAL".into()));
    let _ = std::fs::remove_file(path);
}


#[test]
fn phase12_diagnostics_have_error_codes_and_locations() {
    let error = diagnostics::validate("SET x = 12.4.5\n").expect_err("invalid number should fail");
    assert_eq!(error.code, "S2002");
    assert_eq!(error.line, 1);
    assert!(error.column > 0);
}

#[test]
fn phase12_diagnostics_warn_about_busy_wait() {
    let warnings = diagnostics::warnings("WAIT 0\n");
    assert_eq!(warnings.len(), 1);
    assert_eq!(warnings[0].code, "S3002");
}

#[test]
fn phase12_debug_options_are_available() {
    let options = debugger::DebugOptions { trace: true, inspect: true, breakpoint: Some(3) };
    assert!(options.trace);
    assert!(options.inspect);
    assert_eq!(options.breakpoint, Some(3));
}


#[test]
fn source_lines_follow_nested_statements_into_bytecode() {
    let source = "REPEAT 2 TIMES:\n    SHOW \"outer\"\n\n# keep this physical line\n    IF TRUE:\n        SHOW \"inner\"\n";
    let ast = parser::parse(&lexer::lex(source)).expect("program should parse");
    assert_eq!(ast.statement_lines, vec![1, 2, 5, 6]);

    let ir = lower::lower(&ast);
    assert_eq!(ir.instruction_lines.len(), ir.instructions.len());
    assert!(ir.instruction_lines.iter().any(|line| *line == 2));
    assert!(ir.instruction_lines.iter().any(|line| *line == 4));

    let bytecode = bytecode::compile(&ir).expect("program should compile");
    assert_eq!(bytecode.instruction_lines.len(), bytecode.instructions.len());
    assert!(bytecode.instruction_lines.iter().any(|line| *line == 2));
    assert!(bytecode.instruction_lines.iter().any(|line| *line == 4));
}
