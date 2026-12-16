---
title: Integrate source-to-assembly driver
size: S
status: ready
scope: must
sourceIssue: "https://github.com/serg1210/https-github.com-serg1210-swarm-rust-pilot-utm_source-chatgpt.com/issues/1"
outcome: A valid C-like program compiles end to end
paths: ["src/driver.rs"]
verify: ["cargo test --locked --offline --test driver_contract"]
after: ["lexer", "parser", "codegen"]
---
## Goal
Source issue: https://github.com/serg1210/https-github.com-serg1210-swarm-rust-pilot-utm_source-chatgpt.com/issues/1

Implement `compile(source: &str) -> Result<String, CompileError>` chaining lexer::lex, parser::parse, codegen::emit without swallowing errors. No shell/process execution in driver. Read tests/driver_contract.rs. Only offered after lexer/parser/codegen accepted. Integration tests link plus execute output; no changes to modules or protected test contracts.

## Acceptance
- Only the exact module path changes.
- Project compile check and protected task-specific test pass.
- Work and receipt produced through Swarm; independent review and exact-head verification before integration.
