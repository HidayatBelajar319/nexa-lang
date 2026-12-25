use crate::ast::{BinaryOp, Expr, Stmt, UnaryOp};
use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Type {
    Int,
    Float,
    Bool,
    String,
    None,
    Unit,
}

impl Type {
    fn from_name(name: &str) -> Option<Self> {
        match name {
            "i8" | "i16" | "i32" | "i64" | "u8" | "u16" | "u32" | "u64" => {
                Some(Self::Int)
            }
            "f32" | "f64" => Some(Self::Float),
            "bool" => Some(Self::Bool),
            "String" => Some(Self::String),
            "None" => Some(Self::None),
            "Unit" => Some(Self::Unit),
            _ => None,
        }
    }
}

impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::Int => "integer",
            Self::Float => "float",
            Self::Bool => "bool",
            Self::String => "String",
            Self::None => "None",
            Self::Unit => "Unit",
        };
        write!(f, "{name}")
    }
}

#[derive(Debug, Clone, Copy)]
struct Binding {
    ty: Type,
    mutable: bool,
}

#[derive(Debug, Clone)]
struct Function {
    parameters: Vec<Type>,
    return_type: Type,
}

#[derive(Default)]
struct Checker {
    scopes: Vec<HashMap<String, Binding>>,
    functions: HashMap<String, Function>,
    expected_return: Option<Type>,
}

pub fn check(statements: &[Stmt]) -> Result<(), String> {
    Checker::new().check_program(statements)
}

impl Checker {
    fn new() -> Self {
        Self {
            scopes: vec![HashMap::new()],
            functions: HashMap::new(),
            expected_return: None,
        }
    }

    fn check_program(mut self, statements: &[Stmt]) -> Result<(), String> {
        self.collect_functions(statements)?;

        for statement in statements {
            if !matches!(statement, Stmt::Function { .. }) {
                self.check_statement(statement)?;
            }
        }

        for statement in statements {
            if let Stmt::Function {
                name,
                parameters,
                return_type,
                body,
            } = statement
            {
                let signature = self.functions.get(name).expect("function was collected").clone();
                let mut scope = HashMap::new();

                for (parameter, ty) in parameters.iter().zip(signature.parameters.iter()) {
                    if scope
                        .insert(
                            parameter.name.clone(),
                            Binding {
                                ty: *ty,
                                mutable: false,
                            },
                        )
                        .is_some()
                    {
                        return Err(format!(
                            "function '{name}' declares parameter '{}' more than once",
                            parameter.name
                        ));
                    }
                }

                self.scopes.push(scope);
                self.expected_return = Some(signature.return_type);
                let result = self.check_statements(body);
                self.scopes.pop();
                self.expected_return = None;
                result.map_err(|error| format!("in function '{name}': {error}"))?;

                if return_type.is_none() && signature.return_type != Type::Unit {
                    return Err(format!(
                        "function '{name}' has an invalid inferred return type"
                    ));
                }
            }
        }

        Ok(())
    }

    fn collect_functions(&mut self, statements: &[Stmt]) -> Result<(), String> {
        for statement in statements {
            if let Stmt::Function {
                name,
                parameters,
                return_type,
                ..
            } = statement
            {
                if self.functions.contains_key(name) {
                    return Err(format!("function '{name}' is already defined"));
                }

                let mut parameter_types = Vec::with_capacity(parameters.len());
                for parameter in parameters {
                    let ty = Type::from_name(&parameter.type_name).ok_or_else(|| {
                        format!(
                            "function '{name}' uses unknown type '{}' for parameter '{}'",
                            parameter.type_name, parameter.name
                        )
                    })?;
                    parameter_types.push(ty);
                }

                let result_type = match return_type {
                    Some(type_name) => Type::from_name(type_name).ok_or_else(|| {
                        format!("function '{name}' uses unknown return type '{type_name}'")
                    })?,
                    None => Type::Unit,
                };

                self.functions.insert(
                    name.clone(),
                    Function {
                        parameters: parameter_types,
                        return_type: result_type,
                    },
                );
            }
        }
        Ok(())
    }

    fn check_statements(&mut self, statements: &[Stmt]) -> Result<(), String> {
        for statement in statements {
            self.check_statement(statement)?;
        }
        Ok(())
    }

