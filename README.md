# Orcin

Orcin is an educational compiler project written in Rust, currently transitioning from a bytecode-based virtual machine to an LLVM-based compiler.

The project focuses on exploring compiler development concepts, including parsing, abstract syntax trees (AST), LLVM IR generation, and eventually native machine code generation.

> **Note:** The project is currently in an early stage of LLVM integration. It can generate LLVM IR from an AST, but native machine code generation and execution are not implemented yet.

---

## Current Features

- Arithmetic expressions.
- Operator precedence.
- Parenthesized expressions.
- Comparison operations.
- Integer and floating-point values.
- Boolean values.
- LLVM IR generation from AST.

---

## Supported Value Types

```rust
pub enum Value {
    Int(i32),
    Float(f64),
    Bool(bool),
}
```

---

## Supported Operations

```rust
pub enum Operation {
    Plus,
    Minus,
    Slash,
    Star,
    LParen,
    RParen,
    Equal,
    DouEqual,
    NotEqual,
    LessEqual,
    MoreEqual,
    Less,
    More,
}
```

---

## Current Development

Orcin is transitioning to an LLVM-based compilation pipeline. The current implementation generates LLVM IR from the AST:

```rust
let result = compiler.compile(&AST);

dbg!(result);
```

*Native machine code generation is a planned next step.*

---

## Project Status

Orcin is an ongoing educational project. Its implementation and architecture are still evolving as new compiler concepts are explored.

The transition to LLVM does not mean the existing language features have been rewritten or removed. The main change so far is the compilation and execution approach, moving away from the previous bytecode VM architecture.