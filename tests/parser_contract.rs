use swarm_mini_c::{parser::parse, syntax::{Token::*,Expr,BinOp}};
fn n(x:i64)->Expr{Expr::Number(x)}
fn b(op:BinOp,l:Expr,r:Expr)->Expr{Expr::Binary{op,left:Box::new(l),right:Box::new(r)}}
fn program(e:Vec<swarm_mini_c::syntax::Token>)->Vec<swarm_mini_c::syntax::Token>{
 let mut t=vec![Int,Ident("main".into()),LParen,RParen,LBrace,Return];t.extend(e);t.extend([Semicolon,RBrace,Eof]);t
}
#[test] fn precedence(){assert_eq!(parse(&program(vec![Number(2),Plus,Number(3),Star,Number(4)])).unwrap(),b(BinOp::Add,n(2),b(BinOp::Mul,n(3),n(4))));}
#[test] fn associativity(){assert_eq!(parse(&program(vec![Number(9),Minus,Number(3),Minus,Number(2)])).unwrap(),b(BinOp::Sub,b(BinOp::Sub,n(9),n(3)),n(2)));}
#[test] fn parentheses_and_negation(){assert_eq!(parse(&program(vec![Minus,LParen,Number(2),Plus,Number(3),RParen,Slash,Number(2)])).unwrap(),b(BinOp::Div,Expr::Neg(Box::new(b(BinOp::Add,n(2),n(3)))),n(2)));}
#[test] fn rejects_bad_input(){for t in [program(vec![]), program(vec![Number(2),Plus]),program(vec![LParen,Number(3)]), vec![Int,Eof], {let mut t=program(vec![Number(1)]);t.push(Number(2));t}] {assert!(parse(&t).is_err());}}
