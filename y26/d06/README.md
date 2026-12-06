# Year 26 Day 06

## TODOS

- [x] Add this crate to the global `Cargo.toml` file path.

```
members = [
    "y26/d06",
]
```

- [ ] Add shortcuts to the justfile:

```
y26d06-solve:
    cat ./y26/d06/input.txt | cargo run --release --package y26d06
y26d06-example:
    cat ./y26/d06/example.txt | cargo run --release --package y26d06
y26d06-test:
    cargo test --package y26d06 --lib -- --nocapture tests
y26d06-bench:
    cargo bench --package y26d06
```