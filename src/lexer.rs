use std::fmt;

#[allow(dead_code)] // Tokens are introduced incrementally as the parser grows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenKind {
    Identifier(String),
    Integer(String),
    Float(String),
    String(String),

    Fn,
    Let,
    Mut,
    Const,
    If,
    Else,
    While,
    For,
    In,
    Return,
    True,
    False,
    None,
    Struct,
    Enum,
    Match,
    Import,
    From,
    As,
    Break,
    Continue,

    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Equal,
    EqualEqual,
    Bang,
    BangEqual,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    Arrow,
    FatArrow,
    PlusEqual,
    MinusEqual,

    LeftParen,
    RightParen,
    LeftBracket,
    RightBracket,
    Comma,
    Colon,
    Dot,

    Newline,
    Indent,
    Dedent,
    Eof,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    pub line: usize,
    pub column: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LexError {
    pub message: String,
    pub line: usize,
    pub column: usize,
}

impl fmt::Display for LexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} at {}:{}", self.message, self.line, self.column)
    }
}

pub fn lex(source: &str) -> Result<Vec<Token>, LexError> {
    Scanner::new(source).scan_tokens()
}

struct Scanner {
    chars: Vec<char>,
    start: usize,
    current: usize,
    line: usize,
    column: usize,
    start_line: usize,
    start_column: usize,
    tokens: Vec<Token>,
    at_line_start: bool,
    indent_stack: Vec<usize>,
    grouping_depth: usize,
}

impl Scanner {
    fn new(source: &str) -> Self {
        Self {
            chars: source.chars().collect(),
            start: 0,
            current: 0,
            line: 1,
            column: 1,
            start_line: 1,
            start_column: 1,
            tokens: Vec::new(),
            at_line_start: true,
            indent_stack: vec![0],
            grouping_depth: 0,
        }
    }

    fn scan_tokens(mut self) -> Result<Vec<Token>, LexError> {
        while !self.is_at_end() {
            if self.at_line_start {
                self.handle_indentation()?;
                if self.is_at_end() {
                    break;
                }
                if self.at_line_start {
                    continue;
                }
            }

            self.start = self.current;
            self.start_line = self.line;
            self.start_column = self.column;
            self.scan_token()?;
        }

        if !self.tokens.is_empty()
            && !matches!(
                self.tokens.last().map(|token| &token.kind),
                Some(TokenKind::Newline)
            )
        {
            self.tokens.push(Token {
                kind: TokenKind::Newline,
                line: self.line,
                column: self.column,
            });
        }

        while self.indent_stack.len() > 1 {
            self.indent_stack.pop();
            self.tokens.push(Token {
                kind: TokenKind::Dedent,
                line: self.line,
                column: self.column,
            });
        }

        self.tokens.push(Token {
            kind: TokenKind::Eof,
            line: self.line,
            column: self.column,
        });

        Ok(self.tokens)
    }

    fn handle_indentation(&mut self) -> Result<(), LexError> {
        let line = self.line;
        let mut width = 0usize;

        while self.peek() == ' ' || self.peek() == '\t' {
            let ch = self.advance();
            if ch == '\t' {
                return Err(LexError {
                    message: "tabs are not allowed for indentation; use spaces".to_string(),
                    line,
                    column: self.column.saturating_sub(1),
                });
            }
            width += 1;
        }

        // Blank and comment-only lines do not affect the indentation stack.
        if self.peek() == '\n' {
            self.advance();
            return Ok(());
        }
        if self.peek() == '#' {
            while self.peek() != '\n' && !self.is_at_end() {
                self.advance();
            }
            if self.peek() == '\n' {
                self.advance();
            }
            return Ok(());
        }

        self.at_line_start = false;
        if self.grouping_depth > 0 {
            return Ok(());
        }

        let current = *self.indent_stack.last().expect("indent stack has a root");
        if width > current {
            self.indent_stack.push(width);
            self.tokens.push(Token {
                kind: TokenKind::Indent,
                line,
                column: 1,
            });
        } else if width < current {
            while width < *self.indent_stack.last().expect("indent stack has a root") {
                self.indent_stack.pop();
                self.tokens.push(Token {
                    kind: TokenKind::Dedent,
                    line,
                    column: 1,
                });
            }

            if width != *self.indent_stack.last().expect("indent stack has a root") {
                return Err(LexError {
                    message: "inconsistent indentation".to_string(),
                    line,
                    column: 1,
                });
            }
        }

        Ok(())
    }

