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
