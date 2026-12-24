#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Show,
    Set,
    Ask,
    Answer,
    Calculate,
    Solve,
    Graph,
    Repeat,
    Times,
    If,
    Else,
    True,
    False,
    In,
    For,
    Function,
    Call,
    Game,
    Player,
    Object,
    Position,
    Move,
    Draw,
    Circle,
    Rectangle,
    At,
    To,
    Clear,
    Screen,
    Wait,
    Key,
    Pressed,
    Score,
    Lives,
    GameOver,
    Restart,
    Velocity,
    Boundary,
    Random,
    Touches,
    Sprite,
    Background,
    Sound,
    Music,
    Stop,
    Scene,
    When,
    Start,
    Update,
    Clicked,
    Timer,
    Emit,
    Quiz,
    Question,
    Options,
    Flashcard,
    Lesson,
    Randomize,
    Points,
    Bot,
    User,
    Says,
    Reply,
    Remember,
    Identifier(String),
    Number(f64),
    String(String),
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Caret,
    Equal,
    EqualEqual,
    NotEqual,
    Greater,
    GreaterEqual,
    Less,
    LessEqual,
    Colon,
    Comma,
    LeftParen,
    RightParen,
    LeftBracket,
    RightBracket,
    Newline,
    Indent,
    Dedent,
    Eof,
}

pub fn lex(source: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let lines: Vec<&str> = source.lines().collect();
    let mut indent_stack = vec![0usize];

    for line in lines {
        let mut chars = line.chars().peekable();
        let mut spaces = 0usize;
        while let Some(&c) = chars.peek() {
            if c == ' ' {
                spaces += 1;
                chars.next();
            } else if c == '\t' {
                spaces += 4;
                chars.next();
            } else {
                break;
            }
        }
        let rest: String = chars.collect();
        let trimmed = rest.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            tokens.push(Token::Newline);
            continue;
        }

        let current_indent = *indent_stack.last().unwrap();
        if spaces > current_indent {
            indent_stack.push(spaces);
            tokens.push(Token::Indent);
        } else if spaces < current_indent {
            while spaces < *indent_stack.last().unwrap() {
                indent_stack.pop();
                tokens.push(Token::Dedent);
            }
            if spaces != *indent_stack.last().unwrap() {
                tokens.push(Token::Dedent);
                indent_stack.push(spaces);
                tokens.push(Token::Indent);
            }
        }

        lex_line(trimmed, &mut tokens);
        tokens.push(Token::Newline);
    }

    while indent_stack.len() > 1 {
        indent_stack.pop();
        tokens.push(Token::Dedent);
    }
    tokens.push(Token::Eof);
    tokens
}

