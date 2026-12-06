I'll implement the semantic versioning system. Let me write the complete `src/lib.rs`.

src/lib.rs
```rust
pub struct Version {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
    pub pre: Vec<String>,
}

pub struct Req {
    comparators: Vec<Comparator>,
}

#[derive(Clone, Copy)]
enum Op {
    Eq,
    Gt,
    Ge,
    Lt,
    Le,
    Tilde,
    Caret,
}

struct Comparator {
    op: Op,
    version: Version,
}

pub enum ParseError {
    Version(String),
    Req(String),
}

// ---------- Version parsing ----------

fn parse_number(s: &str) -> Result<u64, ()> {
    if s.is_empty() {
        return Err(());
    }
    if s.len() > 1 && s.starts_with('0') {
        return Err(());
    }
    s.parse::<u64>().map_err(|_| ())
}

fn parse_core(s: &str) -> Result<(u64, u64, u64), ()> {
    let parts: Vec<&str> = s.split('.').collect();
    if parts.len() != 3 {
        return Err(());
    }
    let major = parse_number(parts[0])?;
    let minor = parse_number(parts[1])?;
    let patch = parse_number(parts[2])?;
    Ok((major, minor, patch))
}

fn is_all_digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

fn parse_pre(s: &str) -> Result<Vec<String>, ()> {
    if s.is_empty() {
        return Err(());
    }
    let mut result = Vec::new();
    for ident in s.split('.') {
        if ident.is_empty() {
            return Err(());
        }
        if !ident.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
            return Err(());
        }
        if is_all_digits(ident) {
            if ident.len() > 1 && ident.starts_with('0') {
                return Err(());
            }
            if ident.parse::<u64>().is_err() {
                return Err(());
            }
        }
        result.push(ident.to_string());
    }
    Ok(result)
}

impl Version {
    pub fn parse(s: &str) -> Result<Version, ParseError> {
        let (core, pre_part) = match s.find('-') {
            Some(idx) => (&s[..idx], Some(&s[idx + 1..])),
            None => (s, None),
        };
        let (major, minor, patch) =
            parse_core(core).map_err(|_| ParseError::Version(s.to_string()))?;
        let pre = match pre_part {
            Some(p) => parse_pre(p).map_err(|_| ParseError::Version(s.to_string()))?,
            None => Vec::new(),
        };
        Ok(Version {
            major,
            minor,
            patch,
            pre,
        })
    }
}

// ---------- Version comparison ----------

fn is_numeric(s: &str) -> bool {
    is_all_digits(s)
}

fn compare_ident(a: &str, b: &str) -> std::cmp::Ordering {
    let (an, bn) = (is_numeric(a), is_numeric(b));
    match (an, bn) {
        (true, true) => {
            let na: u64 = a.parse().unwrap();
            let nb: u64 = b.parse().unwrap();
            na.cmp(&nb)
        }
        (true, false) => std::cmp::Ordering::Less,
        (false, true) => std::cmp::Ordering::Greater,
        (false, false) => a.cmp(b),
    }
}

fn compare_pre(a: &[String], b: &[String]) -> std::cmp::Ordering {
    for (ai, bi) in a.iter().zip(b.iter()) {
        let cmp = compare_ident(ai, bi);
        if cmp != std::cmp::Ordering::Equal {
            return cmp;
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

impl Ord for Version {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let core_cmp = self
            .major
            .cmp(&other.major)
            .then(self.minor.cmp(&other.minor))
            .then(self.patch.cmp(&other.patch));
        match core_cmp {
            std::cmp::Ordering::Equal => {
                if self.pre.is_empty() && other.pre.is_empty() {
                    return std::cmp::Ordering::Equal;
                }
                if self.pre.is_empty() {
                    return std::cmp::Ordering::Greater;
                }
                if other.pre.is_empty() {
                    return std::cmp::Ordering::Less;
                }
                compare_pre(&self.pre, &other.pre)
            }
            other => other,
        }
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)?;
        if !self.pre.is_empty() {
            write!(f, "-{}", self.pre.join("."))?;
        }
        Ok(())
    }
}

// ---------- Requirement parsing ----------

fn parse_operator(s: &str) -> Result<(Op, &str), ()> {
    if let Some(rest) = s.strip_prefix(">=") {
        Ok((Op::Ge, rest))
    } else if let Some(rest) = s.strip_prefix("<=") {
        Ok((Op::Le, rest))
    } else if let Some(rest) = s.strip_prefix('>') {
        Ok((Op::Gt, rest))
    } else if let Some(rest) = s.strip_prefix('<') {
        Ok((Op::Lt, rest))
    } else if let Some(rest) = s.strip_prefix('=') {
        Ok((Op::Eq, rest))
    } else if let Some(rest) = s.strip_prefix('~') {
        Ok((Op::Tilde, rest))
    } else if let Some(rest) = s.strip_prefix('^') {
        Ok((Op::Caret, rest))
    } else {
        // No operator means caret.
        Ok((Op::Caret, s))
    }
}

impl Req {
    pub fn parse(s: &str) -> Result<Req, ParseError> {
        let mut comparators = Vec::new();
        for part in s.split(',') {
            let part = part.trim();
            if part.is_empty() {
                return Err(ParseError::Req(s.to_string()));
            }
            let (op, rest) =
                parse_operator(part).map_err(|_| ParseError::Req(s.to_string()))?;
            let version =
                Version::parse(rest).map_err(|_| ParseError::Req(s.to_string()))?;
            comparators.push(Comparator { op, version });
        }
        Ok(Req { comparators })
    }
}

fn caret_upper(v: &Version) -> Version {
    if v.major > 0 {
        Version {
            major: v.major + 1,
            minor: 0,
            patch: 0,
            pre: vec![],
        }
    } else if v.minor > 0 {
        Version {
            major: 0,
            minor: v.minor + 1,
            patch: 0,
            pre: vec![],
        }
    } else {
        Version {
            major: 0,
            minor: 0,
            patch: v.patch + 1,
            pre: vec![],
        }
    }
}

impl Comparator {
    fn applies_to(&self, version: &Version) -> bool {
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
                let upper = caret_upper(&self.version);
                version >= &self.version && version < &upper
            }
        }
    }
}

impl Req {
    pub fn matches(&self, version: &Version) -> bool {
        let pre_rule = if version.pre.is_empty() {
            true
        } else {
            self.comparators.iter().any(|c| {
                !c.version.pre.is_empty()
                    && c.version.major == version.major
                    && c.version.minor == version.minor
                    && c.version.patch == version.patch
            })
        };
        pre_rule && self.comparators.iter().all(|c| c.applies_to(version))
    }

    pub fn best<'a>(&self, versions: &'a [Version]) -> Option<&'a Version> {
        versions
            .iter()
            .filter(|v| self.matches(v))
            .max_by(|a, b| a.cmp(b))
    }
}

// ---------- ParseError ----------

impl PartialEq for ParseError {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (ParseError::Version(a), ParseError::Version(b)) => a == b,
            (ParseError::Req(a), ParseError::Req(b)) => a == b,
            _ => false,
        }
    }
}

impl Eq for ParseError {}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParseError::Version(s) => write!(f, "invalid version: {}", s),
            ParseError::Req(s) => write!(f, "invalid requirement: {}", s),
        }
    }
}

impl std::error::Error for ParseError {}
```

Let me verify my reasoning about a couple of tricky points:

1. **Version Display** — since `major/minor/patch` are stored as `u64` and input can't have leading zeros, printing them back reproduces the original. The pre-release is stored as the exact strings.

2. **Caret upper bounds** — `^1.2.3 → <2.0.0`, `^0.2.3 → <0.3.0`, `^0.0.3 → <0.0.4` ✓

3. **Pre-release gate** — a version with a pre-release only matches if some comparator's version has a pre-release *and* the same major.minor.patch, otherwise `matches` returns `false`.

4. **`best`** — filters to matching versions and returns the greatest via `Ord`.

The implementation handles all the ordering rules, leading-zero/overflow validation, and error reporting as specified.