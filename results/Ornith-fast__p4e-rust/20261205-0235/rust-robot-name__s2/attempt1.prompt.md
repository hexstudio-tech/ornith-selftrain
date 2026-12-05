# Task

# Instructions

Manage robot factory settings.

When a robot comes off the factory floor, it has no name.

The first time you turn on a robot, a random name is generated in the format of two uppercase letters followed by three digits, such as RX837 or BC811.

Every once in a while we need to reset a robot to its factory settings, which means that its name gets wiped.
The next time you ask, that robot will respond with a new random name.

The names must be random: they should not follow a predictable sequence.
Using random names means a risk of collisions.
Your solution must ensure that every existing robot has a unique name.


# Editable files

src/lib.rs
```
use rand::Rng;

/// A `RobotFactory` is responsible for ensuring that all robots produced by
/// it have a unique name. Robots from different factories can have the same
/// name.
pub struct RobotFactory;

pub struct Robot;

impl RobotFactory {
    pub fn new() -> Self {
        todo!("Create a new robot factory")
    }

    pub fn new_robot<R: Rng>(&mut self, _rng: &mut R) -> Robot {
        todo!("Create a new robot with a unique name")
    }
}

impl Robot {
    pub fn name(&self) -> &str {
        todo!("Return a reference to the robot's name");
    }

    pub fn reset<R: Rng>(&mut self, _rng: &mut R) {
        todo!("Assign a new unique name to the robot");
    }
}
```

Cargo.toml
```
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


Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.