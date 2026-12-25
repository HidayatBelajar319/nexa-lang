use crate::ast::{BinaryOp, Expr, Stmt, UnaryOp};
use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Integer(i64),
    Float(f64),
    String(String),
    Boolean(bool),
    None,
    Unit,
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Integer(value) => write!(f, "{value}"),
            Self::Float(value) => write!(f, "{value}"),
            Self::String(value) => write!(f, "{value}"),
            Self::Boolean(value) => write!(f, "{value}"),
            Self::None => write!(f, "none"),
            Self::Unit => write!(f, "()"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeError {
    pub message: String,
}

impl fmt::Display for RuntimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}

#[derive(Debug, Clone)]
struct Binding {
    value: Value,
    mutable: bool,
}

#[derive(Debug, Clone)]
enum Flow {
    Continue,
    Return(Value),
}

pub struct Interpreter {
    scopes: Vec<HashMap<String, Binding>>,
    functions: HashMap<String, (Vec<String>, Vec<Stmt>)>,
}

impl Default for Interpreter {
    fn default() -> Self {
        Self::new()
    }
}

impl Interpreter {
    pub fn new() -> Self {
        Self {
            scopes: vec![HashMap::new()],
            functions: HashMap::new(),
        }
    }

    pub fn run(&mut self, statements: &[Stmt]) -> Result<(), RuntimeError> {
        for statement in statements {
            if let Stmt::Function {
                name,
                parameters,
                body,
                ..
            } = statement
            {
                if self.functions.contains_key(name) {
                    return self.error(&format!("function '{name}' is already defined"));
                }
                self.functions.insert(
                    name.clone(),
                    (
                        parameters.iter().map(|parameter| parameter.name.clone()).collect(),
                        body.clone(),
                    ),
                );
            }
        }

        for statement in statements {
            if matches!(statement, Stmt::Function { .. }) {
                continue;
            }
            match self.execute(statement)? {
                Flow::Continue => {}
                Flow::Return(_) => return self.error("'return' cannot be used outside a function"),
            }
        }
        Ok(())
    }

    fn execute(&mut self, statement: &Stmt) -> Result<Flow, RuntimeError> {
        match statement {
            Stmt::Let {
                name,
                mutable,
                value,
                ..
            } => {
                let value = self.evaluate(value)?;
                let scope = self.scopes.last_mut().expect("global scope always exists");
                if scope.contains_key(name) {
                    return self.error(&format!("'{name}' is already declared in this scope"));
                }
                scope.insert(
                    name.clone(),
                    Binding {
                        value,
                        mutable: *mutable,
                    },
                );
                Ok(Flow::Continue)
            }
            Stmt::Assign { name, value } => {
                let value = self.evaluate(value)?;
                self.assign(name, value)?;
                Ok(Flow::Continue)
            }
            Stmt::Function { .. } => Ok(Flow::Continue),
            Stmt::If {
                condition,
                then_branch,
                else_branch,
            } => match self.evaluate(condition)? {
                Value::Boolean(true) => self.execute_scoped(then_branch),
                Value::Boolean(false) => {
                    if let Some(branch) = else_branch {
                        self.execute_scoped(branch)
                    } else {
                        Ok(Flow::Continue)
                    }
                }
                _ => self.error("if condition must be a boolean"),
            },
            Stmt::While { condition, body } => {
                loop {
                    match self.evaluate(condition)? {
                        Value::Boolean(true) => {
                            if let Flow::Return(value) = self.execute_scoped(body)? {
                                return Ok(Flow::Return(value));
                            }
                        }
                        Value::Boolean(false) => break,
                        _ => return self.error("while condition must be a boolean"),
                    }
                }
                Ok(Flow::Continue)
            }
            Stmt::Return(value) => {
                let value = if let Some(expression) = value {
                    self.evaluate(expression)?
                } else {
                    Value::Unit
                };
                Ok(Flow::Return(value))
            }
            Stmt::Expression(expression) => {
                self.evaluate(expression)?;
                Ok(Flow::Continue)
            }
        }
    }

    fn execute_scoped(&mut self, statements: &[Stmt]) -> Result<Flow, RuntimeError> {
        self.scopes.push(HashMap::new());
        let result = self.execute_statements(statements);
        self.scopes.pop();
        result
    }

    fn execute_statements(&mut self, statements: &[Stmt]) -> Result<Flow, RuntimeError> {
        for statement in statements {
            match self.execute(statement)? {
                Flow::Continue => {}
                Flow::Return(value) => return Ok(Flow::Return(value)),
            }
        }
        Ok(Flow::Continue)
    }

