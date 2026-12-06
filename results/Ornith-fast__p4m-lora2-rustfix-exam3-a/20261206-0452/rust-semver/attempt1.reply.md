Looking at this task, I need to implement semantic version parsing, comparison, and requirement matching.

Let me carefully work through the logic:
- **Version**: parse `MAJOR.MINOR.PATCH[-pre]`, validate no leading zeros, valid chars, u64 bounds
- **Comparison**: semver order with pre-release rules
- **Req**: parse comparators, expand `~`/`^`, apply pre-release matching rule

Here's my implementation:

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
    comparators: Vec<Comparator>,
}

#[derive(Debug, Clone, PartialEq)]
struct Comparator {
    op: Op,
    version: Version,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Op {
    Eq,
    Gt,
    Ge,
    Lt,
    Le,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    Version(String),
    Req(String),
}

impl Version {
    pub fn parse(s: &str) -> Result<Version, ParseError> {
        let (core, pre_str) = match s.split_once('-') {
            Some((core, pre)) => (core, Some(pre)),
            None => (s, None),
        };

        let parts: Vec<&str> = core.split('.').collect();
        if parts.len() != 3 {
            return Err(ParseError::Version(s.to_string()));
        }

        let major = parse_num(parts[0], s)?;
        let minor = parse_num(parts[1], s)?;
        let patch = parse_num(parts[2], s)?;

        let pre = match pre_str {
            Some(p) => {
                if p.is_empty() {
                    return Err(ParseError::Version(s.to_string()));
                }
                p.split('.')
                    .map(|ident| parse_pre_ident(ident, s))
                    .collect::<Result<Vec<_>, _>>()?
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
    s.parse::<u64>().map_err(|_| ParseError::Version(whole.to_string()))
}

fn parse_pre_ident(s: &str, whole: &str) -> Result<String, ParseError> {
    if s.is_empty() {
        return Err(ParseError::Version(whole.to_string()));
    }
    for c in s.chars() {
        if !c.is_ascii_alphanumeric() && c != '-' {
            return Err(ParseError::Version(whole.to_string()));
        }
    }
    if s.chars().all(|c| c.is_ascii_digit()) && s.len() > 1 && s.starts_with('0') {
        return Err(ParseError::Version(whole.to_string()));
    }
    Ok(s.to_string())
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

impl PartialEq for Version {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Version {}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        match self.major.cmp(&other.major) {
            Ordering::Equal => {}
            o => return o,
        }
        match self.minor.cmp(&other.minor) {
            Ordering::Equal => {}
            o => return o,
        }
        match self.patch.cmp(&other.patch) {
            Ordering::Equal => {}
            o => return o,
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
            o => return o,
        }
    }
    a.len().cmp(&b.len())
}

fn compare_ident(x: &str, y: &str) -> Ordering {
    let x_num = x.chars().all(|c| c.is_ascii_digit());
    let y_num = y.chars().all(|c| c.is_ascii_digit());
    if x_num && y_num {
        let xn: u64 = x.parse().unwrap();
        let yn: u64 = y.parse().unwrap();
        xn.cmp(&yn)
    } else if x_num && !y_num {
        Ordering::Less
    } else if !x_num && y_num {
        Ordering::Greater
    } else {
        x.cmp(y)
    }
}

impl Req {
    pub fn parse(s: &str) -> Result<Req, ParseError> {
        let mut comparators = Vec::new();
        for part in s.split(',') {
            comparators.push(parse_comparator(part, s)?);
        }
        Ok(Req { comparators })
    }

    pub fn matches(&self, version: &Version) -> bool {
        for c in &self.comparators {
            for (op, v) in c.expand() {
                if !op_matches(op, v, version) {
                    return false;
                }
            }
        }

        if !version.pre.is_empty() {
            let ok = self
                .comparators
                .iter()
                .any(|c| !c.version.pre.is_empty() && same_core(&c.version, version));
            if !ok {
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

impl Comparator {
    fn expand(&self) -> Vec<(Op, Version)> {
        match self.op {
            Op::Ge | Op::Le | Op::Gt | Op::Lt | Op::Eq => vec![(self.op, self.version.clone())],
            Op::Ge | Op::Le | Op::Gt | Op::Lt | Op::Eq => vec![(self.op, self.version.clone())],
        }
    }
}

fn op_matches(op: Op, v: &Version, version: &Version) -> bool {
    match op {
        Op::Eq => version == v,
        Op::Gt => version > v,
        Op::Ge => version >= v,
        Op::Lt => version < v,
        Op::Le => version <= v,
    }
}

fn same_core(a: &Version, b: &Version) -> bool {
    a.major == b.major && a.minor == b.minor && a.patch == b.patch
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::Version(s) => write!(f, "invalid version: {}", s),
            ParseError::Req(s) => write!(f, "invalid requirement: {}", s),
        }
    }
}

impl fmt::Display for Req {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut first = true;
        for c in &self.comparators {
            if !first {
                write!(f, ", ")?;
            }
            first = false;
            write!(f, "{}", c.version)?;
        }
        Ok(())
    }
}

impl fmt::Display for Comparator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self.op {
            Op::Eq => "=",
            Op::Gt => ">",
            Op::Ge => ">=",
            Op::Lt => "<",
            Op::Le => "<=",
        };
        write!(f, "{}{}", s, self.version)
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.major, self.minor)?;
        write!(f, ".{}", self.patch)?;
        if !self.pre.is_empty() {
            write!(f, "-{}", self.pre.join("."))?;
        }
        Ok(())
    }
}

impl std::error::Error for ParseError {}
```

Wait, I have duplicate/mismatched code. Let me rewrite `Req::parse` and `Comparator::expand` correctly, since I forgot to actually expand `~` and `^`. Let me provide the corrected complete file:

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
    comparators: Vec<Comparator>,
}

#[derive(Debug, Clone, PartialEq)]
struct Comparator {
    op: Op,
    version: Version,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Op {
    Eq,
    Gt,
    Ge,
    Lt,
    Le,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    Version(String),
    Req(String),
}

impl Version {
    pub fn parse(s: &str) -> Result<Version, ParseError> {
        let (core, pre_str) = match s.split_once('-') {
            Some((core, pre)) => (core, Some(pre)),
            None => (s, None),
        };

        let parts: Vec<&str> = core.split('.').collect();
        if parts.len() != 3 {
            return Err(ParseError::Version(s.to_string()));
        }

        let major = parse_num(parts[0], s)?;
        let minor = parse_num(parts[1], s)?;
        let patch = parse_num(parts[2], s)?;

        let pre = match pre_str {
            Some(p) => {
                if p.is_empty() {
                    return Err(ParseError::Version(s.to_string()));
                }
                p.split('.')
                    .map(|ident| parse_pre_ident(ident, s))
                    .collect::<Result<Vec<_>, _>>()?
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
    s.parse::<u64>().map_err(|_| ParseError::Version(whole.to_string()))
}

fn parse_pre_ident(s: &str, whole: &str) -> Result<String, ParseError> {
    if s.is_empty() {
        return Err(ParseError::Version(whole.to_string()));
    }
    for c in s.chars() {
        if !c.is_ascii_alphanumeric() && c != '-' {
            return Err(ParseError::Version(whole.to_string()));
        }
    }
    if s.chars().all(|c| c.is_ascii_digit()) && s.len() > 1 && s.starts_with('0') {
        return Err(ParseError::Version(whole.to_string()));
    }
    Ok(s.to_string())
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.major, self.minor)?;
        write!(f, ".{}", self.patch)?;
        if !self.pre.is_empty() {
            write!(f, "-{}", self.pre.join("."))?;
        }
        Ok(())
    }
}

impl PartialEq for Version {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Version {}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        match self.major.cmp(&other.major) {
            Ordering::Equal => {}
            o => return o,
        }
        match self.minor.cmp(&other.minor) {
            Ordering::Equal => {}
            o => return o,
        }
        match self.patch.cmp(&other.patch) {
            Ordering::Equal => {}
            o => return o,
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
            o => return o,
        }
    }
    a.len().cmp(&b.len())
}

fn compare_ident(x: &str, y: &str) -> Ordering {
    let x_num = x.chars().all(|c| c.is_ascii_digit());
    let y_num = y.chars().all(|c| c.is_ascii_digit());
    if x_num && y_num {
        let xn: u64 = x.parse().unwrap();
        let yn: u64 = y.parse().unwrap();
        xn.cmp(&yn)
    } else if x_num && !y_num {
        Ordering::Less
    } else if !x_num && y_num {
        Ordering::Greater
    } else {
        x.cmp(y)
    }
}

impl Req {
    pub fn parse(s: &str) -> Result<Req, ParseError> {
        let mut comparators = Vec::new();
        for part in s.split(',') {
            comparators.push(parse_comparator(part, s)?);
        }
        Ok(Req { comparators })
    }

    pub fn matches(&self, version: &Version) -> bool {
        for c in &self.comparators {
            for (op, v) in c.expand() {
                if !op_matches(op, &v, version) {
                    return false;
                }
            }
        }

        if !version.pre.is_empty() {
            let ok = self
                .comparators
                .iter()
                .any(|c| !c.version.pre.is_empty() && same_core(&c.version, version));
            if !ok {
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

impl Comparator {
    fn expand(&self) -> Vec<(Op, Version)> {
        match self.op {
            Op::Ge | Op::Le | Op::Gt | Op::Lt | Op::Eq => {
                vec![(self.op, self.version.clone())]
            }
            Op::Tilde => vec![
                (Op::Ge, self.version.clone()),
                (
                    Op::Lt,
                    Version {
                        major: self.version.major,
                        minor: self.version.minor.saturating_add(1),
                        patch: 0,
                        pre: vec![],
                    },
                ),
            ],
            Op::Caret => {
                let (maj, min) = (self.version.major, self.version.minor);
                let (pmaj, pmin) = if maj == 0 {
                    (0, if min == 0 { self.version.patch + 1 } else { min + 1 })
                } else {
                    (maj + 1, 0)
                };
                vec![
                    (Op::Ge, self.version.clone()),
                    (
                        Op::Lt,
                        Version {
                            major: pmaj,
                            minor: pmin,
                            patch: 0,
                            pre: vec![],
                        },
                    ),
                ]
            }
        }
    }
}

fn op_matches(op: Op, v: &Version, version: &Version) -> bool {
    match op {
        Op::Eq => version == v,
        Op::Gt => version > v,
        Op::Ge => version >= v,
        Op::Lt => version < v,
        Op::Le => version <= v,
    }
}

fn same_core(a: &Version, b: &Version) -> bool {
    a.major == b.major && a.minor == b.minor && a.patch == b.patch
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::Version(s) => write!(f, "invalid version: {}", s),
            ParseError::Req(s) => write!(f, "invalid requirement: {}", s),
        }
    }
}

impl std::error::Error for ParseError {}
```

The key design decisions:
- **`Comparator::expand`** turns `~` into `>=v, <(maj).(min+1).0` and `^` into the appropriate upper bound depending on whether major/minor are zero.
- **`matches`** checks all expanded comparators, then applies the pre-release rule: if the tested version has a pre-release, at least one *written* comparator must carry a pre-release with matching major/minor/patch.
- **`best`** filters to matching versions and takes the maximum using the `Ord` impl.
- **Errors** carry the whole input text and `Display` produces the required `invalid version:` / `invalid requirement:` prefixes.