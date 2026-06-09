use std::collections::VecDeque;
use std::iter::Peekable;
use std::str::Chars;

use crate::ast::Span;
use crate::token::Token;

#[derive(Debug, thiserror::Error)]
pub enum LexerError {
    #[error("Unexpected character: {0}")]
    UnexpectedChar(char),
}

pub struct Lexer<'a> {
    input: Peekable<Chars<'a>>,
    current_char: Option<char>,
    line: usize,
    col: usize,
    /// Stack of indentation widths (in spaces). Always starts with [0].
    indent_stack: Vec<usize>,
    /// Tokens queued up by indentation processing — returned before lexing new input.
    pending: VecDeque<(Token, Span)>,
    /// Stack of open `(` or `[` brackets with their opening span.
    /// When non-empty, newlines are insignificant.
    open_brackets: Vec<(char, Span)>,
    /// True once we have queued the final Dedents + EOF at end of input.
    eof_handled: bool,
}

impl<'a> Lexer<'a> {
    pub fn new(input: &'a str) -> Self {
        let mut lexer = Lexer {
            input: input.chars().peekable(),
            current_char: None,
            line: 1,
            col: 0,
            indent_stack: vec![0],
            pending: VecDeque::new(),
            open_brackets: Vec::new(),
            eof_handled: false,
        };
        lexer.read_char();
        lexer
    }

    fn read_char(&mut self) {
        match self.current_char {
            Some('\n') => {
                self.line += 1;
                self.col = 1;
            }
            _ => {
                self.col += 1;
            }
        }
        self.current_char = self.input.next();
    }

    /// Snapshot the current position as the start of a token.
    pub fn position(&self) -> (usize, usize) {
        (self.line, self.col)
    }

    fn peek_char(&mut self) -> Option<&char> {
        self.input.peek()
    }

    // -----------------------------------------------------------------------
    // Whitespace / comment skipping (horizontal only — does NOT consume \n)
    // -----------------------------------------------------------------------

    fn skip_inline_whitespace(&mut self) {
        while let Some(ch) = self.current_char {
            if ch == ' ' || ch == '\t' || ch == '\r' {
                self.read_char();
            } else {
                break;
            }
        }
    }

    /// Skip a `#` line comment, stopping at `\n` without consuming it.
    fn skip_line_comment(&mut self) {
        while let Some(ch) = self.current_char {
            if ch == '\n' {
                break;
            }
            self.read_char();
        }
    }

    /// Skip inline whitespace (spaces/tabs) and `#` comments, but never `\n`.
    fn skip_inline_whitespace_and_comments(&mut self) {
        loop {
            self.skip_inline_whitespace();
            if self.current_char == Some('#') {
                self.skip_line_comment();
            } else {
                break;
            }
        }
    }

    // -----------------------------------------------------------------------
    // Indentation helpers
    // -----------------------------------------------------------------------

    /// Consume leading spaces/tabs at the start of a line, return the column
    /// width (tabs = 4 spaces). Mixing spaces and tabs on the same line is
    /// a TabError — queued as Token::Error.
    fn count_and_consume_indent(&mut self) -> usize {
        let mut count = 0;
        let mut seen_space = false;
        let mut seen_tab = false;
        while let Some(ch) = self.current_char {
            match ch {
                ' ' => {
                    if seen_tab {
                        self.pending.push_back((
                            Token::Error(
                                "TabError: inconsistent use of tabs and spaces in indentation"
                                    .to_string(),
                            ),
                            Span::new(self.line, self.col, self.line, self.col),
                        ));
                    }
                    seen_space = true;
                    count += 1;
                    self.read_char();
                }
                '\t' => {
                    if seen_space {
                        self.pending.push_back((
                            Token::Error(
                                "TabError: inconsistent use of tabs and spaces in indentation"
                                    .to_string(),
                            ),
                            Span::new(self.line, self.col, self.line, self.col),
                        ));
                    }
                    seen_tab = true;
                    count += 4;
                    self.read_char();
                }
                '\r' => {
                    self.read_char();
                } // skip bare CR
                _ => break,
            }
        }
        count
    }

