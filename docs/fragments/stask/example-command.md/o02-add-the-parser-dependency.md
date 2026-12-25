## Add the parser dependency

Keep `publish = false` in the independent `stask/Cargo.toml` and move `template-core` from `[dev-dependencies]` to `[dependencies]` for the handler. Match the parser and handler sources used by `template-stask`. Select the local `thiserror` runtime by its parent path. Its exact derive dependency must resolve to the sibling `impl` directory. Check the external providers on `cargo-strict` before refreshing `stask/Cargo.lock`.

```toml
[dependencies]
bpaf = { version = "0.10.1", registry = "cargo-strict", default-features = false }
template-core = { version = "0.17.1", registry = "cargo-strict" }
template-stask = { version = "0.17.1", registry = "cargo-strict" }
thiserror = { path = ".." }
```
