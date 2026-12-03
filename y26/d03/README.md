# Year 26 Day 03

## TODOS

- [x] Add this crate to the global `Cargo.toml` file path.

```
members = [
    "y26/d03",
]
```

- [ ] Add shortcuts to the justfile:

```
y26d03-solve:
    cat ./y26/d03/input.txt | cargo run --release --package y26d03
y26d03-example:
    cat ./y26/d03/example.txt | cargo run --release --package y26d03
y26d03-test:
    cargo test --package y26d03 --lib -- --nocapture tests
y26d03-bench:
    cargo bench --package y26d03
```