    fn check_statement(&mut self, statement: &Stmt) -> Result<(), String> {
        match statement {
            Stmt::Let {
                name,
                mutable,
                type_name,
                value,
            } => {
                let value_type = self.check_expression(value)?;
                let declared_type = match type_name {
                    Some(type_name) => Some(Type::from_name(type_name).ok_or_else(|| {
                        format!("variable '{name}' uses unknown type '{type_name}'")
                    })?),
                    None => None,
                };
                let ty = declared_type.unwrap_or(value_type);

                if let Some(declared) = declared_type {
                    Self::expect_type(declared, value_type, &format!("initializer of '{name}'"))?;
                }

                let scope = self.scopes.last_mut().expect("global scope always exists");
                if scope.contains_key(name) {
                    return Err(format!("'{name}' is already declared in this scope"));
                }
                scope.insert(
                    name.clone(),
                    Binding {
                        ty,
                        mutable: *mutable,
                    },
                );
                Ok(())
            }
            Stmt::Assign { name, value } => {
                let value_type = self.check_expression(value)?;
                let binding = self.lookup_binding(name)?;
                if !binding.mutable {
                    return Err(format!("cannot assign to immutable binding '{name}'"));
                }
                Self::expect_type(binding.ty, value_type, &format!("assignment to '{name}'"))
            }
            Stmt::Function { .. } => Ok(()),
            Stmt::If {
                condition,
                then_branch,
                else_branch,
            } => {
                let condition_type = self.check_expression(condition)?;
                Self::expect_type(Type::Bool, condition_type, "if condition")?;
                self.check_scoped(then_branch)?;
                if let Some(branch) = else_branch {
                    self.check_scoped(branch)?;
                }
                Ok(())
            }
            Stmt::While { condition, body } => {
                let condition_type = self.check_expression(condition)?;
                Self::expect_type(Type::Bool, condition_type, "while condition")?;
                self.check_scoped(body)
            }
            Stmt::Return(value) => {
                let expected = self
                    .expected_return
                    .ok_or_else(|| "'return' cannot be used outside a function".to_string())?;
                let actual = match value {
                    Some(expression) => self.check_expression(expression)?,
                    None => Type::Unit,
                };
                Self::expect_type(expected, actual, "return value")
            }
            Stmt::Expression(expression) => {
                self.check_expression(expression)?;
                Ok(())
            }
        }
    }

    fn check_scoped(&mut self, statements: &[Stmt]) -> Result<(), String> {
        self.scopes.push(HashMap::new());
        let result = self.check_statements(statements);
        self.scopes.pop();
        result
    }

    fn check_expression(&self, expression: &Expr) -> Result<Type, String> {
        match expression {
            Expr::Integer(_) => Ok(Type::Int),
            Expr::Float(_) => Ok(Type::Float),
            Expr::String(_) => Ok(Type::String),
            Expr::Boolean(_) => Ok(Type::Bool),
            Expr::None => Ok(Type::None),
            Expr::Name(name) => Ok(self.lookup_binding(name)?.ty),
            Expr::Grouping(expression) => self.check_expression(expression),
            Expr::Unary { operator, right } => {
                let operand = self.check_expression(right)?;
                match (operator, operand) {
                    (UnaryOp::Negate, Type::Int | Type::Float) => Ok(operand),
                    (UnaryOp::Not, Type::Bool) => Ok(Type::Bool),
                    (UnaryOp::Negate, _) => Err(format!(
                        "unary '-' requires a number, found {operand}"
                    )),
                    (UnaryOp::Not, _) => {
                        Err(format!("'!' requires bool, found {operand}"))
                    }
                }
            }
            Expr::Binary {
                left,
                operator,
                right,
            } => {
                let left_type = self.check_expression(left)?;
                let right_type = self.check_expression(right)?;
                self.check_binary(*operator, left_type, right_type)
            }
            Expr::Call { callee, arguments } => {
                let Expr::Name(name) = callee.as_ref() else {
                    return Err("only named functions can be called".into());
                };

                if name == "print" {
                    for argument in arguments {
                        self.check_expression(argument)?;
                    }
                    return Ok(Type::Unit);
                }

                let function = self
                    .functions
                    .get(name)
                    .ok_or_else(|| format!("undefined function '{name}'"))?;

                if arguments.len() != function.parameters.len() {
                    return Err(format!(
                        "function '{name}' expects {} argument(s), got {}",
                        function.parameters.len(),
                        arguments.len()
                    ));
                }

                for (index, (argument, expected)) in arguments
                    .iter()
                    .zip(function.parameters.iter())
                    .enumerate()
                {
                    let actual = self.check_expression(argument)?;
                    Self::expect_type(
                        *expected,
                        actual,
                        &format!("argument {} of '{name}'", index + 1),
                    )?;
                }

                Ok(function.return_type)
            }
        }
    }

