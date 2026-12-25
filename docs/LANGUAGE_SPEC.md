# NEXA Language Specification — Draft 0.2

This document describes the current syntax direction. Parser support is identified separately from runtime and semantic support.

## 1. Design goals

NEXA combines Python-inspired readability and indentation-based blocks with static typing, local type inference, and a planned Rust-inspired ownership model. Native compilation is a long-term goal.

## 2. Source files and layout

- Extension: `.nexa`
- Encoding: UTF-8
- Comments: `# comment`
- Indentation: spaces; tabs are rejected by the lexer.
- A block begins after a header ending in `:` and an indented next line.
- Blank and comment-only lines do not change indentation.

## 3. Bindings and assignment

```python
let count = 10
let mut total: i32 = 0
total = count
total += 1
total -= 1
```

`let` creates an immutable binding by default. `let mut` marks a mutable binding. The parser recognizes assignments; enforcing mutability and resolving names belong to semantic analysis and are not implemented yet.

## 4. Functions and calls

```python
fn add(a: i32, b: i32) -> i32:
    return a + b

fn greet(name: String):
    print("Hello, " + name)

fn main():
    let answer = add(20, 22)
    greet("NEXA")
```

Function parameters require type annotations. Return annotations are optional in the current parser. Calls accept comma-separated expressions, including nested calls. Function signatures and calls are parsed into the AST; argument checking and execution are future work.

## 5. Control flow

```python
if ready:
    start()
else:
    wait()

while count < 10:
    count += 1
```

The parser supports `if`, optional `else`, and `while` with indentation-based bodies. Conditions are parsed as expressions. Boolean-condition validation and loop execution are not implemented.

## 6. Expressions

Supported expression forms:
- Integer and floating-point literals.
- String, boolean, and `none` literals.
- Names and grouped expressions.
- Function calls.
- Unary negation and logical negation (`-`, `!`).
- Multiplication, division, remainder, addition, and subtraction.
- Equality and comparison operators.

Precedence, from high to low: call; unary; multiplication/division/remainder; addition/subtraction; comparisons; equality.

## 7. Execution status\n\nThe initial tree-walk interpreter supports top-level function declarations, calls, local bindings, assignment, arithmetic, comparisons, `if` / `else`, `while`, return values, and the built-in `print`. Functions are invoked explicitly; the compiler does not automatically call `main`. Type annotations are currently syntax metadata and are not yet checked against runtime values. Nested function declarations, break/continue, closures, and a standard library are not implemented.\n\n## 8. Initial type candidates

- `bool`
- `i8`, `i16`, `i32`, `i64`
- `u8`, `u16`, `u32`, `u64`
- `f32`, `f64`
- `String`
- `Unit`

The exact overflow, conversion, inference, and generic rules must be specified before the type checker is stable.

## 9. Errors and safety

The compiler should provide source-positioned diagnostics. A typed `Result<T, E>` and propagation syntax may be introduced after generics and enums exist.

The long-term memory-safety goal includes ownership, checked references, and restrictions on mutable aliasing. Do not claim Rust-equivalent safety until complete rules and compiler checks exist.

## 10. Compilation pipeline

1. Source loading and diagnostics.
2. Lexing.
3. Indentation-aware parsing.
4. AST construction.
5. Name resolution and semantic analysis.
6. Type checking and ownership analysis.
7. Lowering to an intermediate representation.
8. Optimization.
9. Native code generation (Cranelift candidate first).
10. Linking with the platform runtime.

## 11. Implementation boundaries

Rust owns the compiler frontend and orchestration. C is reserved for small, stable runtime or interoperability components where useful. C++ is optional and requires a concrete justification. Node.js is not required by the compiler.

## 12. Compatibility

NEXA 0.x may change syntax and semantics. A stable specification and compatibility policy must be published before 1.0.
