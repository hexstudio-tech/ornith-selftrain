use std::fmt;
use std::ops::{Add, Sub};
use std::str::FromStr;

/// Days since 0001-01-01 (day 0).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    n: i64,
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

impl fmt::Display for DateError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            DateError::OutOfRange => "year out of range",
            DateError::InvalidMonth => "invalid month",
            DateError::InvalidDay => "invalid day",
            DateError::Format => "expected YYYY-MM-DD",
        })
    }
}

impl std::error::Error for DateError {}

fn leap(y: i64) -> bool {
    y % 4 == 0 && (y % 100 != 0 || y % 400 == 0)
}

fn month_len(y: i64, m: u32) -> u32 {
    match m {
        2 if leap(y) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

fn days_before_year(y: i64) -> i64 {
    let p = y - 1;
    p * 365 + p / 4 - p / 100 + p / 400
}

const MAX: i64 = 3652058; // 9999-12-31

impl Date {
    pub fn new(year: i32, month: u32, day: u32) -> Result<Date, DateError> {
        let y = year as i64;
        if !(1..=9999).contains(&y) {
            return Err(DateError::OutOfRange);
        }
        if !(1..=12).contains(&month) {
            return Err(DateError::InvalidMonth);
        }
        if day == 0 || day > month_len(y, month) {
            return Err(DateError::InvalidDay);
        }
        let before: u32 = (1..month).map(|m| month_len(y, m)).sum();
        Ok(Date { n: days_before_year(y) + (before + day - 1) as i64 })
    }

    fn parts(&self) -> (i32, u32, u32) {
        let mut y = (self.n * 400 / 146097 + 1).max(1);
        while days_before_year(y + 1) <= self.n {
            y += 1;
        }
        while days_before_year(y) > self.n {
            y -= 1;
        }
        let mut rest = (self.n - days_before_year(y)) as u32;
        let mut m = 1;
        while rest >= month_len(y, m) {
            rest -= month_len(y, m);
            m += 1;
        }
        (y as i32, m, rest + 1)
    }

    pub fn year(&self) -> i32 {
        self.parts().0
    }

    pub fn month(&self) -> u32 {
        self.parts().1
    }

    pub fn day(&self) -> u32 {
        self.parts().2
    }

    pub fn ordinal(&self) -> u32 {
        (self.n - days_before_year(self.year() as i64)) as u32 + 1
    }

    pub fn weekday(&self) -> Weekday {
        use Weekday::*;
        [Mon, Tue, Wed, Thu, Fri, Sat, Sun][self.n.rem_euclid(7) as usize] // 0001-01-01 was a Monday
    }

    pub fn add_months(&self, n: i32) -> Result<Date, DateError> {
        let (y, m, d) = self.parts();
        let total = y as i64 * 12 + (m as i64 - 1) + n as i64;
        let (ny, nm) = (total.div_euclid(12), total.rem_euclid(12) as u32 + 1);
        if !(1..=9999).contains(&ny) {
            return Err(DateError::OutOfRange);
        }
        Date::new(ny as i32, nm, d.min(month_len(ny, nm)))
    }
}

impl Add<Days> for Date {
    type Output = Date;
    fn add(self, d: Days) -> Date {
        let n = self.n.checked_add(d.0).filter(|n| (0..=MAX).contains(n)).expect("date out of range");
        Date { n }
    }
}

impl Sub<Days> for Date {
    type Output = Date;
    fn sub(self, d: Days) -> Date {
        self + Days(d.0.checked_neg().expect("date out of range"))
    }
}

impl Sub for Date {
    type Output = i64;
    fn sub(self, o: Date) -> i64 {
        self.n - o.n
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let (y, m, d) = self.parts();
        write!(f, "{y:04}-{m:02}-{d:02}")
    }
}

impl FromStr for Date {
    type Err = DateError;
    fn from_str(s: &str) -> Result<Date, DateError> {
        let b = s.as_bytes();
        let shape = b.len() == 10
            && b.iter().enumerate().all(|(i, c)| if i == 4 || i == 7 { *c == b'-' } else { c.is_ascii_digit() });
        if !shape {
            return Err(DateError::Format);
        }
        Date::new(s[..4].parse().unwrap(), s[5..7].parse().unwrap(), s[8..].parse().unwrap())
    }
}