    fn evaluate(&mut self, expression: &Expr) -> Result<Value, RuntimeError> {
        match expression {
            Expr::Integer(value) => Ok(Value::Integer(*value)),
            Expr::Float(value) => Ok(Value::Float(*value)),
            Expr::String(value) => Ok(Value::String(value.clone())),
            Expr::Boolean(value) => Ok(Value::Boolean(*value)),
            Expr::None => Ok(Value::None),
            Expr::Name(name) => self.lookup(name),
            Expr::Grouping(expression) => self.evaluate(expression),
            Expr::Unary { operator, right } => {
                let value = self.evaluate(right)?;
                match (operator, value) {
                    (UnaryOp::Negate, Value::Integer(value)) => value
                        .checked_neg()
                        .map(Value::Integer)
                        .ok_or_else(|| self.runtime_error("integer overflow in negation")),
                    (UnaryOp::Negate, Value::Float(value)) => Ok(Value::Float(-value)),
                    (UnaryOp::Not, Value::Boolean(value)) => Ok(Value::Boolean(!value)),
                    (UnaryOp::Negate, _) => self.error("unary '-' requires a number"),
                    (UnaryOp::Not, _) => self.error("'!' requires a boolean"),
                }
            }
            Expr::Binary {
                left,
                operator,
                right,
            } => {
                let left = self.evaluate(left)?;
                let right = self.evaluate(right)?;
                self.evaluate_binary(left, *operator, right)
            }
            Expr::Call { callee, arguments } => {
                let Expr::Name(name) = callee.as_ref() else {
                    return self.error("only named functions can be called");
                };
                let mut values = Vec::with_capacity(arguments.len());
                for argument in arguments {
                    values.push(self.evaluate(argument)?);
                }
                self.call(name, values)
            }
        }
    }

    fn evaluate_binary(
        &self,
        left: Value,
        operator: BinaryOp,
        right: Value,
    ) -> Result<Value, RuntimeError> {
        use BinaryOp::*;
        match (left, operator, right) {
            (Value::Integer(a), Add, Value::Integer(b)) => a
                .checked_add(b)
                .map(Value::Integer)
                .ok_or_else(|| self.runtime_error("integer overflow in addition")),
            (Value::Integer(a), Subtract, Value::Integer(b)) => a
                .checked_sub(b)
                .map(Value::Integer)
                .ok_or_else(|| self.runtime_error("integer overflow in subtraction")),
            (Value::Integer(a), Multiply, Value::Integer(b)) => a
                .checked_mul(b)
                .map(Value::Integer)
                .ok_or_else(|| self.runtime_error("integer overflow in multiplication")),
            (Value::Integer(_), Divide, Value::Integer(0))
            | (Value::Integer(_), Remainder, Value::Integer(0)) => {
                self.error("division by zero")
            }
            (Value::Integer(a), Divide, Value::Integer(b)) => a
                .checked_div(b)
                .map(Value::Integer)
                .ok_or_else(|| self.runtime_error("integer overflow in division")),
            (Value::Integer(a), Remainder, Value::Integer(b)) => a
                .checked_rem(b)
                .map(Value::Integer)
                .ok_or_else(|| self.runtime_error("integer overflow in remainder")),
            (Value::Float(a), Add, Value::Float(b)) => Ok(Value::Float(a + b)),
            (Value::Float(a), Subtract, Value::Float(b)) => Ok(Value::Float(a - b)),
            (Value::Float(a), Multiply, Value::Float(b)) => Ok(Value::Float(a * b)),
            (Value::Float(_), Divide, Value::Float(0.0)) => {
                self.error("division by zero")
            }
            (Value::Float(a), Divide, Value::Float(b)) => Ok(Value::Float(a / b)),
            (Value::String(a), Add, Value::String(b)) => Ok(Value::String(a + &b)),
            (a, Equal, b) => Ok(Value::Boolean(a == b)),
            (a, NotEqual, b) => Ok(Value::Boolean(a != b)),
            (Value::Integer(a), Less, Value::Integer(b)) => Ok(Value::Boolean(a < b)),
            (Value::Integer(a), LessEqual, Value::Integer(b)) => Ok(Value::Boolean(a <= b)),
            (Value::Integer(a), Greater, Value::Integer(b)) => Ok(Value::Boolean(a > b)),
            (Value::Integer(a), GreaterEqual, Value::Integer(b)) => Ok(Value::Boolean(a >= b)),
            (Value::Float(a), Less, Value::Float(b)) => Ok(Value::Boolean(a < b)),
            (Value::Float(a), LessEqual, Value::Float(b)) => Ok(Value::Boolean(a <= b)),
            (Value::Float(a), Greater, Value::Float(b)) => Ok(Value::Boolean(a > b)),
            (Value::Float(a), GreaterEqual, Value::Float(b)) => Ok(Value::Boolean(a >= b)),
            (Value::String(a), Less, Value::String(b)) => Ok(Value::Boolean(a < b)),
            (Value::String(a), LessEqual, Value::String(b)) => Ok(Value::Boolean(a <= b)),
            (Value::String(a), Greater, Value::String(b)) => Ok(Value::Boolean(a > b)),
            (Value::String(a), GreaterEqual, Value::String(b)) => Ok(Value::Boolean(a >= b)),
            _ => self.error("operator does not support these operand types"),
        }
    }

