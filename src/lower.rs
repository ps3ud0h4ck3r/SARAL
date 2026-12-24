use crate::ast::{Event, Expr, Program as AstProgram, Statement};
use crate::ir::{Instruction, Operand, Program, Value};

pub fn lower(program: &AstProgram) -> Program {
    let mut lowerer = Lowerer {
        instructions: Vec::new(),
        next_temp: 0,
        next_label: 0,
        next_event: 0,
        source_lines: program.statement_lines.clone(),
        source_cursor: 0,
        ranges: Vec::new(),
    };

    let has_functions = program
        .statements
        .iter()
        .any(|s| matches!(s, Statement::Function { .. }));
    let end_functions = if has_functions {
        Some(lowerer.label())
    } else {
        None
    };

    for statement in &program.statements {
        if !matches!(statement, Statement::Function { .. }) {
            lowerer.lower_statement(statement);
        }
    }

    if let Some(end) = end_functions {
        lowerer.instructions.push(Instruction::Jump { target: end });
        for statement in &program.statements {
            if let Statement::Function {
                name,
                parameters,
                body,
            } = statement
            {
                lowerer.next_statement_line();
                lowerer.instructions.push(Instruction::FunctionStart {
                    name: name.clone(),
                    parameters: parameters.clone(),
                });
                for statement in body {
                    lowerer.lower_statement(statement);
                }
                lowerer.instructions.push(Instruction::Return);
            }
        }
        lowerer.instructions.push(Instruction::Label(end));
    }

    let instruction_lines = lowerer.build_instruction_lines();
    Program {
        instructions: lowerer.instructions,
        instruction_lines,
    }
}

struct Lowerer {
    instructions: Vec<Instruction>,
    next_temp: usize,
    next_label: usize,
    next_event: usize,
    source_lines: Vec<usize>,
    source_cursor: usize,
    ranges: Vec<(usize, usize, usize)>,
}

impl Lowerer {
    fn temp(&mut self) -> usize {
        let id = self.next_temp;
        self.next_temp += 1;
        id
    }

    fn label(&mut self) -> usize {
        let id = self.next_label;
        self.next_label += 1;
        id
    }

    fn next_statement_line(&mut self) -> usize {
        let line = self.source_lines.get(self.source_cursor).copied().unwrap_or(1);
        self.source_cursor += 1;
        line
    }

    fn lower_statement(&mut self, statement: &Statement) {
        let line = self.next_statement_line();
        let start = self.instructions.len();
        self.lower_statement_inner(statement);
        let end = self.instructions.len();
        if start < end {
            self.ranges.push((start, end, line));
        }
    }

