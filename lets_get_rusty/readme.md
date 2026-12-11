# lets_get_rusty

Let's Get Rusty Bootcamp

## commands

```bash
cargo clean build
cargo new package_name       # binary crate
cargo new --lib package_name # library crate

cargo test -- --nocapture
cargo test -- --test-threads=1

# target/debug
cargo run
cargo run --bin base_package
cargo run --bin another_main

# module within workspace
cargo run -p blog_api
cargo run -p blog_web

# target/release
cargo run --release

# modules
cargo-modules modules structure

# plugins
cargo install cargo-modules

# workspaces
cargo build -b blog_api
cargo build -b blog_web
cargo build -b blog_shared

# documentation
cargo doc
cargo doc --open

# run benchmark tests
cargo bench

docker build .
```

## content

```
- m01 beginner
  - c01 Get up and running fast
    - u01 Setup
    - u02 Hello world
    - u03 Variables
    - u04 Data types
    - u05 Constants and statics
    - u06 Functions
    - u07 Flow control
    - u08 Comments
  - c02 How Rust achieves memory safety
    - u01 Memory regions
    - u02 Ownership part 1
    - u03 Ownership part 2
    - u04 Borrowing
    - u05 Slices
    - u06 Strings
  - c03 Build your own data types
    - u01 Structs
    - u02 Implementation blocks
    - u03 Tupple structs
    - u04 Enums
    - u05 Matching
    - u06 Option
    - u07 Result
    - u08 Vector
  - c04 How to structure your projects
    - u01 Project structure overview
      - p01_basic
    - u02 Modules 
      - p02_in_line
      - p03_mod_file
      - p04_mod_folder
    - u03 External dependencies
    - u04 Publishing your package
  - c05 Structuring larger projects
    - u01 Cargo features
      - p05_features_lib
      - p06_features_bin
    - u02 Cargo workspaces
      - p07_workspace
  - c06 How to test and document your code
    - u01 Unit tests
    - u02 Integration tests
      - p08_tests
    - u03 Documentation
    - u04 Benchmark testing
      - p09_benchmark
- m02 intermediate
  - c01 Polymorphism with generics and traits
    - u01 Generics
    - u02 Traits
    - u03 Trait bounds
    - u04 Super traits
    - u05 Trait objects
    - u06 Deriving traits
    - u07 The orphan rule
  - c02 Advanced memory management
    - u01 Concrete lifetimes
    - u02 Generic lifetimes
    - u03 Structs and lifetime elision
    - u04 Box smart pointer
    - u05 Rc smart pointer
    - u06 RefCell smart pointer
    - u07 DeRef Coercion
  - c03 Understanding error handling
    - u01 Unrecoverable errors
    - u02 Recoverable errors
[ºº]
    - u03 Propagating errors
    - u04 Result and Option
    - u05 Multiple error types
  - c04 Advanced error handling
    - u01 Overview of error handling
    - u02 Basic error handling
    - u03 Custom errors 1
    - u04 Custom errors 2
    - u05 Custom errors 3
    - u06 thiserror & anyhow
    - u07 error-stack
  - c05 Functional Features in Rust
    - u01 Closures
    - u02 Closures Continued
    - u03 Function Pointers
    - u04 Iterator Pattern
    - u05 Iterator Pattern Continued
    - u06 Iterating Over Collections
    - u07 Combinators 
  - c06 CLI Project
    - u01 Jira CLI Clone
- m03 Advanced
  - c01 Concurrency & async/await
    - u01 Intro to Concurrency 
    - u02 Creating Threads
    - u03 Moving Values into Threads
    - u04 Message Passing Between Threads
    - u05 Sharing State Between Threads
    - u06 Sharing State Between Threads Continued
    - u07 Send & Sync Traits
    - u08 async/await Basics
    - u09 Tokio Tasks
    - u10 CPU Intensive Code
    - u11 Streams
  - c02 Rust's Powerful Macro System
    - u01 Intro to Macros
    - u02 Declarative Macros
    - u03 Declarative Macros Continued
    - u04 Procedural Macros
    - u05 Procedural Macros - Function Like
    - u06 Procedural Macros - Custom Derive
    - u07 Procedural Macros - Attribute Like
    - u08 Procedural Macros - Attribute Continued
  - c03 Unsafe Rust and FFI
    - u01 Unsafe Basics
    - u02 Dereferencing a Raw Pointer
    - u03 Calling an Unsafe Function
    - u04 Implementing an Unsafe Trait
    - u05 Mutable Static Variables
    - u06 Inline Assembly
    - u07 FFI C from Rust
    - u08 FFI Rust from C
    - u09 Rust from Python
  - c04 API Project
    - u01 StackOverflow API Project
- m04 Masterclass
  - c01 Microservices
    - u01 What are microservices
    - u02 Why Rust is great for microservices
    - u03 Communication with gRPC
    - u04 Containerization with Docker
    - u05 CI/CD with GitHub Actions
    - u06 Cloud Providers
    - u07 Microservices Project
  - c02 Advanced Embedded Project
    - u01 Project Description
```

## benchmark

```
# bubble_sort

Sorting algorithm       time:   [2.7247 ns 2.7290 ns 2.7372ns]                               
Found 13 outliers among 100 measurements (13.00%)
  5 (5.00%) high mild
  8 (8.00%) high severe

# bubble_sort

Sorting algorithm       time:   [2.7353 ns 2.7390 ns 2.7428 ns]                               
                        change: [-0.1197% +0.1971% +0.4848%] (p = 0.22 > 0.05)
                        No change in performance detected.
Found 3 outliers among 100 measurements (3.00%)
  1 (1.00%) high mild
  2 (2.00%) high severe

# selection_sort

Sorting algorithm       time:   [8.5274 ns 8.5505 ns 8.5719 ns]                               
                        change: [+210.36% +211.47% +212.65%] (p = 0.00 < 0.05)
                        Performance has regressed.
Found 3 outliers among 100 measurements (3.00%)
  1 (1.00%) low mild
  1 (1.00%) high mild
  1 (1.00%) high severe
```