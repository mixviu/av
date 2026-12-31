# Contributing

Contributions are licensed under MIT OR Apache-2.0, matching the repository.

Please open an issue before large changes and keep pull requests focused.
Before submitting, verify that the workspace checks pass:

- `cargo fmt --all -- --check`
- `cargo clippy --locked --workspace --all-targets -- -D warnings`
- `cargo test --locked --workspace --all-targets` and `cargo deny check`
