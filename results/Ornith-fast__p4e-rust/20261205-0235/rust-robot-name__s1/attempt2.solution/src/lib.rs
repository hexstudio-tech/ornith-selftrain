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