    /// Queue a Newline token and any Indent / Dedent tokens that follow from
    /// the indent level change `new_indent` vs the top of `indent_stack`.
    fn emit_indent_tokens(&mut self, new_indent: usize, span: &Span) {
        let current = *self.indent_stack.last().unwrap_or(&0);
        self.pending.push_back((Token::Newline, span.clone()));
        if new_indent > current {
            self.indent_stack.push(new_indent);
            self.pending.push_back((Token::Indent, span.clone()));
        } else if new_indent < current {
            while self.indent_stack.len() > 1
                && *self.indent_stack.last().unwrap_or(&0) > new_indent
            {
                self.indent_stack.pop();
                self.pending.push_back((Token::Dedent, span.clone()));
            }
        }
        // new_indent == current → only the Newline is needed
    }

    /// Queue the final Newline + all pending Dedents + EOF at end of input.
    /// Also emits errors for any unclosed brackets, innermost first.
    fn queue_eof_tokens(&mut self, span: Span) {
        for (ch, open_span) in self.open_brackets.drain(..).rev() {
            self.pending.push_back((
                Token::Error(format!(
                    "unclosed '{}' at line {}, col {}",
                    ch, open_span.start_line, open_span.start_col
                )),
                open_span,
            ));
        }
        self.pending.push_back((Token::Newline, span.clone()));
        while self.indent_stack.len() > 1 {
            self.indent_stack.pop();
            self.pending.push_back((Token::Dedent, span.clone()));
        }
        self.eof_handled = true;
        self.pending.push_back((Token::EOF, span));
    }

    /// Process a significant `\n` (called when `open_brackets` is empty).
    /// Consumes the `\n`, skips blank / comment-only lines, then queues
    /// Newline + Indent/Dedent for the first real line that follows.
    fn process_significant_newline(&mut self) {
        let span = Span::new(self.line, self.col, self.line, self.col);
        self.read_char(); // consume '\n'

        loop {
            let indent = self.count_and_consume_indent();

            // After consuming indent spaces, check what's on this line.
            match self.current_char {
                // ---- End of input -----------------------------------------
                None => {
                    self.queue_eof_tokens(span);
                    return;
                }
                // ---- Blank line (empty or only spaces we just consumed) ---
                Some('\n') => {
                    self.read_char(); // consume blank line's \n, try next line
                    continue;
                }
                // ---- Comment-only line (#) --------------------------------
                Some('#') => {
                    self.skip_line_comment(); // stops before \n
                    match self.current_char {
                        Some('\n') => {
                            self.read_char();
                            continue;
                        }
                        None => {
                            self.queue_eof_tokens(span);
                            return;
                        }
                        _ => unreachable!(),
                    }
                }
                // ---- Real content ----------------------------------------
                _ => {
                    self.emit_indent_tokens(indent, &span);
                    return;
                }
            }
        }
    }

    // -----------------------------------------------------------------------
    // Token reading helpers
    // -----------------------------------------------------------------------

    fn read_identifier(&mut self) -> String {
        let mut ident = String::new();
        while let Some(ch) = self.current_char {
            if ch.is_alphanumeric() || ch == '_' {
                ident.push(ch);
                self.read_char();
            } else {
                break;
            }
        }
        ident
    }

    fn read_number(&mut self) -> String {
        let mut number_str = String::new();
        while let Some(ch) = self.current_char {
            if ch.is_ascii_digit() {
                number_str.push(ch);
                self.read_char();
            } else {
                break;
            }
        }
        number_str
    }

    fn read_short_string(&mut self) -> Token {
        let mut s = String::new();
        self.read_char(); // consume opening '
        while let Some(ch) = self.current_char {
            if ch == '\'' {
                self.read_char(); // consume closing '
                break;
            }
            s.push(ch);
            self.read_char();
        }
        Token::Str(s)
    }

