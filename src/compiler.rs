use std::collections::HashMap;

use crate::ast::{BinOp, CmpOp, Expr, Stmt};

#[derive(Debug, Clone, PartialEq)]
pub enum OpCode {
    PushConst(i64),
    LoadVar(String),
    StoreVar(String),
    Add,
    Sub,
    Mul,
    Div,
    Eq,
    Ne,
    Lt,
    Gt,
    JumpIfFalse(usize),
    Jump(usize),
    Call { name: String, arg_count: usize },
    Return,
    Show,
    Halt,
}

#[derive(Debug, Clone)]
pub struct FnChunk {
    pub params: Vec<String>,
    pub code: Vec<OpCode>,
}

pub struct CompiledProgram {
    pub main_code: Vec<OpCode>,
    pub functions: HashMap<String, FnChunk>,
}

pub struct Compiler {
    code: Vec<OpCode>,
    functions: HashMap<String, FnChunk>,
}

impl Compiler {
    pub fn new() -> Self {
        Self {
            code: Vec::new(),
            functions: HashMap::new(),
        }
    }

    fn emit(&mut self, op: OpCode) -> usize {
        self.code.push(op);
        self.code.len() - 1
    }

    pub fn fold_expr(expr: &Expr) -> Expr {
        match expr {
            Expr::Number(n) => Expr::Number(*n),
            Expr::Var(name) => Expr::Var(name.clone()),
            Expr::Call { name, args } => Expr::Call {
                name: name.clone(),
                args: args.iter().map(Self::fold_expr).collect(),
            },
            Expr::If {
                cond,
                then_expr,
                else_expr,
            } => Expr::If {
                cond: Box::new(Self::fold_expr(cond)),
                then_expr: Box::new(Self::fold_expr(then_expr)),
                else_expr: Box::new(Self::fold_expr(else_expr)),
            },
            Expr::Binary { left, op, right } => {
                let l = Self::fold_expr(left);
                let r = Self::fold_expr(right);
                if let (Expr::Number(a), Expr::Number(b)) = (&l, &r) {
                    match op {
                        BinOp::Add => return Expr::Number(a + b),
                        BinOp::Sub => return Expr::Number(a - b),
                        BinOp::Mul => return Expr::Number(a * b),
                        BinOp::Div if *b != 0 => return Expr::Number(a / b),
                        BinOp::Div => {}
                    }
                }
                Expr::Binary {
                    left: Box::new(l),
                    op: op.clone(),
                    right: Box::new(r),
                }
            }
            Expr::Compare { left, op, right } => {
                let l = Self::fold_expr(left);
                let r = Self::fold_expr(right);
                if let (Expr::Number(a), Expr::Number(b)) = (&l, &r) {
                    let res = match op {
                        CmpOp::Eq => a == b,
                        CmpOp::Ne => a != b,
                        CmpOp::Lt => a < b,
                        CmpOp::Gt => a > b,
                    };
                    return Expr::Number(if res { 1 } else { 0 });
                }
                Expr::Compare {
                    left: Box::new(l),
                    op: op.clone(),
                    right: Box::new(r),
                }
            }
        }
    }

    fn compile_expr(&mut self, expr: &Expr) -> Result<(), String> {
        let folded = Self::fold_expr(expr);
        match folded {
            Expr::Number(n) => {
                self.emit(OpCode::PushConst(n));
            }
            Expr::Var(name) => {
                self.emit(OpCode::LoadVar(name));
            }
            Expr::Call { name, args } => {
                let arg_count = args.len();
                for arg in args {
                    self.compile_expr(&arg)?;
                }
                self.emit(OpCode::Call { name, arg_count });
            }
            Expr::If {
                cond,
                then_expr,
                else_expr,
            } => {
                self.compile_expr(&cond)?;
                let jump_if_false_idx = self.emit(OpCode::JumpIfFalse(0));

                self.compile_expr(&then_expr)?;
                let jump_over_else_idx = self.emit(OpCode::Jump(0));

                let else_start = self.code.len();
                self.code[jump_if_false_idx] = OpCode::JumpIfFalse(else_start);

                self.compile_expr(&else_expr)?;

                let after_if = self.code.len();
                self.code[jump_over_else_idx] = OpCode::Jump(after_if);
            }
            Expr::Binary { left, op, right } => {
                self.compile_expr(&left)?;
                self.compile_expr(&right)?;
                match op {
                    BinOp::Add => {
                        self.emit(OpCode::Add);
                    }
                    BinOp::Sub => {
                        self.emit(OpCode::Sub);
                    }
                    BinOp::Mul => {
                        self.emit(OpCode::Mul);
                    }
                    BinOp::Div => {
                        self.emit(OpCode::Div);
                    }
                }
            }
            Expr::Compare { left, op, right } => {
                self.compile_expr(&left)?;
                self.compile_expr(&right)?;
                match op {
                    CmpOp::Eq => {
                        self.emit(OpCode::Eq);
                    }
                    CmpOp::Ne => {
                        self.emit(OpCode::Ne);
                    }
                    CmpOp::Lt => {
                        self.emit(OpCode::Lt);
                    }
                    CmpOp::Gt => {
                        self.emit(OpCode::Gt);
                    }
                }
            }
        }
        Ok(())
    }

    fn compile_stmt(&mut self, stmt: &Stmt) -> Result<(), String> {
        match stmt {
            Stmt::FnDef { name, params, body } => {
                let mut fn_compiler = Compiler::new();
                fn_compiler.compile_expr(body)?;
                fn_compiler.emit(OpCode::Return);
                self.functions.insert(
                    name.clone(),
                    FnChunk {
                        params: params.clone(),
                        code: fn_compiler.code,
                    },
                );
            }
            Stmt::Set { name, value } => {
                self.compile_expr(value)?;
                self.emit(OpCode::StoreVar(name.clone()));
            }
            Stmt::Show(expr) => {
                self.compile_expr(expr)?;
                self.emit(OpCode::Show);
            }
            Stmt::If {
                cond,
                then_branch,
                else_branch,
            } => {
                self.compile_expr(cond)?;
                let jump_if_false_idx = self.emit(OpCode::JumpIfFalse(0));

                self.compile_stmt(then_branch)?;
                let jump_over_else_idx = self.emit(OpCode::Jump(0));

                let else_start = self.code.len();
                self.code[jump_if_false_idx] = OpCode::JumpIfFalse(else_start);

                self.compile_stmt(else_branch)?;

                let after_if = self.code.len();
                self.code[jump_over_else_idx] = OpCode::Jump(after_if);
            }
        }
        Ok(())
    }

    pub fn compile_program(&mut self, stmts: &[Stmt]) -> Result<CompiledProgram, String> {
        for stmt in stmts {
            self.compile_stmt(stmt)?;
        }
        self.emit(OpCode::Halt);
        Ok(CompiledProgram {
            main_code: self.code.clone(),
            functions: self.functions.clone(),
        })
    }
}