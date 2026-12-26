
## Mental Model

_What is its type? Who owns it? Is this operation borrowing, moving, or copying it?_

```rust
fn main() {
    let name = String::from("Alice");
    // Type: String
    // Owner: name

    let borrowed = &name;
    // Type: &String
    // Borrows name's data; no move or copy.

    println!("{borrowed}");
    println!("{name}"); // name is still usable.

    let new_owner = name;
    // Type: String
    // Ownership MOVES from name to new_owner.

    println!("{new_owner}");
    // println!("{name}"); // Error: name was moved.

    let age: i32 = 25;
    let copied_age = age;
    // Type: i32
    // The value is COPIED; both variables remain usable.

    println!("{age}, {copied_age}");
}
```

|Expression|Type of result|Operation|Ownership afterward|
|---|---|---|---|
|`&name`|`&String`|Borrow|`name` still owns the string|
|`let new_owner = name`|`String` for `new_owner`|Move|`new_owner` owns the string|
|`let copied_age = age`|`i32` for `copied_age`|Copy|Each variable owns its own integer|

To make an independent copy of a `String`, use `.clone()` explicitly:

```rust
let first = String::from("Alice");
let second = first.clone();

println!("{first}, {second}"); // Both own separate strings.
```


## Macros

_A macro processes Rust syntax and generates code during compilation.
The generated code runs normally_


```text
Macro invocation → generated Rust code → compiled program
```


**Function**
- Receives typed values when called.
- Has a fixed parameter signature.
- Called with `name(...)`.


**Macro**
- Receives syntax during compilation.
- Can accept patterns, repeated arguments, or custom syntax.
- Function-like macros use `name!(...)`, `name![...]`, or `name!{...}`.

### Examples
```rust
println!("Hello, {}", "Alice"); // Format and print output
let numbers = vec![10, 20, 30]; // Construct a Vec
assert_eq!(numbers.len(), 3); // Check equality; panic if unequal
```

`println!` checks a literal format string during compilation; printing happens when the program runs.

```rust
macro_rules! say_hello {

($name:expr) => {
println!("Hello, {}!", $name);
};

}

fn main() {
say_hello!("Alice");
say_hello!(String::from("Bob"));

}
```


- `macro_rules!`: defines a declarative macro using matching rules.
- `$name:expr`: matches one Rust expression and captures its syntax as `$name`.
- `=> { ... }`: specifies the code to generate.
- `$name`: inserts the captured expression into that code.

Conceptually, `say_hello!("Alice")` expands to `println!("Hello, {}!", "Alice")`.
This example could also be a function; it just demonstrates macro syntax.

#### Macro Types

- **Declarative** — `macro_rules!`: generates code using syntax patterns.
- **Procedural: derive** — `#[derive(...)]`: generates trait implementations for a type.
- **Procedural: attribute** — `#[some_attribute]`: transforms the annotated item.
- **Procedural: function-like** — `some_macro!(...)`: generates code by processing tokens.

The `!` identifies a function-like macro invocation. Attribute and derive macros use `#[...]` syntax instead. Not every attribute is a macro.

#### **1. Declarative macro**
```rust
macro_rules! say_hello {
    () => {
        println!("Hello, Rust!");
    };
}

say_hello!();
```

Matches a syntax pattern and expands it into Rust code.

#### **2. Procedural: derive macro**

```rust
#[derive(Debug, Clone)]
struct User {
    name: String,
}
```

Automatically generates `Debug` and `Clone` trait implementations for `User`. For a Java developer, Lombok is a rough analogy.

#### **3. Procedural: attribute macro**

```rust
#[tokio::main]
async fn main() {
    println!("Hello, Rust!");
}
```

Transforms the `main` function to initialize a Tokio asynchronous runtime and execute the async code.

Requires the `tokio` crate.

#### **4. Procedural: function-like macro**

```rust
use serde_json::json;

let user = json!({
    "name": "Roshan",
    "age": 25
});
```

Processes the supplied tokens and generates Rust code that constructs a JSON value.

Requires the `serde_json` crate.

**Key difference:** Declarative macros use pattern matching to generate code, whereas procedural macros execute Rust code at compile time to process and generate token streams.
