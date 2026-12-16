# Rounder (RounderGuard v0.2.0)

**Rounder** is a zero-dependency compiler and stack-based virtual machine written in Rust, enhanced in **v0.2.0** with **RounderGuard** safety and policy-enforcement constructs.

## Architecture

`Source (.rnd)` -> `Lexer` -> `Parser (AST)` -> `Static Typechecker` -> `Bytecode Compiler` -> `Stack VM`

## What's New in v0.2.0 (RounderGuard)

- **Immutable Constants (`const`):** Define compile-time/immutable configuration values.
- **Guard Clauses (`guard ... else ...`):** Enforce preconditions and fail-fast policy checks cleanly.
- **Pattern Matching (`match` with Ranges):** Match exact values, inclusive ranges (`0..30`, `31..70`), and wildcard defaults (`_`).
- **Null-Safety & Coalescing (`int?`, `null`, `??`):** Nullable type annotations with static typechecker enforcement that prevents unsafe operations on nullable values without unwrapping.
- **Line & Column Diagnostics:** Precise `[line, col]` error reporting across lexing and parsing.

## Quick Start

### Run Tests
```bash
cargo test
'''
cargo build --release
cargo run -- examples/fraud_guard.rnd
const MAX_RISK_SCORE = 80
set txn_amount: int? = null
set amount = txn_amount ?? 25000
set user_risk: int? = 65
set score = user_risk ?? 50
guard score < MAX_RISK_SCORE else show 999
set decision = match score {
    0..30 => 1,
    31..70 => 2,
    _ => 3
}
show amount
show decision
25000
2
