use crate::ast::{BinaryOperator, Event, Expr, Program, Statement};
use crate::lexer::Token;

pub fn parse(tokens: &[Token]) -> Result<Program, String> {
    let mut parser = Parser { tokens, current: 0, statement_lines: Vec::new() };
    let statements = parser.parse_statements(false)?;
    if !parser.is_at_end() {
        return Err(format!("Unexpected token: {:?}", parser.peek()));
    }
    Ok(Program { statements, statement_lines: parser.statement_lines })
}

struct Parser<'a> {
    tokens: &'a [Token],
    current: usize,
    statement_lines: Vec<usize>,
}

impl<'a> Parser<'a> {
    fn parse_statements(&mut self, stop_at_else: bool) -> Result<Vec<Statement>, String> {
        let mut statements = Vec::new();

        while !self.is_at_end() {
            self.skip_newlines();
            if self.check(&Token::Dedent) || (stop_at_else && self.check(&Token::Else)) {
                break;
            }
            if self.is_at_end() {
                break;
            }
            statements.push(self.parse_statement()?);
            self.skip_newlines();
        }

        Ok(statements)
    }

    fn parse_statement(&mut self) -> Result<Statement, String> {
        self.statement_lines.push(self.current_line());
        match self.advance() {
            Token::Show => Ok(Statement::Show(self.parse_expression(0)?)),
            Token::Set => {
                let name = match self.advance() {
                    Token::Identifier(name) => name.clone(),
                    _ => return Err("Expected a variable name after SET".into()),
                };
                self.consume(&Token::Equal, "Expected '=' after variable name")?;
                Ok(Statement::Set {
                    name,
                    value: self.parse_expression(0)?,
                })
            }
            Token::Ask => Ok(Statement::Ask(self.parse_expression(0)?)),
            Token::Calculate => Ok(Statement::Calculate(self.parse_expression(0)?)),
            Token::Solve => self.parse_solve(),
            Token::Graph => {
                let x = self.parse_expression(0)?;
                self.consume(&Token::To, "Expected TO between GRAPH X and Y values")?;
                let y = self.parse_expression(0)?;
                Ok(Statement::Graph { x, y })
            }
            Token::Clear => {
                self.consume(&Token::Screen, "Expected SCREEN after CLEAR")?;
                Ok(Statement::ClearScreen)
            }
            Token::Wait => Ok(Statement::Wait(self.parse_expression(0)?)),
            Token::Sprite => {
                let name = match self.advance() { Token::Identifier(name) => name.clone(), _ => return Err("Expected a sprite name after SPRITE".into()) };
                let path = self.parse_expression(0)?;
                Ok(Statement::Sprite { name, path })
            }
            Token::Background => Ok(Statement::Background { path: self.parse_expression(0)? }),
            Token::Sound => Ok(Statement::Sound { path: self.parse_expression(0)? }),
            Token::Music => Ok(Statement::Music { path: self.parse_expression(0)? }),
            Token::Stop => { self.consume(&Token::Music, "Expected MUSIC after STOP")?; Ok(Statement::StopMusic) }
            Token::Quiz => {
                let name = self.parse_expression(0)?;
                self.expect_colon_and_block("QUIZ")?;
                let body = self.parse_statements(false)?;
                self.consume(&Token::Dedent, "Expected an indented block after QUIZ")?;
                Ok(Statement::Quiz { name, body })
            }
            Token::Question => Ok(Statement::Question(self.parse_expression(0)?)),
            Token::Options => {
                self.expect_colon_and_block("OPTIONS")?;
                let mut options = Vec::new();
                while !self.check(&Token::Dedent) && !self.is_at_end() {
                    self.skip_newlines();
                    if self.check(&Token::Dedent) { break; }
                    options.push(self.parse_expression(0)?);
                    self.skip_newlines();
                }
                self.consume(&Token::Dedent, "Expected an indented block after OPTIONS")?;
                Ok(Statement::Options(options))
            }
            Token::Answer => Ok(Statement::QuizAnswer(self.parse_expression(0)?)),
            Token::Points => Ok(Statement::QuizScore(self.parse_expression(0)?)),
            Token::Timer => Ok(Statement::QuizTimer(self.parse_expression(0)?)),
            Token::Randomize => Ok(Statement::QuizRandomize),
            Token::Flashcard => {
                let front = self.parse_expression(0)?;
                let back = self.parse_expression(0)?;
                Ok(Statement::Flashcard { front, back })
            }
            Token::Bot => {
                let name = self.parse_expression(0)?;
                self.expect_colon_and_block("BOT")?;
                let body = self.parse_statements(false)?;
                self.consume(&Token::Dedent, "Expected an indented block after BOT")?;
                Ok(Statement::Bot { name, body })
            }
            Token::User => {
                self.consume(&Token::Says, "Expected SAYS after USER")?;
                let phrase = self.parse_expression(0)?;
                self.expect_colon_and_block("WHEN USER SAYS")?;
                let body = self.parse_statements(false)?;
                self.consume(&Token::Dedent, "Expected an indented block after WHEN USER SAYS")?;
                Ok(Statement::UserSays { phrase, body })
            }
            Token::Reply => Ok(Statement::Reply(self.parse_expression(0)?)),
            Token::Remember => {
                let name = match self.advance() {
                    Token::Identifier(name) => name.clone(),
                    _ => return Err("Expected a memory name after REMEMBER".into()),
                };
                self.consume(&Token::Equal, "Expected '=' after memory name")?;
                Ok(Statement::Remember { name, value: self.parse_expression(0)? })
            }
            Token::Lesson => {
                let name = self.parse_expression(0)?;
                self.expect_colon_and_block("LESSON")?;
                let body = self.parse_statements(false)?;
                self.consume(&Token::Dedent, "Expected an indented block after LESSON")?;
                Ok(Statement::Lesson { name, body })
            }
            Token::When => {
                let event = match self.advance() {
                    Token::Start => Event::Start,
                    Token::Update => Event::Update,
                    Token::User => {
                        self.consume(&Token::Says, "Expected SAYS after USER")?;
                        let phrase = self.parse_expression(0)?;
                        self.expect_colon_and_block("WHEN USER SAYS")?;
                        let body = self.parse_statements(false)?;
                        self.consume(&Token::Dedent, "Expected an indented block after WHEN USER SAYS")?;
                        return Ok(Statement::UserSays { phrase, body });
                    },
                    Token::Key => {
                        self.consume(&Token::Pressed, "Expected PRESSED after KEY")?;
                        Event::KeyPressed(self.parse_expression(0)?)
                    }
                    Token::Clicked => Event::Clicked,
                    Token::Timer => Event::Timer(self.parse_expression(0)?),
                    Token::String(name) => Event::Custom(name.clone()),
                    Token::Identifier(left) => {
                        let left = left.clone();
                        if self.match_token(&Token::Touches) {
                            let right = match self.advance() {
                                Token::Identifier(name) => name.clone(),
                                _ => return Err("Expected an entity name after TOUCHES".into()),
                            };
                            Event::Touches { left, right }
                        } else {
                            Event::Custom(left)
                        }
                    }
                    token => return Err(format!("Expected an event after WHEN, found {:?}", token)),
                };
                self.expect_colon_and_block("WHEN")?;
                let body = self.parse_statements(false)?;
                self.consume(&Token::Dedent, "Expected an indented block after WHEN")?;
                Ok(Statement::When { event, body })
            }
            Token::Emit => Ok(Statement::Emit(self.parse_expression(0)?)),
            Token::Scene => {
                let name = match self.advance() { Token::Identifier(name) => name.clone(), _ => return Err("Expected a scene name after SCENE".into()) };
                self.expect_colon_and_block("SCENE")?;
                let body = self.parse_statements(false)?;
                self.consume(&Token::Dedent, "Expected an indented block after SCENE")?;
                Ok(Statement::Scene { name, body })
            }
            Token::Draw => match self.advance() {
                Token::Circle => {
                    let radius = self.parse_expression(0)?;
                    self.consume(&Token::At, "Expected AT after circle radius")?;
                    let x = self.parse_expression(0)?;
                    let y = self.parse_expression(0)?;
                    Ok(Statement::DrawCircle { radius, x, y })
                }
                Token::Rectangle => {
                    let width = self.parse_expression(0)?;
                    let height = self.parse_expression(0)?;
                    self.consume(&Token::At, "Expected AT after rectangle size")?;
                    let x = self.parse_expression(0)?;
                    let y = self.parse_expression(0)?;
                    Ok(Statement::DrawRectangle {
                        width,
                        height,
                        x,
                        y,
                    })
                }
                token => Err(format!(
                    "Expected CIRCLE or RECTANGLE after DRAW, found {:?}",
                    token
                )),
            },
            Token::Game => {
                if let Token::Identifier(name) = self.peek() {
                    if name.to_uppercase() == "OVER" {
                        self.current += 1;
                        return Ok(Statement::GameOver);
                    }
                }
                let name = self.parse_expression(0)?;
                self.expect_colon_and_block("GAME")?;
                let body = self.parse_statements(false)?;
                self.consume(&Token::Dedent, "Expected an indented block after GAME")?;
                Ok(Statement::Game { name, body })
            }
            Token::Player => {
                let name = match self.advance() {
                    Token::Identifier(name) => name.clone(),
                    _ => return Err("Expected a player name after PLAYER".into()),
                };
                Ok(Statement::Player(name))
            }
            Token::Object => {
                let name = match self.advance() {
                    Token::Identifier(name) => name.clone(),
                    _ => return Err("Expected an object name after OBJECT".into()),
                };
                Ok(Statement::Object(name))
            }
            Token::Position => {
                let name = match self.advance() {
                    Token::Identifier(name) => name.clone(),
                    _ => return Err("Expected an entity name after POSITION".into()),
                };
                self.consume(&Token::At, "Expected AT after entity name")?;
                let x = self.parse_expression(0)?;
                let y = self.parse_expression(0)?;
                Ok(Statement::Position { name, x, y })
            }
            Token::Velocity => {
                let name = match self.advance() { Token::Identifier(name) => name.clone(), _ => return Err("Expected an entity name after VELOCITY".into()) };
                let x = self.parse_expression(0)?; let y = self.parse_expression(0)?;
                Ok(Statement::Velocity { name, x, y })
            }
            Token::Boundary => {
                let name = match self.advance() { Token::Identifier(name) => name.clone(), _ => return Err("Expected an entity name after BOUNDARY".into()) };
                let min_x = self.parse_expression(0)?; let max_x = self.parse_expression(0)?;
                let min_y = self.parse_expression(0)?; let max_y = self.parse_expression(0)?;
                Ok(Statement::Boundary { name, min_x, max_x, min_y, max_y })
            }
            Token::Score => Ok(Statement::Score(self.parse_expression(0)?)),
            Token::Lives => Ok(Statement::Lives(self.parse_expression(0)?)),
            Token::GameOver => Ok(Statement::GameOver),
            Token::Restart => Ok(Statement::Restart),
            Token::Move => {
                let name = match self.advance() {
                    Token::Identifier(name) => name.clone(),
                    _ => return Err("Expected an entity name after MOVE".into()),
                };
                self.consume(&Token::To, "Expected TO after entity name")?;
                let x = self.parse_expression(0)?;
                let y = self.parse_expression(0)?;
                Ok(Statement::Move { name, x, y })
            }
            Token::Call => {
                let name = match self.advance() {
                    Token::Identifier(name) => name.clone(),
                    _ => return Err("Expected a function name after CALL".into()),
                };
                let arguments = self.parse_call_arguments()?;
                Ok(Statement::Call { name, arguments })
            }
            Token::Function => {
                let name = match self.advance() {
                    Token::Identifier(name) => name.clone(),
                    _ => return Err("Expected a function name after FUNCTION".into()),
                };
                let parameters = self.parse_parameter_list()?;
                self.expect_colon_and_block("FUNCTION")?;
                let body = self.parse_statements(false)?;
                self.consume(&Token::Dedent, "Expected an indented block after FUNCTION")?;
                Ok(Statement::Function {
                    name,
                    parameters,
                    body,
                })
            }
            Token::For => {
                let variable = match self.advance() {
                    Token::Identifier(name) => name.clone(),
                    _ => return Err("Expected a variable name after FOR".into()),
                };
                self.consume(&Token::In, "Expected IN after FOR variable")?;
                let collection = self.parse_expression(0)?;
                self.expect_colon_and_block("FOR")?;
                let body = self.parse_statements(false)?;
                self.consume(&Token::Dedent, "Expected an indented block after FOR")?;
                Ok(Statement::For {
                    variable,
                    collection,
                    body,
                })
            }
            Token::Repeat => {
                let count = self.parse_expression(0)?;
                self.consume(&Token::Times, "Expected TIMES after REPEAT count")?;
                self.expect_colon_and_block("REPEAT")?;
                let body = self.parse_statements(false)?;
                self.consume(&Token::Dedent, "Expected an indented block after REPEAT")?;
                Ok(Statement::Repeat { count, body })
            }
            Token::If => {
                let condition = self.parse_expression(0)?;
                self.expect_colon_and_block("IF")?;
                let then_branch = self.parse_statements(true)?;
                self.consume(&Token::Dedent, "Expected an indented block after IF")?;
                let mut else_branch = Vec::new();

                if self.match_token(&Token::Else) {
                    self.expect_colon_and_block("ELSE")?;
                    else_branch = self.parse_statements(false)?;
                    self.consume(&Token::Dedent, "Expected an indented block after ELSE")?;
                }

                Ok(Statement::If {
                    condition,
                    then_branch,
                    else_branch,
                })
            }
            token => Err(format!("Unexpected token: {:?}", token)),
        }
    }