fn lex_line(line: &str, tokens: &mut Vec<Token>) {
    let chars: Vec<char> = line.chars().collect();
    let mut i = 0usize;

    while i < chars.len() {
        match chars[i] {
            ' ' | '\t' | '\r' => i += 1,
            '#' => break,
            ':' => {
                tokens.push(Token::Colon);
                i += 1;
            }
            ',' => {
                tokens.push(Token::Comma);
                i += 1;
            }
            '(' => {
                tokens.push(Token::LeftParen);
                i += 1;
            }
            ')' => {
                tokens.push(Token::RightParen);
                i += 1;
            }
            '[' => {
                tokens.push(Token::LeftBracket);
                i += 1;
            }
            ']' => {
                tokens.push(Token::RightBracket);
                i += 1;
            }
            '+' => {
                tokens.push(Token::Plus);
                i += 1;
            }
            '-' => {
                tokens.push(Token::Minus);
                i += 1;
            }
            '*' => {
                tokens.push(Token::Star);
                i += 1;
            }
            '/' => {
                tokens.push(Token::Slash);
                i += 1;
            }
            '%' => {
                tokens.push(Token::Percent);
                i += 1;
            }
            '^' => {
                tokens.push(Token::Caret);
                i += 1;
            }
            '=' => {
                if chars.get(i + 1) == Some(&'=') {
                    tokens.push(Token::EqualEqual);
                    i += 2;
                } else {
                    tokens.push(Token::Equal);
                    i += 1;
                }
            }
            '!' if chars.get(i + 1) == Some(&'=') => {
                tokens.push(Token::NotEqual);
                i += 2;
            }
            '>' => {
                if chars.get(i + 1) == Some(&'=') {
                    tokens.push(Token::GreaterEqual);
                    i += 2;
                } else {
                    tokens.push(Token::Greater);
                    i += 1;
                }
            }
            '<' => {
                if chars.get(i + 1) == Some(&'=') {
                    tokens.push(Token::LessEqual);
                    i += 2;
                } else {
                    tokens.push(Token::Less);
                    i += 1;
                }
            }
            '"' => {
                i += 1;
                let mut value = String::new();
                while i < chars.len() {
                    match chars[i] {
                        '"' => {
                            i += 1;
                            break;
                        }
                        '\\' if i + 1 < chars.len() => {
                            i += 1;
                            match chars[i] {
                                '"' => value.push('"'),
                                '\\' => value.push('\\'),
                                'n' => value.push('\n'),
                                'r' => value.push('\r'),
                                't' => value.push('\t'),
                                other => {
                                    value.push('\\');
                                    value.push(other);
                                }
                            }
                            i += 1;
                        }
                        ch => {
                            value.push(ch);
                            i += 1;
                        }
                    }
                }
                tokens.push(Token::String(value));
            }
            c if c.is_ascii_digit() => {
                let start = i;
                while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                    i += 1;
                }
                let text: String = chars[start..i].iter().collect();
                tokens.push(Token::Number(text.parse().unwrap_or(0.0)));
            }
            c if c.is_ascii_alphabetic() || c == '_' => {
                let start = i;
                while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                    i += 1;
                }
                let word: String = chars[start..i].iter().collect();
                tokens.push(match word.to_uppercase().as_str() {
                    "SHOW" => Token::Show,
                    "SET" => Token::Set,
                    "ASK" => Token::Ask,
                    "ANSWER" => Token::Answer,
                    "CALCULATE" => Token::Calculate,
                    "SOLVE" => Token::Solve,
                    "GRAPH" => Token::Graph,
                    "REPEAT" => Token::Repeat,
                    "TIMES" => Token::Times,
                    "IF" => Token::If,
                    "ELSE" => Token::Else,
                    "TRUE" => Token::True,
                    "FALSE" => Token::False,
                    "IN" => Token::In,
                    "FOR" => Token::For,
                    "FUNCTION" => Token::Function,
                    "CALL" => Token::Call,
                    "GAME" => Token::Game,
                    "PLAYER" => Token::Player,
                    "OBJECT" => Token::Object,
                    "POSITION" => Token::Position,
                    "MOVE" => Token::Move,
                    "DRAW" => Token::Draw,
                    "CIRCLE" => Token::Circle,
                    "RECTANGLE" => Token::Rectangle,
                    "AT" => Token::At,
                    "TO" => Token::To,
                    "CLEAR" => Token::Clear,
                    "SCREEN" => Token::Screen,
                    "WAIT" => Token::Wait,
                    "KEY" => Token::Key,
                    "PRESSED" => Token::Pressed,
                    "SCORE" => Token::Score,
                    "LIVES" => Token::Lives,
                    "GAMEOVER" => Token::GameOver,
                    "RESTART" => Token::Restart,
                    "VELOCITY" => Token::Velocity,
                    "BOUNDARY" => Token::Boundary,
                    "RANDOM" => Token::Random,
                    "TOUCHES" => Token::Touches,
                    "SPRITE" => Token::Sprite,
                    "BACKGROUND" => Token::Background,
                    "SOUND" => Token::Sound,
                    "MUSIC" => Token::Music,
                    "STOP" => Token::Stop,
                    "SCENE" => Token::Scene,
                    "WHEN" => Token::When,
                    "START" => Token::Start,
                    "UPDATE" => Token::Update,
                    "CLICKED" => Token::Clicked,
                    "TIMER" => Token::Timer,
                    "EMIT" => Token::Emit,
                    "QUIZ" => Token::Quiz,
                    "QUESTION" => Token::Question,
                    "OPTIONS" => Token::Options,
                    "FLASHCARD" => Token::Flashcard,
                    "LESSON" => Token::Lesson,
                    "RANDOMIZE" => Token::Randomize,
                    "POINTS" => Token::Points,
                    "BOT" => Token::Bot,
                    "USER" => Token::User,
                    "SAYS" => Token::Says,
                    "REPLY" => Token::Reply,
                    "REMEMBER" => Token::Remember,
                    _ => Token::Identifier(word),
                });
            }
            _ => i += 1,
        }
    }
}