    fn read_path_string(&mut self) -> Token {
        let mut s = String::new();
        self.read_char(); // consume opening "
        while let Some(ch) = self.current_char {
            if ch == '"' {
                self.read_char(); // consume closing "
                break;
            }
            s.push(ch);
            self.read_char();
        }
        Token::PathStr(s)
    }

    fn lookup_ident(ident: &str) -> Token {
        match ident {
            "circuit" => Token::Circuit,
            "def" => Token::Def,
            "hint" => Token::Hint,
            "verify" => Token::Verify,
            "pub" => Token::Pub,
            "struct" => Token::Struct,
            "for" => Token::For,
            "in" => Token::In,
            "return" => Token::Return,
            "import" => Token::Import,
            "from" => Token::From,
            "int" => Token::TypeInt,
            "u8" => Token::TypeU8,
            "u16" => Token::TypeU16,
            "u32" => Token::TypeU32,
            "u64" => Token::TypeU64,
            "u128" => Token::TypeU128,
            "u256" => Token::TypeU256,
            "i8" => Token::TypeI8,
            "i16" => Token::TypeI16,
            "i32" => Token::TypeI32,
            "i64" => Token::TypeI64,
            "i128" => Token::TypeI128,
            "i256" => Token::TypeI256,
            "bool" => Token::TypeBool,
            "str" => Token::TypeStr,
            _ => Token::Ident(ident.to_string()),
        }
    }

    // -----------------------------------------------------------------------
    // Main entry point
    // -----------------------------------------------------------------------

