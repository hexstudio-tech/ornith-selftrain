The tests use `.parse()` directly, so I need to implement `FromStr` for both `Version` and `Req`.

src/lib.rs
```rust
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

#[derive(Debug, Clone, PartialEq)]
pub struct Req {
    comparators: Vec<Comparator>,
}

#[derive(Debug, Clone, PartialEq)]
struct Comparator {
    op: Op,
    version: Version,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Op {
    Eq,
    Gt,
    Ge,
    Lt,
    Le,
    Tilde,
    Caret,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    Version(String),
    Req(String),
}

impl FromStr for Version {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Version, ParseError> {
        Version::parse(s)
    }
}

impl Version {
    pub fn parse(s: &str) -> Result<Version, ParseError> {
        let (core, pre_str) = match s.find('-') {
            Some(idx) => (&s[..idx], Some(&s[idx + 1..])),
            None => (s, None),
        };

        let core_parts: Vec<&str> = core.split('.').collect();
        if core_parts.len() != 3 {
            return Err(ParseError::Version(s.to_string()));
        }

        let major = parse_num(core_parts[0], s)?;
        let minor = parse_num(core_parts[1], s)?;
        let patch = parse_num(core_parts[2], s)?;

        let pre = match pre_str {
            None => Vec::new(),
            Some(p) => {
                if p.is_empty() {
                    return Err(ParseError::Version(s.to_string()));
                }
                let mut pre = Vec::new();
                for ident in p.split('.') {
                    if ident.is_empty() {
                        return Err(ParseError::Version(s.to_string()));
                    }
                    if !ident.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
                        return Err(ParseError::Version(s.to_string()));
                    }
                    if ident.chars().all(|c| c.is_ascii_digit())
                        && ident.len() > 1
                        && ident.starts_with('0')
                    {
                        return Err(ParseError::Version(s.to_string()));
                    }
                    pre.push(ident.to_string());
                }
                pre
            }
        };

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
    if !s.chars().all(|c| c.is_ascii_digit()) {
        return Err(ParseError::Version(whole.to_string()));
    }
    if s.len() > 1 && s.starts_with('0') {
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

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        match self.major.cmp(&other.major) {
            Ordering::Equal => {}
            ord => return ord,
        }
        match self.minor.cmp(&other.minor) {
            Ordering::Equal => {}
            ord => return ord,
        }
        match self.patch.cmp(&other.patch) {
            Ordering::Equal => {}
            ord => return ord,
        }
        match (self.pre.is_empty(), other.pre.is_empty()) {
            (true, true) => Ordering::Equal,
            (true, false) => Ordering::Greater,
            (false, true) => Ordering::Less,
            (false, false) => compare_pre(&self.pre, &other.pre),
        }
    }
}

fn compare_pre(a: &[String], b: &[String]) -> Ordering {
    for (x, y) in a.iter().zip(b.iter()) {
        match compare_ident(x, y) {
            Ordering::Equal => continue,
            ord => return ord,
        }
    }
    a.len().cmp(&b.len())
}

fn compare_ident(x: &str, y: &str) -> Ordering {
    let x_num = x.chars().all(|c| c.is_ascii_digit());
    let y_num = y.chars().all(|c| c.is_ascii_digit());
    match (x_num, y_num) {
        (true, true) => {
            let xn: u64 = x.parse().unwrap();
            let yn: u64 = y.parse().unwrap();
            xn.cmp(&yn)
        }
        (true, false) => Ordering::Less,
        (false, true) => Ordering::Greater,
        (false, false) => x.cmp(y),
    }
}

impl FromStr for Req {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Req, ParseError> {
        Req::parse(s)
    }
}

impl Req {
    pub fn parse(s: &str) -> Result<Req, ParseError> {
        let mut comparators = Vec::new();
        for raw in s.split(',') {
            let part = raw.trim();
            if part.is_empty() {
                return Err(ParseError::Req(s.to_string()));
            }
            let (op, ver_str) = match part.as_bytes() {
                [b'>', b'=', rest @ ..] => (Op::Ge, std::str::from_utf8(rest).unwrap()),
                [b'>', rest @ ..] => (Op::Gt, std::str::from_utf8(rest).unwrap()),
                [b'<', b'=', rest @ ..] => (Op::Le, std::str::from_utf8(rest).unwrap()),
                [b'<', rest @ ..] => (Op::Lt, std::str::from_utf8(rest).unwrap()),
                [b'=', rest @ ..] => (Op::Eq, std::str::from_utf8(rest).unwrap()),
                [b'~', rest @ ..] => (Op::Tilde, std::str::from_utf8(rest).unwrap()),
                [b'^', rest @ ..] => (Op::Caret, std::str::from_utf8(rest).unwrap()),
                _ => (Op::Caret, part),
            };
            let version = Version::parse(ver_str)
                .map_err(|_| ParseError::Req(s.to_string()))?;
            comparators.push(Comparator { op, version });
        }
        Ok(Req { comparators })
    }

    pub fn matches(&self, version: &Version) -> bool {
        for c in &self.comparators {
            if !c.matches(version) {
                return false;
            }
        }
        if !version.pre.is_empty() {
            let ok = self.comparators.iter().any(|c| {
                !c.version.pre.is_empty()
                    && c.version.major == version.major
                    && c.version.minor == version.minor
                    && c.version.patch == version.patch
            });
            if !ok {
                return false;
            }
        }
        true
    }

    pub fn best<'a>(&self, versions: &'a [Version]) -> Option<&'a Version> {
        versions.iter().filter(|v| self.matches(v)).max()
    }
}

impl Comparator {
    fn matches(&self, version: &Version) -> bool {
        match self.op {
            Op::Eq => version == &self.version,
            Op::Gt => version > &self.version,
            Op::Ge => version >= &self.version,
            Op::Lt => version < &self.version,
            Op::Le => version <= &self.version,
            Op::Tilde => {
                let upper = Version {
                    major: self.version.major,
                    minor: self.version.minor + 1,
                    patch: 0,
                    pre: vec![],
                };
                version >= &self.version && version < &upper
            }
            Op::Caret => {
                let upper = if self.version.major > 0 {
                    Version {
                        major: self.version.major + 1,
                        minor: 0,
                        patch: 0,
                        pre: vec![],
                    }
                } else if self.version.minor > 0 {
                    Version {
                        major: 0,
                        minor: self.version.minor + 1,
                        patch: 0,
                        pre: vec![],
                    }
                } else {
                    Version {
                        major: 0,
                        minor: 0,
                        patch: self.version.patch + 1,
                        pre: vec![],
                    }
                };
                version >= &self.version && version < &upper
            }
        }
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
```