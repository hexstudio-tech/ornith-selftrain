Looking at this task, I need to:
1. Generate random names in format `AA999` (2 uppercase letters + 3 digits)
2. Ensure uniqueness across robots from the same factory
3. Support lazy name generation (robot comes off with no name, generates on first `name()` call)
4. Support `reset()` which wipes the name

The key challenge is that `name(&self)` needs to lazily generate a name (no `&mut self`, no RNG param), so I'll use interior mutability (`RefCell`) plus `thread_rng()`. Uniqueness is tracked via a shared `Arc<Mutex<HashSet<String>>>`.

src/lib.rs
```rust
use std::cell::RefCell;
use std::collections::HashSet;
use std::sync::{Arc, Mutex};

use rand::Rng;
use rand::thread_rng;

/// A `RobotFactory` is responsible for ensuring that all robots produced by
/// it have a unique name. Robots from different factories can have the same
/// name.
pub struct RobotFactory {
    used_names: Arc<Mutex<HashSet<String>>>,
}

pub struct Robot {
    name: RefCell<Option<String>>,
    used_names: Arc<Mutex<HashSet<String>>>,
}

impl Default for RobotFactory {
    fn default() -> Self {
        Self::new()
    }
}

impl RobotFactory {
    pub fn new() -> Self {
        RobotFactory {
            used_names: Arc::new(Mutex::new(HashSet::new())),
        }
    }

    pub fn new_robot<R: Rng>(&mut self, rng: &mut R) -> Robot {
        let name = self.generate_unique_name(rng);
        Robot {
            name: RefCell::new(Some(name)),
            used_names: Arc::clone(&self.used_names),
        }
    }
}

impl Robot {
    pub fn name(&self) -> &str {
        if self.name.borrow().is_none() {
            let mut rng = thread_rng();
            let name = self.generate_unique_name(&mut rng);
            *self.name.borrow_mut() = Some(name);
        }
        self.name.borrow().as_deref().unwrap_or("")
    }

    pub fn reset<R: Rng>(&mut self, _rng: &mut R) {
        self.name = RefCell::new(None);
    }
}

impl Robot {
    fn generate_unique_name<R: Rng>(&self, rng: &mut R) -> String {
        loop {
            let name = generate_random_name(rng);
            let mut used = self.used_names.lock().unwrap();
            if used.insert(name) {
                return name;
            }
        }
    }
}

fn generate_random_name<R: Rng>(rng: &mut R) -> String {
    let letters: String = (0..2)
        .map(|_| (b'A' + rng.gen_range(0u8..26u8)) as char)
        .collect();
    let digits: String = (0..3)
        .map(|_| (b'0' + rng.gen_range(0u8..10u8)) as char)
        .collect();
    format!("{letters}{digits}")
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
- **`Arc<Mutex<HashSet<String>>>`** shared between factory and robots ensures all robots from the same factory get unique names, while robots from different factories remain independent (each factory has its own set).
- **`RefCell<Option<String>>`** gives the robot interior mutability so `name()` can lazily generate a name on first access (matching "comes off with no name" and "next time you ask, new name").
- **`thread_rng()`** inside `name()` provides randomness since `name(&self)` has no RNG parameter.
- **Collision handling**: generate a random name, try to insert into the set; if it already exists, retry. This guarantees uniqueness even with random generation.