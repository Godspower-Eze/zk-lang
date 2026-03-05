use crate::token::Token;
use std::iter::Peekable;
use std::str::Chars;

#[derive(Debug, thiserror::Error)]
pub enum LexerError {
    #[error("Unexpected character: {0}")]
    UnexpectedChar(char),
}

pub struct Lexer<'a> {
    input: Peekable<Chars<'a>>,
    current_char: Option<char>,
}

impl<'a> Lexer<'a> {
    pub fn new(input: &'a str) -> Self {
        let mut lexer = Lexer {
            input: input.chars().peekable(),
            current_char: None,
        };
        lexer.read_char();
        lexer
    }

    fn read_char(&mut self) {
        self.current_char = self.input.next();
    }

    fn peek_char(&mut self) -> Option<&char> {
        self.input.peek()
    }

    fn skip_whitespace_and_comments(&mut self) {
        loop {
            // Skip whitespace
            while let Some(ch) = self.current_char {
                if ch.is_whitespace() {
                    self.read_char();
                } else {
                    break;
                }
            }

            match self.current_char {
                Some('/') => match self.peek_char() {
                    // Single-line comment: // ...
                    Some('/') => {
                        while let Some(ch) = self.current_char {
                            if ch == '\n' { break; }
                            self.read_char();
                        }
                    }
                    // Multi-line comment: /* ... */
                    Some('*') => {
                        self.read_char(); // consume '/'
                        self.read_char(); // consume '*'
                        loop {
                            match self.current_char {
                                None => break, // unterminated comment — lexer will EOF
                                Some('*') => {
                                    self.read_char(); // consume '*'
                                    if let Some('/') = self.current_char {
                                        self.read_char(); // consume '/'
                                        break;
                                    }
                                }
                                _ => self.read_char(),
                            }
                        }
                    }
                    _ => break, // '/' that is not a comment — stop, let next_token handle it
                },
                _ => break,
            }
        }
    }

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

    // Read a short string literal enclosed in single quotes e.g. 'hello'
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

