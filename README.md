# NEXA

**Simple to write. Powerful to execute.**

NEXA is an experimental, statically typed programming language designed around Python-inspired readability, Rust-inspired safety, and native compilation.

> **Project status:** Early development (0.2 parser milestone). The compiler can tokenize and parse core declarations, expressions, functions, calls, and indentation-based control flow. It does not yet execute NEXA programs or generate native binaries.

## Goals

- Readable, indentation-based syntax with minimal boilerplate.
- Static typing with local type inference.
- Explicit, understandable error diagnostics.
- Memory safety through an ownership-and-borrowing model.
- Native executable output.
- Small, modular tools practical to develop on modest hardware.

## Language example

```python
fn add(a: i32, b: i32) -> i32:
    return a + b

fn main():
    let mut total: i32 = add(2, 3)

    if total > 4:
        print("greater than four")
    else:
        print("four or less")

    while total < 8:
        total += 1

    print(total)
```

The lexer and parser support this syntax. The interpreter/runtime is still under development, so the example is not executable yet.

## Compiler implementation

| Component | Implementation |
|---|---|
| Frontend | Rust |
| Lexer, parser, AST | Rust |
| Type checking and ownership analysis | Planned in Rust |
| Interpreter | Planned in Rust |
| Initial code-generation backend | Cranelift (planned) |
| Optional future backend | LLVM (evaluated later) |
| Small platform runtime / FFI | C where useful |
| Optional native integrations | C++ where justified |
| Developer tooling | Rust CLI first; Node.js only when useful |

The first compiler is Rust-first to keep build and maintenance costs manageable. C and C++ will only be introduced for concrete technical reasons.

## Current development

Requires a Rust toolchain.

```sh
cargo run -- --version
cargo run -- lex examples/hello.nexa
cargo run -- parse examples/control_flow.nexa
cargo test
```

The parser currently supports:
- Immutable and mutable variable declarations with optional type annotations.
- Return statements and expression statements.
- Integer, float, string, boolean, and none literals.
- Unary, arithmetic, comparison, and equality expressions.
- Typed function parameters and optional return annotations.
- Function calls and nested argument expressions.
- Indentation-based `if` / `else` and `while` blocks.
- Variable assignment, `+=`, and `-=`.

The tree-walk interpreter can execute top-level functions, function calls, local variables, assignment, arithmetic, comparisons, `if` / `else`, `while`, `return`, and the built-in `print`. Type annotations are parsed but not yet statically enforced. Ownership checking and native code generation are not implemented.

## Repository layout

```text
nexa-lang/
├── docs/
│   └── LANGUAGE_SPEC.md
├── examples/
│   ├── hello.nexa
│   └── control_flow.nexa
├── src/
│   ├── ast.rs
│   ├── lexer.rs
│   ├── main.rs
│   └── parser.rs
├── .github/workflows/ci.yml
├── Cargo.toml
└── README.md
```

## Roadmap

- [x] Project identity and initial language direction
- [x] Dependency-free lexer foundation
- [x] Indentation-aware tokenization
- [x] Initial parser and AST
- [x] Function declarations and typed parameters
- [x] Function calls and nested argument expressions
- [x] Indentation-based `if` / `else` and `while`
- [x] Basic variable assignment and compound assignment
- [ ] Name resolution and semantic diagnostics
- [ ] Static type checker and inference
- [x] Initial tree-walk interpreter for rapid language iteration
- [ ] Cranelift native backend
- [ ] Ownership and borrowing checks
- [ ] Standard library and package manager
- [ ] Formatter, diagnostics, and language server

## Design principles

1. Correctness before performance claims.
2. Keep the compiler modular and testable.
3. Avoid unnecessary dependencies.
4. Measure compile time and runtime performance with reproducible benchmarks.
5. Never claim a feature is implemented until it has tests.

## License

License has not been selected yet. Until one is added, all rights are reserved by the repository owner.
