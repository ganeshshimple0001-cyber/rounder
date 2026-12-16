# Rounder

**Rounder** is a zero-dependency compiler and stack-based virtual machine written in Rust. It compiles clean, expression-oriented scripts (`.rnd`) into bytecode and executes them with call frames, recursion support, compile-time constant folding, and `[line, col]` error reporting.

## Architecture

Rounder is organized into modular stages inside `src/`:

- `src/lexer.rs` — Tokenizes source code, handles `#` comments, and tracks `[line, col]` error spans.
- `src/ast.rs` — Defines expressions (`Expr`), statements (`Stmt`), arithmetic operators (`BinOp`), and comparisons (`CmpOp`).
- `src/parser.rs` — Recursive descent parser with operator precedence, parentheses, conditionals (`if ... then ... else ...`), and functions (`fn`).
- `src/compiler.rs` — Performs compile-time constant folding, patches jump targets, and emits bytecode (`OpCode`) for `main` and functions.
- `src/vm.rs` — Stack-based virtual machine managing `CallFrame`s, local/global scopes, and recursion.
- `src/main.rs` — CLI entry point for running `.rnd` files or built-in demos, plus unit tests.

## Language Features

- **Variables & Output:** `set x = 10` and `show expr`
- **Arithmetic & Precedence:** `+`, `-`, `*`, `/`, and grouping with `(...)`
- **Comparisons:** `==`, `!=`, `<`, `>`
- **Conditionals:** `if cond then expr else expr` (and `if cond then stmt else stmt`)
- **Functions & Recursion:** `fn fact(n) = if n < 2 then 1 else n * fact(n - 1)`
- **Compile-Time Optimization:** Constant folding for constant arithmetic and comparison expressions
- **Diagnostics:** Accurate line and column error reporting (`[line, col]`)

## Build & Run

Run the unit test suite:

```powershell
cargo test
'''
Build an optimized release binary:

```powershell
cargo build --release
```

Run a Rounder script file:

```powershell
cargo run -- examples\demo.rnd
```

Or run the compiled release binary directly:

```powershell
.\target\release\rounder.exe examples\demo.rnd
```

## Example Program

```text
fn fact(n) = if n < 2 then 1 else n * fact(n - 1)
set total = (42 + 100 - 7) * 2 / 1
show total
show fact(5)
```

## Installing & Using Rounder

Other users and reviewers can run **Rounder** in two ways:

- **Build from source:** Clone the repository, run `cargo test`, and build with `cargo build --release`.
- **Use release binary:** Download `rounder.exe` from GitHub Releases and run `.\rounder.exe examples\demo.rnd` directly.
