# NEXA

**Simple to write. Powerful to execute.**

NEXA is an experimental, statically typed programming language designed around Python-inspired readability, Rust-inspired safety, and native compilation.

> **Project status:** Early development (0.1 foundation). The language design and compiler are evolving. Native code generation, ownership checking, and a stable standard library are not implemented yet.

## Goals

- Readable, indentation-based syntax with minimal boilerplate.
- Static typing with type inference.
- Explicit, understandable error diagnostics.
- Memory safety through an ownership-and-borrowing model.
- Native executable output.
- Small, modular tools that are practical to develop on modest hardware.

## Example (proposed syntax)

```python
fn greet(name: String) -> String:
    return "Hello, {name}!"

fn main():
    let message = greet("Hidayat")
    print(message)
```

This is a design example, not yet executable NEXA code.

## Compiler implementation

| Component | Planned implementation |
|---|---|
| Frontend | Rust |
| Lexer, parser, AST | Rust |
| Type checking and ownership analysis | Rust |
| Intermediate representation | Rust |
| Initial code-generation backend | Cranelift |
| Optional future backend | LLVM |
| Small platform runtime / FFI | C where useful |
| Optional native integrations | C++ where justified |
| Developer tooling | Rust CLI first; Node.js tooling only when useful |

C, C++, and Rust are not mixed merely for appearance. Each component must have a clear boundary and measurable benefit. The first compiler will be Rust-first to keep the build and maintenance footprint manageable.

## Current development

The initial foundation provides a dependency-free Rust CLI, lexer, AST, and an initial parser:

```sh
cargo run -- --version
cargo run -- lex examples/hello.nexa
cargo test
```

Requires a Rust toolchain. The parser currently handles variable declarations, return statements, literals, names, grouping, unary operators, and arithmetic/comparison expressions. Function calls and indented function/control-flow blocks are not parsed yet.

## Repository layout

```text
nexa-lang/
├── docs/
│   └── LANGUAGE_SPEC.md
├── examples/
│   └── hello.nexa
├── src/
│   ├── lexer.rs
│   └── main.rs
├── .gitignore
├── Cargo.toml
└── README.md
```

## Roadmap

- [x] Project identity and initial language direction
- [x] Dependency-free lexer foundation
- [ ] Indentation-aware tokenization
- [x] Initial parser and AST (declarations, returns, arithmetic expressions)
- [ ] Semantic analysis and static type checker
- [ ] Interpreter for rapid language iteration
- [ ] Cranelift native backend
- [ ] Ownership and borrowing checks
- [ ] Standard library and package manager
- [ ] Formatter, diagnostics, and language server
- [ ] Optional LLVM backend after the first backend is stable

## Design principles

1. Correctness before performance claims.
2. Keep the compiler modular and testable.
3. Avoid unnecessary dependencies.
4. Measure compile time and runtime performance with reproducible benchmarks.
5. Never claim a feature is implemented until it has tests.

## License

License has not been selected yet. Until one is added, all rights are reserved by the repository owner.
