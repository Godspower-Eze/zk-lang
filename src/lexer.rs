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
    current_char: Option<char>, // Current char we are inspecting
}

impl<'a> Lexer<'a> {
    pub fn new(input: &'a str) -> Self {
        let mut lexer = Lexer {
            input: input.chars().peekable(),
            current_char: None,
        };
        lexer.read_char(); // Initialize current_char
        lexer
    }

    // Advance to the next character
    fn read_char(&mut self) {
        self.current_char = self.input.next();
    }

    // Look ahead without consuming
    fn peek_char(&mut self) -> Option<&char> {
        self.input.peek()
    }

    fn skip_whitespace(&mut self) {
        while let Some(ch) = self.current_char {
            if ch == ' ' || ch == '\t' || ch == '\r' {
                self.read_char();
            } else {
                break;
            }
        }
    }

    fn read_identifier(&mut self) -> String {
        let mut identifier = String::new();
        while let Some(ch) = self.current_char {
            if ch.is_alphanumeric() || ch == '_' {
                identifier.push(ch);
                self.read_char();
            } else {
                break;
            }
        }
        identifier
    }

    fn read_number(&mut self) -> i64 {
        let mut number_str = String::new();
        while let Some(ch) = self.current_char {
            if ch.is_digit(10) {
                number_str.push(ch);
                self.read_char();
            } else {
                break;
            }
        }
        number_str.parse().unwrap_or(0)
    }

    fn lookup_ident(&self, ident: &str) -> Token {
        match ident {
            "def" => Token::Def,
            "var" => Token::Var,
            "for" => Token::For,
            "in" => Token::In,
            "return" => Token::Return,
            _ => Token::Ident(ident.to_string()),
        }
    }

    pub fn next_token(&mut self) -> Token {
        self.skip_whitespace();

        let token = match self.current_char {
            Some(ch) => match ch {
                '{' => Token::LBrace,
                '}' => Token::RBrace,
                '(' => Token::LParen,
                ')' => Token::RParen,
                '[' => Token::LBracket,
                ']' => Token::RBracket,
                ',' => Token::Comma,
                '.' => {
                    if let Some(&'.') = self.peek_char() {
                        self.read_char(); // consume first '.'
                        Token::DotDot
                    } else {
                        Token::Illegal(ch)
                    }
                }
                '+' => Token::Plus,
                '-' => Token::Minus,
                '*' => Token::Star,
                '/' => Token::Slash,
                '%' => Token::Percent,
                '\n' => Token::Newline,
                '=' => {
                    if let Some(&'=') = self.peek_char() {
                        self.read_char(); // consume first '='
                        if let Some(&'=') = self.peek_char() {
                            self.read_char(); // consume second '='
                            Token::Equals // ===
                        } else {
                            Token::Illegal('=') // == is not in our grammar yet? Assuming === or =
                            // Actually pure equality might correspond to == in some languages, 
                            // but ZK usually uses === for constraints.
                            // If we see == and not ===, it might be illegal or just Equality check.
                            // For now let's assume we only strictly support ===
                        }
                    } else {
                        Token::Assign // =
                    }
                }
                '<' => {
                    if let Some(&'=') = self.peek_char() {
                        self.read_char(); // consume '<'
                        if let Some(&'=') = self.peek_char() {
                            self.read_char(); // consume '='
                            Token::SignalAssign // <==
                        } else {
                            Token::Illegal('<') // <= not supported yet
                        }
                    } else {
                        Token::Illegal(ch)
                    }
                }
                _ => {
                    if ch.is_alphabetic() || ch == '_' {
                        let ident = self.read_identifier();
                        return self.lookup_ident(&ident); // Early return because read_identifier advances
                    } else if ch.is_digit(10) {
                        return Token::Int(self.read_number()); // Early return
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
    fn test_simple_lexing() {
        // Updated syntax: def main(a, b) { x <== a * b }
        let input = "def main(a, b) { x <== a * b }";
        let mut lexer = Lexer::new(input);

        assert_eq!(lexer.next_token(), Token::Def);
        assert_eq!(lexer.next_token(), Token::Ident("main".to_string()));
        assert_eq!(lexer.next_token(), Token::LParen);
        assert_eq!(lexer.next_token(), Token::Ident("a".to_string()));
        assert_eq!(lexer.next_token(), Token::Comma);
        assert_eq!(lexer.next_token(), Token::Ident("b".to_string()));
        assert_eq!(lexer.next_token(), Token::RParen);
        assert_eq!(lexer.next_token(), Token::LBrace);
        assert_eq!(lexer.next_token(), Token::Ident("x".to_string()));
        assert_eq!(lexer.next_token(), Token::SignalAssign);
        assert_eq!(lexer.next_token(), Token::Ident("a".to_string()));
        assert_eq!(lexer.next_token(), Token::Star);
        assert_eq!(lexer.next_token(), Token::Ident("b".to_string()));
        assert_eq!(lexer.next_token(), Token::RBrace);
        assert_eq!(lexer.next_token(), Token::EOF);
    }
    
    #[test]
    fn test_operators() {
        let input = "=== <== = + - * / % ..";
        let mut lexer = Lexer::new(input);
        
        assert_eq!(lexer.next_token(), Token::Equals);
        assert_eq!(lexer.next_token(), Token::SignalAssign);
        assert_eq!(lexer.next_token(), Token::Assign);
        assert_eq!(lexer.next_token(), Token::Plus);
        assert_eq!(lexer.next_token(), Token::Minus);
        assert_eq!(lexer.next_token(), Token::Star);
        assert_eq!(lexer.next_token(), Token::Slash);
        assert_eq!(lexer.next_token(), Token::Percent);
        assert_eq!(lexer.next_token(), Token::DotDot);
    }
}
