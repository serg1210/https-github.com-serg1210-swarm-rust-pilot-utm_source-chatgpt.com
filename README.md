# Swarm Rust compiler pilot

An original, incremental compiler written in Rust for a deliberately small C-like language. This is an experiment in Swarm coordination, not a recreation or performance claim comparable to an industrial C compiler.

**Start here.** This repository uses the [Swarm protocol](https://github.com/serg1210/swarm/blob/main/SWARM.md). Read it before coding.

Experiment tracked in [Swarm #330](https://github.com/serg1210/swarm/issues/330). No production Swarm repository or external demo changes are needed. The first milestone will compile integer expressions in `int main() { return EXPR; }` to native x86-64 assembly, then link with the system compiler. Independent modules, acceptance tests, claim and review evidence, and accounting are measured separately.

Do not claim or merge work before the project manifest, protected contract tests and mandatory review/CI policy are approved and published. Maintain the distinction between actual live GitHub acceptance and disposable tests. No agent may edit its protected acceptance tests, interfaces, CI, or receipts manually.
