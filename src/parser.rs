use crate::ast::{BinaryOp, Expr, Parameter, Stmt, UnaryOp};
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
        let statements = self.block_statements(false)?;
        if !self.check(&TokenKind::Eof) {
            return self.error("unexpected token after program");
        }
        Ok(statements)
    }

    fn block_statements(&mut self, nested: bool) -> Result<Vec<Stmt>, ParseError> {
        let mut statements = Vec::new();
        self.skip_newlines();

        while !self.check(&TokenKind::Eof)
            && !(nested && self.check(&TokenKind::Dedent))
        {
            if self.check(&TokenKind::Indent) || self.check(&TokenKind::Dedent) {
                return self.error("unexpected indentation token");
            }

            let statement = self.statement()?;
            let is_block_statement = matches!(
                statement,
                Stmt::Function { .. } | Stmt::If { .. } | Stmt::While { .. }
            );
            statements.push(statement);

            if !is_block_statement
                && !self.check(&TokenKind::Newline)
                && !self.check(&TokenKind::Dedent)
                && !self.check(&TokenKind::Eof)
            {
                return self.error("expected end of statement");
            }
            self.skip_newlines();
        }

        Ok(statements)
    }

    fn statement(&mut self) -> Result<Stmt, ParseError> {
        if self.matches(&TokenKind::Fn) {
            return self.function_statement();
        }
        if self.matches(&TokenKind::Let) {
            return self.let_statement();
        }
        if self.matches(&TokenKind::If) {
            return self.if_statement();
        }
        if self.matches(&TokenKind::While) {
            return self.while_statement();
        }
        if self.matches(&TokenKind::Return) {
            let value = if self.at_statement_end() {
                None
            } else {
                Some(self.expression()?)
            };
            return Ok(Stmt::Return(value));
        }

        if let TokenKind::Identifier(name) = self.current_kind().clone() {
            if self.peek_kind(1) == Some(&TokenKind::Equal)
                || self.peek_kind(1) == Some(&TokenKind::PlusEqual)
                || self.peek_kind(1) == Some(&TokenKind::MinusEqual)
            {
                self.advance();
                let operator = self.advance().kind.clone();
                let right = self.expression()?;
                let value = match operator {
                    TokenKind::Equal => right,
                    TokenKind::PlusEqual => Expr::Binary {
                        left: Box::new(Expr::Name(name.clone())),
                        operator: BinaryOp::Add,
                        right: Box::new(right),
                    },
                    TokenKind::MinusEqual => Expr::Binary {
                        left: Box::new(Expr::Name(name.clone())),
                        operator: BinaryOp::Subtract,
                        right: Box::new(right),
                    },
                    _ => unreachable!(),
                };
                return Ok(Stmt::Assign { name, value });
            }
        }

        Ok(Stmt::Expression(self.expression()?))
    }

    fn function_statement(&mut self) -> Result<Stmt, ParseError> {
        let name = self.identifier("expected function name after 'fn'")?;
        self.consume(&TokenKind::LeftParen, "expected '(' after function name")?;
        let mut parameters = Vec::new();

        if !self.check(&TokenKind::RightParen) {
            loop {
                let parameter_name = self.identifier("expected parameter name")?;
                self.consume(&TokenKind::Colon, "expected ':' after parameter name")?;
                let type_name = self.identifier("expected parameter type")?;
                parameters.push(Parameter {
                    name: parameter_name,
                    type_name,
                });

                if !self.matches(&TokenKind::Comma) {
                    break;
                }
                if self.check(&TokenKind::RightParen) {
                    break;
                }
            }
        }

        self.consume(&TokenKind::RightParen, "expected ')' after parameters")?;
        let return_type = if self.matches(&TokenKind::Arrow) {
            Some(self.identifier("expected return type after '->'")?)
        } else {
            None
        };
        self.consume(&TokenKind::Colon, "expected ':' after function signature")?;
        let body = self.indented_block()?;

        Ok(Stmt::Function {
            name,
            parameters,
            return_type,
            body,
        })
    }

    fn let_statement(&mut self) -> Result<Stmt, ParseError> {
        let mutable = self.matches(&TokenKind::Mut);
        let name = self.identifier("expected variable name after 'let'")?;
        let type_name = if self.matches(&TokenKind::Colon) {
            Some(self.identifier("expected type name after ':'")?)
        } else {
            None
        };
        self.consume(&TokenKind::Equal, "expected '=' in variable declaration")?;
        let value = self.expression()?;
        Ok(Stmt::Let { name, mutable, type_name, value })
    }

    fn if_statement(&mut self) -> Result<Stmt, ParseError> {
        let condition = self.expression()?;
        self.consume(&TokenKind::Colon, "expected ':' after if condition")?;
        let then_branch = self.indented_block()?;

        let else_branch = if self.matches(&TokenKind::Else) {
            self.consume(&TokenKind::Colon, "expected ':' after else")?;
            Some(self.indented_block()?)
        } else {
            None
        };

        Ok(Stmt::If { condition, then_branch, else_branch })
    }

    fn while_statement(&mut self) -> Result<Stmt, ParseError> {
        let condition = self.expression()?;
        self.consume(&TokenKind::Colon, "expected ':' after while condition")?;
        let body = self.indented_block()?;
        Ok(Stmt::While { condition, body })
    }

    fn indented_block(&mut self) -> Result<Vec<Stmt>, ParseError> {
        self.consume(&TokenKind::Newline, "expected a new line before block")?;
        self.skip_newlines();
        self.consume(&TokenKind::Indent, "expected an indented block")?;
        let body = self.block_statements(true)?;
        if body.is_empty() {
            return self.error("block cannot be empty");
        }
        self.consume(&TokenKind::Dedent, "expected end of indented block")?;
        Ok(body)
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
            expr = Self::binary(expr, operator, right);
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
            expr = Self::binary(expr, operator, right);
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
            expr = Self::binary(expr, operator, right);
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
            expr = Self::binary(expr, operator, right);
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
        self.call()
    }

    fn call(&mut self) -> Result<Expr, ParseError> {
        let mut expr = self.primary()?;
        loop {
            if !self.matches(&TokenKind::LeftParen) {
                break;
            }
            let mut arguments = Vec::new();
            if !self.check(&TokenKind::RightParen) {
                loop {
                    arguments.push(self.expression()?);
                    if !self.matches(&TokenKind::Comma) {
                        break;
                    }
                    if self.check(&TokenKind::RightParen) {
                        break;
                    }
                }
            }
            self.consume(&TokenKind::RightParen, "expected ')' after arguments")?;
            expr = Expr::Call { callee: Box::new(expr), arguments };
        }
        Ok(expr)
    }

    fn primary(&mut self) -> Result<Expr, ParseError> {
        let token = self.advance().clone();
        match token.kind {
            TokenKind::Integer(value) => value.parse().map(Expr::Integer).map_err(|_| ParseError {
                message: "integer literal is out of range".into(),
                line: token.line,
                column: token.column,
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

    fn binary(left: Expr, operator: BinaryOp, right: Expr) -> Expr {
        Expr::Binary { left: Box::new(left), operator, right: Box::new(right) }
    }

    fn identifier(&mut self, message: &str) -> Result<String, ParseError> {
        match self.advance().kind.clone() {
            TokenKind::Identifier(name) => Ok(name),
            _ => self.error(message),
        }
    }

    fn at_statement_end(&self) -> bool {
        self.check(&TokenKind::Newline) || self.check(&TokenKind::Dedent) || self.check(&TokenKind::Eof)
    }

    fn current_kind(&self) -> &TokenKind {
        self.tokens.get(self.current).map(|token| &token.kind).unwrap_or(&TokenKind::Eof)
    }

    fn peek_kind(&self, offset: usize) -> Option<&TokenKind> {
        self.tokens.get(self.current + offset).map(|token| &token.kind)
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
        if self.matches(kind) { Ok(()) } else { self.error(message) }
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
        Err(ParseError { message: message.into(), line, column })
    }
}

#[cfg(test)]
mod tests {
    use super::parse;
    use crate::ast::{BinaryOp, Expr, Parameter, Stmt};
    use crate::lexer::lex;

    fn parse_source(source: &str) -> Vec<Stmt> {
        parse(&lex(source).expect("source should lex")).expect("source should parse")
    }

    #[test]
    fn parses_variable_declaration_and_precedence() {
        let statements = parse_source("let answer = 2 + 3 * 4");
        assert!(matches!(&statements[0], Stmt::Let {
            name, value: Expr::Binary { operator: BinaryOp::Add, .. }, ..
        } if name == "answer"));
    }

    #[test]
    fn parses_mutable_typed_binding_and_return() {
        let statements = parse_source("let mut total: i32 = 10\nreturn total");
        assert!(matches!(&statements[0], Stmt::Let { mutable: true, type_name: Some(name), .. } if name == "i32"));
        assert!(matches!(&statements[1], Stmt::Return(Some(Expr::Name(name))) if name == "total"));
    }

    #[test]
    fn parses_functions_calls_and_nested_blocks() {
        let statements = parse_source("fn add(a: i32, b: i32) -> i32:\n    return a + b\n\nfn main():\n    let result = add(2, 3)\n    print(result)");
        assert!(matches!(&statements[0], Stmt::Function {
            name, parameters, return_type: Some(ret), body, ..
        } if name == "add" && parameters.len() == 2 && ret == "i32" && body.len() == 1));
        assert!(matches!(&statements[1], Stmt::Function { name, body, .. }
            if name == "main" && matches!(&body[0], Stmt::Let { value: Expr::Call { arguments, .. }, .. } if arguments.len() == 2)));
    }

    #[test]
    fn parses_if_else_and_while_blocks() {
        let statements = parse_source("if ready:\n    run()\nelse:\n    wait()\nwhile count < 3:\n    count += 1");
        assert!(matches!(&statements[0], Stmt::If { else_branch: Some(branch), .. } if branch.len() == 1));
        assert!(matches!(&statements[1], Stmt::While { body, .. } if matches!(&body[0], Stmt::Assign { .. })));
    }

    #[test]
    fn rejects_missing_indented_block() {
        let tokens = lex("fn main():\npass").expect("source should lex");
        assert!(parse(&tokens).is_err());
    }

    #[test]
    fn parses_typed_parameters() {
        let statements = parse_source("fn greet(name: String):\n    print(name)");
        assert!(matches!(&statements[0], Stmt::Function {
            parameters, return_type: None, ..
        } if parameters == &vec![Parameter { name: "name".into(), type_name: "String".into() }]));
    }
}
