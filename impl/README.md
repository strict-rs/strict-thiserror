<!-- Do not edit; generated file. -->

# `thiserror-impl`

The procedural macro behind `#[derive(thiserror::Error)]` generates error trait implementations for structs and enums. It interprets attributes such as `#[error]`, `#[source]`, and `#[from]` on the input type.

Depend on `thiserror` in application code. The runtime reexports the derive and supplies its hidden `__private` helpers. Within the `2.1` line, every derive patch selected by `~2.1.2` must compile against the helpers in runtime `2.1.2`.
