use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanError {
    UnknownTask(String),
    Cycle(Vec<String>),
}

impl fmt::Display for PlanError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            PlanError::UnknownTask(t) => write!(f, "unknown task: {t}"),
            PlanError::Cycle(names) => write!(f, "cycle among: {}", names.join(", ")),
        }
    }
}

impl std::error::Error for PlanError {}

/// Rounds of tasks that can be done; the second value is what can never be done.
struct Graph<'a> {
    missing: BTreeMap<&'a str, usize>,
    users: BTreeMap<&'a str, Vec<&'a str>>,
}

fn graph<'a>(tasks: &[&'a str], needs: &[(&'a str, &'a str)]) -> Result<Graph<'a>, PlanError> {
    let mut missing: BTreeMap<&str, usize> = tasks.iter().map(|t| (*t, 0)).collect();
    for &(a, b) in needs {
        for t in [a, b] {
            if !missing.contains_key(t) {
                return Err(PlanError::UnknownTask(t.to_string()));
            }
        }
    }
    let pairs: BTreeSet<(&str, &str)> = needs.iter().copied().collect();
    let mut users: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (a, b) in pairs {
        *missing.get_mut(a).unwrap() += 1;
        users.entry(b).or_default().push(a);
    }
    Ok(Graph { missing, users })
}

impl<'a> Graph<'a> {
    fn done(&mut self, t: &'a str, ready: &mut BTreeSet<&'a str>) {
        for u in self.users.get(t).cloned().unwrap_or_default() {
            let m = self.missing.get_mut(u).unwrap();
            *m -= 1;
            if *m == 0 {
                ready.insert(u);
            }
        }
    }

    fn start(&self) -> BTreeSet<&'a str> {
        self.missing.iter().filter(|(_, &m)| m == 0).map(|(t, _)| *t).collect()
    }

    fn check(&self, placed: usize) -> Result<(), PlanError> {
        if placed == self.missing.len() {
            return Ok(());
        }
        Err(PlanError::Cycle(self.missing.iter().filter(|(_, &m)| m > 0).map(|(t, _)| t.to_string()).collect()))
    }
}

pub fn plan(tasks: &[&str], needs: &[(&str, &str)]) -> Result<Vec<String>, PlanError> {
    let mut g = graph(tasks, needs)?;
    let mut ready = g.start();
    let mut out = Vec::new();
    while let Some(t) = ready.pop_first() {
        out.push(t.to_string());
        g.done(t, &mut ready);
    }
    g.check(out.len())?;
    Ok(out)
}

pub fn batches(tasks: &[&str], needs: &[(&str, &str)]) -> Result<Vec<Vec<String>>, PlanError> {
    let mut g = graph(tasks, needs)?;
    let mut round = g.start();
    let (mut out, mut placed) = (Vec::new(), 0);
    while !round.is_empty() {
        let mut next = BTreeSet::new();
        for &t in &round {
            g.done(t, &mut next);
        }
        placed += round.len();
        out.push(round.iter().map(|t| t.to_string()).collect());
        round = next;
    }
    g.check(placed)?;
    Ok(out)
}
