use std::fmt;

#[derive(Debug, PartialEq, Clone)]
pub enum Token {
    // Keywords
    Circuit, // circuit
    Def,     // def
    Hint,    // hint
    Verify,  // verify
    Pub,     // pub
    Struct,  // struct
    For,     // for
    In,      // in
    Return,  // return
    Import,  // import
    From,    // from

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

    // Delimiters (no braces — blocks use indentation)
    LParen,   // (
    RParen,   // )
    LBracket, // [
    RBracket, // ]
    Comma,    // ,
    Colon,    // :
    Dot,      // .
    DotDot,   // ..
    Arrow,    // ->

    // Operators
    Assign,       // =
    SignalAssign, // <==
    Equals,       // ===
    EqEq,         // ==
    NotEq,        // !=
    LessThan,     // <
    LessEq,       // <=
    GreaterThan,  // >
    GreaterEq,    // >=
    Plus,         // +
    Minus,        // -
    Star,         // *
    Slash,        // /
    Percent,      // %

    // Indentation & statement termination
    Newline,   // end of logical line (significant \n)
    Indent,    // indentation level increased
    Dedent,    // indentation level decreased
    Semicolon, // ; — optional explicit statement terminator (same meaning as Newline)

    // Literals
    Int(String),     // raw digit string — type resolved in semantic analysis
    Str(String),     // short string literal 'hello'
    PathStr(String), // import path string "path/to/file"
    Ident(String),

    // Control
    EOF,
    Illegal(String),
    Error(String), // lexer error with message (e.g. unclosed bracket)
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Token::Circuit => write!(f, "circuit"),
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
            Token::LParen => write!(f, "("),
            Token::RParen => write!(f, ")"),
            Token::LBracket => write!(f, "["),
            Token::RBracket => write!(f, "]"),
            Token::Comma => write!(f, ","),
            Token::Colon => write!(f, ":"),
            Token::Dot => write!(f, "."),
            Token::DotDot => write!(f, ".."),
            Token::Arrow => write!(f, "->"),
            Token::Assign => write!(f, "="),
            Token::SignalAssign => write!(f, "<=="),
            Token::Equals => write!(f, "==="),
            Token::EqEq => write!(f, "=="),
            Token::NotEq => write!(f, "!="),
            Token::LessThan => write!(f, "<"),
            Token::LessEq => write!(f, "<="),
            Token::GreaterThan => write!(f, ">"),
            Token::GreaterEq => write!(f, ">="),
            Token::Plus => write!(f, "+"),
            Token::Minus => write!(f, "-"),
            Token::Star => write!(f, "*"),
            Token::Slash => write!(f, "/"),
            Token::Percent => write!(f, "%"),
            Token::Newline => write!(f, "newline"),
            Token::Indent => write!(f, "indent"),
            Token::Dedent => write!(f, "dedent"),
            Token::Semicolon => write!(f, ";"),
            Token::Int(s) => write!(f, "{}", s),
            Token::Str(s) => write!(f, "'{}'", s),
            Token::PathStr(s) => write!(f, "\"{}\"", s),
            Token::Ident(s) => write!(f, "{}", s),
            Token::EOF => write!(f, "EOF"),
            Token::Illegal(s) => write!(f, "Illegal({})", s),
            Token::Error(msg) => write!(f, "Error({})", msg),
        }
    }
}
