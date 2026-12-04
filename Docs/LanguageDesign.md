
# Language Design

**Version:** 0.1 — Initial Design  
**Status:** Early Development

---

## 1. Design Philosophy

The language aims to be a general-purpose programming language with a balanced approach to performance, simplicity, readability, and developer productivity.

Core principles:

- Readability over unnecessary conciseness.
- Explicit behavior over hidden magic.
- Simple and consistent syntax.
- Minimal unnecessary complexity.
- Clear and predictable code.

---

## 2. Naming Conventions

| Element | Convention | Example |
|---|---|---|
| Variables | snake_case | `user_name` |
| Functions | snake_case | `calculate_total` |
| Types | PascalCase | `UserAccount` |
| Classes | PascalCase | `HttpClient` |
| Structs | PascalCase | `UserData` |
| Enums | PascalCase | `ConnectionState` |
| Enum Variants | PascalCase | `Connected` |
| Constants | SCREAMING_SNAKE_CASE | `MAX_CONNECTIONS` |
| Modules | snake_case | `network_client` |

---

## 3. Functions

Functions are declared using the `fun` keyword.

```rust
fun calculate_total(x: Int, y: Int) -> Int {
    return x + y;
}
```

**Decisions:**

- Function declaration keyword: `fun`.
- Function names use `snake_case`.
- Parameters use `name: Type` syntax.
- Return types are declared using `->`.
- Explicit `return` is required.
- Implicit returns are not supported.
- Function bodies use `{}`.

---

## 4. Variables

Variables are declared using `let`.

The language supports both explicit type annotations and automatic type inference.

### Explicit Typing

```rust
let username: String = "Joe";
let age: Int = 17;
let score: Float = 95.5;
```

### Automatic Type Inference

```rust
let username = "Joe";
let age = 17;
let score = 95.5;
```

**Decisions:**

- Variable declaration keyword: `let`.
- Variable names use `snake_case`.
- Type annotations use `name: Type`.
- Type inference is supported.
- Variables are mutable by default.
- No `mut` keyword is required.
- Immutability may be considered in future versions.

---

## 5. Data Structures and OOP

The language will support:

- `struct`
- `class`

Both will support fields and methods.

### Struct

```rust
struct Rectangle {
    width: Float,
    height: Float
}
```

### Class

```go
class User {
    id: Int,
    username: String

    fun display_name() -> String {
        return username;
    }
}
```

### Initial Design Distinction

| Feature | Struct | Class |
|---|---|---|
| Memory allocation | Stack-oriented | Heap |
| Fields | Yes | Yes |
| Methods | Yes | Yes |

The exact memory allocation, copying, and object semantics still need to be specified.

---

## 6. Control Flow

### If / Else

Rust-style syntax:

```rust
if age >= 18 {
    print("Adult");
} else {
    print("Minor");
}
```

**Decisions:**

- Use `{}` for blocks.
- No parentheses around conditions.
- Support `if`, `else`, and `else if`.

### For Loop

Traditional indexed iteration:

```rust
for i in range(0, 10) {
    print(i);
}
```

**Decisions:**

- Use `for`.
- Use `in range(start, end)` syntax.
- The loop variable represents a numeric value or index.

### Foreach Loop

Collection iteration:

```rust
foreach user in users {
    print(user.username);
}
```

**Decisions:**

- `foreach` is a single keyword.
- It is separate from the traditional `for` loop.
- The iteration variable represents the actual collection value, not its index.

The exact behavior of `range()` and collection iteration remains subject to specification.

---

## 7. Methods

Methods will be declared directly inside their respective classes or structs.

An `impl` block is not currently part of the design.

**Example:**

```rust
struct Rectangle {
    width: Float,
    height: Float

    fun area() -> Float {
        return width * height;
    }
}
```

---

## 8. Error Handling

**Status:** Undecided

No error-handling model has been selected yet.

Design goals:

- Readability.
- Explicit error behavior.
- Minimal repetitive code.
- Clear distinction between recoverable and unrecoverable errors.

A dedicated design discussion is required.

---

## 9. Currently Undecided Features

The following topics require future design decisions:

- Type System.
- Type Inference Details.
- Generics.
- Interfaces / Traits.
- Inheritance.
- Constructors.
- Access Modifiers.
- Function Overloading.
- Pattern Matching.
- Enums.
- Modules and Imports.
- Memory Management.
- Reference and Object Semantics.
- Garbage Collection.
- Error Handling.
- Concurrency.
- Standard Library.

---

## 10. Design Status

| Component | Status |
|---|---|
| Design Philosophy | Initial decisions made |
| Naming Conventions | Decided |
| Function Declaration (`fun`) | Decided |
| Variable Declaration (`let`) | Decided |
| Explicit Typing | Decided |
| Automatic Type Inference | Decided |
| Mutability | Decided |
| Struct / Class | Initial design decided |
| If / Else | Decided |
| For Loop | Initial design decided |
| Foreach Loop | Initial design decided |
| Methods | Initial design decided |
| Error Handling | Undecided |
| Type System | Undecided |
| Memory Management | Undecided |

---

**Document Status:** Initial language design. This is not yet a finalized language specification. Decisions may evolve as the compiler, runtime, and language semantics develop.
