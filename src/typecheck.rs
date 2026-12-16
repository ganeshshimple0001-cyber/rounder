use std::collections::{HashMap, HashSet};

use crate::ast::{BinOp, CmpOp, ContractMethodSig, Expr, MatchPattern, Stmt, TypeAnnotation};

#[derive(Debug, Clone, PartialEq)]
pub enum Ty {
    Int,
    Str,
    Bool,
    Null,
    Named(String),
    Nullable(Box<Ty>),
    Any,
}

impl Ty {
    pub fn from_annotation(ann: &TypeAnnotation) -> Self {
        match ann {
            TypeAnnotation::Int => Ty::Int,
            TypeAnnotation::Str => Ty::Str,
            TypeAnnotation::Bool => Ty::Bool,
            TypeAnnotation::Named(name) => Ty::Named(name.clone()),
            TypeAnnotation::Nullable(inner) => Ty::Nullable(Box::new(Self::from_annotation(inner))),
        }
    }

    pub fn is_nullable(&self) -> bool {
        matches!(self, Ty::Nullable(_) | Ty::Null)
    }

    pub fn unwrap_nullable(&self) -> Ty {
        match self {
            Ty::Nullable(inner) => (**inner).clone(),
            other => other.clone(),
        }
    }

    pub fn is_assignable_to(&self, target: &Ty) -> bool {
        match (self, target) {
            (Ty::Any, _) | (_, Ty::Any) => true,
            (Ty::Null, Ty::Null) => true,
            (Ty::Null, Ty::Nullable(_)) => true,
            (a, Ty::Nullable(inner)) => a.is_assignable_to(inner),
            (Ty::Int, Ty::Int) => true,
            (Ty::Str, Ty::Str) => true,
            (Ty::Bool, Ty::Bool) => true,
            (Ty::Named(a), Ty::Named(b)) => a == b,
            _ => false,
        }
    }
}

pub struct TypeChecker {
    vars: HashMap<String, Ty>,
    consts: HashSet<String>,
    fn_sigs: HashMap<String, (Vec<Ty>, Ty)>,
    contracts: HashMap<String, Vec<ContractMethodSig>>,
}

impl TypeChecker {
    pub fn new() -> Self {
        Self {
            vars: HashMap::new(),
            consts: HashSet::new(),
            fn_sigs: HashMap::new(),
            contracts: HashMap::new(),
        }
    }

    pub fn check_program(&mut self, stmts: &[Stmt]) -> Result<(), String> {
        for stmt in stmts {
            self.check_stmt(stmt)?;
        }
        Ok(())
    }

    fn check_stmt(&mut self, stmt: &Stmt) -> Result<(), String> {
        match stmt {
            Stmt::ContractDef { name, methods } => {
                self.contracts.insert(name.clone(), methods.clone());
                Ok(())
            }
            Stmt::ConstDef { name, ty, value } => {
                if self.consts.contains(name) || self.vars.contains_key(name) {
                    return Err(format!("Duplicate identifier '{}'", name));
                }
                let inferred = self.infer_expr(value)?;
                let final_ty = match ty {
                    Some(ann) => {
                        let expected = Ty::from_annotation(ann);
                        if !inferred.is_assignable_to(&expected) {
                            return Err(format!(
                                "Type mismatch in const '{}': expected {:?}, found {:?}",
                                name, expected, inferred
                            ));
                        }
                        expected
                    }
                    None => inferred,
                };
                self.consts.insert(name.clone());
                self.vars.insert(name.clone(), final_ty);
                Ok(())
            }
            Stmt::Set { name, ty, value } => {
                if self.consts.contains(name) {
                    return Err(format!("Cannot reassign constant '{}'", name));
                }
                let inferred = self.infer_expr(value)?;
                let final_ty = match ty {
                    Some(ann) => {
                        let expected = Ty::from_annotation(ann);
                        if !inferred.is_assignable_to(&expected) {
                            return Err(format!(
                                "Type mismatch in variable '{}': expected {:?}, found {:?}",
                                name, expected, inferred
                            ));
                        }
                        expected
                    }
                    None => inferred,
                };
                self.vars.insert(name.clone(), final_ty);
                Ok(())
            }
            Stmt::Guard { cond, else_stmt } => {
                let cond_ty = self.infer_expr(cond)?;
                if cond_ty.is_nullable() {
                    return Err(format!(
                        "Guard condition cannot have nullable type {:?}",
                        cond_ty
                    ));
                }
                self.check_stmt(else_stmt)
            }
            Stmt::Show(expr) => {
                let _ = self.infer_expr(expr)?;
                Ok(())
            }
            Stmt::If {
                cond,
                then_branch,
                else_branch,
            } => {
                let cond_ty = self.infer_expr(cond)?;
                if cond_ty.is_nullable() {
                    return Err(format!(
                        "If condition cannot have nullable type {:?}",
                        cond_ty
                    ));
                }
                self.check_stmt(then_branch)?;
                self.check_stmt(else_branch)
            }
            Stmt::FnDef {
                name,
                params,
                return_type,
                body,
            } => {
                let mut child = TypeChecker {
                    vars: self.vars.clone(),
                    consts: self.consts.clone(),
                    fn_sigs: self.fn_sigs.clone(),
                    contracts: self.contracts.clone(),
                };

                let mut param_tys = Vec::with_capacity(params.len());
                for (p_name, p_ann) in params {
                    let p_ty = match p_ann {
                        Some(ann) => Ty::from_annotation(ann),
                        None => Ty::Int,
                    };
                    child.vars.insert(p_name.clone(), p_ty.clone());
                    param_tys.push(p_ty);
                }

                let body_ty = child.infer_expr(body)?;
                let ret_ty = match return_type {
                    Some(ann) => {
                        let expected = Ty::from_annotation(ann);
                        if !body_ty.is_assignable_to(&expected) {
                            return Err(format!(
                                "Return type mismatch in function '{}': expected {:?}, found {:?}",
                                name, expected, body_ty
                            ));
                        }
                        expected
                    }
                    None => body_ty,
                };

                self.fn_sigs.insert(name.clone(), (param_tys, ret_ty));
                Ok(())
            }
        }
    }