    fn call(&mut self, name: &str, arguments: Vec<Value>) -> Result<Value, RuntimeError> {
        if name == "print" {
            println!(
                "{}",
                arguments
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(" ")
            );
            return Ok(Value::Unit);
        }

        let Some((parameter_names, body)) = self.functions.get(name).cloned() else {
            return self.error(&format!("undefined function '{name}'"));
        };
        if arguments.len() != parameter_names.len() {
            return self.error(&format!(
                "function '{name}' expects {} argument(s), got {}",
                parameter_names.len(),
                arguments.len()
            ));
        }

        let mut scope = HashMap::new();
        for (parameter, value) in parameter_names.into_iter().zip(arguments) {
            scope.insert(
                parameter,
                Binding {
                    value,
                    mutable: false,
                },
            );
        }
        self.scopes.push(scope);
        let result = self.execute_statements(&body);
        self.scopes.pop();

        match result? {
            Flow::Continue => Ok(Value::Unit),
            Flow::Return(value) => Ok(value),
        }
    }

    fn lookup(&self, name: &str) -> Result<Value, RuntimeError> {
        self.scopes
            .iter()
            .rev()
            .find_map(|scope| scope.get(name))
            .map(|binding| binding.value.clone())
            .ok_or_else(|| self.runtime_error(&format!("undefined variable '{name}'")))
    }

    fn assign(&mut self, name: &str, value: Value) -> Result<(), RuntimeError> {
        for scope in self.scopes.iter_mut().rev() {
            if let Some(binding) = scope.get_mut(name) {
                if !binding.mutable {
                    return Err(RuntimeError {
                        message: format!("cannot assign to immutable binding '{name}'"),
                    });
                }
                binding.value = value;
                return Ok(());
            }
        }
        self.error(&format!("undefined variable '{name}'"))
    }

    fn runtime_error(&self, message: &str) -> RuntimeError {
        RuntimeError {
            message: message.to_string(),
        }
    }

    fn error<T>(&self, message: &str) -> Result<T, RuntimeError> {
        Err(self.runtime_error(message))
    }
}

pub fn run(statements: &[Stmt]) -> Result<(), RuntimeError> {
    Interpreter::new().run(statements)
}

#[cfg(test)]
mod tests {
    use super::run;
    use crate::lexer::lex;
    use crate::parser::parse;

    fn execute(source: &str) -> Result<(), String> {
        let tokens = lex(source).map_err(|error| error.to_string())?;
        let statements = parse(&tokens).map_err(|error| error.to_string())?;
        run(&statements).map_err(|error| error.to_string())
    }

    #[test]
    fn runs_functions_and_control_flow() {
        let source = "fn add(a: i32, b: i32) -> i32:\n    return a + b\n\nfn main():\n    let mut total = add(2, 3)\n    while total < 8:\n        total += 1\n    if total == 8:\n        print(\"success\")\n\nmain()";
        assert!(execute(source).is_ok());
    }

    #[test]
    fn rejects_assignment_to_immutable_binding() {
        assert!(execute("let value = 1\nvalue = 2").is_err());
    }

    #[test]
    fn reports_undefined_names() {
        assert!(execute("print(missing)").is_err());
    }

    #[test]
    fn supports_string_ordering() {
        assert!(execute("print(\"alpha\" < \"beta\")").is_ok());
    }

    #[test]
    fn integer_division_truncates_toward_zero() {
        let mut interpreter = super::Interpreter::new();
        let expression = crate::ast::Expr::Binary {
            left: Box::new(crate::ast::Expr::Integer(5)),
            operator: crate::ast::BinaryOp::Divide,
            right: Box::new(crate::ast::Expr::Integer(2)),
        };
        assert_eq!(
            interpreter.evaluate(&expression).unwrap(),
            super::Value::Integer(2)
        );
    }

    #[test]
    fn reports_wrong_function_argument_count() {
        assert!(execute("fn one(value: i32):\n    print(value)\none()").is_err());
    }
}
