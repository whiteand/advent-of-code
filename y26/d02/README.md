# Year 26 Day 02

## TODOS

- [x] Add this crate to the global `Cargo.toml` file path.

```
members = [
    "y26/d02",
]
```

- [ ] Add shortcuts to the justfile:

```
y26d02-solve:
    cat ./y26/d02/input.txt | cargo run --release --package y26d02
y26d02-example:
    cat ./y26/d02/example.txt | cargo run --release --package y26d02
y26d02-test:
    cargo test --package y26d02 --lib -- --nocapture tests
y26d02-bench:
    cargo bench --package y26d02
```