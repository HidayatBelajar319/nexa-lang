use crate::ast::{BinaryOp, Expr, Stmt, UnaryOp};
use crate::lexer::{Token, TokenKind};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    pub message: String,
    pub line: usize,
    pub column: usize,
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} at {}:{}", self.message, self.line, self.column)
    }
}

pub fn parse(tokens: &[Token]) -> Result<Vec<Stmt>, ParseError> {
    Parser { tokens, current: 0 }.parse_program()
}

struct Parser<'a> {
    tokens: &'a [Token],
    current: usize,
}

impl Parser<'_> {
    fn parse_program(mut self) -> Result<Vec<Stmt>, ParseError> {
        let mut statements = Vec::new();
        self.skip_newlines();
        while !self.check(&TokenKind::Eof) {
            if self.check(&TokenKind::Indent) || self.check(&TokenKind::Dedent) {
                return self.error("unexpected indentation token");
            }
            statements.push(self.statement()?);
            if !self.check(&TokenKind::Newline) && !self.check(&TokenKind::Eof) {
                return self.error("expected end of statement");
            }
            self.skip_newlines();
        }
        Ok(statements)
    }

    fn statement(&mut self) -> Result<Stmt, ParseError> {
        if self.matches(&TokenKind::Let) {
            return self.let_statement();
        }
        if self.matches(&TokenKind::Return) {
            let value = if self.check(&TokenKind::Newline) || self.check(&TokenKind::Eof) {
                None
            } else {
                Some(self.expression()?)
            };
            return Ok(Stmt::Return(value));
        }
        Ok(Stmt::Expression(self.expression()?))
    }

    fn let_statement(&mut self) -> Result<Stmt, ParseError> {
        let mutable = self.matches(&TokenKind::Mut);
        let name = match self.advance().kind.clone() {
            TokenKind::Identifier(name) => name,
            _ => return self.error("expected variable name after 'let'"),
        };
        let type_name = if self.matches(&TokenKind::Colon) {
            match self.advance().kind.clone() {
                TokenKind::Identifier(name) => Some(name),
                _ => return self.error("expected type name after ':'"),
            }
        } else {
            None
        };
        self.consume(&TokenKind::Equal, "expected '=' in variable declaration")?;
        let value = self.expression()?;
        Ok(Stmt::Let {
            name,
            mutable,
            type_name,
            value,
        })
    }

    fn expression(&mut self) -> Result<Expr, ParseError> {
        self.equality()
    }

    fn equality(&mut self) -> Result<Expr, ParseError> {
        let mut expr = self.comparison()?;
        loop {
            let op = if self.matches(&TokenKind::EqualEqual) {
                Some(BinaryOp::Equal)
            } else if self.matches(&TokenKind::BangEqual) {
                Some(BinaryOp::NotEqual)
            } else {
                None
            };
            let Some(operator) = op else { break };
            let right = self.comparison()?;
            expr = Expr::Binary {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            };
        }
        Ok(expr)
    }

    fn comparison(&mut self) -> Result<Expr, ParseError> {
        let mut expr = self.term()?;
        loop {
            let op = if self.matches(&TokenKind::Less) {
                Some(BinaryOp::Less)
            } else if self.matches(&TokenKind::LessEqual) {
                Some(BinaryOp::LessEqual)
            } else if self.matches(&TokenKind::Greater) {
                Some(BinaryOp::Greater)
            } else if self.matches(&TokenKind::GreaterEqual) {
                Some(BinaryOp::GreaterEqual)
            } else {
                None
            };
            let Some(operator) = op else { break };
            let right = self.term()?;
            expr = Expr::Binary {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            };
        }
        Ok(expr)
    }

    fn term(&mut self) -> Result<Expr, ParseError> {
        let mut expr = self.factor()?;
        loop {
            let op = if self.matches(&TokenKind::Plus) {
                Some(BinaryOp::Add)
            } else if self.matches(&TokenKind::Minus) {
                Some(BinaryOp::Subtract)
            } else {
                None
            };
            let Some(operator) = op else { break };
            let right = self.factor()?;
            expr = Expr::Binary {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            };
        }
        Ok(expr)
    }

    fn factor(&mut self) -> Result<Expr, ParseError> {
        let mut expr = self.unary()?;
        loop {
            let op = if self.matches(&TokenKind::Star) {
                Some(BinaryOp::Multiply)
            } else if self.matches(&TokenKind::Slash) {
                Some(BinaryOp::Divide)
            } else if self.matches(&TokenKind::Percent) {
                Some(BinaryOp::Remainder)
            } else {
                None
            };
            let Some(operator) = op else { break };
            let right = self.unary()?;
            expr = Expr::Binary {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            };
        }
        Ok(expr)
    }

    fn unary(&mut self) -> Result<Expr, ParseError> {
        if self.matches(&TokenKind::Minus) {
            return Ok(Expr::Unary {
                operator: UnaryOp::Negate,
                right: Box::new(self.unary()?),
            });
        }
        if self.matches(&TokenKind::Bang) {
            return Ok(Expr::Unary {
                operator: UnaryOp::Not,
                right: Box::new(self.unary()?),
            });
        }
        self.primary()
    }

    fn primary(&mut self) -> Result<Expr, ParseError> {
        let token = self.advance().clone();
        match token.kind {
            TokenKind::Integer(value) => value.parse().map(Expr::Integer).map_err(|_| {
                ParseError {
                    message: "integer literal is out of range".into(),
                    line: token.line,
                    column: token.column,
                }
            }),
            TokenKind::Float(value) => value.parse().map(Expr::Float).map_err(|_| ParseError {
                message: "invalid floating-point literal".into(),
                line: token.line,
                column: token.column,
            }),
            TokenKind::String(value) => Ok(Expr::String(value)),
            TokenKind::True => Ok(Expr::Boolean(true)),
            TokenKind::False => Ok(Expr::Boolean(false)),
            TokenKind::None => Ok(Expr::None),
            TokenKind::Identifier(name) => Ok(Expr::Name(name)),
            TokenKind::LeftParen => {
                let expr = self.expression()?;
                self.consume(&TokenKind::RightParen, "expected ')' after expression")?;
                Ok(Expr::Grouping(Box::new(expr)))
            }
            _ => Err(ParseError {
                message: "expected an expression".into(),
                line: token.line,
                column: token.column,
            }),
        }
    }

    fn skip_newlines(&mut self) {
        while self.matches(&TokenKind::Newline) {}
    }

    fn matches(&mut self, kind: &TokenKind) -> bool {
        if self.check(kind) {
            self.current += 1;
            true
        } else {
            false
        }
    }

    fn consume(&mut self, kind: &TokenKind, message: &str) -> Result<(), ParseError> {
        if self.matches(kind) {
            Ok(())
        } else {
            self.error(message)
        }
    }

    fn check(&self, kind: &TokenKind) -> bool {
        self.tokens.get(self.current).is_some_and(|token| {
            std::mem::discriminant(&token.kind) == std::mem::discriminant(kind)
        })
    }

    fn advance(&mut self) -> &Token {
        let index = self.current.min(self.tokens.len().saturating_sub(1));
        if !self.check(&TokenKind::Eof) {
            self.current += 1;
        }
        &self.tokens[index]
    }

    fn error<T>(&self, message: &str) -> Result<T, ParseError> {
        let token = self.tokens.get(self.current).or_else(|| self.tokens.last());
        let (line, column) = token.map(|t| (t.line, t.column)).unwrap_or((1, 1));
        Err(ParseError {
            message: message.into(),
            line,
            column,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::parse;
    use crate::ast::{BinaryOp, Expr, Stmt};
    use crate::lexer::lex;

    #[test]
    fn parses_variable_declaration_and_precedence() {
        let tokens = lex("let answer = 2 + 3 * 4").unwrap();
        let statements = parse(&tokens).unwrap();
        assert_eq!(
            statements,
            vec![Stmt::Let {
                name: "answer".into(),
                mutable: false,
                type_name: None,
                value: Expr::Binary {
                    left: Box::new(Expr::Integer(2)),
                    operator: BinaryOp::Add,
                    right: Box::new(Expr::Binary {
                        left: Box::new(Expr::Integer(3)),
                        operator: BinaryOp::Multiply,
                        right: Box::new(Expr::Integer(4)),
                    }),
                },
            }]
        );
    }

    #[test]
    fn parses_mutable_typed_binding_and_return() {
        let tokens = lex("let mut total: i32 = 10\nreturn total").unwrap();
        let statements = parse(&tokens).unwrap();
        assert!(matches!(
            &statements[0],
            Stmt::Let {
                mutable: true,
                type_name: Some(name),
                ..
            } if name == "i32"
        ));
        assert!(matches!(
            &statements[1],
            Stmt::Return(Some(Expr::Name(name))) if name == "total"
        ));
    }
}
