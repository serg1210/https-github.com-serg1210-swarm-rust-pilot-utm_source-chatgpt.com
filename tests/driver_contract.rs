use swarm_mini_c::driver::compile;
fn run(s:&str)->i32{
 use std::{fs,process::Command};
 use std::sync::atomic::{AtomicUsize,Ordering};
 static NEXT:AtomicUsize=AtomicUsize::new(0);
 let d=std::env::temp_dir().join(format!("swarm-driver-{}-{}",std::process::id(),NEXT.fetch_add(1,Ordering::Relaxed)));
 fs::create_dir(&d).unwrap();let asm=d.join("out.s");let bin=d.join("out");
 fs::write(&asm,compile(s).unwrap()).unwrap();
 let cc=Command::new("cc").arg(&asm).arg("-o").arg(&bin).output().unwrap();assert!(cc.status.success(),"{}",String::from_utf8_lossy(&cc.stderr));
 let code=Command::new(&bin).status().unwrap().code().unwrap();fs::remove_dir_all(d).unwrap();code
}
#[test] fn fixture_outputs(){for (s,v) in [("int main(){return 2+3*4;}",14),("int main(){return (2+3)*4;}",20),("int main(){return 9-3-2;}",4),("int main(){return -9/2;}",252),("int main(){/* hi */ return 7*8-(5+6);}",45)] {assert_eq!(run(s),v);}}
#[test] fn invalid_source(){for s in ["int main(){return ;}","int main(){return 2+;}","int main(){return 3;} junk","int main(){return @;}"] {assert!(compile(s).is_err(),"{s}");}}
