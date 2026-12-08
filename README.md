This project is developed as a learning experience, with each component being implemented and explored step by step.

## Current Features

- Arithmetic expressions.
- Operator precedence.
- Parenthesized expressions.
- Comparison operations.
- Integer (`i32`) and Boolean values.

## Supported Value Types

```rust
pub enum Value {
    Int(i32),
    Float(f64),
    Bool(bool),
}
```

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

## Example

```text
Orcin > 1 + 2 * (1 - 2) == 2
Some(Bool(false))
```

> **Note:** Orcin is an ongoing educational project and is currently unstable. Its implementation and code structure may change frequently as development progresses and new concepts are explored.
