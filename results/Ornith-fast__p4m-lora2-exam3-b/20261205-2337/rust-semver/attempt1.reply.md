Looking at this task, I need to implement semantic version parsing, comparison, and requirement matching.

Let me analyze the key requirements:
- `Version`: parse `MAJOR.MINOR.PATCH[-pre]`, implement `Display`, `Ord`/`PartialEq` with semver ordering
- `Req`: parse comma-separated comparators, expand `~`/`^` rules, implement `matches`/`best`
- `ParseError`: custom `Display`, equality

Here's my implementation:

src/lib.rs
```rust
use std::fmt;
use std::str::FromStr;

#[derive(Clone)]
pub struct Version {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
    pub pre: Vec<String>,
}

#[derive(PartialEq, Eq, Clone)]
pub enum ParseError {
    Version(String),
    Req(String),
}

#[derive(Clone, Copy)]
enum Op {
    Eq,
    Gt,
    Gte,
    Lt,
    Lte,
}

pub struct Req {
    comparators: Vec<(Op, Version)>,
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)?;
        if !self.pre.is_empty() {
            write!(f, "-{}", self.pre.join("."))?;
        }
        Ok(())
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::Version(text) => write!(f, "invalid version: {}", text),
            ParseError::Req(text) => write!(f, "invalid requirement: {}", text),
        }
    }
}

impl std::error::Error for ParseError {}

fn parse_num(s: &str, original: &str) -> Result<u64, ParseError> {
    if s.is_empty() {
        return Err(ParseError::Version(original.to_string()));
    }
    if !s.chars().all(|c| c.is_ascii_digit()) {
        return Err(ParseError::Version(original.to_string()));
    }
    if s.len() > 1 && s.starts_with('0') {
        return Err(ParseError::Version(original.to_string()));
    }
    s.parse::<u64>().map_err(|_| ParseError::Version(original.to_string()))
}

impl FromStr for Version {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (core, pre_part) = match s.split_once('-') {
            Some((core, pre_part)) => (core, Some(pre_part)),
            None => (s, None),
        };

        let parts: Vec<&str> = core.split('.').collect();
        if parts.len() != 3 {
            return Err(ParseError::Version(s.to_string()));
        }

        let major = parse_num(parts[0], s)?;
        let minor = parse_num(parts[1], s)?;
        let patch = parse_num(parts[2], s)?;

        let pre = match pre_part {
            Some(p) => {
                if p.is_empty() {
                    return Err(ParseError::Version(s.to_string()));
                }
                let mut result = Vec::new();
                for ident in p.split('.') {
                    if ident.is_empty() {
                        return Err(ParseError::Version(s.to_string()));
                    }
                    if !ident.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
                        return Err(ParseError::Version(s.to_string()));
                    }
                    if ident.chars().all(|c| c.is_ascii_digit()) {
                        if ident.len() > 1 && ident.starts_with('0') {
                            return Err(ParseError::Version(s.to_string()));
                        }
                    }
                    result.push(ident.to_string());
                }
                result
            }
            None => vec![],
        };

        Ok(Version {
            major,
            minor,
            patch,
            pre,
        })
    }
}

fn compare_ident(a: &str, b: &str) -> std::cmp::Ordering {
    let a_numeric = a.chars().all(|c| c.is_ascii_digit());
    let b_numeric = b.chars().all(|c| c.is_ascii_digit());
    if a_numeric && b_numeric {
        let an: u64 = a.parse().unwrap();
        let bn: u64 = b.parse().unwrap();
        an.cmp(&bn)
    } else if a_numeric && !b_numeric {
        std::cmp::Ordering::Less
    } else if !a_numeric && b_numeric {
        std::cmp::Ordering::Greater
    } else {
        a.cmp(b)
    }
}

fn compare_pre(a: &[String], b: &[String]) -> std::cmp::Ordering {
    for (x, y) in a.iter().zip(b.iter()) {
        let ord = compare_ident(x, y);
        if ord != std::cmp::Ordering::Equal {
            return ord;
        }
    }
    a.len().cmp(&b.len())
}

impl PartialEq for Version {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == std::cmp::Ordering::Equal
    }
}

impl Eq for Version {}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let core = self
            .major
            .cmp(&other.major)
            .then(self.minor.cmp(&other.minor))
            .then(self.patch.cmp(&other.patch));
        if core != std::cmp::Ordering::Equal {
            return core;
        }
        match (self.pre.is_empty(), other.pre.is_empty()) {
            (true, true) => std::cmp::Ordering::Equal,
            (true, false) => std::cmp::Ordering::Greater,
            (false, true) => std::cmp::Ordering::Less,
            (false, false) => compare_pre(&self.pre, &other.pre),
        }
    }
}

impl FromStr for Req {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut comparators = Vec::new();
        for part in s.split(',') {
            let part = part.trim();
            if part.is_empty() {
                return Err(ParseError::Req(s.to_string()));
            }

            let (op, rest) = if let Some(r) = part.strip_prefix(">=") {
                (Op::Gte, r)
            } else if let Some(r) = part.strip_prefix("<=") {
                (Op::Lte, r)
            } else if let Some(r) = part.strip_prefix(">") {
                (Op::Gt, r)
            } else if let Some(r) = part.strip_prefix("<") {
                (Op::Lt, r)
            } else if let Some(r) = part.strip_prefix("~") {
                (Op::Tilde, r)
            } else if let Some(r) = part.strip_prefix("^") {
                (Op::Caret, r)
            } else if let Some(r) = part.strip_prefix("=") {
                (Op::Eq, r)
            } else {
                (Op::Caret, part)
            };

            let version = rest
                .parse::<Version>()
                .map_err(|_| ParseError::Req(s.to_string()))?;

            for (o, v) in expand(op, &version) {
                comparators.push((o, v));
            }
        }
        Ok(Req { comparators })
    }
}

impl Req {
    pub fn matches(&self, version: &Version) -> bool {
        for (op, v) in &self.comparators {
            if !comparator_holds(op, v, version) {
                return false;
            }
        }
        if !version.pre.is_empty() {
            let has_matching_pre = self
                .comparators
                .iter()
                .any(|(_, v)| !v.pre.is_empty() && v.major == version.major && v.minor == version.minor && v.patch == version.patch);
            if !has_matching_pre {
                return false;
            }
        }
        true
    }

    pub fn best<'a>(&self, versions: &'a [Version]) -> Option<&'a Version> {
        versions
            .iter()
            .filter(|v| self.matches(v))
            .max_by(|a, b| a.cmp(b))
    }
}

fn comparator_holds(op: &Op, v: &Version, version: &Version) -> bool {
    match op {
        Op::Eq => version == v,
        Op::Gt => version > v,
        Op::Gte => version >= v,
        Op::Lt => version < v,
        Op::Lte => version <= v,
        _ => false,
    }
}

fn expand(op: Op, v: &Version) -> Vec<(Op, Version)> {
    match op {
        Op::Tilde => vec![
            (Op::Gte, v.clone()),
            (
                Op::Lt,
                Version {
                    major: v.major,
                    minor: v.minor + 1,
                    patch: 0,
                    pre: vec![],
                },
            ),
        ],
        Op::Caret => {
            let (major, minor, patch) = if v.major > 0 {
                (v.major + 1, 0, 0)
            } else if v.minor > 0 {
                (0, v.minor + 1, 0)
            } else {
                (0, 0, v.patch + 1)
            };
            vec![
                (Op::Gte, v.clone()),
                (
                    Op::Lt,
                    Version {
                        major,
                        minor,
                        patch,
                        pre: vec![],
                    },
                ),
            ]
        }
        other => vec![(other, v.clone())],
    }
}
```