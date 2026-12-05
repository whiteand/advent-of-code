# Year 26 Day 05

## TODOS

- [x] Add this crate to the global `Cargo.toml` file path.

```
members = [
    "y26/d05",
]
```

- [ ] Add shortcuts to the justfile:

```
y26d05-solve:
    cat ./y26/d05/input.txt | cargo run --release --package y26d05
y26d05-example:
    cat ./y26/d05/example.txt | cargo run --release --package y26d05
y26d05-test:
    cargo test --package y26d05 --lib -- --nocapture tests
y26d05-bench:
    cargo bench --package y26d05
```