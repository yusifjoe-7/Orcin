# Orcin

Orcin is an experimental programming language and compiler written in Rust.

The project started as a bytecode-based virtual machine and is now transitioning into an LLVM-based compiler capable of generating **native machine code**.

Orcin is primarily a learning project focused on exploring compiler development, from parsing and AST construction to LLVM IR generation and native code execution.

## Current Features

- Arithmetic expressions.
- Operator precedence.
- Parenthesized expressions.
- Comparison operations.
- Integer and floating-point values.
- Boolean values.
- Variable declarations.
- Variable usage in expressions.
- Built-in `print` function.
- LLVM IR generation.
- Native machine code generation.

## Example

```rust
let x = 2.2 + 2.4;
print(x);

let y = 4 == 9;
print(y);
```

Output:

```text
4.60
False
```

## Compilation

Orcin currently generates native object files that can be linked using Clang.

```bash
clang io.o output.o -o program
./program
```

This produces a standalone native executable.

## Project Status

<escape>Orcin is currently in an experimental and unstable stage.</escape>

The compiler can generate native machine code and execute programs, but there are still many unexpected behaviors, bugs, and limitations.

The current implementation is not well-organized, and error handling is still missing or incomplete.

These are known areas for improvement, not the focus of the current development stage.

### What's Next?

The next development phase will focus on:

- Improving the overall project architecture and code organization.
- Implementing proper error handling.
- Fixing unexpected behaviors and existing bugs.
- Improving compiler reliability and stability.

## Motivation

Orcin is a hands-on journey into compiler development, LLVM, and low-level programming.

The goal is not just to build a programming language, but to understand how compilers work by building one step by step.