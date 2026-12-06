use std::collections::HashMap;
use std::hash::Hash;

pub trait Stats: Iterator + Sized {
    // your methods
}

impl<I: Iterator> Stats for I {}

pub struct Runs<I: Iterator> {
    iter: I,
}
