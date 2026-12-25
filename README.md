# NEXA

**Simple to write. Powerful to execute.**

NEXA is an experimental, statically typed programming language built around Python-inspired readability, indentation-based blocks, and a Rust implementation.

> **Project status:** Early development (0.3 semantic-checking milestone). NEXA has a lexer, parser, initial static type checker, and tree-walk interpreter. Native machine-code generation and ownership checking are not implemented.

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

main()
```

## Try NEXA

Requires a stable Rust toolchain.

```sh
cargo run -- --version
cargo run -- lex examples/hello.nexa
cargo run -- parse examples/control_flow.nexa
cargo run -- check examples/control_flow.nexa
cargo run -- run examples/control_flow.nexa
cargo test
```

- `lex` tokenizes a source file.
- `parse` prints the parsed abstract syntax tree.
- `check` validates names, mutability, expression types, function arguments, conditions, and return values.
- `run` performs the same static checks before executing the program with the tree-walk interpreter.

## Implemented language features

- Immutable and mutable local bindings: `let`, `let mut`.
- Optional variable type annotations and basic local type inference.
- Typed function parameters and optional return annotations.
- Function calls, including nested argument expressions.
- `if` / `else` and `while` blocks using indentation.
- Assignment, `+=`, and `-=`.
- Integer, float, string, boolean, and `none` literals.
- Unary negation and boolean negation.
- Integer and floating-point arithmetic, equality, and comparison operators. Integer division truncates toward zero; floating-point remainder is not supported.
- Built-in `print`.
- Static checks for undefined names, immutable assignment, incompatible types, invalid conditions, function argument count/types, and return types.
- Tree-walk execution of supported constructs.

## Current type-checking boundaries

The initial checker groups all signed and unsigned integer annotations into one integer category, and both float annotations into one float category. It does not yet validate numeric ranges, integer signedness, implicit conversions, complete return paths, or ownership/borrowing. These are deliberate next steps, not completed guarantees.

The interpreter is a development runtime, not a native compiler. Function declarations are registered at the top level; programs call `main()` explicitly.

## Compiler implementation

| Component | Implementation |
|---|---|
| Lexer, parser, AST | Rust |
| Static type checker | Rust |
| Initial interpreter | Rust |
| Future native backend | Cranelift candidate |
| Platform runtime / FFI | C only where useful |
| Other languages | Added only when there is a concrete benefit |

The compiler is Rust-first to keep the build footprint and maintenance costs manageable. LLVM, C++, and Node.js are not dependencies of the current compiler.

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
│   ├── interpreter.rs
│   ├── lexer.rs
│   ├── main.rs
│   ├── parser.rs
│   └── typecheck.rs
├── .github/workflows/ci.yml
├── Cargo.toml
└── README.md
```

## Roadmap

- [x] Project identity and language direction
- [x] Dependency-free lexer and indentation tokens
- [x] Initial AST and parser
- [x] Functions, calls, and control flow
- [x] Initial tree-walk interpreter
- [x] Initial static type checker
- [ ] Better numeric types, conversions, and return-path analysis
- [ ] Rich source diagnostics and name-resolution pass
- [ ] Standard library and input support
- [ ] Intermediate representation
- [ ] Cranelift native backend
- [ ] Ownership and borrowing checks
- [ ] Formatter, package manager, and language server

## Design principles

1. Correctness before performance claims.
2. Keep the compiler modular and testable.
3. Avoid unnecessary dependencies.
4. Measure performance with reproducible benchmarks.
5. Never claim a feature is implemented until it has tests.

## License

No license has been selected yet. Until one is added, all rights are reserved by the repository owner.
