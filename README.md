# Orcin

**Orcin** is an experimental programming language and compiler written in **Rust**.

The project started as a bytecode-based virtual machine and has evolved into an **LLVM-based compiler** capable of generating native machine code.

Orcin is primarily a learning project focused on exploring compiler development, from parsing and AST construction to LLVM IR generation and native code execution.

---

## Current Features

- Arithmetic expressions
- Operator precedence
- Parenthesized expressions
- Comparison operations
- Integer and floating-point values
- Boolean values
- Variable declarations
- Variable usage in expressions
- Built-in `print` function
- LLVM IR generation
- Native object file generation
- Automatic linking and program execution
- CLI commands for project creation and execution

---

## Getting Started

### Creating a Project

Create a new project using:

```bash
orcin new my_project
```

This generates the following project structure:

```text
my_project/
├── build/
│   └── obj/
│       └── std.o
└── main.orn
```

- `main.orn`: The main source file.
- `build/obj/std.o`: The standard library object file.

### Writing a Program

Edit `main.orn`:

```text
let x = 2.2 + 2.4;
print(x);

let y = 4 == 9;
print(y);
```

### Running a Project

Navigate to the project directory and execute:

```bash
cd my_project
orcin run
```

Orcin automatically:
1. Compiles the source code.
2. Generates the native object file.
3. Links the generated object files with the standard library using GCC.
4. Produces the final executable.
5. Runs the program.

**Output:**

```text
4.60
False
```

The generated build directory looks like this:

```text
build/
├── obj/
│   ├── output.o
│   └── std.o
└── program
```

---

## Compilation Architecture

Orcin uses **LLVM** to generate native object files. **GCC** is used only for linking, combining the generated object files and runtime dependencies into the final executable.

> **Note:** GCC is not responsible for compiling Orcin source code or generating its machine code.

---

## Project Status

Orcin is currently in an **experimental and unstable** stage.

The compiler can generate native machine code and execute programs, but there are still unexpected behaviors, bugs, and limitations. The current implementation is not well-organized, and error handling is still missing or incomplete.

---

## What's Next?

The next development phase will focus on:
- Improving the overall project architecture and code organization.
- Implementing proper error handling.
- Fixing unexpected behaviors and existing bugs.
- Improving compiler reliability and stability.

---

## Motivation

Orcin is a hands-on journey into compiler development, LLVM, and low-level programming.

The goal is not just to build a programming language, but to understand how compilers work by building one step at a time.