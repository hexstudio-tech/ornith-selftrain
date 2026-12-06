Looking at this task, I need to implement semantic version parsing, comparison, requirement parsing, matching, and selection.

Let me work through the key parts:
- `Version`: parse `MAJOR.MINOR.PATCH[-pre]`, validate leading zeros/u64/identifier chars, implement semver `Ord`, and `Display`.
- `Req`: parse comma-separated comparators with operators, expand `~`/`^`, implement `matches` (with the pre-release rule) and `best`.

src/lib.rs
```rust
use std::cmp::Ordering;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Version {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
    pub pre: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Req {
    comparators: Vec<(Op, Version)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Op {
    Eq,
    Gt,
    Gte,
    Lt,
    Lte,
    Tilde,
    Caret,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    Version(String),
    Req(String),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::Version(t) => write!(f, "invalid version: {}", t),
            ParseError::Req(t) => write!(f, "invalid requirement: {}", t),
        }
    }
}

impl Version {
    pub fn parse(s: &str) -> Result<Version, ParseError> {
        let (core, pre_str) = match s.split_once('-') {
            Some((c, p)) => (c, Some(p)),
            None => (s, None),
        };

        let parts: Vec<&str> = core.split('.').collect();
        if parts.len() != 3 {
            return Err(ParseError::Version(s.to_string()));
        }

        let major = parse_num(parts[0], s)?;
        let minor = parse_num(parts[1], s)?;
        let patch = parse_num(parts[2], s)?;

        let mut pre = Vec::new();
        if let Some(p) = pre_str {
            if p.is_empty() {
                return Err(ParseError::Version(s.to_string()));
            }
            for ident in p.split('.') {
                if ident.is_empty() {
                    return Err(ParseError::Version(s.to_string()));
                }
                if !ident.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
                    return Err(ParseError::Version(s.to_string()));
                }
                if ident.bytes().all(|b| b.is_ascii_digit()) {
                    if ident.len() > 1 && ident.as_bytes()[0] == b'0' {
                        return Err(ParseError::Version(s.to_string()));
                    }
                    if ident.parse::<u64>().is_err() {
                        return Err(ParseError::Version(s.to_string()));
                    }
                }
                pre.push(ident.to_string());
            }
        }

        Ok(Version {
            major,
            minor,
            patch,
            pre,
        })
    }
}

fn parse_num(s: &str, whole: &str) -> Result<u64, ParseError> {
    if s.is_empty() {
        return Err(ParseError::Version(whole.to_string()));
    }
    if s.len() > 1 && s.as_bytes()[0] == b'0' {
        return Err(ParseError::Version(whole.to_string()));
    }
    s.parse::<u64>()
        .map_err(|_| ParseError::Version(whole.to_string()))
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

impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        self.major
            .cmp(&other.major)
            .then(self.minor.cmp(&other.minor))
            .then(self.patch.cmp(&other.patch))
            .then_with(|| cmp_pre(&self.pre, &other.pre))
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn cmp_pre(a: &[String], b: &[String]) -> Ordering {
    let ae = a.is_empty();
    let be = b.is_empty();
    if ae && be {
        return Ordering::Equal;
    }
    if ae {
        return Ordering::Greater;
    }
    if be {
        return Ordering::Less;
    }
    for (x, y) in a.iter().zip(b.iter()) {
        let c = cmp_ident(x, y);
        if c != Ordering::Equal {
            return c;
        }
    }
    a.len().cmp(&b.len())
}

fn cmp_ident(a: &str, b: &str) -> Ordering {
    let an = a.bytes().all(|b| b.is_ascii_digit());
    let bn = b.bytes().all(|b| b.is_ascii_digit());
    match (an, bn) {
        (true, true) => a.parse::<u64>().unwrap().cmp(&b.parse::<u64>().unwrap()),
        (true, false) => Ordering::Less,
        (false, true) => Ordering::Greater,
        (false, false) => a.cmp(b),
    }
}

impl Req {
    pub fn parse(s: &str) -> Result<Req, ParseError> {
        let mut comparators = Vec::new();
        for part in s.split(',') {
            let trimmed = part.trim();
            if trimmed.is_empty() {
                return Err(ParseError::Req(s.to_string()));
            }

            let (op, ver_str) = if let Some(rest) = trimmed.strip_prefix(">=") {
                (Op::Gte, rest)
            } else if let Some(rest) = trimmed.strip_prefix("<=") {
                (Op::Lte, rest)
            } else if let Some(rest) = trimmed.strip_prefix("~") {
                (Op::Tilde, rest)
            } else if let Some(rest) = trimmed.strip_prefix("^") {
                (Op::Caret, rest)
            } else if let Some(rest) = trimmed.strip_prefix("=") {
                (Op::Eq, rest)
            } else if let Some(rest) = trimmed.strip_prefix(">") {
                (Op::Gt, rest)
            } else if let Some(rest) = trimmed.strip_prefix("<") {
                (Op::Lt, rest)
            } else {
                (Op::Caret, trimmed)
            };

            let ver = Version::parse(ver_str).map_err(|_| ParseError::Req(s.to_string()))?;
            comparators.push((op, ver));
        }

        Ok(Req { comparators })
    }

    pub fn matches(&self, version: &Version) -> bool {
        for (op, target) in &self.comparators {
            if !op_holds(op, version, target) {
                return false;
            }
        }

        if !version.pre.is_empty() {
            let has_matching_pre = self
                .comparators
                .iter()
                .any(|(_, t)| !t.pre.is_empty() && t.major == version.major && t.minor == version.minor && t.patch == version.patch);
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

fn op_holds(op: &Op, version: &Version, target: &Version) -> bool {
    match op {
        Op::Eq => version == target,
        Op::Gt => version > target,
        Op::Gte => version >= target,
        Op::Lt => version < target,
        Op::Lte => version <= target,
        Op::Tilde => {
            let upper = Version {
                major: target.major,
                minor: target.minor + 1,
                patch: 0,
                pre: vec![],
            };
            version >= target && version < upper
        }
        Op::Caret => {
            let upper = match (target.major, target.minor) {
                (0, 0) => Version {
                    major: 0,
                    minor: 0,
                    patch: target.patch + 1,
                    pre: vec![],
                },
                (0, _) => Version {
                    major: 0,
                    minor: target.minor + 1,
                    patch: 0,
                    pre: vec![],
                },
                _ => Version {
                    major: target.major + 1,
                    minor: 0,
                    patch: 0,
                    pre: vec![],
                },
            };
            version >= target && version < upper
        }
    }
}
```