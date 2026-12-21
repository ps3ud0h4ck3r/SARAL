#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Show, Set, If, Else, True, False,
    Identifier(String), Number(f64), String(String),
    Plus, Minus, Star, Slash, Percent,
    Equal, EqualEqual, NotEqual, Greater, GreaterEqual, Less, LessEqual,
    Colon, Newline, Eof,
}

pub fn lex(source: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let chars: Vec<char> = source.chars().collect();
    let mut i = 0;

    while i < chars.len() {
        match chars[i] {
            ' ' | '\t' | '\r' => i += 1,
            '\n' => { tokens.push(Token::Newline); i += 1; }
            ':' => { tokens.push(Token::Colon); i += 1; }
            '+' => { tokens.push(Token::Plus); i += 1; }
            '-' => { tokens.push(Token::Minus); i += 1; }
            '*' => { tokens.push(Token::Star); i += 1; }
            '/' => { tokens.push(Token::Slash); i += 1; }
            '%' => { tokens.push(Token::Percent); i += 1; }
            '=' => {
                if chars.get(i + 1) == Some(&'=') {
                    tokens.push(Token::EqualEqual); i += 2;
                } else { tokens.push(Token::Equal); i += 1; }
            }
            '!' if chars.get(i + 1) == Some(&'=') => {
                tokens.push(Token::NotEqual); i += 2;
            }
            '>' => {
                if chars.get(i + 1) == Some(&'=') {
                    tokens.push(Token::GreaterEqual); i += 2;
                } else { tokens.push(Token::Greater); i += 1; }
            }
            '<' => {
                if chars.get(i + 1) == Some(&'=') {
                    tokens.push(Token::LessEqual); i += 2;
                } else { tokens.push(Token::Less); i += 1; }
            }
            '"' => {
                i += 1;
                let start = i;
                while i < chars.len() && chars[i] != '"' { i += 1; }
                tokens.push(Token::String(chars[start..i].iter().collect()));
                if i < chars.len() { i += 1; }
            }
            c if c.is_ascii_digit() => {
                let start = i;
                while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') { i += 1; }
                let text: String = chars[start..i].iter().collect();
                tokens.push(Token::Number(text.parse().unwrap_or(0.0)));
            }
            c if c.is_ascii_alphabetic() || c == '_' => {
                let start = i;
                while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') { i += 1; }
                let word: String = chars[start..i].iter().collect();
                tokens.push(match word.to_uppercase().as_str() {
                    "SHOW" => Token::Show, "SET" => Token::Set, "IF" => Token::If,
                    "ELSE" => Token::Else, "TRUE" => Token::True, "FALSE" => Token::False,
                    _ => Token::Identifier(word),
                });
            }
            _ => i += 1,
        }
    }

    tokens.push(Token::Eof);
    tokens
}
