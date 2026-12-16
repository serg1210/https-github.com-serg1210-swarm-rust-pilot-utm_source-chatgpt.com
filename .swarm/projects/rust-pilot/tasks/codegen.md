---
title: Emit native x86-64 assembly for AST
size: M
status: ready
scope: must
sourceIssue: "https://github.com/serg1210/https-github.com-serg1210-swarm-rust-pilot-utm_source-chatgpt.com/issues/3"
outcome: Expression AST links and runs as a native program
paths: ["src/codegen.rs"]
verify: ["cargo test --locked --offline --test codegen_contract"]
---
## Goal
Source issue: https://github.com/serg1210/https-github.com-serg1210-swarm-rust-pilot-utm_source-chatgpt.com/issues/3

Implement `emit(expr: &Expr) -> Result<String, CompileError>` producing GNU assembler text for Linux x86-64 SysV main. Return signed integer result in RAX (process exit code is low byte). Support numeric i64, unary negation and addition/subtraction/multiplication/signed division with truncation toward zero. Preserve operand order and balance the stack; no external calls. Division by zero and signed overflow runtime behavior outside milestone. Test against manually built AST, no parser dependency. Read tests/codegen_contract.rs.

## Acceptance
- Only the exact module path changes.
- Project compile check and protected task-specific test pass.
- Work and receipt produced through Swarm; independent review and exact-head verification before integration.
