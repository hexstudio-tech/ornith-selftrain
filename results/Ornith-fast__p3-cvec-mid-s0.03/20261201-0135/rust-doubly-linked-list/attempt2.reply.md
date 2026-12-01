The error is that the `version` field needs to be a string. Let me fix the `Cargo.toml`.

Cargo.toml
```toml
[package]
name = "doubly-linked-list"
version = "0.0.0"
edition = 2021

[features]
# check correct covariance and Send, Sync
advanced = []
default = ["advanced"]
```