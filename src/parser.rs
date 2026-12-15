use crate::ast::{BinOp, CmpOp, Expr, Stmt};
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

    pub fn parse_program(&mut self) -> Result<Vec<Stmt>, String> {
        let mut stmts = Vec::new();
        while self.peek().kind != TokenKind::Eof {
            stmts.push(self.parse_stmt()?);
        }
        Ok(stmts)
    }

    fn parse_stmt(&mut self) -> Result<Stmt, String> {
        let tok = self.peek().clone();
        match tok.kind {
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

                let lparen_tok = self.advance();
                if lparen_tok.kind != TokenKind::LParen {
                    return Err(format!(
                        "[line {}, col {}] Expected '(' after function name '{}', found {:?}",
                        lparen_tok.line, lparen_tok.col, name, lparen_tok.kind
                    ));
                }

                let mut params = Vec::new();
                if self.peek().kind != TokenKind::RParen {
                    loop {
                        let p_tok = self.advance();
                        match p_tok.kind {
                            TokenKind::Ident(p) => params.push(p),
                            other => {
                                return Err(format!(
                                    "[line {}, col {}] Expected parameter name, found {:?}",
                                    p_tok.line, p_tok.col, other
                                ));
                            }
                        }

                        if self.peek().kind == TokenKind::Comma {
                            self.advance();
                        } else {
                            break;
                        }
                    }
                }

                let rparen_tok = self.advance();
                if rparen_tok.kind != TokenKind::RParen {
                    return Err(format!(
                        "[line {}, col {}] Expected ')' after parameters, found {:?}",
                        rparen_tok.line, rparen_tok.col, rparen_tok.kind
                    ));
                }

                let eq_tok = self.advance();
                if eq_tok.kind != TokenKind::Assign {
                    return Err(format!(
                        "[line {}, col {}] Expected '=' before function body, found {:?}",
                        eq_tok.line, eq_tok.col, eq_tok.kind
                    ));
                }

                let body = self.parse_expr()?;
                Ok(Stmt::FnDef {
                    name,
                    params,
                    body,
                })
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

                let assign_tok = self.advance();
                if assign_tok.kind != TokenKind::Assign {
                    return Err(format!(
                        "[line {}, col {}] Expected '=' after variable '{}', found {:?}",
                        assign_tok.line, assign_tok.col, name, assign_tok.kind
                    ));
                }

                let value = self.parse_expr()?;
                Ok(Stmt::Set { name, value })
            }
            TokenKind::Show => {
                self.advance();
                let expr = self.parse_expr()?;
                Ok(Stmt::Show(expr))
            }
            TokenKind::If => {
                self.advance();
                let cond = self.parse_expr()?;

                let then_tok = self.advance();
                if then_tok.kind != TokenKind::Then {
                    return Err(format!(
                        "[line {}, col {}] Expected 'then' after 'if' condition, found {:?}",
                        then_tok.line, then_tok.col, then_tok.kind
                    ));
                }

                let then_branch = Box::new(self.parse_stmt()?);

                let else_tok = self.advance();
                if else_tok.kind != TokenKind::Else {
                    return Err(format!(
                        "[line {}, col {}] Expected 'else' after 'then' branch, found {:?}",
                        else_tok.line, else_tok.col, else_tok.kind
                    ));
                }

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
        self.parse_comparison()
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

    fn parse_primary(&mut self) -> Result<Expr, String> {
        let tok = self.advance();
        match tok.kind {
            TokenKind::Number(n) => Ok(Expr::Number(n)),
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
                let then_tok = self.advance();
                if then_tok.kind != TokenKind::Then {
                    return Err(format!(
                        "[line {}, col {}] Expected 'then' after 'if' condition, found {:?}",
                        then_tok.line, then_tok.col, then_tok.kind
                    ));
                }
                let then_expr = Box::new(self.parse_expr()?);
                let else_tok = self.advance();
                if else_tok.kind != TokenKind::Else {
                    return Err(format!(
                        "[line {}, col {}] Expected 'else' after 'then' expression, found {:?}",
                        else_tok.line, else_tok.col, else_tok.kind
                    ));
                }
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
                "[line {}, col {}] Expected number, identifier, or '(', found {:?}",
                tok.line, tok.col, other
            )),
        }
    }
}