    // Read a path string enclosed in double quotes e.g. "path/to/file" or std.hints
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
            "class"  => Token::Class,
            "def"    => Token::Def,
            "hint"   => Token::Hint,
            "verify" => Token::Verify,
            "pub"    => Token::Pub,
            "struct" => Token::Struct,
            "for"    => Token::For,
            "in"     => Token::In,
            "return" => Token::Return,
            "import" => Token::Import,
            "from"   => Token::From,
            "int"    => Token::TypeInt,
            "u8"     => Token::TypeU8,
            "u16"    => Token::TypeU16,
            "u32"    => Token::TypeU32,
            "u64"    => Token::TypeU64,
            "u128"   => Token::TypeU128,
            "u256"   => Token::TypeU256,
            "i8"     => Token::TypeI8,
            "i16"    => Token::TypeI16,
            "i32"    => Token::TypeI32,
            "i64"    => Token::TypeI64,
            "i128"   => Token::TypeI128,
            "i256"   => Token::TypeI256,
            "bool"   => Token::TypeBool,
            "str"    => Token::TypeStr,
            _        => Token::Ident(ident.to_string()),
        }
    }

    pub fn next_token(&mut self) -> Token {
        self.skip_whitespace_and_comments();

        let token = match self.current_char {
            Some(ch) => match ch {
                '{' => Token::LBrace,
                '}' => Token::RBrace,
                '(' => Token::LParen,
                ')' => Token::RParen,
                '[' => Token::LBracket,
                ']' => Token::RBracket,
                ',' => Token::Comma,
                ';' => Token::Semicolon,
                ':' => Token::Colon,
                '+' => Token::Plus,
                '*' => Token::Star,
                '/' => Token::Slash,
                '%' => Token::Percent,
                '\'' => return self.read_short_string(), // early return — read_short_string advances
                '"'  => return self.read_path_string(),  // early return — read_path_string advances
                '.' => {
                    if let Some(&'.') = self.peek_char() {
                        self.read_char(); // consume first '.'
                        Token::DotDot
                    } else {
                        Token::Dot
                    }
                }
                '-' => {
                    if let Some(&'>') = self.peek_char() {
                        self.read_char(); // consume '-'
                        Token::Arrow
                    } else {
                        Token::Minus
                    }
                }
                '=' => {
                    if let Some(&'=') = self.peek_char() {
                        self.read_char(); // consume first '='
                        if let Some(&'=') = self.peek_char() {
                            self.read_char(); // consume second '='
                            Token::Equals // ===
                        } else {
                            Token::Illegal('=') // == is not in the grammar
                        }
                    } else {
                        Token::Assign // =
                    }
                }
                '<' => {
                    if let Some(&'=') = self.peek_char() {
                        self.read_char(); // consume '<'
                        if let Some(&'=') = self.peek_char() {
                            self.read_char(); // consume first '='
                            Token::SignalAssign // <==
                        } else {
                            Token::Illegal('<') // <= not in the grammar
                        }
                    } else {
                        Token::LessThan // < used in range constraints
                    }
                }
                _ => {
                    if ch.is_alphabetic() || ch == '_' {
                        let ident = self.read_identifier();
                        return Self::lookup_ident(&ident); // early return — read_identifier advances
                    } else if ch.is_ascii_digit() {
                        return Token::Int(self.read_number()); // early return — semantic analysis resolves type
                    } else {
                        Token::Illegal(ch)
                    }
                }
            },
            None => Token::EOF,
        };

        self.read_char();
        token
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_class_definition() {
        let input = "class Multiplier(a, pub b) -> c { }";
        let mut lexer = Lexer::new(input);

        assert_eq!(lexer.next_token(), Token::Class);
        assert_eq!(lexer.next_token(), Token::Ident("Multiplier".to_string()));
        assert_eq!(lexer.next_token(), Token::LParen);
        assert_eq!(lexer.next_token(), Token::Ident("a".to_string()));
        assert_eq!(lexer.next_token(), Token::Comma);
        assert_eq!(lexer.next_token(), Token::Pub);
        assert_eq!(lexer.next_token(), Token::Ident("b".to_string()));
        assert_eq!(lexer.next_token(), Token::RParen);
        assert_eq!(lexer.next_token(), Token::Arrow);
        assert_eq!(lexer.next_token(), Token::Ident("c".to_string()));
        assert_eq!(lexer.next_token(), Token::LBrace);
        assert_eq!(lexer.next_token(), Token::RBrace);
        assert_eq!(lexer.next_token(), Token::EOF);
    }

    #[test]
    fn test_def_with_types() {
        let input = "def process(x: u256, y: u64) -> u256 { return x; }";
        let mut lexer = Lexer::new(input);

        assert_eq!(lexer.next_token(), Token::Def);
        assert_eq!(lexer.next_token(), Token::Ident("process".to_string()));
        assert_eq!(lexer.next_token(), Token::LParen);
        assert_eq!(lexer.next_token(), Token::Ident("x".to_string()));
        assert_eq!(lexer.next_token(), Token::Colon);
        assert_eq!(lexer.next_token(), Token::TypeU256);
        assert_eq!(lexer.next_token(), Token::Comma);
        assert_eq!(lexer.next_token(), Token::Ident("y".to_string()));
        assert_eq!(lexer.next_token(), Token::Colon);
        assert_eq!(lexer.next_token(), Token::TypeU64);
        assert_eq!(lexer.next_token(), Token::RParen);
        assert_eq!(lexer.next_token(), Token::Arrow);
        assert_eq!(lexer.next_token(), Token::TypeU256);
        assert_eq!(lexer.next_token(), Token::LBrace);
        assert_eq!(lexer.next_token(), Token::Return);
        assert_eq!(lexer.next_token(), Token::Ident("x".to_string()));
        assert_eq!(lexer.next_token(), Token::Semicolon);
        assert_eq!(lexer.next_token(), Token::RBrace);
        assert_eq!(lexer.next_token(), Token::EOF);
    }

    #[test]
    fn test_operators() {
        let input = "=== <== = -> < + - * / % .. .";
        let mut lexer = Lexer::new(input);

        assert_eq!(lexer.next_token(), Token::Equals);
        assert_eq!(lexer.next_token(), Token::SignalAssign);
        assert_eq!(lexer.next_token(), Token::Assign);
        assert_eq!(lexer.next_token(), Token::Arrow);
        assert_eq!(lexer.next_token(), Token::LessThan);
        assert_eq!(lexer.next_token(), Token::Plus);
        assert_eq!(lexer.next_token(), Token::Minus);
        assert_eq!(lexer.next_token(), Token::Star);
        assert_eq!(lexer.next_token(), Token::Slash);
        assert_eq!(lexer.next_token(), Token::Percent);
        assert_eq!(lexer.next_token(), Token::DotDot);
        assert_eq!(lexer.next_token(), Token::Dot);
    }

    #[test]
    fn test_hint_and_verify() {
        let input = "hint div_rem(a, b) { } verify { }";
        let mut lexer = Lexer::new(input);

        assert_eq!(lexer.next_token(), Token::Hint);
        assert_eq!(lexer.next_token(), Token::Ident("div_rem".to_string()));
        assert_eq!(lexer.next_token(), Token::LParen);
        assert_eq!(lexer.next_token(), Token::Ident("a".to_string()));
        assert_eq!(lexer.next_token(), Token::Comma);
        assert_eq!(lexer.next_token(), Token::Ident("b".to_string()));
        assert_eq!(lexer.next_token(), Token::RParen);
        assert_eq!(lexer.next_token(), Token::LBrace);
        assert_eq!(lexer.next_token(), Token::RBrace);
        assert_eq!(lexer.next_token(), Token::Verify);
        assert_eq!(lexer.next_token(), Token::LBrace);
        assert_eq!(lexer.next_token(), Token::RBrace);
        assert_eq!(lexer.next_token(), Token::EOF);
    }

    #[test]
    fn test_integer_literals() {
        let input = "42 115792089237316195423570985008687907853269984665640564039457584007913129639935";
        let mut lexer = Lexer::new(input);

        // small number
        assert_eq!(lexer.next_token(), Token::Int("42".to_string()));
        // u256 max — would overflow i64, stored as raw string
        assert_eq!(lexer.next_token(), Token::Int(
            "115792089237316195423570985008687907853269984665640564039457584007913129639935".to_string()
        ));
        assert_eq!(lexer.next_token(), Token::EOF);
    }

    #[test]
    fn test_imports() {
        let input = r#"import Multiplier from "circuits/multiplier""#;
        let mut lexer = Lexer::new(input);

        assert_eq!(lexer.next_token(), Token::Import);
        assert_eq!(lexer.next_token(), Token::Ident("Multiplier".to_string()));
        assert_eq!(lexer.next_token(), Token::From);
        assert_eq!(lexer.next_token(), Token::PathStr("circuits/multiplier".to_string()));
        assert_eq!(lexer.next_token(), Token::EOF);
    }

    #[test]
    fn test_std_import() {
        let input = r#"import hint_div, hint_sqrt from std.hints"#;
        let mut lexer = Lexer::new(input);

        assert_eq!(lexer.next_token(), Token::Import);
        assert_eq!(lexer.next_token(), Token::Ident("hint_div".to_string()));
        assert_eq!(lexer.next_token(), Token::Comma);
        assert_eq!(lexer.next_token(), Token::Ident("hint_sqrt".to_string()));
        assert_eq!(lexer.next_token(), Token::From);
        assert_eq!(lexer.next_token(), Token::Ident("std".to_string()));
        assert_eq!(lexer.next_token(), Token::Dot);
        assert_eq!(lexer.next_token(), Token::Ident("hints".to_string()));
        assert_eq!(lexer.next_token(), Token::EOF);
    }

    #[test]
    fn test_integer_types() {
        let input = "u8 u16 u32 u64 u128 u256 i8 i16 i32 i64 i128 i256 int bool str";
        let mut lexer = Lexer::new(input);

        assert_eq!(lexer.next_token(), Token::TypeU8);
        assert_eq!(lexer.next_token(), Token::TypeU16);
        assert_eq!(lexer.next_token(), Token::TypeU32);
        assert_eq!(lexer.next_token(), Token::TypeU64);
        assert_eq!(lexer.next_token(), Token::TypeU128);
        assert_eq!(lexer.next_token(), Token::TypeU256);
        assert_eq!(lexer.next_token(), Token::TypeI8);
        assert_eq!(lexer.next_token(), Token::TypeI16);
        assert_eq!(lexer.next_token(), Token::TypeI32);
        assert_eq!(lexer.next_token(), Token::TypeI64);
        assert_eq!(lexer.next_token(), Token::TypeI128);
        assert_eq!(lexer.next_token(), Token::TypeI256);
        assert_eq!(lexer.next_token(), Token::TypeInt);
        assert_eq!(lexer.next_token(), Token::TypeBool);
        assert_eq!(lexer.next_token(), Token::TypeStr);
        assert_eq!(lexer.next_token(), Token::EOF);
    }

    #[test]
    fn test_short_string_literal() {
        let input = "'hello'";
        let mut lexer = Lexer::new(input);
        assert_eq!(lexer.next_token(), Token::Str("hello".to_string()));
        assert_eq!(lexer.next_token(), Token::EOF);
    }

    #[test]
    fn test_struct() {
        let input = "struct Point { x, y }";
        let mut lexer = Lexer::new(input);

        assert_eq!(lexer.next_token(), Token::Struct);
        assert_eq!(lexer.next_token(), Token::Ident("Point".to_string()));
        assert_eq!(lexer.next_token(), Token::LBrace);
        assert_eq!(lexer.next_token(), Token::Ident("x".to_string()));
        assert_eq!(lexer.next_token(), Token::Comma);
        assert_eq!(lexer.next_token(), Token::Ident("y".to_string()));
        assert_eq!(lexer.next_token(), Token::RBrace);
        assert_eq!(lexer.next_token(), Token::EOF);
    }

    #[test]
    fn test_inheritance() {
        let input = "class Child(a, b) -> c : Base { }";
        let mut lexer = Lexer::new(input);

        assert_eq!(lexer.next_token(), Token::Class);
        assert_eq!(lexer.next_token(), Token::Ident("Child".to_string()));
        assert_eq!(lexer.next_token(), Token::LParen);
        assert_eq!(lexer.next_token(), Token::Ident("a".to_string()));
        assert_eq!(lexer.next_token(), Token::Comma);
        assert_eq!(lexer.next_token(), Token::Ident("b".to_string()));
        assert_eq!(lexer.next_token(), Token::RParen);
        assert_eq!(lexer.next_token(), Token::Arrow);
        assert_eq!(lexer.next_token(), Token::Ident("c".to_string()));
        assert_eq!(lexer.next_token(), Token::Colon);
        assert_eq!(lexer.next_token(), Token::Ident("Base".to_string()));
        assert_eq!(lexer.next_token(), Token::LBrace);
        assert_eq!(lexer.next_token(), Token::RBrace);
        assert_eq!(lexer.next_token(), Token::EOF);
    }
}
