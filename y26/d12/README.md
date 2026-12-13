# Year 26 Day 12

## TODOS

- [x] Add this crate to the global `Cargo.toml` file path.

```
members = [
    "y26/d12",
]
```

- [ ] Add shortcuts to the justfile:

```
y26d12-solve:
    cat ./y26/d12/input.txt | cargo run --release --package y26d12
y26d12-example:
    cat ./y26/d12/example.txt | cargo run --release --package y26d12
y26d12-test:
    cargo test --package y26d12 --lib -- --nocapture tests
y26d12-bench:
    cargo bench --package y26d12
```