# NEXA Language Specification — Draft 0.3

This document records the current syntax and the implemented semantic/runtime subset. Features marked as future work must not be treated as implemented guarantees.

## 1. Design goals

NEXA uses readable, indentation-based syntax with static type checking and a small compiler implemented in Rust. Native compilation and ownership checking are long-term goals.

## 2. Source layout

- Source extension: `.nexa`
- Encoding: UTF-8
- Comments begin with `#`.
- Indentation uses spaces; tabs are rejected by the lexer.
- A block follows a header ending in `:` and an indented line.
- Blank and comment-only lines do not change indentation.

## 3. Bindings

```python
let count = 10
let mut total: i32 = 0
total = count
total += 1
total -= 1
```

`let` creates an immutable binding. `let mut` creates a mutable binding. Local types are inferred from initializers when annotations are omitted. The checker rejects duplicate declarations in one scope, unknown names, assignment to immutable bindings, and incompatible assigned values.

## 4. Functions

```python
fn add(a: i32, b: i32) -> i32:
    return a + b

fn greet(name: String):
    print("Hello, " + name)
```

Parameter types are required. Return annotations are optional; an omitted annotation currently means `Unit`. The checker validates function names, argument counts, argument types, and return expression types. Every function must be called explicitly; the runtime does not automatically invoke `main`.

## 5. Control flow

```python
if ready:
    start()
else:
    wait()

while count < 10:
    count += 1
```

The checker requires boolean conditions for `if` and `while`. Each indented block has its own local scope while assignments can update visible mutable outer bindings.

## 6. Expressions and operators

Supported expressions include integer and floating-point literals, strings, booleans, `none`, names, grouped expressions, calls, unary negation, boolean negation, arithmetic, equality, and comparisons.

Current operator typing:
- Integer arithmetic accepts integer operands.
- Floating-point `+`, `-`, `*`, and `/` accept floating-point operands; floating-point remainder is not supported.
- Integer division returns an integer and truncates toward zero.
- String addition concatenates two strings.
- Equality requires operands from the same broad type category.
- Ordering comparisons support matching integer, float, or string categories.
- Boolean negation requires a boolean.

Implicit numeric conversion is not implemented. Mixed integer/float arithmetic is rejected.

## 7. Type checker boundaries

The first checker recognizes `i8/i16/i32/i64` and `u8/u16/u32/u64` as one broad integer category, and `f32/f64` as one broad float category. It does not yet enforce width, signedness, literal ranges, implicit conversions, or that all control-flow paths return a value. These limitations will be addressed before the type system is considered stable.

## 8. Runtime

The initial tree-walk interpreter supports top-level functions, calls, local bindings, assignment, arithmetic, comparisons, `if` / `else`, `while`, return values, and built-in `print`. The `run` CLI command performs static checking before interpretation.

## 9. Initial type names

- `bool`
- `i8`, `i16`, `i32`, `i64`
- `u8`, `u16`, `u32`, `u64`
- `f32`, `f64`
- `String`
- `None`
- `Unit`

## 10. Compilation pipeline

1. Source loading and diagnostics.
2. Lexing.
3. Parsing and AST construction.
4. Name resolution and semantic analysis.
5. Type checking.
6. Intermediate representation (planned).
7. Optimization (planned).
8. Native code generation (Cranelift candidate).
9. Linking with the platform runtime.

## 11. Implementation boundaries

Rust owns the compiler frontend, semantic analysis, interpreter, and orchestration. C may be used for a small stable runtime or interoperability layer when useful. C++ and Node.js are not required by the current implementation.

## 12. Compatibility

NEXA 0.x may change syntax and semantics. A stable specification and compatibility policy must be published before 1.0.
