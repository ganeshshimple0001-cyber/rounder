#[derive(Debug, Clone, PartialEq)]
pub enum TypeAnnotation {
    Int,
    Str,
    Bool,
    Named(String),
    Nullable(Box<TypeAnnotation>),
}

#[derive(Debug, Clone, PartialEq)]
pub enum MatchPattern {
    RangeInclusive { start: i64, end: i64 },
    IntLit(i64),
    StrLit(String),
    Ident(String),
    Wildcard,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MatchArm {
    pub pattern: MatchPattern,
    pub expr: Expr,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ContractMethodSig {
    pub name: String,
    pub params: Vec<(String, TypeAnnotation)>,
    pub return_type: Option<TypeAnnotation>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
}

#[derive(Debug, Clone, PartialEq)]
pub enum CmpOp {
    Eq,
    Ne,
    Lt,
    Gt,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Number(i64),
    Str(String),
    Null,
    Var(String),
    Call {
        name: String,
        args: Vec<Expr>,
    },
    Coalesce {
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Match {
        target: Box<Expr>,
        arms: Vec<MatchArm>,
    },
    If {
        cond: Box<Expr>,
        then_expr: Box<Expr>,
        else_expr: Box<Expr>,
    },
    Binary {
        left: Box<Expr>,
        op: BinOp,
        right: Box<Expr>,
    },
    Compare {
        left: Box<Expr>,
        op: CmpOp,
        right: Box<Expr>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    ConstDef {
        name: String,
        ty: Option<TypeAnnotation>,
        value: Expr,
    },
    Set {
        name: String,
        ty: Option<TypeAnnotation>,
        value: Expr,
    },
    Guard {
        cond: Expr,
        else_stmt: Box<Stmt>,
    },
    Show(Expr),
    If {
        cond: Expr,
        then_branch: Box<Stmt>,
        else_branch: Box<Stmt>,
    },
    FnDef {
        name: String,
        params: Vec<(String, Option<TypeAnnotation>)>,
        return_type: Option<TypeAnnotation>,
        body: Expr,
    },
    ContractDef {
        name: String,
        methods: Vec<ContractMethodSig>,
    },
}