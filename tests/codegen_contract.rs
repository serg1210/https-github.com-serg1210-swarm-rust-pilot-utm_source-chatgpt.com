use swarm_mini_c::{codegen::emit,syntax::{Expr,BinOp}};
fn n(x:i64)->Expr{Expr::Number(x)}
fn b(op:BinOp,l:Expr,r:Expr)->Expr{Expr::Binary{op,left:Box::new(l),right:Box::new(r)}}
fn run(e:Expr)->i32{
 use std::{fs,process::Command};
 use std::sync::atomic::{AtomicUsize,Ordering};
 static NEXT:AtomicUsize=AtomicUsize::new(0);
 let d=std::env::temp_dir().join(format!("swarm-codegen-{}-{}",std::process::id(),NEXT.fetch_add(1,Ordering::Relaxed)));
 fs::create_dir(&d).unwrap();let asm=d.join("out.s");let bin=d.join("out");
 fs::write(&asm,emit(&e).unwrap()).unwrap();
 let cc=Command::new("cc").arg(&asm).arg("-o").arg(&bin).output().unwrap();assert!(cc.status.success(),"{}",String::from_utf8_lossy(&cc.stderr));
 let code=Command::new(&bin).status().unwrap().code().unwrap();fs::remove_dir_all(d).unwrap();code
}
#[test] fn arithmetic(){assert_eq!(run(b(BinOp::Add,n(2),b(BinOp::Mul,n(3),n(4)))),14);}
#[test] fn subtraction_order(){assert_eq!(run(b(BinOp::Sub,n(9),n(3))),6);}
#[test] fn division_and_negation(){assert_eq!(run(b(BinOp::Div,Expr::Neg(Box::new(n(9))),n(2))),252);}
#[test] fn nested_stack(){assert_eq!(run(b(BinOp::Sub,b(BinOp::Mul,n(7),n(8)),b(BinOp::Add,n(5),n(6)))),45);}
