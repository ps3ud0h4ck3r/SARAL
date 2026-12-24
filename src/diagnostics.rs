use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub struct Diagnostic {
    pub code: &'static str,
    pub severity: Severity,
    pub message: String,
    pub line: usize,
    pub column: usize,
    pub source_line: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
}

impl Diagnostic {
    fn new(source: &str, code: &'static str, line: usize, column: usize, message: impl Into<String>) -> Self {
        let source_line = source.lines().nth(line.saturating_sub(1)).unwrap_or("").to_string();
        Self { code, severity: Severity::Error, message: message.into(), line, column, source_line }
    }
    fn warning(source: &str, code: &'static str, line: usize, column: usize, message: impl Into<String>) -> Self {
        let source_line = source.lines().nth(line.saturating_sub(1)).unwrap_or("").to_string();
        Self { code, severity: Severity::Warning, message: message.into(), line, column, source_line }
    }
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let kind = match self.severity { Severity::Error => "error", Severity::Warning => "warning" };
        writeln!(f, "{}[{}] at line {}, column {}", kind, self.code, self.line, self.column)?;
        writeln!(f, "{}", self.source_line)?;
        writeln!(f, "{}^", " ".repeat(self.column.saturating_sub(1)))?;
        write!(f, "{}", self.message)
    }
}

pub fn validate(source: &str) -> Result<(), Diagnostic> {
    let mut indent_stack = vec![0usize];
    for (line_index, raw_line) in source.lines().enumerate() {
        let line = line_index + 1;
        let leading = raw_line.chars().take_while(|c| *c == ' ' || *c == '\t').count();
        let mut spaces = 0usize;
        for ch in raw_line.chars() {
            match ch { ' ' => spaces += 1, '\t' => spaces += 4, _ => break }
        }
        let trimmed = raw_line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') { continue; }
        if spaces % 4 != 0 {
            return Err(Diagnostic::new(source, "S1001", line, 1, "Indentation must use multiples of 4 spaces."));
        }
        if leading != spaces {
            return Err(Diagnostic::new(source, "S1002", line, 1, "Tabs are not supported for indentation. Use spaces."));
        }
        let current = *indent_stack.last().unwrap();
        if spaces > current { indent_stack.push(spaces); }
        else if spaces < current {
            while spaces < *indent_stack.last().unwrap() && indent_stack.len() > 1 { indent_stack.pop(); }
            if spaces != *indent_stack.last().unwrap() {
                return Err(Diagnostic::new(source, "S1003", line, 1, "Inconsistent indentation."));
            }
        }
        let chars: Vec<char> = raw_line.chars().collect();
        let mut i = spaces;
        while i < chars.len() {
            match chars[i] {
                '"' => {
                    let start = i + 1;
                    i += 1;
                    while i < chars.len() && chars[i] != '"' { i += 1; }
                    if i >= chars.len() {
                        return Err(Diagnostic::new(source, "S2001", line, start + 1, "Unclosed string. Add a closing quote."));
                    }
                    i += 1;
                }
                '#' => break,
                c if c.is_ascii_digit() => {
                    let start = i; let mut dots = 0;
                    while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                        if chars[i] == '.' { dots += 1; } i += 1;
                    }
                    if dots > 1 {
                        return Err(Diagnostic::new(source, "S2002", line, start + 1, "Invalid number. A number can contain only one decimal point."));
                    }
                }
                c if c.is_ascii_alphabetic() || c == '_' => {
                    i += 1;
                    while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') { i += 1; }
                }
                '+' | '-' | '*' | '/' | '%' | '^' | '=' | '!' | '>' | '<' | ':' | ',' | '(' | ')' | '[' | ']' | ' ' | '\t' | '\r' => i += 1,
                _ => return Err(Diagnostic::new(source, "S2003", line, i + 1, format!("Unknown character '{}'.", chars[i]))),
            }
        }
    }
    Ok(())
}

pub fn warnings(source: &str) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for (line_index, raw_line) in source.lines().enumerate() {
        let line = line_index + 1;
        let trimmed = raw_line.trim();
        if trimmed.starts_with("SHOW ") && trimmed.len() > 120 {
            out.push(Diagnostic::warning(source, "S3001", line, 1, "This SHOW statement is very long."));
        }
        if trimmed == "WAIT 0" {
            out.push(Diagnostic::warning(source, "S3002", line, 1, "WAIT 0 can create a very fast loop and consume CPU."));
        }
    }
    out
}


pub fn enhance_parse_error(source: &str, error: &str) -> String {
    let lower = error.to_ascii_lowercase();
    let mut suggestion = String::new();
    if lower.contains("expected a variable name") {
        suggestion = " Use an identifier such as score, name, or player.".into();
    } else if lower.contains("expected '='") {
        suggestion = " Assignment syntax is: name = value.".into();
    } else if lower.contains("expected an indented block") {
        suggestion = " Add a colon ':' and indent the following statements by 4 spaces.".into();
    } else if lower.contains("expected times") {
        suggestion = " Repeat syntax is: REPEAT 5 TIMES:".into();
    } else if lower.contains("expected to") {
        suggestion = " Check the command syntax and use TO between the two values.".into();
    } else if lower.contains("expected at") {
        suggestion = " Check the command syntax and use AT before coordinates.".into();
    } else if lower.contains("unexpected token") {
        suggestion = " Check spelling, indentation, and the command keywords on this line.".into();
    }
    let line_hint = source.lines().enumerate().find(|(_, line)| {
        let t=line.trim();
        !t.is_empty() && !t.starts_with('#')
    }).map(|(i,line)| format!(" Source begins at line {}: {}", i+1, line.trim()));
    match (line_hint, suggestion.is_empty()) {
        (Some(h), false) => format!("{}{} {}", error, suggestion, h),
        (Some(h), true) => format!("{} {}", error, h),
        _ if !suggestion.is_empty() => format!("{}{}", error, suggestion),
        _ => error.to_string()
    }
}