    fn scan_token(&mut self) -> Result<(), LexError> {
        let ch = self.advance();

        match ch {
            ' ' | '\r' | '\t' => {}
            '\n' => {
                if self.grouping_depth == 0 {
                    self.add(TokenKind::Newline);
                }
                self.at_line_start = true;
            }
            '#' => {
                while self.peek() != '\n' && !self.is_at_end() {
                    self.advance();
                }
            }
            '(' => {
                self.grouping_depth += 1;
                self.add(TokenKind::LeftParen);
            }
            ')' => {
                self.grouping_depth = self.grouping_depth.saturating_sub(1);
                self.add(TokenKind::RightParen);
            }
            '[' => {
                self.grouping_depth += 1;
                self.add(TokenKind::LeftBracket);
            }
            ']' => {
                self.grouping_depth = self.grouping_depth.saturating_sub(1);
                self.add(TokenKind::RightBracket);
            }
            ',' => self.add(TokenKind::Comma),
            ':' => self.add(TokenKind::Colon),
            '.' => self.add(TokenKind::Dot),
            '+' => {
                let kind = if self.matches('=') {
                    TokenKind::PlusEqual
                } else {
                    TokenKind::Plus
                };
                self.add(kind);
            }
            '-' => {
                let kind = if self.matches('>') {
                    TokenKind::Arrow
                } else if self.matches('=') {
                    TokenKind::MinusEqual
                } else {
                    TokenKind::Minus
                };
                self.add(kind);
            }
            '*' => self.add(TokenKind::Star),
            '/' => self.add(TokenKind::Slash),
            '%' => self.add(TokenKind::Percent),
            '=' => {
                let kind = if self.matches('=') {
                    TokenKind::EqualEqual
                } else if self.matches('>') {
                    TokenKind::FatArrow
                } else {
                    TokenKind::Equal
                };
                self.add(kind);
            }
            '!' => {
                let kind = if self.matches('=') {
                    TokenKind::BangEqual
                } else {
                    TokenKind::Bang
                };
                self.add(kind);
            }
            '<' => {
                let kind = if self.matches('=') {
                    TokenKind::LessEqual
                } else {
                    TokenKind::Less
                };
                self.add(kind);
            }
            '>' => {
                let kind = if self.matches('=') {
                    TokenKind::GreaterEqual
                } else {
                    TokenKind::Greater
                };
                self.add(kind);
            }
            '"' => self.scan_string()?,
            ch if ch.is_ascii_digit() => self.scan_number(),
            ch if is_identifier_start(ch) => self.scan_identifier(),
            _ => {
                return Err(LexError {
                    message: format!("unexpected character '{ch}'"),
                    line: self.start_line,
                    column: self.start_column,
                });
            }
        }

        Ok(())
    }

    fn scan_string(&mut self) -> Result<(), LexError> {
        let mut value = String::new();

        while !self.is_at_end() && self.peek() != '"' {
            let ch = self.advance();

            if ch == '\n' {
                return Err(LexError {
                    message: "unterminated string literal".to_string(),
                    line: self.start_line,
                    column: self.start_column,
                });
            }

            if ch == '\\' {
                let escaped = if self.is_at_end() {
                    return Err(LexError {
                        message: "unterminated escape sequence".to_string(),
                        line: self.start_line,
                        column: self.start_column,
                    });
                } else {
                    self.advance()
                };

                value.push(match escaped {
                    'n' => '\n',
                    'r' => '\r',
                    't' => '\t',
                    '"' => '"',
                    '\\' => '\\',
                    other => {
                        return Err(LexError {
                            message: format!("unsupported escape sequence '\\{other}'"),
                            line: self.line,
                            column: self.column.saturating_sub(1),
                        });
                    }
                });
            } else {
                value.push(ch);
            }
        }

        if self.is_at_end() {
            return Err(LexError {
                message: "unterminated string literal".to_string(),
                line: self.start_line,
                column: self.start_column,
            });
        }

        self.advance(); // Closing quote.
        self.add(TokenKind::String(value));
        Ok(())
    }

    fn scan_number(&mut self) {
        while self.peek().is_ascii_digit() {
            self.advance();
        }

        if self.peek() == '.' && self.peek_next().is_ascii_digit() {
            self.advance();
            while self.peek().is_ascii_digit() {
                self.advance();
            }

            self.add(TokenKind::Float(self.lexeme()));
        } else {
            self.add(TokenKind::Integer(self.lexeme()));
        }
    }

