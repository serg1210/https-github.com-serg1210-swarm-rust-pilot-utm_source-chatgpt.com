---
title: Tokenize the integer-expression language
size: M
status: ready
scope: must
sourceIssue: "https://github.com/serg1210/https-github.com-serg1210-swarm-rust-pilot-utm_source-chatgpt.com/issues/4"
outcome: Programs become a reliable token stream
paths: ["src/lexer.rs"]
verify: ["cargo test --locked --offline --test lexer_contract"]
---
## Goal
Source issue: https://github.com/serg1210/https-github.com-serg1210-swarm-rust-pilot-utm_source-chatgpt.com/issues/4

Implement `lex(source: &str) -> Result<Vec<Token>, CompileError>` using frozen `src/syntax.rs`. Accept ASCII whitespace, line comments // and block comments /* ... */, identifiers ASCII letter or underscore followed by ASCII letters/digits/underscore, reserved exactly int and return, decimal nonnegative integers fitting i64, operators + - * / and delimiters ( ) { } ;. End exactly once with Eof. Reject unknown characters, unterminated block comments, overflow. Read protected tests/lexer_contract.rs. Do not broaden scope.

## Acceptance
- Only the exact module path changes.
- Project compile check and protected task-specific test pass.
- Work and receipt produced through Swarm; independent review and exact-head verification before integration.
