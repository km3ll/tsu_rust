# workspaces

[The Book / 14.3. Cargo Workspaces](https://doc.rust-lang.org/book/ch14-03-cargo-workspaces.html)

## commands

```bash
cargo run

# Specifying the package
cargo run -p adder
cargo test -p add_one
```

## tree

```
.
├── Cargo.lock
├── Cargo.toml
├── add_one
│   ├── Cargo.toml
│   └── src
│       └── lib.rs
├── add_two
│   ├── Cargo.toml
│   └── src
│       └── lib.rs
├── adder
│   ├── Cargo.toml
│   └── src
│       └── main.rs
└── readme.md
```