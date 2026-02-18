use std::fmt;

#[derive(Debug, PartialEq, Clone)]
pub enum Token {
    // Keywords
    Def,      // def
    Var,      // var
    For,      // for
    In,       // in
    Return,   // return

    // Symbols & Delimiters
    LBrace,   // {
    RBrace,   // }
    LParen,   // (
    RParen,   // )
    LBracket, // [
    RBracket, // ]
    Comma,    // ,
    DotDot,   // ..
    Newline,  // \n

    // Operators
    Assign,       // =
    SignalAssign, // <==
    Equals,       // ===
    Plus,         // +
    Minus,        // -
    Star,         // *
    Slash,        // /
    Percent,      // %

    // Literals
    Int(i64),
    Ident(String),

    // Control
    EOF,
    Illegal(char),
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Token::Def => write!(f, "def"),
            Token::Var => write!(f, "var"),
            Token::For => write!(f, "for"),
            Token::In => write!(f, "in"),
            Token::Return => write!(f, "return"),
            Token::LBrace => write!(f, "{{"),
            Token::RBrace => write!(f, "}}"),
            Token::LParen => write!(f, "("),
            Token::RParen => write!(f, ")"),
            Token::LBracket => write!(f, "["),
            Token::RBracket => write!(f, "]"),
            Token::Comma => write!(f, ","),
            Token::DotDot => write!(f, ".."),
            Token::Newline => write!(f, "\\n"),
            Token::Assign => write!(f, "="),
            Token::SignalAssign => write!(f, "<=="),
            Token::Equals => write!(f, "==="),
            Token::Plus => write!(f, "+"),
            Token::Minus => write!(f, "-"),
            Token::Star => write!(f, "*"),
            Token::Slash => write!(f, "/"),
            Token::Percent => write!(f, "%"),
            Token::Int(i) => write!(f, "{}", i),
            Token::Ident(s) => write!(f, "{}", s),
            Token::EOF => write!(f, "EOF"),
            Token::Illegal(c) => write!(f, "Illegal({})", c),
        }
    }
}
