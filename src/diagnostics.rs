use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub struct Diagnostic {
    pub message: String,
    pub line: usize,
    pub column: usize,
    pub source_line: String,
}

impl Diagnostic {
    fn new(source: &str, line: usize, column: usize, message: impl Into<String>) -> Self {
        let source_line = source
            .lines()
            .nth(line.saturating_sub(1))
            .unwrap_or("")
            .to_string();
        Self {
            message: message.into(),
            line,
            column,
            source_line,
        }
    }
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Error in line {}, column {}", self.line, self.column)?;
        writeln!(f, "{}", self.source_line)?;
        writeln!(f, "{}^", " ".repeat(self.column.saturating_sub(1)))?;
        write!(f, "{}", self.message)
    }
}

pub fn validate(source: &str) -> Result<(), Diagnostic> {
    let mut indent_stack = vec![0usize];

    for (line_index, raw_line) in source.lines().enumerate() {
        let line = line_index + 1;
        let mut spaces = 0usize;
        for ch in raw_line.chars() {
            match ch {
                ' ' => spaces += 1,
                '\t' => spaces += 4,
                _ => break,
            }
        }

        let trimmed = raw_line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }

        if spaces % 4 != 0 {
            return Err(Diagnostic::new(
                source,
                line,
                1,
                "Indentation must use multiples of 4 spaces.",
            ));
        }

        let current = *indent_stack.last().unwrap();
        if spaces > current {
            indent_stack.push(spaces);
        } else if spaces < current {
            while spaces < *indent_stack.last().unwrap() && indent_stack.len() > 1 {
                indent_stack.pop();
            }
            if spaces != *indent_stack.last().unwrap() {
                return Err(Diagnostic::new(
                    source,
                    line,
                    1,
                    "Inconsistent indentation.",
                ));
            }
        }

        let chars: Vec<char> = raw_line.chars().collect();
        let mut i = spaces;
        while i < chars.len() {
            match chars[i] {
                '"' => {
                    let start = i + 1;
                    i += 1;
                    while i < chars.len() && chars[i] != '"' {
                        i += 1;
                    }
                    if i >= chars.len() {
                        return Err(Diagnostic::new(
                            source,
                            line,
                            start + 1,
                            "Unclosed string. Add a closing quote.",
                        ));
                    }
                    i += 1;
                }
                '#' => break,
                c if c.is_ascii_digit() => {
                    let start = i;
                    let mut dots = 0;
                    while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                        if chars[i] == '.' {
                            dots += 1;
                        }
                        i += 1;
                    }
                    if dots > 1 {
                        return Err(Diagnostic::new(
                            source,
                            line,
                            start + 1,
                            "Invalid number. A number can contain only one decimal point.",
                        ));
                    }
                }
                c if c.is_ascii_alphabetic() || c == '_' => {
                    i += 1;
                    while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                        i += 1;
                    }
                }
                '+' | '-' | '*' | '/' | '%' | '=' | '!' | '>' | '<' | ':' | ',' | '(' | ')'
                | '[' | ']' | ' ' | '\t' | '\r' => i += 1,
                _ => {
                    return Err(Diagnostic::new(
                        source,
                        line,
                        i + 1,
                        format!("Unknown character '{}'.", chars[i]),
                    ));
                }
            }
        }
    }

    Ok(())
}