    fn lower_statement_inner(&mut self, statement: &Statement) {
        match statement {
            Statement::Show(expr) | Statement::Calculate(expr) => {
                let value = self.lower_expr(expr);
                self.instructions.push(Instruction::Print(value));
            }
            Statement::Solve { variable, a, b, c, d } => {
                self.instructions.push(Instruction::Solve {
                    variable: variable.clone(),
                    a: *a,
                    b: *b,
                    c: *c,
                    d: *d,
                });
            }
            Statement::Graph { x, y } => {
                let x = self.lower_expr(x);
                let y = self.lower_expr(y);
                self.instructions.push(Instruction::Graph { x, y });
            }
            Statement::Set { name, value } => {
                let value = self.lower_expr(value);
                self.instructions.push(Instruction::Store {
                    name: name.clone(),
                    value,
                });
            }
            Statement::Ask(prompt) => {
                let prompt = self.lower_expr(prompt);
                self.instructions.push(Instruction::Input {
                    prompt,
                    target: "ANSWER".into(),
                });
            }
            Statement::For {
                variable,
                collection,
                body,
            } => {
                let collection = self.lower_expr(collection);
                let counter = self.temp();
                let length = self.temp();
                let start = self.label();
                let end = self.label();

                self.instructions.push(Instruction::Load {
                    destination: counter,
                    value: Operand::Constant(Value::Number(0.0)),
                });
                self.instructions.push(Instruction::Length {
                    destination: length,
                    collection: collection.clone(),
                });
                self.instructions.push(Instruction::Label(start));

                let condition = self.temp();
                self.instructions.push(Instruction::Binary {
                    destination: condition,
                    left: Operand::Temporary(counter),
                    operator: crate::ast::BinaryOperator::Less,
                    right: Operand::Temporary(length),
                });
                self.instructions.push(Instruction::JumpIfFalse {
                    condition: Operand::Temporary(condition),
                    target: end,
                });

                let item = self.temp();
                self.instructions.push(Instruction::Index {
                    destination: item,
                    collection: collection.clone(),
                    index: Operand::Temporary(counter),
                });
                self.instructions.push(Instruction::Store {
                    name: variable.clone(),
                    value: Operand::Temporary(item),
                });

                for statement in body {
                    self.lower_statement(statement);
                }

                let next = self.temp();
                self.instructions.push(Instruction::Binary {
                    destination: next,
                    left: Operand::Temporary(counter),
                    operator: crate::ast::BinaryOperator::Add,
                    right: Operand::Constant(Value::Number(1.0)),
                });
                self.instructions.push(Instruction::Load {
                    destination: counter,
                    value: Operand::Temporary(next),
                });
                self.instructions.push(Instruction::Jump { target: start });
                self.instructions.push(Instruction::Label(end));
            }
            Statement::Repeat { count, body } => {
                let counter = self.temp();
                let start = self.label();
                let end = self.label();

                let count = self.lower_expr(count);
                self.instructions.push(Instruction::Load {
                    destination: counter,
                    value: count,
                });
                self.instructions.push(Instruction::Label(start));

                let condition = self.temp();
                self.instructions.push(Instruction::Binary {
                    destination: condition,
                    left: Operand::Temporary(counter),
                    operator: crate::ast::BinaryOperator::Greater,
                    right: Operand::Constant(Value::Number(0.0)),
                });
                self.instructions.push(Instruction::JumpIfFalse {
                    condition: Operand::Temporary(condition),
                    target: end,
                });

                for statement in body {
                    self.lower_statement(statement);
                }

                let next = self.temp();
                self.instructions.push(Instruction::Binary {
                    destination: next,
                    left: Operand::Temporary(counter),
                    operator: crate::ast::BinaryOperator::Subtract,
                    right: Operand::Constant(Value::Number(1.0)),
                });
                self.instructions.push(Instruction::Load {
                    destination: counter,
                    value: Operand::Temporary(next),
                });
                self.instructions.push(Instruction::Jump { target: start });
                self.instructions.push(Instruction::Label(end));
            }
            Statement::Game { name, body } => {
                let name = self.lower_expr(name);
                self.instructions.push(Instruction::GameStart { name });
                for statement in body {
                    self.lower_statement(statement);
                }
            }
            Statement::Player(name) => {
                self.instructions.push(Instruction::CreatePlayer { name: name.clone() });
            }
            Statement::Object(name) => {
                self.instructions.push(Instruction::CreateObject { name: name.clone() });
            }
            Statement::Position { name, x, y } => {
                let x = self.lower_expr(x);
                let y = self.lower_expr(y);
                self.instructions.push(Instruction::Position {
                    name: name.clone(),
                    x,
                    y,
                });
            }
            Statement::Velocity { name, x, y } => {
                let x = self.lower_expr(x); let y = self.lower_expr(y);
                self.instructions.push(Instruction::Velocity { name: name.clone(), x, y });
            }
            Statement::Boundary { name, min_x, max_x, min_y, max_y } => {
                let min_x = self.lower_expr(min_x); let max_x = self.lower_expr(max_x);
                let min_y = self.lower_expr(min_y); let max_y = self.lower_expr(max_y);
                self.instructions.push(Instruction::Boundary { name: name.clone(), min_x, max_x, min_y, max_y });
            }
            Statement::Score(value) => { let value = self.lower_expr(value); self.instructions.push(Instruction::Score(value)); }
            Statement::Lives(value) => { let value = self.lower_expr(value); self.instructions.push(Instruction::Lives(value)); }
            Statement::GameOver => self.instructions.push(Instruction::GameOver),
            Statement::Restart => self.instructions.push(Instruction::Restart),
            Statement::Move { name, x, y } => {
                let x = self.lower_expr(x);
                let y = self.lower_expr(y);
                self.instructions.push(Instruction::Move {
                    name: name.clone(),
                    x,
                    y,
                });
            }
            Statement::Call { name, arguments } => {
                let arguments = arguments.iter().map(|arg| self.lower_expr(arg)).collect();
                self.instructions.push(Instruction::Call {
                    name: name.clone(),
                    arguments,
                });
            }
            Statement::ClearScreen => {
                self.instructions.push(Instruction::ClearScreen);
            }
            Statement::Wait(expr) => {
                let value = self.lower_expr(expr);
                self.instructions.push(Instruction::Wait(value));
            }
            Statement::DrawCircle { radius, x, y } => {
                let radius = self.lower_expr(radius);
                let x = self.lower_expr(x);
                let y = self.lower_expr(y);
                self.instructions
                    .push(Instruction::DrawCircle { radius, x, y });
            }
            Statement::DrawRectangle {
                width,
                height,
                x,
                y,
            } => {
                let width = self.lower_expr(width);
                let height = self.lower_expr(height);
                let x = self.lower_expr(x);
                let y = self.lower_expr(y);
                self.instructions.push(Instruction::DrawRectangle {
                    width,
                    height,
                    x,
                    y,
                });
            }
            Statement::Sprite { name, path } => {
                let path = self.lower_expr(path); self.instructions.push(Instruction::Sprite { name: name.clone(), path });
            }
            Statement::Background { path } => { let path = self.lower_expr(path); self.instructions.push(Instruction::Background { path }); }
            Statement::Sound { path } => { let path = self.lower_expr(path); self.instructions.push(Instruction::Sound { path }); }
            Statement::Music { path } => { let path = self.lower_expr(path); self.instructions.push(Instruction::Music { path }); }
            Statement::StopMusic => self.instructions.push(Instruction::StopMusic),
            Statement::Scene { name, body } => {
                self.instructions.push(Instruction::SceneStart { name: name.clone() });
                for statement in body { self.lower_statement(statement); }
            }
            Statement::Function { .. } => {}
            Statement::Quiz { name, body } => {
                let name = self.lower_expr(name);
                self.instructions.push(Instruction::QuizStart { name });
                for statement in body {
                    self.lower_statement(statement);
                }
            }
            Statement::Question(question) => {
                let question = self.lower_expr(question);
                self.instructions.push(Instruction::QuizQuestion { question });
            }
            Statement::Options(options) => {
                let options = options.iter().map(|e| self.lower_expr(e)).collect();
                self.instructions.push(Instruction::QuizOptions { options });
            }
            Statement::QuizAnswer(answer) => {
                let answer = self.lower_expr(answer);
                self.instructions.push(Instruction::QuizAnswer { answer });
            }
            Statement::QuizScore(points) => {
                let points = self.lower_expr(points);
                self.instructions.push(Instruction::QuizScore { points });
            }
            Statement::QuizTimer(milliseconds) => {
                let milliseconds = self.lower_expr(milliseconds);
                self.instructions.push(Instruction::QuizTimer { milliseconds });
            }
            Statement::QuizRandomize => self.instructions.push(Instruction::QuizRandomize),
            Statement::Flashcard { front, back } => {
                let front = self.lower_expr(front);
                let back = self.lower_expr(back);
                self.instructions.push(Instruction::Flashcard { front, back });
            }
            Statement::Bot { name, body } => {
                let name = self.lower_expr(name);
                self.instructions.push(Instruction::BotStart { name });
                for statement in body {
                    self.lower_statement(statement);
                }
            }
            Statement::UserSays { phrase, body } => {
                let id = self.next_event;
                self.next_event += 1;
                let phrase = self.lower_expr(phrase);
                self.instructions.push(Instruction::UserSaysHandler { id, phrase });
                for statement in body {
                    self.lower_statement(statement);
                }
                self.instructions.push(Instruction::EventReturn);
            }
            Statement::Reply(value) => {
                let value = self.lower_expr(value);
                self.instructions.push(Instruction::Reply(value));
            }
            Statement::Remember { name, value } => {
                let value = self.lower_expr(value);
                self.instructions.push(Instruction::Remember { name: name.clone(), value });
            }
            Statement::Lesson { name, body } => {
                let name = self.lower_expr(name);
                self.instructions.push(Instruction::LessonStart { name });
                for statement in body {
                    self.lower_statement(statement);
                }
            }
            Statement::When { event, body } => {
                let id = self.next_event;
                self.next_event += 1;
                let end = self.label();
                self.instructions.push(Instruction::Jump { target: end });
                let kind = match event {
                    Event::Start => crate::ir::EventKind::Start,
                    Event::Update => crate::ir::EventKind::Update,
                    Event::KeyPressed(key) => crate::ir::EventKind::KeyPressed(self.lower_expr(key)),
                    Event::Touches { left, right } => crate::ir::EventKind::Touches { left: left.clone(), right: right.clone() },
                    Event::Clicked => crate::ir::EventKind::Clicked,
                    Event::Timer(interval) => crate::ir::EventKind::Timer(self.lower_expr(interval)),
                    Event::Custom(name) => crate::ir::EventKind::Custom(name.clone()),
                };
                self.instructions.push(Instruction::EventStart { id, kind });
                for statement in body {
                    self.lower_statement(statement);
                }
                self.instructions.push(Instruction::EventReturn);
                self.instructions.push(Instruction::Label(end));
            }
            Statement::Emit(event) => {
                let event = self.lower_expr(event);
                self.instructions.push(Instruction::Emit(event));
            }
            Statement::If {
                condition,
                then_branch,
                else_branch,
            } => {
                let condition = self.lower_expr(condition);
                let else_label = self.label();
                let end_label = self.label();

                self.instructions.push(Instruction::JumpIfFalse {
                    condition,
                    target: else_label,
                });

                for statement in then_branch {
                    self.lower_statement(statement);
                }

                self.instructions
                    .push(Instruction::Jump { target: end_label });
                self.instructions.push(Instruction::Label(else_label));

                for statement in else_branch {
                    self.lower_statement(statement);
                }

                self.instructions.push(Instruction::Label(end_label));
            }
        }
    }

