mod ast;
mod compiler;
mod lexer;
mod parser;
mod typecheck;
mod vm;

use std::env;
use std::fs;
use std::process;

#[cfg(test)]
use ast::{BinOp, Expr};
use compiler::Compiler;
use lexer::tokenize;
use parser::Parser;
use typecheck::TypeChecker;
use vm::VM;

pub fn execute_source(source: &str) -> Result<Vec<i64>, String> {
    let tokens = tokenize(source)?;
    let mut parser = Parser::new(tokens);
    let ast = parser.parse_program()?;
    let mut checker = TypeChecker::new();
    checker.check_program(&ast)?;
    let mut compiler = Compiler::new();
    let compiled = compiler.compile_program(&ast)?;
    let mut vm = VM::new();
    vm.run(&compiled)?;
    Ok(vm.outputs)
}

fn run_cli() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();

    match args.as_slice() {
        [] => {
            let sample = "\
# RounderGuard policy & bytecode demo
const RISK_LIMIT = 80
set score = 45
guard score < RISK_LIMIT else show 999
set action_code = match score {
    0..40 => 1,
    41..80 => 2,
    _ => 3
}
show action_code
";
            execute_source(sample)?;
            Ok(())
        }
        [flag] if flag == "--help" || flag == "-h" => {
            println!("Rounder / RounderGuard Compiler & Stack VM (v0.2.0)");
            println!("Usage:");
            println!("  rounder <file.rnd>   Run a Rounder / RounderGuard source file");
            println!("  rounder              Run built-in demo program");
            Ok(())
        }
        [path] => {
            let source = fs::read_to_string(path)
                .map_err(|e| format!("Failed to read '{}': {}", path, e))?;
            execute_source(&source)?;
            Ok(())
        }
        _ => Err("Usage: rounder <file.rnd>".to_string()),
    }
}

fn main() {
    if let Err(err) = run_cli() {
        eprintln!("Error: {}", err);
        process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_precedence_and_parentheses() {
        let out =
            execute_source("show (42 + 100 - 7) * 2 / 1\nshow 42 + 100 - 7 * 2 / 1").unwrap();
        assert_eq!(out, vec![270, 128]);
    }

    #[test]
    fn test_if_then_else_branches() {
        let out = execute_source(
            "set x = 50\nif x > 100 then show 1 else show 2\nif x == 50 then show 10 else show 20",
        )
        .unwrap();
        assert_eq!(out, vec![2, 10]);
    }

    #[test]
    fn test_user_defined_functions() {
        let out = execute_source(
            "fn add_scaled(a, b) = a + b * 3\nset r = add_scaled(10, 4)\nshow r\nshow add_scaled(2, 5)",
        )
        .unwrap();
        assert_eq!(out, vec![22, 17]);
    }

    #[test]
    fn test_recursion_factorial() {
        let out = execute_source("fn fact(n) = if n < 2 then 1 else n * fact(n - 1)\nshow fact(5)")
            .unwrap();
        assert_eq!(out, vec![120]);
    }

    #[test]
    fn test_constant_folding() {
        let expr = Expr::Binary {
            left: Box::new(Expr::Number(6)),
            op: BinOp::Mul,
            right: Box::new(Expr::Number(7)),
        };
        assert_eq!(Compiler::fold_expr(&expr), Expr::Number(42));
    }

    #[test]
    fn test_division_by_zero() {
        let err = execute_source("show 10 / 0").unwrap_err();
        assert!(err.contains("Division by zero"));
    }

    #[test]
    fn test_undefined_variable() {
        let err = execute_source("show missing_var").unwrap_err();
        assert!(err.contains("Undefined variable"));
    }

    #[test]
    fn test_line_col_error_reporting() {
        let err = execute_source("set a = 1\nshow @").unwrap_err();
        assert!(err.contains("[line 2, col 6]"));
    }

    #[test]
    fn test_rounderguard_const_guard_match_coalesce() {
        let code = "\
const LIMIT = 100
set raw: int? = null
set fallback = raw ?? 25
guard fallback < LIMIT else show 0
set tier = match fallback {
    0..30 => 10,
    31..100 => 20,
    _ => 30
}
show tier
";
        let out = execute_source(code).unwrap();
        assert_eq!(out, vec![10]);
    }

    #[test]
    fn test_typechecker_rejects_nullable_arithmetic() {
        let err = execute_source("set x: int? = null\nshow x + 5").unwrap_err();
        assert!(err.contains("nullable"));
    }
}