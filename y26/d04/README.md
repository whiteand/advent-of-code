# Year 26 Day 04

## TODOS

- [x] Add this crate to the global `Cargo.toml` file path.

```
members = [
    "y26/d04",
]
```

- [ ] Add shortcuts to the justfile:

```
y26d04-solve:
    cat ./y26/d04/input.txt | cargo run --release --package y26d04
y26d04-example:
    cat ./y26/d04/example.txt | cargo run --release --package y26d04
y26d04-test:
    cargo test --package y26d04 --lib -- --nocapture tests
y26d04-bench:
    cargo bench --package y26d04
```