    fn build_instruction_lines(&self) -> Vec<usize> {
        if self.instructions.is_empty() {
            return Vec::new();
        }
        let mut lines = vec![1usize; self.instructions.len()];
        for pc in 0..self.instructions.len() {
            let mut best: Option<(usize, usize)> = None;
            for (start, end, line) in &self.ranges {
                if *start <= pc && pc < *end {
                    let width = end - start;
                    if best.map(|(w, _)| width < w).unwrap_or(true) {
                        best = Some((width, *line));
                    }
                }
            }
            if let Some((_, line)) = best {
                lines[pc] = line;
            } else {
                lines[pc] = self.ranges.iter()
                    .filter(|(start, _, _)| *start <= pc)
                    .max_by_key(|(start, _, _)| *start)
                    .map(|(_, _, line)| *line)
                    .or_else(|| self.ranges.first().map(|(_, _, line)| *line))
                    .unwrap_or(1);
            }
        }
        lines
    }

    fn lower_expr(&mut self, expr: &Expr) -> Operand {
        match expr {
            Expr::String(value) => Operand::Constant(Value::String(value.clone())),
            Expr::Number(value) => Operand::Constant(Value::Number(*value)),
            Expr::Boolean(value) => Operand::Constant(Value::Boolean(*value)),
            Expr::Identifier(name) => Operand::Variable(name.clone()),
            Expr::Random(max) => {
                let max = self.lower_expr(max); let destination = self.temp();
                self.instructions.push(Instruction::Random { destination, max });
                Operand::Temporary(destination)
            }
            Expr::Touches { left, right } => {
                let destination = self.temp();
                self.instructions.push(Instruction::Touches { destination, left: left.clone(), right: right.clone() });
                Operand::Temporary(destination)
            }
            Expr::KeyPressed(key) => {
                let key = self.lower_expr(key);
                let destination = self.temp();
                self.instructions
                    .push(Instruction::KeyPressed { destination, key });
                Operand::Temporary(destination)
            }
            Expr::List(items) => {
                let items = items.iter().map(|item| self.lower_expr(item)).collect();
                let destination = self.temp();
                self.instructions
                    .push(Instruction::MakeList { destination, items });
                Operand::Temporary(destination)
            }
            Expr::Index { collection, index } => {
                let collection = self.lower_expr(collection);
                let index = self.lower_expr(index);
                let destination = self.temp();
                self.instructions.push(Instruction::Index {
                    destination,
                    collection,
                    index,
                });
                Operand::Temporary(destination)
            }
            Expr::Call { name, arguments } => {
                let arguments = arguments.iter().map(|arg| self.lower_expr(arg)).collect();
                let destination = self.temp();
                self.instructions.push(Instruction::MathCall {
                    destination,
                    name: name.clone(),
                    arguments,
                });
                Operand::Temporary(destination)
            }
            Expr::Binary {
                left,
                operator,
                right,
            } => {
                let left = self.lower_expr(left);
                let right = self.lower_expr(right);
                let destination = self.temp();

                self.instructions.push(Instruction::Binary {
                    destination,
                    left,
                    operator: *operator,
                    right,
                });

                Operand::Temporary(destination)
            }
        }
    }
}
