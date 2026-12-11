# Year 26 Day 11

## TODOS

- [x] Add this crate to the global `Cargo.toml` file path.

```
members = [
    "y26/d11",
]
```

- [ ] Add shortcuts to the justfile:

```
y26d11-solve:
    cat ./y26/d11/input.txt | cargo run --release --package y26d11
y26d11-example:
    cat ./y26/d11/example.txt | cargo run --release --package y26d11
y26d11-test:
    cargo test --package y26d11 --lib -- --nocapture tests
y26d11-bench:
    cargo bench --package y26d11
```