    fn scan_identifier(&mut self) {
        while is_identifier_continue(self.peek()) {
            self.advance();
        }

        let kind = match self.lexeme().as_str() {
            "fn" => TokenKind::Fn,
            "let" => TokenKind::Let,
            "mut" => TokenKind::Mut,
            "const" => TokenKind::Const,
            "if" => TokenKind::If,
            "else" => TokenKind::Else,
            "while" => TokenKind::While,
            "for" => TokenKind::For,
            "in" => TokenKind::In,
            "return" => TokenKind::Return,
            "true" => TokenKind::True,
            "false" => TokenKind::False,
            "none" => TokenKind::None,
            "struct" => TokenKind::Struct,
            "enum" => TokenKind::Enum,
            "match" => TokenKind::Match,
            "import" => TokenKind::Import,
            "from" => TokenKind::From,
            "as" => TokenKind::As,
            "break" => TokenKind::Break,
            "continue" => TokenKind::Continue,
            name => TokenKind::Identifier(name.to_string()),
        };

        self.add(kind);
    }

    fn add(&mut self, kind: TokenKind) {
        self.tokens.push(Token {
            kind,
            line: self.start_line,
            column: self.start_column,
        });
    }

    fn lexeme(&self) -> String {
        self.chars[self.start..self.current].iter().collect()
    }

    fn advance(&mut self) -> char {
        let ch = self.chars[self.current];
        self.current += 1;

        if ch == '\n' {
            self.line += 1;
            self.column = 1;
        } else {
            self.column += 1;
        }

        ch
    }

    fn matches(&mut self, expected: char) -> bool {
        if self.is_at_end() || self.peek() != expected {
            return false;
        }

        self.advance();
        true
    }

    fn peek(&self) -> char {
        self.chars.get(self.current).copied().unwrap_or('\0')
    }

    fn peek_next(&self) -> char {
        self.chars.get(self.current + 1).copied().unwrap_or('\0')
    }

    fn is_at_end(&self) -> bool {
        self.current >= self.chars.len()
    }
}

fn is_identifier_start(ch: char) -> bool {
    ch == '_' || ch.is_ascii_alphabetic()
}

fn is_identifier_continue(ch: char) -> bool {
    ch == '_' || ch.is_ascii_alphanumeric()
}

#[cfg(test)]
mod tests {
    use super::{lex, TokenKind};

    #[test]
    fn scans_keywords_identifiers_and_numbers() {
        let tokens = lex("let answer = 42").expect("source should lex");

        assert_eq!(tokens[0].kind, TokenKind::Let);
        assert_eq!(tokens[1].kind, TokenKind::Identifier("answer".to_string()));
        assert_eq!(tokens[2].kind, TokenKind::Equal);
        assert_eq!(tokens[3].kind, TokenKind::Integer("42".to_string()));
        assert_eq!(tokens[4].kind, TokenKind::Newline);
        assert_eq!(tokens[5].kind, TokenKind::Eof);
    }

    #[test]
    fn emits_indentation_and_dedentation() {
        let tokens =
            lex("fn main():\n    let x = 1\n    print(x)\nlet y = 2").expect("source should lex");
        assert_eq!(
            tokens
                .iter()
                .filter(|token| token.kind == TokenKind::Indent)
                .count(),
            1
        );
        assert_eq!(
            tokens
                .iter()
                .filter(|token| token.kind == TokenKind::Dedent)
                .count(),
            1
        );
    }

    #[test]
    fn ignores_indentation_inside_parentheses() {
        let tokens = lex("call(\n    1,\n    2\n)").expect("source should lex");
        assert!(!tokens
            .iter()
            .any(|token| { token.kind == TokenKind::Indent || token.kind == TokenKind::Dedent }));
    }

    #[test]
    fn rejects_tabs_and_inconsistent_indentation() {
        assert!(lex("fn main():\n\tpass").is_err());
        assert!(lex("fn main():\n    pass\n  pass").is_err());
    }

    #[test]
    fn blank_and_comment_lines_do_not_change_indentation() {
        let tokens = lex("fn main():\n    # comment\n\n    run()\n").expect("source should lex");
        assert_eq!(
            tokens
                .iter()
                .filter(|token| token.kind == TokenKind::Indent)
                .count(),
            1
        );
        assert_eq!(
            tokens
                .iter()
                .filter(|token| token.kind == TokenKind::Dedent)
                .count(),
            1
        );
    }

    #[test]
    fn scans_function_arrows_and_strings() {
        let tokens = lex("fn main() -> String:\n    print(\"hello\")").expect("source should lex");

        assert!(tokens.iter().any(|token| token.kind == TokenKind::Fn));
        assert!(tokens.iter().any(|token| token.kind == TokenKind::Arrow));
        assert!(tokens
            .iter()
            .any(|token| { token.kind == TokenKind::String("hello".to_string()) }));
    }

    #[test]
    fn reports_unterminated_strings() {
        assert!(lex("print(\"unfinished)").is_err());
    }

    #[test]
    fn ignores_comments() {
        let tokens = lex("let value = 1 # comment").expect("source should lex");
        assert_eq!(tokens.len(), 6);
    }
}
