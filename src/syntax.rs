//! Frozen milestone 1 interfaces.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Token {
    Int, Return, Ident(String), Number(i64),
    LParen, RParen, LBrace, RBrace, Semicolon, Plus, Minus, Star, Slash, Eof,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinOp { Add, Sub, Mul, Div }
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Expr {
    Number(i64),
    Neg(Box<Expr>),
    Binary { op: BinOp, left: Box<Expr>, right: Box<Expr> },
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompileError(pub String);
impl std::fmt::Display for CompileError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f,"{}",self.0) }
}
impl std::error::Error for CompileError {}
