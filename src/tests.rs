#[cfg(test)]
mod tests {
    use crate::{lexer, parser};

    #[test]
    fn lexes_core_keywords() {
        let tokens = lexer::lex("SHOW 10\nASK "Name"\nREPEAT 3 TIMES:\n    SHOW "x"\n");
        assert!(tokens.iter().any(|t| matches!(t, lexer::Token::Show)));
        assert!(tokens.iter().any(|t| matches!(t, lexer::Token::Ask)));
        assert!(tokens.iter().any(|t| matches!(t, lexer::Token::Repeat)));
        assert!(tokens.iter().any(|t| matches!(t, lexer::Token::Indent)));
        assert!(tokens.iter().any(|t| matches!(t, lexer::Token::Dedent)));
    }

    #[test]
    fn parses_repeat_block() {
        let tokens = lexer::lex("REPEAT 3 TIMES:\n    SHOW "SARAL"\n");
        let program = parser::parse(&tokens).expect("program should parse");
        assert_eq!(program.statements.len(), 1);
    }

    #[test]
    fn parses_if_else() {
        let source = "SET marks = 87\nIF marks >= 75:\n    SHOW "Good"\nELSE:\n    SHOW "Practice"\n";
        let tokens = lexer::lex(source);
        let program = parser::parse(&tokens).expect("if/else should parse");
        assert_eq!(program.statements.len(), 2);
    }

    #[test]
    fn comments_are_ignored() {
        let tokens = lexer::lex("# comment\nSHOW "hello" # inline comment\n");
        assert_eq!(tokens.iter().filter(|t| matches!(t, lexer::Token::Show)).count(), 1);
    }
}
