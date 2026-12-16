---
title: Parse an integer-expression program
size: M
status: ready
scope: must
sourceIssue: "https://github.com/serg1210/https-github.com-serg1210-swarm-rust-pilot-utm_source-chatgpt.com/issues/2"
outcome: Tokens become a precedence-correct syntax tree
paths: ["src/parser.rs"]
verify: ["cargo test --locked --offline --test parser_contract"]
---
## Goal
Source issue: https://github.com/serg1210/https-github.com-serg1210-swarm-rust-pilot-utm_source-chatgpt.com/issues/2

Implement `parse(tokens: &[Token]) -> Result<Expr, CompileError>`. Whole program grammar: int Ident("main") ( ) { return expr ; } Eof. Expr grammar: expr = sum; sum = product (('+'|'-') product)*; product = unary (('*'|'/') unary)*; unary = '-' unary | atom; atom = Number | '(' expr ')'. Left associative binary operators; reject missing/unexpected/trailing tokens, wrong function, malformed input; no panic. Read frozen interface and tests/parser_contract.rs. Test uses synthetic tokens, no lexer dependency.

## Acceptance
- Only the exact module path changes.
- Project compile check and protected task-specific test pass.
- Work and receipt produced through Swarm; independent review and exact-head verification before integration.
