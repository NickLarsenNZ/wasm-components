# WASM Component

Example of how to define a WIT for a guest to implement and a host to run.

## Bootstrapping

```sh
rustup target add wasm32-wasip2
```

```sh
cargo build -p wasm-component-guest --target wasm32-wasip2
cargo run -p wasm-component-host
```
