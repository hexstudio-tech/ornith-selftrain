use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap};
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RouteError {
    SelfLoop,
    ZeroLength,
    UnknownPlace(String),
    Unreachable,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Route {
    pub places: Vec<String>,
    pub metres: u64,
}

impl fmt::Display for RouteError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            RouteError::SelfLoop => write!(f, "a place cannot have a road to itself"),
            RouteError::ZeroLength => write!(f, "a road must be longer than 0 m"),
            RouteError::UnknownPlace(p) => write!(f, "unknown place {p}"),
            RouteError::Unreachable => write!(f, "no route"),
        }
    }
}

impl std::error::Error for RouteError {}

#[derive(Default)]
pub struct RouteMap {
    roads: BTreeMap<String, BTreeMap<String, u32>>,
}

impl RouteMap {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_road(&mut self, a: &str, b: &str, metres: u32) -> Result<(), RouteError> {
        if a == b {
            return Err(RouteError::SelfLoop);
        }
        if metres == 0 {
            return Err(RouteError::ZeroLength);
        }
        self.roads.entry(a.to_string()).or_default().insert(b.to_string(), metres);
        self.roads.entry(b.to_string()).or_default().insert(a.to_string(), metres);
        Ok(())
    }

    pub fn remove_road(&mut self, a: &str, b: &str) -> bool {
        let found = self.roads.get_mut(a).and_then(|m| m.remove(b)).is_some();
        if let Some(m) = self.roads.get_mut(b) {
            m.remove(a);
        }
        found
    }

    pub fn places(&self) -> Vec<&str> {
        self.roads.keys().map(String::as_str).collect()
    }

    pub fn neighbours(&self, a: &str) -> Vec<(&str, u32)> {
        self.roads.get(a).map(|m| m.iter().map(|(k, v)| (k.as_str(), *v)).collect()).unwrap_or_default()
    }

    /// Dijkstra keyed by (distance, path): ties resolve to the smallest list of names.
    fn paths(&self, from: &str) -> BTreeMap<&str, (u64, Vec<&str>)> {
        let from = self.roads.get_key_value(from).unwrap().0.as_str();
        let mut best: BTreeMap<&str, (u64, Vec<&str>)> = BTreeMap::new();
        let mut heap = BinaryHeap::new();
        heap.push(Reverse((0u64, vec![from])));
        while let Some(Reverse((d, path))) = heap.pop() {
            let at = *path.last().unwrap();
            if best.contains_key(at) {
                continue;
            }
            for (n, m) in &self.roads[at] {
                if !best.contains_key(n.as_str()) {
                    let mut p = path.clone();
                    p.push(n);
                    heap.push(Reverse((d + *m as u64, p)));
                }
            }
            best.insert(at, (d, path));
        }
        best
    }

    pub fn shortest(&self, from: &str, to: &str) -> Result<Route, RouteError> {
        for p in [from, to] {
            if !self.roads.contains_key(p) {
                return Err(RouteError::UnknownPlace(p.to_string()));
            }
        }
        let (metres, path) = self.paths(from).remove(to).ok_or(RouteError::Unreachable)?;
        Ok(Route { places: path.into_iter().map(String::from).collect(), metres })
    }

    pub fn within(&self, from: &str, metres: u32) -> Vec<(&str, u32)> {
        if !self.roads.contains_key(from) {
            return vec![];
        }
        let mut v: Vec<(&str, u32)> = self
            .paths(from)
            .into_iter()
            .filter(|(_, (d, _))| *d <= metres as u64)
            .map(|(k, (d, _))| (k, d as u32))
            .collect();
        v.sort_by(|a, b| (a.1, a.0).cmp(&(b.1, b.0)));
        v
    }

    pub fn components(&self) -> Vec<Vec<&str>> {
        let mut seen = BTreeSet::new();
        let mut out = vec![];
        for p in self.roads.keys() {
            if seen.contains(p.as_str()) {
                continue;
            }
            let group: Vec<&str> = self.paths(p).into_keys().collect();
            seen.extend(group.iter().copied());
            out.push(group);
        }
        out
    }
}
