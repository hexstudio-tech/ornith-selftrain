Let me analyze the errors:

1. **`gen` not found**: In rand 0.9/0.10, `gen` was moved to the `RngExt` trait (or I can use `gen_range`, which is on `Rng`). I'll use `gen_range` since `Rng` is already imported.
2. **`name` moved error**: `HashSet::insert` consumes the value. I'll use its return value (`true` if newly inserted) to avoid the double-move.

src/lib.rs
```rust
use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use rand::Rng;

/// A `RobotFactory` is responsible for ensuring that all robots produced by
/// it have a unique name. Robots from different factories can have the same
/// name.
pub struct RobotFactory {
    // Names that have been handed out by this factory. Shared (by reference
    // counting) with every robot it creates so that `reset` can also guarantee
    // that a robot never reuses a name that is currently in use.
    used_names: Arc<Mutex<HashSet<String>>>,
}

pub struct Robot {
    name: String,
    used_names: Arc<Mutex<HashSet<String>>>,
}

impl RobotFactory {
    pub fn new() -> Self {
        RobotFactory {
            used_names: Arc::new(Mutex::new(HashSet::new())),
        }
    }

    pub fn new_robot<R: Rng>(&mut self, rng: &mut R) -> Robot {
        let name = pick_unique_name(&self.used_names, rng);
        Robot {
            name,
            used_names: Arc::clone(&self.used_names),
        }
    }
}

impl Robot {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn reset<R: Rng>(&mut self, rng: &mut R) {
        self.name = pick_unique_name(&self.used_names, rng);
    }
}

/// Generate a random `AA000` name that is not already present in `used`.
fn pick_unique_name<R: Rng>(used: &Arc<Mutex<HashSet<String>>>, rng: &mut R) -> String {
    loop {
        let name = random_name(rng);
        let mut set = used.lock().unwrap();
        // `insert` returns `true` only when the name was not already present,
        // which is exactly the case in which we can keep it.
        if set.insert(name) {
            return name;
        }
    }
}

/// Generate a single random name in the form `AA000`.
fn random_name<R: Rng>(rng: &mut R) -> String {
    let letters: String = (0..2)
        .map(|_| (b'A' + rng.gen_range(0..26) as u8) as char)
        .collect();
    let digits: String = (0..3)
        .map(|_| (b'0' + rng.gen_range(0..10) as u8) as char)
        .collect();
    format!("{}{}", letters, digits)
}
```

Cargo.toml
```toml
[package]
name = "robot_name"
version = "0.1.0"
edition = "2024"

# Not all libraries from crates.io are available in Exercism's test runner.
# The full list of available libraries is here:
# https://github.com/exercism/rust-test-runner/blob/main/local-registry/Cargo.toml
[dependencies]
rand = "0.10"

[lints.clippy]
new_without_default = "allow"
```

Changes made:
- **`gen` → `gen_range`**: `gen` isn't available on `Rng` in rand 0.10 (it lives on `RngExt`), but `gen_range` is a method on `Rng` which is already imported. This generates the random bytes for the letters (`0..26`) and digits (`0..10`).
- **Fixed the move error**: `HashSet::insert(name)` returns `true` iff the name was newly added, so `if set.insert(name) { return name; }` both records and returns the name in a single ownership transfer, eliminating the double-move.