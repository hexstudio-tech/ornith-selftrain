The error is simple: the `version = 0.0.0` needs quotes because `0.0.0` is being parsed as a float. It should be `version = "0.0.0"`.

Let me fix the Cargo.toml.