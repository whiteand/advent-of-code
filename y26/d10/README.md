# Year 26 Day 10

## TODOS

- [x] Add this crate to the global `Cargo.toml` file path.

```
members = [
    "y26/d10",
]
```

- [ ] Add shortcuts to the justfile:

```
y26d10-solve:
    cat ./y26/d10/input.txt | cargo run --release --package y26d10
y26d10-example:
    cat ./y26/d10/example.txt | cargo run --release --package y26d10
y26d10-test:
    cargo test --package y26d10 --lib -- --nocapture tests
y26d10-bench:
    cargo bench --package y26d10
```