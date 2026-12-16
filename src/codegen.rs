use crate::syntax::{CompileError,Expr};
pub fn emit(_expr:&Expr)->Result<String,CompileError>{Err(CompileError("codegen not implemented".into()))}
