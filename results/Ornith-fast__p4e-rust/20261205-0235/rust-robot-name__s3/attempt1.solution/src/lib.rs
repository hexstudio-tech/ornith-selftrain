use rand::Rng;
use std::collections::HashSet;
use std::sync::Arc;

/// A `RobotFactory` is responsible for ensuring that all robots produced by
/// it have a unique name. Robots from different factories can have the same
/// name.
pub struct RobotFactory {
    used_names: Arc<HashSet<String>>,
}

pub struct Robot {
    name: String,
    used_names: Arc<HashSet<String>>,
}

/// Generate a random name of the form: two uppercase letters followed by
/// three digits, e.g. `RX837` or `BC811`.
fn random_name<R: Rng>(rng: &mut R) -> String {
    let letters: String = (0..2)
        .map(|_| rng.gen_range(b'A'..=b'Z') as char)
        .collect();
    let digits: String = (0..3)
        .map(|_| rng.gen_range(b'0'..=b'9') as char)
        .collect();
    format!("{}{}", letters, digits)
}

/// Generate a unique name, re-rolling on collision, and register it.
fn unique_name<R: Rng>(used_names: &mut HashSet<String>, rng: &mut R) -> String {
    loop {
        let candidate = random_name(rng);
        if used_names.insert(candidate.clone()) {
            return candidate;
        }
    }
}

impl RobotFactory {
    pub fn new() -> Self {
        RobotFactory {
            used_names: Arc::new(HashSet::new()),
        }
    }

    pub fn new_robot<R: Rng>(&mut self, rng: &mut R) -> Robot {
        let name = unique_name(&mut self.used_names, rng);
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
        // Wipe the current name and free it so it can be reused.
        let old = std::mem::replace(&mut self.name, String::new());
        self.used_names.remove(&old);

        // Assign a brand new unique name that also differs from the old one.
        loop {
            let candidate = random_name(rng);
            if candidate != old && self.used_names.insert(candidate.clone()) {
                self.name = candidate;
                break;
            }
        }
    }
}
