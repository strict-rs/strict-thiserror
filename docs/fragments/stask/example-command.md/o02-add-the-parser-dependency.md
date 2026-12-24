## Add the parser dependency

Extend `[dependencies]` in the independent `stask/Cargo.toml`. Keep `publish = false` on the runner. Use the same `bpaf` and `template-core` sources as `template-stask` so the parser and handler share types with the runner. Use `thiserror` for typed registration errors. Check the selected versions on `cargo-strict` before refreshing `stask/Cargo.lock`. Use the parent path for the local error derive.

```toml
[dependencies]
bpaf = { version = "0.10.1", registry = "cargo-strict", default-features = false }
template-core = { version = "0.17.1", registry = "cargo-strict" }
template-stask = { version = "0.17.1", registry = "cargo-strict" }
thiserror = { path = ".." }
```
