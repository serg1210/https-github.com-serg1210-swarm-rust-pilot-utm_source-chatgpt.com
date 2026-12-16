use swarm_mini_c::{lexer::lex, syntax::Token::*};
#[test] fn recognizes_complete_program(){
 assert_eq!(lex("int main() { return 42; }").unwrap(),vec![Int,Ident("main".into()),LParen,RParen,LBrace,Return,Number(42),Semicolon,RBrace,Eof]);
}
#[test] fn skips_comments_and_whitespace(){
 assert_eq!(lex("int /* x */ main // comment\n() { return -2+3*4/7; }").unwrap(),vec![Int,Ident("main".into()),LParen,RParen,LBrace,Return,Minus,Number(2),Plus,Number(3),Star,Number(4),Slash,Number(7),Semicolon,RBrace,Eof]);
}
#[test] fn separates_keywords_and_identifiers(){
 assert_eq!(lex("integer returnx _name int return 0").unwrap(),vec![Ident("integer".into()),Ident("returnx".into()),Ident("_name".into()),Int,Return,Number(0),Eof]);
}
#[test] fn rejects_invalid_tokens(){
 for s in ["@","/* unterminated","9223372036854775808","é"] {assert!(lex(s).is_err(),"{s}");}
}
