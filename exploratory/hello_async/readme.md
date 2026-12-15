# hello_async

[Teh Book / 17.1. Futures and the Async Syntax](https://doc.rust-lang.org/book/ch17-01-futures-and-syntax.html)

## commands

```bash
cargo run -- "https://www.rust-lang.org" "http://www.google.com"
```

## result

```
 > main: args: ["target/debug/hello_async", "https://www.rust-lang.org", "http://www.google.com"]
 > async fn: get_response()
 > async fn: get_response()
 > async fn: get_title()
 > main: url 'https://www.rust-lang.org' returned first
 > main: its page title was: '
            Rust Programming Language
```

## tree

```
.
├── Cargo.lock
├── Cargo.toml
├── readme.md
└── src
    └── main.rs
```