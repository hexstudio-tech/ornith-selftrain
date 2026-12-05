Looking at this task, I need to:
1. Track used names per-factory to ensure uniqueness
2. Generate random names in `AA000` format using the provided RNG
3. Share the "used names" set between factory and robots (via `Arc<Mutex<...>>`) so that `reset` can also guarantee global uniqueness

Let me write the implementation.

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
        if set.contains(&name) {
            continue;
        }
        set.insert(name);
        return name;
    }
}

/// Generate a single random name in the form `AA000`.
fn random_name<R: Rng>(rng: &mut R) -> String {
    let letters: String = (0..2)
        .map(|_| (b'A' + rng.gen::<u8>() % 26) as char)
        .collect();
    let digits: String = (0..3)
        .map(|_| (b'0' + rng.gen::<u8>() % 10) as char)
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

Key design decisions:
- **Shared `used_names` set**: The factory and every robot it creates share the same `Arc<Mutex<HashSet<String>>>`. This lets `new_robot` and `reset` both draw from the same pool, guaranteeing no two robots from the same factory ever collide.
- **Never free names**: A name stays "used" even after a robot is reset. This keeps the invariant simple and correct (an old name can never be handed to a different robot), and conveniently means `reset` always yields a *different* name than the current one.
- **Randomness**: Names are built from the caller-supplied `rng` (via `gen::<u8>()`), so sequences aren't predictable.
- **Uniqueness loop**: If a random name collides with an already-used one, regenerate until free.