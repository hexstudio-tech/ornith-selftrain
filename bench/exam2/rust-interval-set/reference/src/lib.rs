use std::fmt;
use std::ops::{BitAnd, BitOr, Sub};

/// A set of `i64` numbers, stored as sorted, disjoint, non-touching half-open ranges.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IntervalSet {
    ranges: Vec<(i64, i64)>,
}

impl IntervalSet {
    pub fn from_ranges(ranges: &[(i64, i64)]) -> Self {
        ranges.iter().copied().collect()
    }

    pub fn ranges(&self) -> Vec<(i64, i64)> {
        self.ranges.clone()
    }

    pub fn contains(&self, x: i64) -> bool {
        self.ranges.iter().any(|&(s, e)| s <= x && x < e)
    }

    pub fn count(&self) -> u64 {
        self.ranges.iter().map(|&(s, e)| e.abs_diff(s)).sum()
    }
}

impl FromIterator<(i64, i64)> for IntervalSet {
    fn from_iter<I: IntoIterator<Item = (i64, i64)>>(iter: I) -> Self {
        let mut sorted: Vec<_> = iter.into_iter().filter(|&(s, e)| s < e).collect();
        sorted.sort_unstable();
        let mut ranges: Vec<(i64, i64)> = Vec::new();
        for (s, e) in sorted {
            match ranges.last_mut() {
                Some(last) if s <= last.1 => last.1 = last.1.max(e),
                _ => ranges.push((s, e)),
            }
        }
        IntervalSet { ranges }
    }
}

impl BitOr for &IntervalSet {
    type Output = IntervalSet;
    fn bitor(self, other: &IntervalSet) -> IntervalSet {
        self.ranges.iter().chain(&other.ranges).copied().collect()
    }
}

impl BitAnd for &IntervalSet {
    type Output = IntervalSet;
    fn bitand(self, other: &IntervalSet) -> IntervalSet {
        self.ranges
            .iter()
            .flat_map(|&(s, e)| other.ranges.iter().map(move |&(os, oe)| (s.max(os), e.min(oe))))
            .collect()
    }
}

impl Sub for &IntervalSet {
    type Output = IntervalSet;
    fn sub(self, other: &IntervalSet) -> IntervalSet {
        let mut out = Vec::new();
        for &(mut s, e) in &self.ranges {
            for &(os, oe) in &other.ranges {
                out.push((s, e.min(os)));
                s = s.max(oe);
            }
            out.push((s, e));
        }
        out.into_iter().collect()
    }
}

impl fmt::Display for IntervalSet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let parts: Vec<String> = self.ranges.iter().map(|(s, e)| format!("[{s}, {e})")).collect();
        write!(f, "{{{}}}", parts.join(", "))
    }
}
