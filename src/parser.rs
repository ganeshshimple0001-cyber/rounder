use crate::ast::{
    BinOp, CmpOp, ContractMethodSig, Expr, MatchArm, MatchPattern, Stmt, TypeAnnotation,
};
use crate::lexer::{Token, TokenKind};

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    fn peek(&self) -> &Token {
        self.tokens
            .get(self.pos)
            .unwrap_or_else(|| self.tokens.last().unwrap())
    }

    fn advance(&mut self) -> Token {
        let tok = self.peek().clone();
        if self.pos < self.tokens.len() - 1 {
            self.pos += 1;
        }
        tok
    }

    fn expect(&mut self, expected: TokenKind, context: &str) -> Result<Token, String> {
        let tok = self.advance();
        if tok.kind == expected {
            Ok(tok)
        } else {
            Err(format!(
                "[line {}, col {}] Expected {:?} {}, found {:?}",
                tok.line, tok.col, expected, context, tok.kind
            ))
        }
    }

    pub fn parse_program(&mut self) -> Result<Vec<Stmt>, String> {
        let mut stmts = Vec::new();
        while self.peek().kind != TokenKind::Eof {
            stmts.push(self.parse_stmt()?);
        }
        Ok(stmts)
    }

    fn parse_type_annotation(&mut self) -> Result<TypeAnnotation, String> {
        let tok = self.advance();
        let mut ty = match tok.kind {
            TokenKind::Ident(name) => match name.as_str() {
                "int" => TypeAnnotation::Int,
                "str" | "string" => TypeAnnotation::Str,
                "bool" => TypeAnnotation::Bool,
                other => TypeAnnotation::Named(other.to_string()),
            },
            other => {
                return Err(format!(
                    "[line {}, col {}] Expected type name, found {:?}",
                    tok.line, tok.col, other
                ));
            }
        };

        while self.peek().kind == TokenKind::Question {
            self.advance();
            ty = TypeAnnotation::Nullable(Box::new(ty));
        }

        Ok(ty)
    }

    fn parse_stmt(&mut self) -> Result<Stmt, String> {
        let tok = self.peek().clone();
        match tok.kind {
            TokenKind::Contract => {
                self.advance();
                let name_tok = self.advance();
                let name = match name_tok.kind {
                    TokenKind::Ident(n) => n,
                    other => {
                        return Err(format!(
                            "[line {}, col {}] Expected contract name after 'contract', found {:?}",
                            name_tok.line, name_tok.col, other
                        ));
                    }
                };

                self.expect(TokenKind::LBrace, "after contract name")?;
                let mut methods = Vec::new();
                while self.peek().kind != TokenKind::RBrace && self.peek().kind != TokenKind::Eof {
                    self.expect(TokenKind::Fn, "inside contract body")?;
                    let m_name_tok = self.advance();
                    let m_name = match m_name_tok.kind {
                        TokenKind::Ident(n) => n,
                        other => {
                            return Err(format!(
                                "[line {}, col {}] Expected method name in contract, found {:?}",
                                m_name_tok.line, m_name_tok.col, other
                            ));
                        }
                    };

                    self.expect(TokenKind::LParen, "after method name")?;
                    let mut params = Vec::new();
                    if self.peek().kind != TokenKind::RParen {
                        loop {
                            let p_tok = self.advance();
                            let p_name = match p_tok.kind {
                                TokenKind::Ident(p) => p,
                                other => {
                                    return Err(format!(
                                        "[line {}, col {}] Expected parameter name, found {:?}",
                                        p_tok.line, p_tok.col, other
                                    ));
                                }
                            };
                            self.expect(TokenKind::Colon, "after parameter name in contract")?;
                            let p_ty = self.parse_type_annotation()?;
                            params.push((p_name, p_ty));

                            if self.peek().kind == TokenKind::Comma {
                                self.advance();
                            } else {
                                break;
                            }
                        }
                    }
                    self.expect(TokenKind::RParen, "after contract method parameters")?;

                    let return_type = if self.peek().kind == TokenKind::Arrow {
                        self.advance();
                        Some(self.parse_type_annotation()?)
                    } else {
                        None
                    };

                    methods.push(ContractMethodSig {
                        name: m_name,
                        params,
                        return_type,
                    });
                }
                self.expect(TokenKind::RBrace, "to close contract body")?;

                Ok(Stmt::ContractDef { name, methods })
            }
            TokenKind::Fn => {
                self.advance();
                let name_tok = self.advance();
                let name = match name_tok.kind {
                    TokenKind::Ident(n) => n,
                    other => {
                        return Err(format!(
                            "[line {}, col {}] Expected function name after 'fn', found {:?}",
                            name_tok.line, name_tok.col, other
                        ));
                    }
                };

                self.expect(TokenKind::LParen, &format!("after function name '{}'", name))?;

                let mut params = Vec::new();
                if self.peek().kind != TokenKind::RParen {
                    loop {
                        let p_tok = self.advance();
                        let p_name = match p_tok.kind {
                            TokenKind::Ident(p) => p,
                            other => {
                                return Err(format!(
                                    "[line {}, col {}] Expected parameter name, found {:?}",
                                    p_tok.line, p_tok.col, other
                                ));
                            }
                        };

                        let p_ty = if self.peek().kind == TokenKind::Colon {
                            self.advance();
                            Some(self.parse_type_annotation()?)
                        } else {
                            None
                        };

                        params.push((p_name, p_ty));

                        if self.peek().kind == TokenKind::Comma {
                            self.advance();
                        } else {
                            break;
                        }
                    }
                }

                self.expect(TokenKind::RParen, "after parameters")?;

                let return_type = if self.peek().kind == TokenKind::Arrow {
                    self.advance();
                    Some(self.parse_type_annotation()?)
                } else {
                    None
                };

                self.expect(TokenKind::Assign, "before function body")?;

                let body = self.parse_expr()?;
                Ok(Stmt::FnDef {
                    name,
                    params,
                    return_type,
                    body,
                })
            }
            TokenKind::Const => {
                self.advance();
                let name_tok = self.advance();
                let name = match name_tok.kind {
                    TokenKind::Ident(n) => n,
                    other => {
                        return Err(format!(
                            "[line {}, col {}] Expected constant name after 'const', found {:?}",
                            name_tok.line, name_tok.col, other
                        ));
                    }
                };

                let ty = if self.peek().kind == TokenKind::Colon {
                    self.advance();
                    Some(self.parse_type_annotation()?)
                } else {
                    None
                };

                self.expect(TokenKind::Assign, &format!("after constant '{}'", name))?;
                let value = self.parse_expr()?;
                Ok(Stmt::ConstDef { name, ty, value })
            }
            TokenKind::Set => {
                self.advance();
                let name_tok = self.advance();
                let name = match name_tok.kind {
                    TokenKind::Ident(n) => n,
                    other => {
                        return Err(format!(
                            "[line {}, col {}] Expected variable name after 'set', found {:?}",
                            name_tok.line, name_tok.col, other
                        ));
                    }
                };

                let ty = if self.peek().kind == TokenKind::Colon {
                    self.advance();
                    Some(self.parse_type_annotation()?)
                } else {
                    None
                };

                self.expect(TokenKind::Assign, &format!("after variable '{}'", name))?;

                let value = self.parse_expr()?;
                Ok(Stmt::Set { name, ty, value })
            }
            TokenKind::Guard => {
                self.advance();
                let cond = self.parse_expr()?;
                self.expect(TokenKind::Else, "after 'guard' condition")?;
                let else_stmt = Box::new(self.parse_stmt()?);
                Ok(Stmt::Guard { cond, else_stmt })
            }
            TokenKind::Show => {
                self.advance();
                let expr = self.parse_expr()?;
                Ok(Stmt::Show(expr))
            }
            TokenKind::If => {
                self.advance();
                let cond = self.parse_expr()?;
                self.expect(TokenKind::Then, "after 'if' condition")?;
                let then_branch = Box::new(self.parse_stmt()?);
                self.expect(TokenKind::Else, "after 'then' branch")?;
                let else_branch = Box::new(self.parse_stmt()?);

                Ok(Stmt::If {
                    cond,
                    then_branch,
                    else_branch,
                })
            }
            other => Err(format!(
                "[line {}, col {}] Unexpected token at start of statement: {:?}",
                tok.line, tok.col, other
            )),
        }
    }

    fn parse_expr(&mut self) -> Result<Expr, String> {
        self.parse_coalesce()
    }

    fn parse_coalesce(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_comparison()?;
        while self.peek().kind == TokenKind::Question2 {
            self.advance();
            let right = self.parse_comparison()?;
            left = Expr::Coalesce {
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_comparison(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_additive()?;

        let op = match self.peek().kind {
            TokenKind::EqEq => Some(CmpOp::Eq),
            TokenKind::BangEq => Some(CmpOp::Ne),
            TokenKind::Lt => Some(CmpOp::Lt),
            TokenKind::Gt => Some(CmpOp::Gt),
            _ => None,
        };

        if let Some(cmp_op) = op {
            self.advance();
            let right = self.parse_additive()?;
            left = Expr::Compare {
                left: Box::new(left),
                op: cmp_op,
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    fn parse_additive(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_multiplicative()?;

        loop {
            let op = match self.peek().kind {
                TokenKind::Plus => BinOp::Add,
                TokenKind::Minus => BinOp::Sub,
                _ => break,
            };
            self.advance();
            let right = self.parse_multiplicative()?;
            left = Expr::Binary {
                left: Box::new(left),
                op,
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    fn parse_multiplicative(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_primary()?;

        loop {
            let op = match self.peek().kind {
                TokenKind::Star => BinOp::Mul,
                TokenKind::Slash => BinOp::Div,
                _ => break,
            };
            self.advance();
            let right = self.parse_primary()?;
            left = Expr::Binary {
                left: Box::new(left),
                op,
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    fn parse_match_pattern(&mut self) -> Result<MatchPattern, String> {
        let tok = self.peek().clone();
        match tok.kind {
            TokenKind::Underscore => {
                self.advance();
                Ok(MatchPattern::Wildcard)
            }
            TokenKind::Str(s) => {
                self.advance();
                Ok(MatchPattern::StrLit(s))
            }
            TokenKind::Number(start_val) => {
                self.advance();
                if self.peek().kind == TokenKind::DotDot {
                    self.advance();
                    let end_tok = self.advance();
                    match end_tok.kind {
                        TokenKind::Number(end_val) => Ok(MatchPattern::RangeInclusive {
                            start: start_val,
                            end: end_val,
                        }),
                        other => Err(format!(
                            "[line {}, col {}] Expected ending integer after '..', found {:?}",
                            end_tok.line, end_tok.col, other
                        )),
                    }
                } else {
                    Ok(MatchPattern::IntLit(start_val))
                }
            }
            TokenKind::Ident(name) => {
                self.advance();
                Ok(MatchPattern::Ident(name))
            }
            other => Err(format!(
                "[line {}, col {}] Invalid match pattern: {:?}",
                tok.line, tok.col, other
            )),
        }
    }

    fn parse_primary(&mut self) -> Result<Expr, String> {
        let tok = self.advance();
        match tok.kind {
            TokenKind::Number(n) => Ok(Expr::Number(n)),
            TokenKind::Str(s) => Ok(Expr::Str(s)),
            TokenKind::Null => Ok(Expr::Null),
            TokenKind::Match => {
                let target = Box::new(self.parse_expr()?);
                self.expect(TokenKind::LBrace, "after 'match' target expression")?;
                let mut arms = Vec::new();
                while self.peek().kind != TokenKind::RBrace && self.peek().kind != TokenKind::Eof {
                    let pattern = self.parse_match_pattern()?;
                    self.expect(TokenKind::FatArrow, "after match pattern")?;
                    let expr = self.parse_expr()?;
                    arms.push(MatchArm { pattern, expr });
                    if self.peek().kind == TokenKind::Comma {
                        self.advance();
                    } else {
                        break;
                    }
                }
                self.expect(TokenKind::RBrace, "to close 'match' expression")?;
                Ok(Expr::Match { target, arms })
            }
            TokenKind::Ident(name) => {
                if self.peek().kind == TokenKind::LParen {
                    self.advance();
                    let mut args = Vec::new();
                    if self.peek().kind != TokenKind::RParen {
                        loop {
                            args.push(self.parse_expr()?);
                            if self.peek().kind == TokenKind::Comma {
                                self.advance();
                            } else {
                                break;
                            }
                        }
                    }
                    let close_tok = self.advance();
                    if close_tok.kind != TokenKind::RParen {
                        return Err(format!(
                            "[line {}, col {}] Expected ')' after arguments, found {:?}",
                            close_tok.line, close_tok.col, close_tok.kind
                        ));
                    }
                    Ok(Expr::Call { name, args })
                } else {
                    Ok(Expr::Var(name))
                }
            }
            TokenKind::If => {
                let cond = Box::new(self.parse_expr()?);
                self.expect(TokenKind::Then, "after 'if' condition")?;
                let then_expr = Box::new(self.parse_expr()?);
                self.expect(TokenKind::Else, "after 'then' expression")?;
                let else_expr = Box::new(self.parse_expr()?);
                Ok(Expr::If {
                    cond,
                    then_expr,
                    else_expr,
                })
            }
            TokenKind::LParen => {
                let expr = self.parse_expr()?;
                let close_tok = self.advance();
                if close_tok.kind != TokenKind::RParen {
                    return Err(format!(
                        "[line {}, col {}] Expected ')' to close '(' at line {}, col {}, found {:?}",
                        close_tok.line, close_tok.col, tok.line, tok.col, close_tok.kind
                    ));
                }
                Ok(expr)
            }
            other => Err(format!(
                "[line {}, col {}] Expected expression, found {:?}",
                tok.line, tok.col, other
            )),
        }
    }
}