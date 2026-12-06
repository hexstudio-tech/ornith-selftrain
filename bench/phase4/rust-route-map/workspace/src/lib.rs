use std::collections::{BTreeMap, BinaryHeap, HashMap};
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

#[derive(Default)]
pub struct RouteMap {
    roads: BTreeMap<String, BTreeMap<String, u32>>,
}

impl RouteMap {
    pub fn new() -> Self {
        todo!()
    }
}
