# Year 26 Day 01

## TODOS

- [x] Add this crate to the global `Cargo.toml` file path.

```
members = [
    "y26/d01",
]
```

- [ ] Add shortcuts to the justfile:

```
y26d01-solve:
    cat ./y26/d01/input.txt | cargo run --release --package y26d01
y26d01-example:
    cat ./y26/d01/example.txt | cargo run --release --package y26d01
y26d01-test:
    cargo test --package y26d01 --lib -- --nocapture tests
y26d01-bench:
    cargo bench --package y26d01
```