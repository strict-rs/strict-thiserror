## Add the parser dependency

Declare `bpaf` and `template-core` in the root `Cargo.toml`, because this workspace does not otherwise depend on them directly.

```toml
[workspace.dependencies]
bpaf = { version = "0.10.0", default-features = false, git = "https://github.com/strict-rs/strict-bpaf.git", branch = "async" }
template-core = { version = "0.5.1", git = "https://github.com/earthlings-dev/template-rs.git", branch = "main" }
```

Add `bpaf`, `thiserror` and `template-core` to the `stask` dependencies for the parser, its typed registration errors and the command output.

```toml
[dependencies]
bpaf.workspace = true
thiserror.workspace = true
template-core.workspace = true
template-stask.workspace = true
```
