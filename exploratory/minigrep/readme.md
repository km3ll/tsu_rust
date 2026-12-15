# minigrep

[The Book / 12. An I/O Project: Building a Command Line Program](https://doc.rust-lang.org/book/ch12-00-an-io-project.html)

## commands

```bash
cargo run -- frog files/poem.txt

cargo run -- to files/poem.txt
IGNORE_CASE=1 cargo run -- to files/poem.txt

cargo run > files/output.log
```

## tree

```
.
├── Cargo.lock
├── Cargo.toml
├── files
│   ├── output.log
│   └── poem.txt
├── readme.md
└── src
    ├── lib.rs
    ├── main.rs
    └── main_v1.rs
```