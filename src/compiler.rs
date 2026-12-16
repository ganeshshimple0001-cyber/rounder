use std::collections::HashMap;

use crate::ast::{BinOp, CmpOp, Expr, MatchPattern, Stmt};

#[derive(Debug, Clone, PartialEq)]
pub enum OpCode {
    PushConst(i64),
    PushStr(String),
    PushNull,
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
    JumpIfTrue(usize),
    JumpIfNotNull(usize),
    Pop,
    Dup,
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
    consts: HashMap<String, Expr>,
}

impl Compiler {
    pub fn new() -> Self {
        Self {
            code: Vec::new(),
            functions: HashMap::new(),
            consts: HashMap::new(),
        }
    }

    fn emit(&mut self, op: OpCode) -> usize {
        self.code.push(op);
        self.code.len() - 1
    }

    fn patch_jump(&mut self, idx: usize, target: usize) {
        match &mut self.code[idx] {
            OpCode::JumpIfFalse(t)
            | OpCode::JumpIfTrue(t)
            | OpCode::JumpIfNotNull(t)
            | OpCode::Jump(t) => *t = target,
            _ => {}
        }
    }

    pub fn fold_expr(expr: &Expr) -> Expr {
        match expr {
            Expr::Number(n) => Expr::Number(*n),
            Expr::Str(s) => Expr::Str(s.clone()),
            Expr::Null => Expr::Null,
            Expr::Var(name) => Expr::Var(name.clone()),
            Expr::Call { name, args } => Expr::Call {
                name: name.clone(),
                args: args.iter().map(Self::fold_expr).collect(),
            },
            Expr::Coalesce { left, right } => {
                let l = Self::fold_expr(left);
                let r = Self::fold_expr(right);
                match l {
                    Expr::Null => r,
                    other => Expr::Coalesce {
                        left: Box::new(other),
                        right: Box::new(r),
                    },
                }
            }
            Expr::Match { target, arms } => Expr::Match {
                target: Box::new(Self::fold_expr(target)),
                arms: arms
                    .iter()
                    .map(|arm| crate::ast::MatchArm {
                        pattern: arm.pattern.clone(),
                        expr: Self::fold_expr(&arm.expr),
                    })
                    .collect(),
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

    fn resolve_consts(&self, expr: &Expr) -> Expr {
        match expr {
            Expr::Var(name) => {
                if let Some(const_expr) = self.consts.get(name) {
                    Self::fold_expr(const_expr)
                } else {
                    Expr::Var(name.clone())
                }
            }
            Expr::Call { name, args } => Expr::Call {
                name: name.clone(),
                args: args.iter().map(|a| self.resolve_consts(a)).collect(),
            },
            Expr::Coalesce { left, right } => Expr::Coalesce {
                left: Box::new(self.resolve_consts(left)),
                right: Box::new(self.resolve_consts(right)),
            },
            Expr::Match { target, arms } => Expr::Match {
                target: Box::new(self.resolve_consts(target)),
                arms: arms
                    .iter()
                    .map(|arm| crate::ast::MatchArm {
                        pattern: arm.pattern.clone(),
                        expr: self.resolve_consts(&arm.expr),
                    })
                    .collect(),
            },
            Expr::If {
                cond,
                then_expr,
                else_expr,
            } => Expr::If {
                cond: Box::new(self.resolve_consts(cond)),
                then_expr: Box::new(self.resolve_consts(then_expr)),
                else_expr: Box::new(self.resolve_consts(else_expr)),
            },
            Expr::Binary { left, op, right } => Expr::Binary {
                left: Box::new(self.resolve_consts(left)),
                op: op.clone(),
                right: Box::new(self.resolve_consts(right)),
            },
            Expr::Compare { left, op, right } => Expr::Compare {
                left: Box::new(self.resolve_consts(left)),
                op: op.clone(),
                right: Box::new(self.resolve_consts(right)),
            },
            other => other.clone(),
        }
    }

    fn compile_expr(&mut self, expr: &Expr) -> Result<(), String> {
        let substituted = self.resolve_consts(expr);
        let folded = Self::fold_expr(&substituted);
        match folded {
            Expr::Number(n) => {
                self.emit(OpCode::PushConst(n));
            }
            Expr::Str(s) => {
                self.emit(OpCode::PushStr(s));
            }
            Expr::Null => {
                self.emit(OpCode::PushNull);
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
            Expr::Coalesce { left, right } => {
                self.compile_expr(&left)?;
                let jump_not_null = self.emit(OpCode::JumpIfNotNull(0));
                self.emit(OpCode::Pop);
                self.compile_expr(&right)?;
                let end_idx = self.code.len();
                self.patch_jump(jump_not_null, end_idx);
            }
            Expr::Match { target, arms } => {
                self.compile_expr(&target)?;
                let mut end_jumps = Vec::new();

                for arm in arms {
                    match arm.pattern {
                        MatchPattern::Wildcard | MatchPattern::Ident(_) => {
                            self.emit(OpCode::Pop);
                            self.compile_expr(&arm.expr)?;
                            end_jumps.push(self.emit(OpCode::Jump(0)));
                        }
                        MatchPattern::IntLit(val) => {
                            self.emit(OpCode::Dup);
                            self.emit(OpCode::PushConst(val));
                            self.emit(OpCode::Eq);
                            let skip_arm = self.emit(OpCode::JumpIfFalse(0));
                            self.emit(OpCode::Pop);
                            self.compile_expr(&arm.expr)?;
                            end_jumps.push(self.emit(OpCode::Jump(0)));
                            let next_arm = self.code.len();
                            self.patch_jump(skip_arm, next_arm);
                        }
                        MatchPattern::StrLit(s) => {
                            self.emit(OpCode::Dup);
                            self.emit(OpCode::PushStr(s));
                            self.emit(OpCode::Eq);
                            let skip_arm = self.emit(OpCode::JumpIfFalse(0));
                            self.emit(OpCode::Pop);
                            self.compile_expr(&arm.expr)?;
                            end_jumps.push(self.emit(OpCode::Jump(0)));
                            let next_arm = self.code.len();
                            self.patch_jump(skip_arm, next_arm);
                        }
                        MatchPattern::RangeInclusive { start, end } => {
                            // Check target >= start (i.e., !(target < start)) and target <= end (i.e., !(target > end))
                            self.emit(OpCode::Dup);
                            self.emit(OpCode::PushConst(start));
                            self.emit(OpCode::Lt);
                            let too_low = self.emit(OpCode::JumpIfTrue(0));

                            self.emit(OpCode::Dup);
                            self.emit(OpCode::PushConst(end));
                            self.emit(OpCode::Gt);
                            let too_high = self.emit(OpCode::JumpIfTrue(0));

                            self.emit(OpCode::Pop);
                            self.compile_expr(&arm.expr)?;
                            end_jumps.push(self.emit(OpCode::Jump(0)));

                            let next_arm = self.code.len();
                            self.patch_jump(too_low, next_arm);
                            self.patch_jump(too_high, next_arm);
                        }
                    }
                }

                // Fallback pop if no arm matched
                self.emit(OpCode::Pop);
                self.emit(OpCode::PushNull);

                let after_match = self.code.len();
                for j in end_jumps {
                    self.patch_jump(j, after_match);
                }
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
                self.patch_jump(jump_if_false_idx, else_start);

                self.compile_expr(&else_expr)?;

                let after_if = self.code.len();
                self.patch_jump(jump_over_else_idx, after_if);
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
            Stmt::ContractDef { .. } => {
                // Contracts are compile-time / type-level policy specifications
            }
            Stmt::ConstDef { name, ty: _, value } => {
                let folded = Self::fold_expr(&self.resolve_consts(value));
                self.consts.insert(name.clone(), folded.clone());
                self.compile_expr(&folded)?;
                self.emit(OpCode::StoreVar(name.clone()));
            }
            Stmt::Guard { cond, else_stmt } => {
                self.compile_expr(cond)?;
                let passed_jump = self.emit(OpCode::JumpIfTrue(0));
                self.compile_stmt(else_stmt)?;
                let after_guard = self.code.len();
                self.patch_jump(passed_jump, after_guard);
            }
            Stmt::FnDef {
                name,
                params,
                return_type: _,
                body,
            } => {
                let mut fn_compiler = Compiler::new();
                fn_compiler.consts = self.consts.clone();
                fn_compiler.compile_expr(body)?;
                fn_compiler.emit(OpCode::Return);
                let param_names: Vec<String> = params.iter().map(|(p, _)| p.clone()).collect();
                self.functions.insert(
                    name.clone(),
                    FnChunk {
                        params: param_names,
                        code: fn_compiler.code,
                    },
                );
            }
            Stmt::Set { name, ty: _, value } => {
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
                self.patch_jump(jump_if_false_idx, else_start);

                self.compile_stmt(else_branch)?;

                let after_if = self.code.len();
                self.patch_jump(jump_over_else_idx, after_if);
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