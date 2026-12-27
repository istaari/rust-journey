# Rust Guide

A concise, beginner-friendly reference for core Rust concepts, mental models, and practical patterns used in this repository.

## Contents

1. [Mental Model: Ownership, Move, Copy, and Borrowing](#1-mental-model-ownership-move-copy-and-borrowing)
2. [Variables, Types, Strings, and Slices](#2-variables-types-strings-and-slices)
3. [Structs, Enums, and Pattern Matching](#3-structs-enums-and-pattern-matching)
4. [Error Handling (`Option`, `Result`, and `?`)](#4-error-handling-option-result-and-)
5. [Traits and Generics](#5-traits-and-generics)
6. [Lifetimes](#6-lifetimes)
7. [Closures and Iterators](#7-closures-and-iterators)
8. [Smart Pointers and Interior Mutability](#8-smart-pointers-and-interior-mutability)
9. [Concurrency and Parallelism](#9-concurrency-and-parallelism)
10. [Async Rust (`async`/`await` and Tokio)](#10-async-rust-asyncawait-and-tokio)
11. [Macros](#11-macros)
12. [Modules, Crates, Workspaces, and Testing](#12-modules-crates-workspaces-and-testing)
13. [Controlled `unsafe` Rust](#13-controlled-unsafe-rust)
14. [Quick Reference Cheat Sheet](#14-quick-reference-cheat-sheet)

---

## 1. Mental Model: Ownership, Move, Copy, and Borrowing

_What is its type? Who owns it? Is this operation borrowing, moving, or copying it?_

Rust manages memory without a garbage collector by tracking **one owner** for every value. When the owner goes out of scope, Rust automatically frees its memory (`Drop`).

- **Move**: Assigning a heap-backed value (like `String` or `Vec<T>`) transfers ownership to the new variable. The old variable becomes invalid.
- **Copy**: Small fixed-size stack values (like `i32`, `bool`, `char`, and `&T`) duplicate cheaply on assignment; both variables remain usable.
- **Clone**: Calling `.clone()` explicitly makes an independent deep copy of heap data.
- **Borrow (`&T` / `&mut T`)**: Lets another variable read or modify a value without taking ownership. At any moment, you can have **either** many shared readers (`&T`) **or** one exclusive writer (`&mut T`), never both.

![Ownership, move, borrow, and copy](assets/ownership-borrowing.svg)

```rust
fn main() {
    let name = String::from("Alice"); // `name` owns the heap String

    let borrowed = &name;             // Shared borrow (&String); `name` still owns it
    println!("{borrowed}");
    println!("{name}");               // Still valid

    let new_owner = name;             // Ownership MOVES to `new_owner`
    println!("{new_owner}");
    // println!("{name}");            // Compile error: `name` was moved

    let copy = new_owner.clone();     // Explicit deep copy on the heap
    println!("{new_owner}, {copy}");  // Both own separate Strings

    let age: i32 = 25;
    let copied_age = age;             // i32 implements Copy; stack value is copied
    println!("{age}, {copied_age}");  // Both remain valid
}
```

| Expression | Type | Operation | Who owns it afterward |
|---|---|---|---|
| `let r = &name;` | `&String` | Shared borrow | `name` |
| `let r = &mut name;` | `&mut String` | Mutable borrow (exclusive) | `name` |
| `let b = name;` | `String` | Move | `b` (`name` invalid) |
| `let b = name.clone();` | `String` | Explicit deep clone | Both own separate data |
| `let y = age;` | `i32` | Copy | Both own independent integers |

---

## 2. Variables, Types, Strings, and Slices

_Variables are immutable by default (`let`); add `mut` only when a value needs to change._

- **Scalar & compound types**: `i32`, `u64`, `f64`, `bool`, `char`, `usize` (pointer-sized index), tuples `(u16, &str)`, fixed arrays `[u8; 4]`, and growable vectors `Vec<T>`.
- **Shadowing**: Re-declaring `let x = ...;` creates a new variable (even with a different type) without needing `mut`.

### `String` vs `&str` vs `Cow<'a, str>`

- **`String`**: Owned, growable UTF-8 text on the heap. Use when a struct owns its text or you build/modify text.
- **`&str`**: Borrowed view (slice) into UTF-8 text stored elsewhere (string literal, `String`, or byte buffer). Prefer `&str` for read-only function parameters.
- **`&[T]`**: Borrowed slice into any contiguous sequence (`Vec<T>` or `[T; N]`).
- **`Cow<'a, str>`** (*Clone on Write*): Holds either a borrowed `&'a str` or an owned `String`—great for zero-copy parsers that only allocate when normalization is needed.

```rust
use std::borrow::Cow;

fn print_route(path: &str) {          // Accepts &String, &str, or string literals
    println!("Route: {path}");
}

fn normalize_header(raw: &str) -> Cow<'_, str> {
    if raw.contains('\t') {
        Cow::Owned(raw.replace('\t', " ")) // Allocate only when needed
    } else {
        Cow::Borrowed(raw)                 // Zero-copy fast path
    }
}

fn main() {
    let mut port: u16 = 8080;
    port += 1;

    let host = String::from("127.0.0.1");
    print_route(&host);               // &String derefs to &str automatically
    print_route("/health");

    let clean = normalize_header("application/json");
    println!("{clean}, port {port}");
}
```

---

## 3. Structs, Enums, and Pattern Matching

_Use structs to group related fields, enums to model mutually exclusive states, and `match` so the compiler checks every case._

Rust has no `null`. Instead, enums carry typed data inside each variant, and `match` forces you to handle every possibility.

- **`&self`**: Reads the struct without taking ownership.
- **`&mut self`**: Modifies the struct in place.
- **`self`**: Consumes the struct (useful for builder methods or conversions).

```rust
enum RequestState {
    Pending,
    Routed { upstream: String },
    Failed(u16),
}

struct ServerConfig {
    port: u16,
    max_conns: usize,
}

impl ServerConfig {
    fn new(port: u16) -> Self {
        Self { port, max_conns: 128 }
    }

    fn describe(&self) -> String {
        format!("0.0.0.0:{} (max {})", self.port, self.max_conns)
    }
}

fn log_state(state: &RequestState) {
    match state {
        RequestState::Pending => println!("Waiting..."),
        RequestState::Routed { upstream } => println!("Sent to {upstream}"),
        RequestState::Failed(code) => println!("Error status: {code}"),
    }

    // Use `if let` when you only care about one variant
    if let RequestState::Failed(code) = state {
        eprintln!("Alert: failed with {code}");
    }
}

fn main() {
    let cfg = ServerConfig::new(8080);
    println!("{}", cfg.describe());
    log_state(&RequestState::Routed {
        upstream: String::from("127.0.0.1:9001"),
    });
}
```

---

## 4. Error Handling (`Option`, `Result`, and `?`)

_Return `Option<T>` when absence is normal, `Result<T, E>` when an operation can fail, and reserve `panic!` for unrecoverable bugs._

The `?` operator is shorthand for matching a `Result` (or `Option`): on `Ok(val)` it unwraps `val`; on `Err(e)` it converts `e` via `From` and returns early from the current function.

![How the ? operator works](assets/option-result-flow.svg)

```rust
use std::num::ParseIntError;

fn parse_port(input: &str) -> Result<u16, ParseIntError> {
    let port: u16 = input.trim().parse()?; // Returns Err early if parse fails
    Ok(port)
}

fn find_header<'a>(headers: &[(&'a str, &'a str)], name: &str) -> Option<&'a str> {
    for (k, v) in headers {
        if k.eq_ignore_ascii_case(name) {
            return Some(v);
        }
    }
    None
}

fn main() {
    match parse_port("8080") {
        Ok(port) => println!("Listening on {port}"),
        Err(err) => eprintln!("Bad port: {err}"),
    }

    let hdrs = [("Host", "localhost")];
    let host = find_header(&hdrs, "host").unwrap_or("unknown");
    println!("Host: {host}");
}
```

- **Libraries**: Define typed error enums with `thiserror` (`#[derive(Debug, Error)]`) so callers can match specific failure cases.
- **Binaries / apps**: Use `anyhow::Result<T>` for ergonomic context-rich propagation without boilerplate.

---

## 5. Traits and Generics

_A `trait` defines shared behavior (like an interface); generics let one function or struct work across any type that satisfies those bounds._

Common standard-library traits you will implement or `#[derive(...)]` constantly:
- `Debug` (`{:?}` formatting), `Clone` (`.clone()`), `Copy`, `PartialEq` / `Eq`, `Default`.
- `Display` (`{}` user-facing formatting), `From<T>` / `TryFrom<T>` (infallible and fallible conversions).

### Static Dispatch vs Dynamic Dispatch

- **Static dispatch (`<T: Display>` or `impl Display`)**: The compiler generates specialized code for each concrete type (*monomorphization*). Fastest; default choice.
- **Dynamic dispatch (`&dyn Display` or `Box<dyn Display>`)**: Uses a fat pointer (`data_ptr` + `vtable_ptr`) at runtime. Use when storing mixed concrete types in one collection (e.g., `Vec<Box<dyn Middleware>>`).

![Static dispatch vs dynamic dispatch](assets/dispatch-comparison.svg)

```rust
use std::fmt::Display;

trait Summarize {
    fn summary(&self) -> String;
}

struct Metric {
    name: String,
    count: u64,
}

impl Summarize for Metric {
    fn summary(&self) -> String {
        format!("{}: {}", self.name, self.count)
    }
}

// Static dispatch: specialized at compile time
fn print_summary<T: Summarize>(item: &T) {
    println!("{}", item.summary());
}

// Dynamic dispatch: single function for any Summarize trait object
fn print_any(items: &[&dyn Summarize]) {
    for item in items {
        println!("{}", item.summary());
    }
}

fn show_display(val: impl Display) {
    println!("{val}");
}

fn main() {
    let m = Metric { name: String::from("requests"), count: 42 };
    print_summary(&m);
    print_any(&[&m]);
    show_display(200);
}
```

---

## 6. Lifetimes

_A lifetime (`'a`) does not change how long a value lives; it describes how references relate so the compiler can prove none ever dangles._

In most functions, Rust infers lifetimes automatically (**lifetime elision**). You write `'a` explicitly when:
1. A function returns a reference that could come from more than one input reference.
2. A struct holds a reference (for example, a zero-copy `Request<'a>` borrowing from an input byte buffer).

![Lifetimes: preventing dangling references](assets/lifetimes.svg)

```rust
// The returned &str lives at least as long as the shorter of `a` and `b`
fn first_non_empty<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.is_empty() { b } else { a }
}

// Zero-copy struct borrowing directly from the raw TCP buffer
struct RequestLine<'a> {
    method: &'a str,
    target: &'a str,
}

// `'static` means data is valid for the entire program (e.g., string literals)
const HEALTH_PATH: &'static str = "/health";

fn main() {
    let raw = String::from("GET /health");
    let parts: Vec<&str> = raw.split(' ').collect();
    let line = RequestLine {
        method: parts[0],
        target: parts[1],
    };
    println!("{} {}", line.method, first_non_empty(line.target, HEALTH_PATH));
}
```

---

## 7. Closures and Iterators

_Closures are anonymous functions that capture variables from their scope; iterators are lazy pipelines that compile down to tight loops._

- **Closure traits**:
  - `Fn`: borrows captured values immutably (can be called many times).
  - `FnMut`: borrows captured values mutably.
  - `FnOnce`: consumes captured values (can only be called once).
- **`move` closures**: Force the closure to take ownership of captured variables (required when spawning threads).

```rust
fn main() {
    let min_status = 400;
    let statuses = vec![200, 404, 502, 200];

    // Lazy iterator chain: borrows `statuses`, filters, maps, then collects
    let errors: Vec<String> = statuses
        .iter()
        .filter(|&&code| code >= min_status) // Closure captures `min_status`
        .map(|code| format!("ERR {code}"))
        .collect();

    println!("{errors:?}"); // ["ERR 404", "ERR 502"]
}
```

- **Three ways to iterate**: `.iter()` borrows `&T`, `.iter_mut()` borrows `&mut T`, and `.into_iter()` moves `T` out of the collection.

---

## 8. Smart Pointers and Interior Mutability

_Smart pointers own heap data or allow multiple owners; interior mutability lets you mutate safely behind `&T` when the borrow checker cannot verify it statically._

![Choosing a smart pointer](assets/smart-pointers.svg)

| Type | Ownership | Thread-safe? | Mutability | Typical use |
|---|---|---|---|---|
| `Box<T>` | Single owner | Yes (`Send` if `T: Send`) | Normal (`&mut`) | Heap allocation, recursive types, `Box<dyn Trait>` |
| `Rc<T>` | Shared (ref count) | No (1 thread) | Read-only | Shared graphs/trees on one thread |
| `RefCell<T>` | Single owner | No (1 thread) | Checked at runtime | Paired as `Rc<RefCell<T>>` |
| `Arc<T>` | Shared (atomic) | Yes | Read-only | Read-only config shared across threads |
| `Mutex<T>` / `RwLock<T>` | Single / shared | Yes | Locked at runtime | Paired as `Arc<Mutex<T>>` or `Arc<RwLock<T>>` |

```rust
use std::sync::{Arc, Mutex};

fn main() {
    let boxed = Box::new(42);                  // Single owner on the heap
    let counter = Arc::new(Mutex::new(0_u64)); // Shared mutable state across threads

    {
        let mut guard = counter.lock().expect("lock");
        *guard += *boxed;
    } // Lock is automatically released when `guard` drops

    println!("Count: {}", *counter.lock().expect("lock"));
}
```

---

## 9. Concurrency and Parallelism

_Rust prevents data races at compile time using two marker traits: `Send` (safe to transfer to another thread) and `Sync` (safe to share `&T` across threads)._

Three core concurrency tools in `std`:
1. **`std::thread::spawn`**: Runs a `move` closure on a new OS thread; call `.join()` to wait for it.
2. **`std::sync::mpsc`**: Multi-producer, single-consumer channel for sending jobs or messages between threads.
3. **Atomics (`AtomicU64`) & Locks (`Arc<Mutex<T>>`, `Arc<RwLock<T>>`)**: Safe shared state without data races.

```rust
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, mpsc};
use std::thread;

fn main() {
    let total = Arc::new(AtomicU64::new(0));
    let (tx, rx) = mpsc::channel();

    let total_worker = Arc::clone(&total);
    let handle = thread::spawn(move || {
        while let Ok(val) = rx.recv() {
            total_worker.fetch_add(val, Ordering::Relaxed);
        }
    });

    tx.send(10).expect("send");
    tx.send(32).expect("send");
    drop(tx); // Closing all senders ends `rx.recv()` loop cleanly

    handle.join().expect("join");
    println!("Total: {}", total.load(Ordering::SeqCst));
}
```

---

## 10. Async Rust (`async`/`await` and Tokio)

_An `async fn` returns a lazy `Future` that does nothing until `.await`ed on a runtime like Tokio._

OS threads are great for CPU work, but each thread reserves stack memory and blocks while waiting on network sockets. Async tasks yield at `.await` so a handful of worker threads can serve thousands of concurrent connections.

![OS threads vs async Tokio runtime](assets/sync-vs-async.svg)

```rust
use tokio::time::{Duration, sleep};

async fn fetch_upstream(id: u32) -> String {
    sleep(Duration::from_millis(20)).await; // Yields control while waiting
    format!("ok from upstream {id}")
}

#[tokio::main]
async fn main() {
    // Run two async tasks concurrently
    let task1 = tokio::spawn(fetch_upstream(1));
    let task2 = tokio::spawn(fetch_upstream(2));

    let (r1, r2) = tokio::join!(task1, task2);
    println!("{} | {}", r1.expect("join1"), r2.expect("join2"));
}
```

> **Rule of thumb:** Never call blocking I/O (`std::thread::sleep`, `std::fs` heavy reads) directly inside an `async` task—use `tokio::fs` or `tokio::task::spawn_blocking`.

---

## 11. Macros

_A macro processes Rust syntax at compile time and generates normal Rust code before type checking runs._

| Kind | Receives | Called with | Example |
|---|---|---|---|
| **Function** | Typed runtime values | `name(...)` | `parse_port("8080")` |
| **Macro** | Compile-time syntax / tokens | `name!(...)` or `#[...]` | `println!(...)`, `#[derive(Debug)]` |

![How macros work at compile time](assets/macro-pipeline.svg)

### Declarative Macro (`macro_rules!`)

Matches syntax patterns and expands them into Rust code.

```rust
macro_rules! say_hello {
    // `$name:expr` captures any Rust expression as `$name`
    ($name:expr) => {
        println!("Hello, {}!", $name);
    };
}

fn main() {
    say_hello!("Alice");              // Expands to: println!("Hello, {}!", "Alice");
    say_hello!(String::from("Bob"));  // Works with any expression
}
```

### Procedural Macros (4 Macro Types Total)

Procedural macros run Rust code at compile time to transform `TokenStream`s (usually in a `proc-macro = true` crate using `syn` and `quote`):

1. **Declarative (`macro_rules!`)**: Pattern-matching code generation (above).
2. **Derive (`#[derive(Debug, Clone)]`)**: Generates trait implementations for a struct or enum.
3. **Attribute (`#[tokio::main]`)**: Transforms the annotated function or item (e.g., sets up the Tokio runtime).
4. **Function-like (`serde_json::json!({ ... })`)**: Parses custom syntax inside `!(...)` into Rust code.

---

## 12. Modules, Crates, Workspaces, and Testing

_A **crate** is a compilation unit (library or binary), a **package** has a `Cargo.toml`, and a **workspace** coordinates multiple packages together._

- **Visibility**: Everything inside a module is private by default. Use `pub` for public items and `pub(crate)` for crate-internal sharing.
- **Testing**:
  - **Unit tests**: `#[cfg(test)] mod tests` inside the same file (can test private helpers).
  - **Integration tests**: Files under `tests/` (test only the public API).
  - **Doc tests**: Code blocks in `///` doc comments run during `cargo test`.
  - **`#[ignore]`**: Skips a test by default; run with `cargo test -- --ignored`.
- **Quality tools**: `cargo fmt` (formatting) and `cargo clippy --all-targets -- -D warnings` (linting).

```rust
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::add;

    #[test]
    fn adds_numbers() {
        assert_eq!(add(2, 3), 5);
    }
}
```

---

## 13. Controlled `unsafe` Rust

_`unsafe` does not turn off the borrow checker; it only unlocks 5 extra low-level capabilities whose safety invariants you must uphold manually._

The 5 operations allowed inside `unsafe { ... }`:
1. Dereferencing a raw pointer (`*const T` / `*mut T`).
2. Calling an `unsafe fn` or C FFI function (like `libc::mmap`).
3. Accessing or modifying a `mutable static`.
4. Implementing an `unsafe trait` (such as `Send` or `Sync`).
5. Accessing fields of a `union`.

**Best practice:** Keep `unsafe` isolated in a small module, wrap it in a safe public API, document every block with a `// SAFETY: ...` comment, and test with `cargo +nightly miri test` to catch undefined behavior.

```rust
/// Returns the first byte of `ptr` if non-null.
///
/// # Safety
/// `ptr` must be null or point to a valid, initialized `u8`.
unsafe fn read_optional_byte(ptr: *const u8) -> Option<u8> {
    if ptr.is_null() {
        None
    } else {
        // SAFETY: Caller guarantees `ptr` is non-null and points to initialized `u8`.
        Some(unsafe { *ptr })
    }
}
```

---

## 14. Quick Reference Cheat Sheet

| When you need to... | Use |
|---|---|
| Read text without copying | `&str` (or `Cow<'a, str>` if sometimes modified) |
| Own and grow text | `String` |
| Represent optional absence | `Option<T>` |
| Return a recoverable error | `Result<T, E>` + `?` |
| Define a library error enum | `#[derive(thiserror::Error)]` |
| Handle errors in a binary | `anyhow::Result<T>` |
| Share behavior across types | `trait` + `<T: Trait>` (or `dyn Trait` for mixed collections) |
| Store a value on the heap | `Box<T>` |
| Share read-only data across threads | `Arc<T>` |
| Share mutable data across threads | `Arc<Mutex<T>>` or `Arc<RwLock<T>>` |
| Run lock-free counters | `AtomicU64` |
| Handle many concurrent I/O connections | `async fn` + `tokio` |
