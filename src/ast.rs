/// Source location — carried by every AST node for precise error messages
#[derive(Debug, PartialEq, Clone)]
pub struct Span {
    pub start_line: usize,
    pub start_col: usize,
    pub end_line: usize,
    pub end_col: usize,
}

impl Span {
    pub fn new(start_line: usize, start_col: usize, end_line: usize, end_col: usize) -> Self {
        Span {
            start_line,
            start_col,
            end_line,
            end_col,
        }
    }
}

// ---------------------------------------------------------------------------
// Types
// ---------------------------------------------------------------------------

#[derive(Debug, PartialEq, Clone)]
pub enum TypeAnnotation {
    Int,
    U8,
    U16,
    U32,
    U64,
    U128,
    U256,
    I8,
    I16,
    I32,
    I64,
    I128,
    I256,
    Bool,
    Str,
    Array(Box<TypeAnnotation>, usize), // [T; N]
    Named(String),                     // struct name
}

// ---------------------------------------------------------------------------
// Top-level
// ---------------------------------------------------------------------------

#[derive(Debug, PartialEq, Clone)]
pub struct Program {
    pub items: Vec<TopLevel>,
}

#[derive(Debug, PartialEq, Clone)]
pub enum TopLevel {
    Circuit(CircuitDef),
    Func(FuncDef),
    Hint(HintDef),
    Struct(StructDef),
    Import(ImportStmt),
}

// ---------------------------------------------------------------------------
// Import
// ---------------------------------------------------------------------------

#[derive(Debug, PartialEq, Clone)]
pub struct ImportStmt {
    /// Names being imported e.g. `Multiplier` or `hint_div, hint_sqrt`
    pub names: Vec<String>,
    /// Source — either a file path string or a dotted std path e.g. `std.hints`
    pub source: ImportSource,
    pub span: Span,
}

#[derive(Debug, PartialEq, Clone)]
pub enum ImportSource {
    File(String),     // "path/to/file"
    Std(Vec<String>), // std.hints → ["std", "hints"]
}

// ---------------------------------------------------------------------------
// Struct
// ---------------------------------------------------------------------------

#[derive(Debug, PartialEq, Clone)]
pub struct StructDef {
    pub name: String,
    pub fields: Vec<String>,
    pub span: Span,
}

// ---------------------------------------------------------------------------
// Circuit
// ---------------------------------------------------------------------------

#[derive(Debug, PartialEq, Clone)]
pub struct CircuitDef {
    pub name: String,
    pub parents: Vec<String>,
    pub body: Vec<CircuitItem>,
    pub span: Span,
}

#[derive(Debug, PartialEq, Clone)]
pub enum CircuitItem {
    Func(FuncDef),
    Hint(HintDef),
}

// ---------------------------------------------------------------------------
// Function
// ---------------------------------------------------------------------------

#[derive(Debug, PartialEq, Clone)]
pub struct FuncDef {
    pub name: String,
    pub params: Vec<Param>,
    pub return_type: Option<TypeAnnotation>,
    pub body: Vec<Statement>,
    pub span: Span,
}

/// A parameter in a function or class signature
#[derive(Debug, PartialEq, Clone)]
pub struct Param {
    pub name: String,
    pub is_pub: bool,
    pub type_ann: Option<TypeAnnotation>,
    pub span: Span,
}

// ---------------------------------------------------------------------------
// Hint
// ---------------------------------------------------------------------------

#[derive(Debug, PartialEq, Clone)]
pub struct HintDef {
    /// None for anonymous hint inside a def, Some for named hint
    pub name: Option<String>,
    pub params: Vec<Param>,
    pub body: Vec<HintAssign>,
    pub verify: Vec<Constraint>,
    pub span: Span,
}

/// A single assignment inside a hint body: `q = a / b;`
#[derive(Debug, PartialEq, Clone)]
pub struct HintAssign {
    pub name: String,
    pub value: Expr,
    pub span: Span,
}

// ---------------------------------------------------------------------------
// Statements
// ---------------------------------------------------------------------------

#[derive(Debug, PartialEq, Clone)]
pub enum Statement {
    Assign(AssignStmt),
    SignalAssign(SignalAssignStmt),
    Constraint(Constraint),
    Return(ReturnStmt),
    For(ForStmt),
    AnonHint(HintDef),
}

/// `x = expr;`
#[derive(Debug, PartialEq, Clone)]
pub struct AssignStmt {
    pub name: String,
    pub value: Expr,
    pub span: Span,
}

/// `x <== expr;`
#[derive(Debug, PartialEq, Clone)]
pub struct SignalAssignStmt {
    pub name: String,
    pub value: Expr,
    pub span: Span,
}

/// `expr === expr;` or `expr < expr;`
#[derive(Debug, PartialEq, Clone)]
pub struct Constraint {
    pub kind: ConstraintKind,
    pub left: Expr,
    pub right: Expr,
    pub span: Span,
}

#[derive(Debug, PartialEq, Clone)]
pub enum ConstraintKind {
    Equal,       // ===
    EqEq,        // ==
    NotEq,       // !=
    LessThan,    // <
    LessEq,      // <=
    GreaterThan, // >
    GreaterEq,   // >=
}

/// `return expr;`
#[derive(Debug, PartialEq, Clone)]
pub struct ReturnStmt {
    pub value: Expr,
    pub span: Span,
}

/// `for i in lo..hi { stmts }`
#[derive(Debug, PartialEq, Clone)]
pub struct ForStmt {
    pub var: String,
    pub from: Expr,
    pub to: Expr,
    pub body: Vec<Statement>,
    pub span: Span,
}

// ---------------------------------------------------------------------------
// Expressions
// ---------------------------------------------------------------------------

#[derive(Debug, PartialEq, Clone)]
pub enum Expr {
    /// Raw digit string — actual numeric type resolved in semantic analysis
    Int(String, Span),
    Str(String, Span),
    Ident(String, Span),
    BinOp(Box<BinOpExpr>),
    Call(Box<CallExpr>),
    Index(Box<IndexExpr>),
    Field(Box<FieldExpr>),
}

impl Expr {
    pub fn span(&self) -> &Span {
        match self {
            Expr::Int(_, s) => s,
            Expr::Str(_, s) => s,
            Expr::Ident(_, s) => s,
            Expr::BinOp(e) => &e.span,
            Expr::Call(e) => &e.span,
            Expr::Index(e) => &e.span,
            Expr::Field(e) => &e.span,
        }
    }
}

#[derive(Debug, PartialEq, Clone)]
pub struct BinOpExpr {
    pub op: BinOp,
    pub left: Expr,
    pub right: Expr,
    pub span: Span,
}

#[derive(Debug, PartialEq, Clone)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
}

#[derive(Debug, PartialEq, Clone)]
pub struct CallExpr {
    pub callee: String,
    pub args: Vec<Expr>,
    pub span: Span,
}

/// `arr[i]`
#[derive(Debug, PartialEq, Clone)]
pub struct IndexExpr {
    pub array: Expr,
    pub index: Expr,
    pub span: Span,
}

/// `point.x`
#[derive(Debug, PartialEq, Clone)]
pub struct FieldExpr {
    pub object: String,
    pub field: String,
    pub span: Span,
}
