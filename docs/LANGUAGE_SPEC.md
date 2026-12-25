# NEXA Language Specification — Draft 0.1

This document records the current design direction. It is a draft, not a promise that every listed feature is implemented.

## 1. Design goals

NEXA aims to combine:

- Python-like readability and indentation-based blocks.
- Static typing with local type inference.
- Rust-inspired ownership and borrowing for memory safety.
- Native compilation without requiring a managed runtime for ordinary programs.

Simplicity is a language-level goal; safety and performance must be enforced by compiler implementation rather than marketing claims.

## 2. Source files

- Extension: `.nexa`
- Source encoding: UTF-8
- Blocks: indentation-based (four spaces recommended)
- Comments: `# comment`

Tabs should be diagnosed or normalized consistently. The compiler must not silently accept ambiguous indentation.

## 3. Declarations

Proposed syntax:

```python
let count = 10
const LIMIT: i32 = 100
let title: String = "NEXA"
```

- `let` introduces an immutable binding by default.
- `let mut` introduces a mutable binding.
- `const` declares a compile-time constant.
- Type annotations are optional when the compiler can infer a type.

## 4. Functions

```python
fn add(a: i32, b: i32) -> i32:
    return a + b

fn greet(name: String):
    print("Hello, {name}!")
```

Function parameters are typed. Return type inference may be supported for local/private functions, but public API signatures should be explicit for stable diagnostics and tooling.

## 5. Control flow

```python
if ready:
    run()
else:
    wait()

while count < 10:
    count += 1
```

Blocks are defined by indentation, not braces.

## 6. Types

Initial built-in type candidates:

- `bool`
- `i8`, `i16`, `i32`, `i64`
- `u8`, `u16`, `u32`, `u64`
- `f32`, `f64`
- `String`
- `Unit`

The exact integer overflow behavior and numeric conversion rules must be specified before the type checker is considered stable.

## 7. Errors

The intended model distinguishes recoverable errors from programmer errors. A typed `Result<T, E>` and explicit propagation syntax may be introduced after generics and enums exist.

## 8. Memory model

The long-term goal is ownership and borrowing inspired by Rust:

- Values have clear ownership.
- References have checked lifetimes.
- Mutable aliases are restricted.
- Safe code cannot use freed memory or create data races.

The exact lifetime syntax and inference rules remain open design work. Do not claim Rust-equivalent safety until the complete rules and compiler checks exist.

## 9. Compilation pipeline

Planned pipeline:

1. UTF-8 source loading and diagnostics.
2. Lexing.
3. Indentation-aware parsing.
4. AST construction.
5. Name resolution and semantic analysis.
6. Type checking and ownership analysis.
7. Lowering to an intermediate representation.
8. Optimization.
9. Native code generation (Cranelift first; LLVM may be evaluated later).
10. Linking with the platform runtime.

## 10. Implementation boundaries

- Rust owns the compiler frontend and orchestration.
- Cranelift is the initial native code-generation candidate.
- C is reserved for small, stable runtime or interoperability components where needed.
- C++ is optional and should only be introduced for a concrete dependency or backend integration.
- Node.js is not required by the compiler; optional editor or ecosystem tooling may use it later.

## 11. Compatibility and stability

NEXA 0.x may change syntax and semantics. A stable language specification and compatibility policy must be published before 1.0.
