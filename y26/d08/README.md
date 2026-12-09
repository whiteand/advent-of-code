# Year 26 Day 08

## TODOS

- [x] Add this crate to the global `Cargo.toml` file path.

```
members = [
    "y26/d08",
]
```

- [ ] Add shortcuts to the justfile:

```
y26d08-solve:
    cat ./y26/d08/input.txt | cargo run --release --package y26d08
y26d08-example:
    cat ./y26/d08/example.txt | cargo run --release --package y26d08
y26d08-test:
    cargo test --package y26d08 --lib -- --nocapture tests
y26d08-bench:
    cargo bench --package y26d08
```