    pub fn next_token(&mut self) -> (Token, Span) {
        // Drain the pending queue before lexing new input.
        if let Some(tok) = self.pending.pop_front() {
            return tok;
        }

        // Skip horizontal whitespace and inline comments (never newlines).
        self.skip_inline_whitespace_and_comments();

        let (start_line, start_col) = self.position();

        match self.current_char {
            // ---- End of input -------------------------------------------
            None => {
                if !self.eof_handled {
                    let span = Span::new(start_line, start_col, start_line, start_col);
                    self.queue_eof_tokens(span);
                    return self.pending.pop_front().unwrap();
                }
                let span = Span::new(start_line, start_col, start_line, start_col);
                (Token::EOF, span)
            }

            // ---- Significant newline ------------------------------------
            Some('\n') => {
                if self.open_brackets.is_empty() {
                    self.process_significant_newline();
                    // pending is now populated; return the first queued token.
                    // If pending is somehow empty (all-blank file), recurse.
                    if let Some(tok) = self.pending.pop_front() {
                        return tok;
                    }
                    return self.next_token();
                } else {
                    // Inside `(` or `[` — newline is insignificant, skip it.
                    self.read_char();
                    return self.next_token();
                }
            }

            // ---- Semicolon (optional explicit statement terminator) -----
            Some(';') => {
                let span = Span::new(start_line, start_col, start_line, start_col + 1);
                self.read_char();
                (Token::Semicolon, span)
            }

            // ---- All other characters -----------------------------------
            Some(ch) => {
                let token = match ch {
                    '(' => {
                        let open_span = Span::new(start_line, start_col, start_line, start_col + 1);
                        self.open_brackets.push(('(', open_span));
                        Token::LParen
                    }
                    ')' => match self.open_brackets.last() {
                        Some(('(', _)) => {
                            self.open_brackets.pop();
                            Token::RParen
                        }
                        Some((ch, span)) => {
                            let msg = format!(
                                "mismatched bracket: '{}' opened at line {}, col {} closed by ')'",
                                ch, span.start_line, span.start_col
                            );
                            self.open_brackets.pop();
                            Token::Error(msg)
                        }
                        None => Token::Error("unmatched ')' — no opening '(' found".to_string()),
                    },
                    '[' => {
                        let open_span = Span::new(start_line, start_col, start_line, start_col + 1);
                        self.open_brackets.push(('[', open_span));
                        Token::LBracket
                    }
                    ']' => match self.open_brackets.last() {
                        Some(('[', _)) => {
                            self.open_brackets.pop();
                            Token::RBracket
                        }
                        Some((ch, span)) => {
                            let msg = format!(
                                "mismatched bracket: '{}' opened at line {}, col {} closed by ']'",
                                ch, span.start_line, span.start_col
                            );
                            self.open_brackets.pop();
                            Token::Error(msg)
                        }
                        None => Token::Error("unmatched ']' — no opening '[' found".to_string()),
                    },
                    ',' => Token::Comma,
                    ':' => Token::Colon,
                    '+' => Token::Plus,
                    '*' => Token::Star,
                    '%' => Token::Percent,
                    '\'' => {
                        let tok = self.read_short_string();
                        let (el, ec) = self.position();
                        return (tok, Span::new(start_line, start_col, el, ec));
                    }
                    '"' => {
                        let tok = self.read_path_string();
                        let (el, ec) = self.position();
                        return (tok, Span::new(start_line, start_col, el, ec));
                    }
                    '.' => {
                        if let Some(&'.') = self.peek_char() {
                            self.read_char();
                            Token::DotDot
                        } else {
                            Token::Dot
                        }
                    }
                    '/' => Token::Slash,
                    '-' => {
                        if let Some(&'>') = self.peek_char() {
                            self.read_char();
                            Token::Arrow
                        } else {
                            Token::Minus
                        }
                    }
                    '=' => {
                        if let Some(&'=') = self.peek_char() {
                            self.read_char();
                            if let Some(&'=') = self.peek_char() {
                                self.read_char();
                                Token::Equals // ===
                            } else {
                                Token::EqEq // ==
                            }
                        } else {
                            Token::Assign // =
                        }
                    }
                    '!' => {
                        if let Some(&'=') = self.peek_char() {
                            self.read_char();
                            Token::NotEq // !=
                        } else {
                            Token::Illegal("!".to_string())
                        }
                    }
                    '<' => {
                        if let Some(&'=') = self.peek_char() {
                            self.read_char();
                            if let Some(&'=') = self.peek_char() {
                                self.read_char();
                                Token::SignalAssign // <==
                            } else {
                                Token::LessEq // <=
                            }
                        } else {
                            Token::LessThan // <
                        }
                    }
                    '>' => {
                        if let Some(&'=') = self.peek_char() {
                            self.read_char();
                            Token::GreaterEq // >=
                        } else {
                            Token::GreaterThan // >
                        }
                    }
                    _ => {
                        if ch.is_alphabetic() || ch == '_' {
                            let ident = self.read_identifier();
                            let (el, ec) = self.position();
                            return (
                                Self::lookup_ident(&ident),
                                Span::new(start_line, start_col, el, ec),
                            );
                        } else if ch.is_ascii_digit() {
                            let num = self.read_number();
                            let (el, ec) = self.position();
                            return (Token::Int(num), Span::new(start_line, start_col, el, ec));
                        } else {
                            Token::Illegal(ch.to_string())
                        }
                    }
                };

                self.read_char();
                let (end_line, end_col) = self.position();
                (token, Span::new(start_line, start_col, end_line, end_col))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tok(lexer: &mut Lexer) -> Token {
        lexer.next_token().0
    }

    /// Collect all tokens until (and including) EOF.
    fn all_tokens(input: &str) -> Vec<Token> {
        let mut lexer = Lexer::new(input);
        let mut tokens = Vec::new();
        loop {
            let t = tok(&mut lexer);
            let done = t == Token::EOF;
            tokens.push(t);
            if done {
                break;
            }
        }
        tokens
    }

    // -----------------------------------------------------------------------
    // Circuit header
    // -----------------------------------------------------------------------

    #[test]
    fn test_circuit_header() {
        let tokens = all_tokens("circuit Multiplier:");
        assert_eq!(
            tokens,
            vec![
                Token::Circuit,
                Token::Ident("Multiplier".to_string()),
                Token::Colon,
                Token::Newline,
                Token::EOF,
            ]
        );
    }

    // -----------------------------------------------------------------------
    // def with indented body
    // -----------------------------------------------------------------------

    #[test]
    fn test_def_with_indented_body() {
        let input = "def process(x: u256, y: u64) -> u256:\n    return x\n";
        let tokens = all_tokens(input);
        assert_eq!(
            tokens,
            vec![
                Token::Def,
                Token::Ident("process".to_string()),
                Token::LParen,
                Token::Ident("x".to_string()),
                Token::Colon,
                Token::TypeU256,
                Token::Comma,
                Token::Ident("y".to_string()),
                Token::Colon,
                Token::TypeU64,
                Token::RParen,
                Token::Arrow,
                Token::TypeU256,
                Token::Colon,
                Token::Newline,
                Token::Indent,
                Token::Return,
                Token::Ident("x".to_string()),
                Token::Newline,
                Token::Dedent,
                Token::EOF,
            ]
        );
    }

    // -----------------------------------------------------------------------
    // Operators (all on one line — no indentation changes)
    // -----------------------------------------------------------------------

    #[test]
    fn test_operators() {
        let tokens = all_tokens("=== == != <== <= < >= > = -> + - * / % .. .");
        assert_eq!(tokens[0], Token::Equals);
        assert_eq!(tokens[1], Token::EqEq);
        assert_eq!(tokens[2], Token::NotEq);
        assert_eq!(tokens[3], Token::SignalAssign);
        assert_eq!(tokens[4], Token::LessEq);
        assert_eq!(tokens[5], Token::LessThan);
        assert_eq!(tokens[6], Token::GreaterEq);
        assert_eq!(tokens[7], Token::GreaterThan);
        assert_eq!(tokens[8], Token::Assign);
        assert_eq!(tokens[9], Token::Arrow);
        assert_eq!(tokens[10], Token::Plus);
        assert_eq!(tokens[11], Token::Minus);
        assert_eq!(tokens[12], Token::Star);
        assert_eq!(tokens[13], Token::Slash);
        assert_eq!(tokens[14], Token::Percent);
        assert_eq!(tokens[15], Token::DotDot);
        assert_eq!(tokens[16], Token::Dot);
    }

    // -----------------------------------------------------------------------
    // hint header
    // -----------------------------------------------------------------------

    #[test]
    fn test_hint_header() {
        let tokens = all_tokens("hint div_rem(a, b):");
        assert_eq!(
            tokens,
            vec![
                Token::Hint,
                Token::Ident("div_rem".to_string()),
                Token::LParen,
                Token::Ident("a".to_string()),
                Token::Comma,
                Token::Ident("b".to_string()),
                Token::RParen,
                Token::Colon,
                Token::Newline,
                Token::EOF,
            ]
        );
    }

    // -----------------------------------------------------------------------
    // hint with indented verify sub-block
    // -----------------------------------------------------------------------

    #[test]
    fn test_hint_with_verify_block() {
        let input = "hint div_rem(a, b):\n    q = a / b\n    verify:\n        q * b === a\n";
        let tokens = all_tokens(input);
        assert_eq!(
            tokens,
            vec![
                Token::Hint,
                Token::Ident("div_rem".to_string()),
                Token::LParen,
                Token::Ident("a".to_string()),
                Token::Comma,
                Token::Ident("b".to_string()),
                Token::RParen,
                Token::Colon,
                Token::Newline,
                Token::Indent,
                Token::Ident("q".to_string()),
                Token::Assign,
                Token::Ident("a".to_string()),
                Token::Slash,
                Token::Ident("b".to_string()),
                Token::Newline,
                Token::Verify,
                Token::Colon,
                Token::Newline,
                Token::Indent,
                Token::Ident("q".to_string()),
                Token::Star,
                Token::Ident("b".to_string()),
                Token::Equals,
                Token::Ident("a".to_string()),
                Token::Newline,
                Token::Dedent,
                Token::Dedent,
                Token::EOF,
            ]
        );
    }

    // -----------------------------------------------------------------------
    // Integer literals (including u256-sized)
    // -----------------------------------------------------------------------

    #[test]
    fn test_integer_literals() {
        let input =
            "42 115792089237316195423570985008687907853269984665640564039457584007913129639935";
        let mut lexer = Lexer::new(input);
        assert_eq!(tok(&mut lexer), Token::Int("42".to_string()));
        assert_eq!(
            tok(&mut lexer),
            Token::Int(
                "115792089237316195423570985008687907853269984665640564039457584007913129639935"
                    .to_string()
            )
        );
    }

    // -----------------------------------------------------------------------
    // Imports
    // -----------------------------------------------------------------------

    #[test]
    fn test_import_from_file() {
        let tokens = all_tokens(r#"import Multiplier from "circuits/multiplier""#);
        assert_eq!(
            tokens,
            vec![
                Token::Import,
                Token::Ident("Multiplier".to_string()),
                Token::From,
                Token::PathStr("circuits/multiplier".to_string()),
                Token::Newline,
                Token::EOF,
            ]
        );
    }

    #[test]
    fn test_std_import() {
        let mut lexer = Lexer::new("import hint_div, hint_sqrt from std.hints");
        assert_eq!(tok(&mut lexer), Token::Import);
        assert_eq!(tok(&mut lexer), Token::Ident("hint_div".to_string()));
        assert_eq!(tok(&mut lexer), Token::Comma);
        assert_eq!(tok(&mut lexer), Token::Ident("hint_sqrt".to_string()));
        assert_eq!(tok(&mut lexer), Token::From);
        assert_eq!(tok(&mut lexer), Token::Ident("std".to_string()));
        assert_eq!(tok(&mut lexer), Token::Dot);
        assert_eq!(tok(&mut lexer), Token::Ident("hints".to_string()));
    }

    // -----------------------------------------------------------------------
    // Type keywords
    // -----------------------------------------------------------------------

    #[test]
    fn test_integer_types() {
        let input = "u8 u16 u32 u64 u128 u256 i8 i16 i32 i64 i128 i256 int bool str";
        let mut lexer = Lexer::new(input);
        assert_eq!(tok(&mut lexer), Token::TypeU8);
        assert_eq!(tok(&mut lexer), Token::TypeU16);
        assert_eq!(tok(&mut lexer), Token::TypeU32);
        assert_eq!(tok(&mut lexer), Token::TypeU64);
        assert_eq!(tok(&mut lexer), Token::TypeU128);
        assert_eq!(tok(&mut lexer), Token::TypeU256);
        assert_eq!(tok(&mut lexer), Token::TypeI8);
        assert_eq!(tok(&mut lexer), Token::TypeI16);
        assert_eq!(tok(&mut lexer), Token::TypeI32);
        assert_eq!(tok(&mut lexer), Token::TypeI64);
        assert_eq!(tok(&mut lexer), Token::TypeI128);
        assert_eq!(tok(&mut lexer), Token::TypeI256);
        assert_eq!(tok(&mut lexer), Token::TypeInt);
        assert_eq!(tok(&mut lexer), Token::TypeBool);
        assert_eq!(tok(&mut lexer), Token::TypeStr);
    }

    // -----------------------------------------------------------------------
    // String literal
    // -----------------------------------------------------------------------

    #[test]
    fn test_short_string_literal() {
        let mut lexer = Lexer::new("'hello'");
        assert_eq!(tok(&mut lexer), Token::Str("hello".to_string()));
    }

    // -----------------------------------------------------------------------
    // Struct header
    // -----------------------------------------------------------------------

    #[test]
    fn test_struct_header() {
        let tokens = all_tokens("struct Point");
        assert_eq!(
            tokens,
            vec![
                Token::Struct,
                Token::Ident("Point".to_string()),
                Token::Newline,
                Token::EOF,
            ]
        );
    }

    // -----------------------------------------------------------------------
    // Inheritance syntax: circuit Child(Base1, Base2):
    // -----------------------------------------------------------------------

    #[test]
    fn test_circuit_with_inheritance() {
        let tokens = all_tokens("circuit Child(Base1, Base2):");
        assert_eq!(
            tokens,
            vec![
                Token::Circuit,
                Token::Ident("Child".to_string()),
                Token::LParen,
                Token::Ident("Base1".to_string()),
                Token::Comma,
                Token::Ident("Base2".to_string()),
                Token::RParen,
                Token::Colon,
                Token::Newline,
                Token::EOF,
            ]
        );
    }

    // -----------------------------------------------------------------------
    // Multi-level indentation (circuit body with a nested def)
    // -----------------------------------------------------------------------

    #[test]
    fn test_nested_indentation() {
        let input = "circuit Foo:\n    def __main__():\n        c <== a\n";
        let tokens = all_tokens(input);
        assert_eq!(
            tokens,
            vec![
                Token::Circuit,
                Token::Ident("Foo".to_string()),
                Token::Colon,
                Token::Newline,
                Token::Indent,
                Token::Def,
                Token::Ident("__main__".to_string()),
                Token::LParen,
                Token::RParen,
                Token::Colon,
                Token::Newline,
                Token::Indent,
                Token::Ident("c".to_string()),
                Token::SignalAssign,
                Token::Ident("a".to_string()),
                Token::Newline,
                Token::Dedent,
                Token::Dedent,
                Token::EOF,
            ]
        );
    }

    // -----------------------------------------------------------------------
    // Implicit line continuation inside parentheses
    // -----------------------------------------------------------------------

    #[test]
    fn test_implicit_continuation_in_parens() {
        // Newlines inside () are ignored — no Indent/Dedent/Newline emitted
        let input = "foo(\n    a,\n    b\n)";
        let tokens = all_tokens(input);
        assert_eq!(
            tokens,
            vec![
                Token::Ident("foo".to_string()),
                Token::LParen,
                Token::Ident("a".to_string()),
                Token::Comma,
                Token::Ident("b".to_string()),
                Token::RParen,
                Token::Newline,
                Token::EOF,
            ]
        );
    }

    // -----------------------------------------------------------------------
    // Optional semicolon
    // -----------------------------------------------------------------------

    #[test]
    fn test_semicolon_optional() {
        let tokens = all_tokens("x = 1; y = 2");
        assert_eq!(
            tokens,
            vec![
                Token::Ident("x".to_string()),
                Token::Assign,
                Token::Int("1".to_string()),
                Token::Semicolon,
                Token::Ident("y".to_string()),
                Token::Assign,
                Token::Int("2".to_string()),
                Token::Newline,
                Token::EOF,
            ]
        );
    }

    // -----------------------------------------------------------------------
    // Blank lines are ignored
    // -----------------------------------------------------------------------

    #[test]
    fn test_blank_lines_ignored() {
        let input = "a = 1\n\n\nb = 2\n";
        let tokens = all_tokens(input);
        assert_eq!(
            tokens,
            vec![
                Token::Ident("a".to_string()),
                Token::Assign,
                Token::Int("1".to_string()),
                Token::Newline,
                Token::Ident("b".to_string()),
                Token::Assign,
                Token::Int("2".to_string()),
                Token::Newline,
                Token::EOF,
            ]
        );
    }

    // -----------------------------------------------------------------------
    // Hash comments (Python-style)
    // -----------------------------------------------------------------------

    #[test]
    fn test_inline_comment_ignored() {
        // # comment after statement — treated as end of line
        let tokens = all_tokens("x = 1 # this is a comment\ny = 2\n");
        assert_eq!(
            tokens,
            vec![
                Token::Ident("x".to_string()),
                Token::Assign,
                Token::Int("1".to_string()),
                Token::Newline,
                Token::Ident("y".to_string()),
                Token::Assign,
                Token::Int("2".to_string()),
                Token::Newline,
                Token::EOF,
            ]
        );
    }

    #[test]
    fn test_comment_only_line_ignored() {
        // A line with only a # comment is treated as blank
        let tokens = all_tokens("a = 1\n# full line comment\nb = 2\n");
        assert_eq!(
            tokens,
            vec![
                Token::Ident("a".to_string()),
                Token::Assign,
                Token::Int("1".to_string()),
                Token::Newline,
                Token::Ident("b".to_string()),
                Token::Assign,
                Token::Int("2".to_string()),
                Token::Newline,
                Token::EOF,
            ]
        );
    }

    // -----------------------------------------------------------------------
    // Span tracking
    // -----------------------------------------------------------------------

    #[test]
    fn test_span_tracking() {
        let input = "circuit Foo";
        let mut lexer = Lexer::new(input);

        let (tok1, span1) = lexer.next_token();
        assert_eq!(tok1, Token::Circuit);
        assert_eq!(span1.start_line, 1);
        assert_eq!(span1.start_col, 1);

        let (tok2, span2) = lexer.next_token();
        assert_eq!(tok2, Token::Ident("Foo".to_string()));
        assert_eq!(span2.start_line, 1);
        assert_eq!(span2.start_col, 9); // "circuit " = 7 chars + space → col 9
    }

    // -----------------------------------------------------------------------
    // Bracket error detection
    // -----------------------------------------------------------------------

    #[test]
    fn test_unclosed_paren_at_eof() {
        let tokens = all_tokens("foo(a, b");
        assert!(tokens
            .iter()
            .any(|t| matches!(t, Token::Error(m) if m.contains("unclosed '('"))))
    }

    #[test]
    fn test_unclosed_bracket_at_eof() {
        let tokens = all_tokens("foo[0");
        assert!(tokens
            .iter()
            .any(|t| matches!(t, Token::Error(m) if m.contains("unclosed '['"))))
    }

    #[test]
    fn test_mismatched_paren_closed_by_bracket() {
        let tokens = all_tokens("foo(a]");
        assert!(tokens
            .iter()
            .any(|t| matches!(t, Token::Error(m) if m.contains("mismatched"))))
    }

    #[test]
    fn test_mismatched_bracket_closed_by_paren() {
        let tokens = all_tokens("foo[a)");
        assert!(tokens
            .iter()
            .any(|t| matches!(t, Token::Error(m) if m.contains("mismatched"))))
    }

    #[test]
    fn test_unmatched_close_paren() {
        let tokens = all_tokens("foo)");
        assert!(tokens
            .iter()
            .any(|t| matches!(t, Token::Error(m) if m.contains("unmatched ')'"))))
    }

    #[test]
    fn test_unmatched_close_bracket() {
        let tokens = all_tokens("foo]");
        assert!(tokens
            .iter()
            .any(|t| matches!(t, Token::Error(m) if m.contains("unmatched ']'"))))
    }

    #[test]
    fn test_nested_unclosed_brackets() {
        // outer ( unclosed, inner [ properly closed
        let tokens = all_tokens("foo(bar[0]");
        assert!(tokens
            .iter()
            .any(|t| matches!(t, Token::Error(m) if m.contains("unclosed '('"))))
    }

    // -----------------------------------------------------------------------
    // Tab/space mixing detection
    // -----------------------------------------------------------------------

    #[test]
    fn test_tab_then_space_is_taberror() {
        // tab followed by space on same indented line
        let tokens = all_tokens("circuit Foo:\n\t out <== 1\n");
        assert!(tokens
            .iter()
            .any(|t| matches!(t, Token::Error(m) if m.contains("TabError"))))
    }

    #[test]
    fn test_space_then_tab_is_taberror() {
        // space followed by tab on same indented line
        let tokens = all_tokens("circuit Foo:\n \t out <== 1\n");
        assert!(tokens
            .iter()
            .any(|t| matches!(t, Token::Error(m) if m.contains("TabError"))))
    }

    #[test]
    fn test_spaces_only_no_taberror() {
        let tokens = all_tokens("circuit Foo:\n    out <== 1\n");
        assert!(!tokens
            .iter()
            .any(|t| matches!(t, Token::Error(m) if m.contains("TabError"))))
    }

    #[test]
    fn test_tab_only_no_taberror() {
        let tokens = all_tokens("circuit Foo:\n\tout <== 1\n");
        assert!(!tokens
            .iter()
            .any(|t| matches!(t, Token::Error(m) if m.contains("TabError"))))
    }
}
