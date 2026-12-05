use std::cmp::Ordering;
use std::fmt;
use std::str::FromStr;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Version {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
    pub pre: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    Version(String),
    Req(String),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ParseError::Version(t) => write!(f, "invalid version: {t}"),
            ParseError::Req(t) => write!(f, "invalid requirement: {t}"),
        }
    }
}

impl std::error::Error for ParseError {}

fn number(s: &str) -> Option<u64> {
    let ok = !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) && (s == "0" || !s.starts_with('0'));
    ok.then(|| s.parse().ok()).flatten()
}

impl FromStr for Version {
    type Err = ParseError;
    fn from_str(s: &str) -> Result<Self, ParseError> {
        let bad = || ParseError::Version(s.to_string());
        let (core, pre) = match s.split_once('-') {
            Some((c, p)) => (c, Some(p)),
            None => (s, None),
        };
        let nums: Vec<u64> = core.split('.').map(number).collect::<Option<_>>().ok_or_else(bad)?;
        let [major, minor, patch] = nums[..] else { return Err(bad()) };
        let pre: Vec<String> = match pre {
            None => vec![],
            Some(p) => p.split('.').map(String::from).collect(),
        };
        for id in &pre {
            let chars_ok = !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
            let numeric = id.bytes().all(|b| b.is_ascii_digit());
            if !chars_ok || (numeric && number(id).is_none()) {
                return Err(bad());
            }
        }
        Ok(Version { major, minor, patch, pre })
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)?;
        if !self.pre.is_empty() {
            write!(f, "-{}", self.pre.join("."))?;
        }
        Ok(())
    }
}

impl Ord for Version {
    fn cmp(&self, o: &Self) -> Ordering {
        let core = (self.major, self.minor, self.patch).cmp(&(o.major, o.minor, o.patch));
        core.then_with(|| match (self.pre.is_empty(), o.pre.is_empty()) {
            (true, true) => Ordering::Equal,
            (true, false) => Ordering::Greater,
            (false, true) => Ordering::Less,
            (false, false) => {
                for (a, b) in self.pre.iter().zip(&o.pre) {
                    let c = match (number(a), number(b)) {
                        (Some(x), Some(y)) => x.cmp(&y),
                        (Some(_), None) => Ordering::Less,
                        (None, Some(_)) => Ordering::Greater,
                        (None, None) => a.cmp(b),
                    };
                    if c != Ordering::Equal {
                        return c;
                    }
                }
                self.pre.len().cmp(&o.pre.len())
            }
        })
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Req {
    comparators: Vec<(String, Version)>,
}

fn v(major: u64, minor: u64, patch: u64) -> Version {
    Version { major, minor, patch, pre: vec![] }
}

fn holds(op: &str, w: &Version, x: &Version) -> bool {
    match op {
        "=" => x == w,
        ">" => x > w,
        ">=" => x >= w,
        "<" => x < w,
        "<=" => x <= w,
        "~" => x >= w && *x < v(w.major, w.minor + 1, 0),
        _ => {
            let upper = match (w.major, w.minor) {
                (0, 0) => v(0, 0, w.patch + 1),
                (0, m) => v(0, m + 1, 0),
                (m, _) => v(m + 1, 0, 0),
            };
            x >= w && *x < upper
        }
    }
}

impl FromStr for Req {
    type Err = ParseError;
    fn from_str(s: &str) -> Result<Self, ParseError> {
        let mut comparators = vec![];
        for part in s.split(',') {
            let part = part.trim();
            let op = [">=", "<=", "=", ">", "<", "~", "^"].into_iter().find(|o| part.starts_with(o)).unwrap_or("");
            let version = part[op.len()..].parse().map_err(|_| ParseError::Req(s.to_string()))?;
            comparators.push((if op.is_empty() { "^" } else { op }.to_string(), version));
        }
        Ok(Req { comparators })
    }
}

impl Req {
    pub fn matches(&self, x: &Version) -> bool {
        let pre_ok = x.pre.is_empty()
            || self.comparators.iter().any(|(_, w)| !w.pre.is_empty() && (w.major, w.minor, w.patch) == (x.major, x.minor, x.patch));
        pre_ok && self.comparators.iter().all(|(op, w)| holds(op, w, x))
    }

    pub fn best<'a>(&self, versions: &'a [Version]) -> Option<&'a Version> {
        versions.iter().filter(|x| self.matches(x)).max()
    }
}
