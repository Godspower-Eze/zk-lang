use std::fmt;

#[derive(Debug, PartialEq, Clone)]
pub enum Token {
    // Keywords
    Class,    // class
    Def,      // def
    Hint,     // hint
    Verify,   // verify
    Pub,      // pub
    Struct,   // struct
    For,      // for
    In,       // in
    Return,   // return
    Import,   // import
    From,     // from

    // Type keywords — unsigned
    TypeInt,  // int (default, untyped)
    TypeU8,   // u8
    TypeU16,  // u16
    TypeU32,  // u32
    TypeU64,  // u64
    TypeU128, // u128
    TypeU256, // u256

    // Type keywords — signed
    TypeI8,   // i8
    TypeI16,  // i16
    TypeI32,  // i32
    TypeI64,  // i64
    TypeI128, // i128
    TypeI256, // i256

    // Other types
    TypeBool, // bool
    TypeStr,  // str

    // Symbols & Delimiters
    LBrace,    // {
    RBrace,    // }
    LParen,    // (
    RParen,    // )
    LBracket,  // [
    RBracket,  // ]
    Comma,     // ,
    Semicolon, // ;
    Colon,     // :
    Dot,       // .
    DotDot,    // ..
    Arrow,     // ->

    // Operators
    Assign,       // =
    SignalAssign, // <==
    Equals,       // ===
    LessThan,     // <
    Plus,         // +
    Minus,        // -
    Star,         // *
    Slash,        // /
    Percent,      // %

    // Literals
    Int(String),      // raw digit string — type resolved in semantic analysis
    Str(String),      // short string literal 'hello'
    PathStr(String),  // import path string "path/to/file"
    Ident(String),

    // Control
    EOF,
    Illegal(char),
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Token::Class => write!(f, "class"),
            Token::Def => write!(f, "def"),
            Token::Hint => write!(f, "hint"),
            Token::Verify => write!(f, "verify"),
            Token::Pub => write!(f, "pub"),
            Token::Struct => write!(f, "struct"),
            Token::For => write!(f, "for"),
            Token::In => write!(f, "in"),
            Token::Return => write!(f, "return"),
            Token::Import => write!(f, "import"),
            Token::From => write!(f, "from"),
            Token::TypeInt => write!(f, "int"),
            Token::TypeU8 => write!(f, "u8"),
            Token::TypeU16 => write!(f, "u16"),
            Token::TypeU32 => write!(f, "u32"),
            Token::TypeU64 => write!(f, "u64"),
            Token::TypeU128 => write!(f, "u128"),
            Token::TypeU256 => write!(f, "u256"),
            Token::TypeI8 => write!(f, "i8"),
            Token::TypeI16 => write!(f, "i16"),
            Token::TypeI32 => write!(f, "i32"),
            Token::TypeI64 => write!(f, "i64"),
            Token::TypeI128 => write!(f, "i128"),
            Token::TypeI256 => write!(f, "i256"),
            Token::TypeBool => write!(f, "bool"),
            Token::TypeStr => write!(f, "str"),
            Token::LBrace => write!(f, "{{"),
            Token::RBrace => write!(f, "}}"),
            Token::LParen => write!(f, "("),
            Token::RParen => write!(f, ")"),
            Token::LBracket => write!(f, "["),
            Token::RBracket => write!(f, "]"),
            Token::Comma => write!(f, ","),
            Token::Semicolon => write!(f, ";"),
            Token::Colon => write!(f, ":"),
            Token::Dot => write!(f, "."),
            Token::DotDot => write!(f, ".."),
            Token::Arrow => write!(f, "->"),
            Token::Assign => write!(f, "="),
            Token::SignalAssign => write!(f, "<=="),
            Token::Equals => write!(f, "==="),
            Token::LessThan => write!(f, "<"),
            Token::Plus => write!(f, "+"),
            Token::Minus => write!(f, "-"),
            Token::Star => write!(f, "*"),
            Token::Slash => write!(f, "/"),
            Token::Percent => write!(f, "%"),
            Token::Int(s) => write!(f, "{}", s),
            Token::Str(s) => write!(f, "'{}'", s),
            Token::PathStr(s) => write!(f, "\"{}\"", s),
            Token::Ident(s) => write!(f, "{}", s),
            Token::EOF => write!(f, "EOF"),
            Token::Illegal(c) => write!(f, "Illegal({})", c),
        }
    }
}