    fn parse_parameter_list(&mut self) -> Result<Vec<String>, String> {
        if !self.match_token(&Token::LeftParen) {
            return Ok(Vec::new());
        }

        let mut parameters = Vec::new();
        if self.match_token(&Token::RightParen) {
            return Ok(parameters);
        }

        loop {
            match self.advance() {
                Token::Identifier(name) => parameters.push(name.clone()),
                _ => return Err("Expected a parameter name".into()),
            }
            if self.match_token(&Token::RightParen) {
                break;
            }
            self.consume(&Token::Comma, "Expected ',' between parameters")?;
        }
        Ok(parameters)
    }

    fn parse_call_arguments(&mut self) -> Result<Vec<Expr>, String> {
        if !self.match_token(&Token::LeftParen) {
            return Ok(Vec::new());
        }

        let mut arguments = Vec::new();
        if self.match_token(&Token::RightParen) {
            return Ok(arguments);
        }

        loop {
            arguments.push(self.parse_expression(0)?);
            if self.match_token(&Token::RightParen) {
                break;
            }
            self.consume(&Token::Comma, "Expected ',' between arguments")?;
        }
        Ok(arguments)
    }

    fn expect_colon_and_block(&mut self, keyword: &str) -> Result<(), String> {
        self.consume(&Token::Colon, &format!("Expected ':' after {}", keyword))?;
        self.skip_newlines();
        self.consume(
            &Token::Indent,
            &format!("Expected an indented block after {}", keyword),
        )
    }