    fn check_binary(
        &self,
        operator: BinaryOp,
        left: Type,
        right: Type,
    ) -> Result<Type, String> {
        use BinaryOp::*;

        match operator {
            Add if left == Type::String && right == Type::String => Ok(Type::String),
            Add | Subtract | Multiply | Divide
                if left == right && matches!(left, Type::Int | Type::Float) =>
            {
                Ok(left)
            }
            Remainder if left == Type::Int && right == Type::Int => Ok(Type::Int),
            Equal | NotEqual if left == right => Ok(Type::Bool),
            Less | LessEqual | Greater | GreaterEqual
                if left == right && matches!(left, Type::Int | Type::Float | Type::String) =>
            {
                Ok(Type::Bool)
            }
            _ => Err(format!(
                "operator '{operator:?}' cannot be applied to {left} and {right}"
            )),
        }
    }

    fn lookup_binding(&self, name: &str) -> Result<Binding, String> {
        self.scopes
            .iter()
            .rev()
            .find_map(|scope| scope.get(name).copied())
            .ok_or_else(|| format!("undefined variable '{name}'"))
    }

    fn expect_type(expected: Type, actual: Type, context: &str) -> Result<(), String> {
        if expected == actual {
            Ok(())
        } else {
            Err(format!(
                "{context} expects {expected}, found {actual}"
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::check;
    use crate::lexer::lex;
    use crate::parser::parse;

    fn check_source(source: &str) -> Result<(), String> {
        let tokens = lex(source).map_err(|error| error.to_string())?;
        let statements = parse(&tokens).map_err(|error| error.to_string())?;
        check(&statements)
    }

    #[test]
    fn accepts_valid_typed_function_and_control_flow() {
        let source = "fn add(a: i32, b: i32) -> i32:\n    return a + b\nfn main():\n    let mut total: i32 = add(2, 3)\n    while total < 8:\n        total += 1\n    if total == 8:\n        print(\"ok\")\nmain()";
        assert!(check_source(source).is_ok());
    }

    #[test]
    fn rejects_mismatched_variable_annotation() {
        assert!(check_source("let age: i32 = \"thirteen\"").is_err());
    }

    #[test]
    fn rejects_non_boolean_condition() {
        assert!(check_source("if 123:\n    print(1)").is_err());
    }

    #[test]
    fn rejects_unknown_variable() {
        assert!(check_source("print(not_declared)").is_err());
    }

    #[test]
    fn rejects_wrong_function_argument_type() {
        assert!(check_source(
            "fn greet(name: String):\n    print(name)\ngreet(99)"
        )
        .is_err());
    }

    #[test]
    fn rejects_wrong_return_type() {
        assert!(check_source(
            "fn count() -> i32:\n    return \"wrong\""
        )
        .is_err());
    }

    #[test]
    fn rejects_immutable_assignment() {
        assert!(check_source("let value = 1\nvalue = 2").is_err());
    }

    #[test]
    fn rejects_remainder_for_float_operands() {
        assert!(check_source("let value = 5.0 % 2.0").is_err());
    }

    #[test]
    fn reports_the_unknown_declared_type_name() {
        let error = check_source("let age: UnknownType = 10").unwrap_err();
        assert!(error.contains("variable 'age' uses unknown type 'UnknownType'"));
    }

    #[test]
    fn rejects_mixed_numeric_operands() {
        assert!(check_source("let value = 1 + 2.5").is_err());
    }
}
