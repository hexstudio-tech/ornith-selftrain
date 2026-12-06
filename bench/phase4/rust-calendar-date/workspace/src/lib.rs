use std::fmt;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    // your fields
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DateError {
    OutOfRange,
    InvalidMonth,
    InvalidDay,
    Format,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Weekday {
    Mon,
    Tue,
    Wed,
    Thu,
    Fri,
    Sat,
    Sun,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Days(pub i64);

impl Date {
    pub fn new(year: i32, month: u32, day: u32) -> Result<Date, DateError> {
        todo!("{year}-{month}-{day}")
    }
}