    fn parse_expression(&mut self, min_precedence: u8) -> Result<Expr, String> {
        let mut left = match self.advance() {
            Token::String(v) => Expr::String(v.clone()),
            Token::Number(v) => Expr::Number(*v),
            Token::Minus => Expr::Binary { left: Box::new(Expr::Number(0.0)), operator: BinaryOperator::Subtract, right: Box::new(self.parse_expression(6)?) },
            Token::True => Expr::Boolean(true),
            Token::False => Expr::Boolean(false),
            Token::Key => {
                self.consume(&Token::Pressed, "Expected PRESSED after KEY")?;
                Expr::KeyPressed(Box::new(self.parse_expression(0)?))
            }
            Token::Identifier(v) => {
                let name = v.clone();
                if self.match_token(&Token::LeftParen) {
                    let mut arguments = Vec::new();
                    if !self.match_token(&Token::RightParen) {
                        loop {
                            arguments.push(self.parse_expression(0)?);
                            if self.match_token(&Token::RightParen) {
                                break;
                            }
                            self.consume(&Token::Comma, "Expected ',' between function arguments")?;
                        }
                    }
                    Expr::Call { name, arguments }
                } else {
                    Expr::Identifier(name)
                }
            },
            Token::Random => Expr::Random(Box::new(self.parse_expression(0)?)),
            Token::Answer => Expr::Identifier("ANSWER".into()),
            Token::Score => Expr::Identifier("SCORE".into()),
            Token::Lives => Expr::Identifier("LIVES".into()),
            Token::LeftParen => {
                let expr = self.parse_expression(0)?;
                self.consume(&Token::RightParen, "Expected ')' after expression")?;
                expr
            }
            Token::LeftBracket => {
                let mut items = Vec::new();
                if !self.match_token(&Token::RightBracket) {
                    loop {
                        items.push(self.parse_expression(0)?);
                        if self.match_token(&Token::RightBracket) {
                            break;
                        }
                        self.consume(&Token::Comma, "Expected ',' between list items")?;
                    }
                }
                Expr::List(items)
            }
            token => return Err(format!("Expected an expression, found {:?}", token)),
        };

        loop {
            if self.match_token(&Token::Touches) {
                let right = match self.advance() { Token::Identifier(name) => name.clone(), _ => return Err("Expected an entity name after TOUCHES".into()) };
                let left_name = match &left { Expr::Identifier(name) => name.clone(), _ => return Err("TOUCHES requires an entity name on the left".into()) };
                left = Expr::Touches { left: left_name, right };
                continue;
            }
            if self.match_token(&Token::LeftBracket) {
                let index = self.parse_expression(0)?;
                self.consume(&Token::RightBracket, "Expected ']' after list index")?;
                left = Expr::Index {
                    collection: Box::new(left),
                    index: Box::new(index),
                };
                continue;
            }

            let (operator, precedence) = match self.peek() {
                Token::Plus => (BinaryOperator::Add, 4),
                Token::Minus => (BinaryOperator::Subtract, 4),
                Token::Star => (BinaryOperator::Multiply, 5),
                Token::Slash => (BinaryOperator::Divide, 5),
                Token::Percent => (BinaryOperator::Modulo, 5),
                Token::Caret => (BinaryOperator::Power, 6),
                Token::EqualEqual => (BinaryOperator::Equal, 2),
                Token::NotEqual => (BinaryOperator::NotEqual, 2),
                Token::Greater => (BinaryOperator::Greater, 3),
                Token::GreaterEqual => (BinaryOperator::GreaterEqual, 3),
                Token::Less => (BinaryOperator::Less, 3),
                Token::LessEqual => (BinaryOperator::LessEqual, 3),
                _ => break,
            };

            if precedence < min_precedence {
                break;
            }
            self.advance();
            let right = self.parse_expression(precedence + 1)?;
            left = Expr::Binary {
                left: Box::new(left),
                operator,
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    fn parse_solve(&mut self) -> Result<Statement, String> {
        let left = self.parse_expression(0)?;
        self.consume(&Token::Equal, "Expected '=' in equation")?;
        let right = self.parse_expression(0)?;
        let (variable, a, b) = linear_form(&left)?;
        let (right_variable, c, d) = linear_form(&right)?;
        let variable = if variable.is_empty() { right_variable.clone() } else { variable };
        if variable.is_empty() {
            return Err("SOLVE needs an equation containing a variable".into());
        }
        if !right_variable.is_empty() && right_variable != variable {
            return Err("SOLVE supports one variable per equation".into());
        }
        Ok(Statement::Solve { variable, a, b, c, d })
    }

    fn current_line(&self) -> usize {
        1 + self.tokens[..self.current.min(self.tokens.len())]
            .iter()
            .filter(|token| matches!(token, Token::Newline))
            .count()
    }

    fn skip_newlines(&mut self) {
        while self.check(&Token::Newline) {
            self.current += 1;
        }
    }

    fn consume(&mut self, expected: &Token, message: &str) -> Result<(), String> {
        if std::mem::discriminant(self.peek()) == std::mem::discriminant(expected) {
            self.current += 1;
            Ok(())
        } else {
            Err(message.into())
        }
    }

    fn match_token(&mut self, expected: &Token) -> bool {
        if std::mem::discriminant(self.peek()) == std::mem::discriminant(expected) {
            self.current += 1;
            true
        } else {
            false
        }
    }

    fn check(&self, expected: &Token) -> bool {
        std::mem::discriminant(self.peek()) == std::mem::discriminant(expected)
    }

    fn advance(&mut self) -> &Token {
        let token = &self.tokens[self.current];
        if !matches!(token, Token::Eof) {
            self.current += 1;
        }
        token
    }

    fn peek(&self) -> &Token {
        &self.tokens[self.current]
    }

    fn is_at_end(&self) -> bool {
        matches!(self.peek(), Token::Eof)
    }
}


fn linear_form(expr: &Expr) -> Result<(String, f64, f64), String> {
    match expr {
        Expr::Number(n) => Ok((String::new(), 0.0, *n)),
        Expr::Identifier(name) => Ok((name.clone(), 1.0, 0.0)),
        Expr::Binary { left, operator, right } => {
            let l = linear_form(left)?;
            let r = linear_form(right)?;
            match operator {
                BinaryOperator::Add => merge_linear(l, r, 1.0),
                BinaryOperator::Subtract => merge_linear(l, r, -1.0),
                BinaryOperator::Multiply => {
                    if l.0.is_empty() && r.0.is_empty() {
                        Ok((String::new(), 0.0, l.2 * r.2))
                    } else if l.0.is_empty() {
                        Ok((r.0, r.1 * l.2, r.2 * l.2))
                    } else if r.0.is_empty() {
                        Ok((l.0, l.1 * r.2, l.2 * r.2))
                    } else {
                        Err("SOLVE only supports linear equations".into())
                    }
                }
                BinaryOperator::Divide => {
                    if !r.0.is_empty() || r.1 != 0.0 {
                        return Err("SOLVE cannot divide by a variable expression".into());
                    }
                    if r.2 == 0.0 {
                        return Err("Cannot divide by zero".into());
                    }
                    Ok((l.0, l.1 / r.2, l.2 / r.2))
                }
                BinaryOperator::Power | BinaryOperator::Modulo
                | BinaryOperator::Equal | BinaryOperator::NotEqual
                | BinaryOperator::Greater | BinaryOperator::GreaterEqual
                | BinaryOperator::Less | BinaryOperator::LessEqual => {
                    Err("SOLVE only supports linear arithmetic".into())
                }
            }
        }
        _ => Err("SOLVE supports numbers, variables, +, -, *, and /".into()),
    }
}

fn merge_linear(left: (String, f64, f64), right: (String, f64, f64), sign: f64) -> Result<(String, f64, f64), String> {
    let variable = if left.0.is_empty() { right.0.clone() } else { left.0.clone() };
    if !left.0.is_empty() && !right.0.is_empty() && left.0 != right.0 {
        return Err("SOLVE supports one variable per equation".into());
    }
    Ok((variable, left.1 + sign * right.1, left.2 + sign * right.2))
}