    pub fn infer_expr(&self, expr: &Expr) -> Result<Ty, String> {
        match expr {
            Expr::Number(_) => Ok(Ty::Int),
            Expr::Str(_) => Ok(Ty::Str),
            Expr::Null => Ok(Ty::Null),
            Expr::Var(name) => self
                .vars
                .get(name)
                .cloned()
                .ok_or_else(|| format!("Undefined variable: '{}'", name)),
            Expr::Call { name, args } => {
                if let Some((param_tys, ret_ty)) = self.fn_sigs.get(name).cloned() {
                    if param_tys.len() != args.len() {
                        return Err(format!(
                            "Function '{}' expected {} arguments, got {}",
                            name,
                            param_tys.len(),
                            args.len()
                        ));
                    }
                    for (arg, expected_ty) in args.iter().zip(param_tys.iter()) {
                        let arg_ty = self.infer_expr(arg)?;
                        if !arg_ty.is_assignable_to(expected_ty) {
                            return Err(format!(
                                "Argument type mismatch in call to '{}': expected {:?}, found {:?}",
                                name, expected_ty, arg_ty
                            ));
                        }
                    }
                    Ok(ret_ty)
                } else {
                    for arg in args {
                        let _ = self.infer_expr(arg)?;
                    }
                    Ok(Ty::Any)
                }
            }
            Expr::Coalesce { left, right } => {
                let l_ty = self.infer_expr(left)?;
                let r_ty = self.infer_expr(right)?;
                let unwrapped_l = l_ty.unwrap_nullable();
                if r_ty.is_assignable_to(&unwrapped_l) {
                    Ok(unwrapped_l)
                } else if unwrapped_l.is_assignable_to(&r_ty) {
                    Ok(r_ty)
                } else {
                    Err(format!(
                        "Incompatible types in '??' coalesce: {:?} and {:?}",
                        l_ty, r_ty
                    ))
                }
            }
            Expr::Match { target, arms } => {
                let target_ty = self.infer_expr(target)?;
                if arms.is_empty() {
                    return Err("Match expression must have at least one arm".to_string());
                }

                let mut arm_ty: Option<Ty> = None;
                for arm in arms {
                    match &arm.pattern {
                        MatchPattern::RangeInclusive { .. } | MatchPattern::IntLit(_) => {
                            if target_ty.unwrap_nullable() != Ty::Int && target_ty != Ty::Any {
                                return Err(format!(
                                    "Integer/range pattern cannot match target of type {:?}",
                                    target_ty
                                ));
                            }
                        }
                        MatchPattern::StrLit(_) => {
                            if target_ty.unwrap_nullable() != Ty::Str && target_ty != Ty::Any {
                                return Err(format!(
                                    "String pattern cannot match target of type {:?}",
                                    target_ty
                                ));
                            }
                        }
                        MatchPattern::Ident(_) | MatchPattern::Wildcard => {}
                    }

                    let current_arm_ty = self.infer_expr(&arm.expr)?;
                    arm_ty = match arm_ty {
                        None => Some(current_arm_ty),
                        Some(prev) => {
                            if prev == current_arm_ty {
                                Some(prev)
                            } else if current_arm_ty.is_assignable_to(&prev) {
                                Some(prev)
                            } else if prev.is_assignable_to(&current_arm_ty) {
                                Some(current_arm_ty)
                            } else {
                                Some(Ty::Any)
                            }
                        }
                    };
                }

                Ok(arm_ty.unwrap_or(Ty::Any))
            }
            Expr::If {
                cond,
                then_expr,
                else_expr,
            } => {
                let cond_ty = self.infer_expr(cond)?;
                if cond_ty.is_nullable() {
                    return Err(format!(
                        "If condition cannot have nullable type {:?}",
                        cond_ty
                    ));
                }
                let t_ty = self.infer_expr(then_expr)?;
                let e_ty = self.infer_expr(else_expr)?;
                if t_ty == e_ty {
                    Ok(t_ty)
                } else {
                    Ok(Ty::Any)
                }
            }
            Expr::Binary { left, op, right } => {
                let l_ty = self.infer_expr(left)?;
                let r_ty = self.infer_expr(right)?;
                if l_ty.is_nullable() || r_ty.is_nullable() {
                    return Err(format!(
                        "Cannot apply {:?} to nullable operand ({:?} and {:?})",
                        op, l_ty, r_ty
                    ));
                }
                match op {
                    BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div => Ok(Ty::Int),
                }
            }
            Expr::Compare { left, op, right } => {
                let l_ty = self.infer_expr(left)?;
                let r_ty = self.infer_expr(right)?;
                match op {
                    CmpOp::Eq | CmpOp::Ne => Ok(Ty::Bool),
                    CmpOp::Lt | CmpOp::Gt => {
                        if l_ty.is_nullable() || r_ty.is_nullable() {
                            return Err(format!(
                                "Cannot apply {:?} to nullable operand ({:?} and {:?})",
                                op, l_ty, r_ty
                            ));
                        }
                        Ok(Ty::Bool)
                    }
                }
            }
        }
    }
}