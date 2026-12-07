# Year 26 Day 07

## TODOS

- [x] Add this crate to the global `Cargo.toml` file path.

```
members = [
    "y26/d07",
]
```

- [ ] Add shortcuts to the justfile:

```
y26d07-solve:
    cat ./y26/d07/input.txt | cargo run --release --package y26d07
y26d07-example:
    cat ./y26/d07/example.txt | cargo run --release --package y26d07
y26d07-test:
    cargo test --package y26d07 --lib -- --nocapture tests
y26d07-bench:
    cargo bench --package y26d07
```