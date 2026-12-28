derive(Error)
=============

The [Strict fork of thiserror](https://github.com/strict-rs/strict-thiserror) derives the standard library's [`std::error::Error`] trait for structs and enums.

[`std::error::Error`]: https://doc.rust-lang.org/std/error/trait.Error.html

Use Rust `1.100` or newer. Configure `cargo-strict` for the runtime and derive, and `cargo-upgrade` for the token and syntax libraries.

```toml
[dependencies]
thiserror = { version = "2.1.2", registry = "cargo-strict" }
```

Import `thiserror::Error`. The runtime selects the derive using `~2.1.2`, which admits compatible patches on the `2.1` line. The hidden `__private` module supplies the helpers used by generated code. Application code needs only the public derive and the standard error traits.

<br>
