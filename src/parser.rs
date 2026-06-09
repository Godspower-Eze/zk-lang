use std::mem::{discriminant, replace};

use crate::ast::{Program, Span};
use crate::lexer::Lexer;
use crate::token::Token;

// ---------------------------------------------------------------------------
// Error
// ---------------------------------------------------------------------------

#[derive(Debug, PartialEq, Clone)]
pub struct ParseError {
    pub message: String,
    pub span: Span,
}

impl ParseError {
    fn new(message: impl Into<String>, span: Span) -> Self {
        ParseError {
            message: message.into(),
            span,
        }
    }
}

// ---------------------------------------------------------------------------
// Parser
// ---------------------------------------------------------------------------

pub struct Parser<'a> {
    lexer: Lexer<'a>,
    /// The token currently being examined
    current: Token,
    current_span: Span,
    /// One token of lookahead
    peek: Token,
    peek_span: Span,
    /// Accumulated errors — all reported before compilation stops
    errors: Vec<ParseError>,
    /// Suppresses cascading errors immediately after a recovery point
    in_error_recovery: bool,
}

impl<'a> Parser<'a> {
    pub fn new(input: &'a str) -> Self {
        let mut lexer = Lexer::new(input);
        let (current, current_span) = lexer.next_token();
        let (peek, peek_span) = lexer.next_token();
        Parser {
            lexer,
            current,
            current_span,
            peek,
            peek_span,
            errors: Vec::new(),
            in_error_recovery: false,
        }
    }

    // -----------------------------------------------------------------------
    // Core movement
    // -----------------------------------------------------------------------

    fn advance_full(&mut self) -> (Token, Span) {
        let (next, next_span) = self.lexer.next_token();
        let prev = replace(&mut self.current, replace(&mut self.peek, next));
        let prev_span = replace(
            &mut self.current_span,
            replace(&mut self.peek_span, next_span),
        );
        (prev, prev_span)
    }

    /// Check whether the current token matches `expected`; if so consume it.
    /// If not, emit an error.
    fn expect(&mut self, expected: &Token) -> Option<Span> {
        if discriminant(&self.current) == discriminant(expected) {
            let (_, span) = self.advance_full();
            self.in_error_recovery = false;
            Some(span)
        } else {
            if !self.in_error_recovery {
                self.emit_error(
                    format!("expected `{}`, found `{}`", expected, self.current),
                    self.current_span.clone(),
                );
            }
            None
        }
    }

    /// True if the current token has the same variant as `token`
    fn current_is(&self, token: &Token) -> bool {
        discriminant(&self.current) == discriminant(token)
    }

    /// True if the peek token has the same variant as `token`
    fn peek_is(&self, token: &Token) -> bool {
        discriminant(&self.peek) == discriminant(token)
    }

    // -----------------------------------------------------------------------
    // Error infrastructure
    // -----------------------------------------------------------------------

    fn emit_error(&mut self, message: impl Into<String>, span: Span) {
        self.errors.push(ParseError::new(message, span));
        self.in_error_recovery = true;
    }

    /// Skip tokens until we find a synchronisation point (`;` or `}`), then resume
    fn synchronise(&mut self) {
        loop {
            match &self.current {
                // Consume the statement terminator and resume
                Token::Newline | Token::Semicolon => {
                    self.advance_full();
                    break;
                }
                // Block end or file end — don't consume, let the caller handle it
                Token::Dedent | Token::EOF => {
                    break;
                }
                _ => {
                    self.advance_full();
                }
            }
        }
        self.in_error_recovery = false;
    }

    // -----------------------------------------------------------------------
    // Entry point
    // -----------------------------------------------------------------------

    pub fn parse(mut self) -> Result<Program, Vec<ParseError>> {
        let program = self.parse_program();
        if self.errors.is_empty() {
            Ok(program)
        } else {
            Err(self.errors)
        }
    }

    fn parse_program(&mut self) -> Program {
        let mut items = Vec::new();
        while !self.current_is(&Token::EOF) {
            // top-level parsing will be added in Step 3
            // for now, skip unknown tokens to keep skeleton compilable
            self.advance_full();
        }
        Program { items }
    }
}

// ---------------------------------------------------------------------------
// Tests — written first (TDD Step 2)
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(input: &str) -> Result<Program, Vec<ParseError>> {
        Parser::new(input).parse()
    }

    #[test]
    fn test_parser_returns_empty_program_for_empty_input() {
        let result = parse("");
        assert!(result.is_ok());
        let program = result.unwrap();
        assert!(program.items.is_empty());
    }

    #[test]
    fn test_parser_collects_multiple_errors() {
        // Two deliberate bad tokens — parser should report both, not stop at first
        // This will exercise the error accumulator once top-level parsing is in place.
        // For now, skeleton skips unknown tokens, so this produces no errors.
        // This test will be updated in Step 3 when parse_program dispatches properly.
        let result = parse("");
        assert!(result.is_ok());
    }

    #[test]
    fn test_parser_recovers_after_error_and_continues() {
        // Skeleton always succeeds on empty — real recovery tested in Step 6
        let result = parse("");
        assert!(result.is_ok());
    }
}
