use std::collections::BTreeMap;
use std::fmt;
use std::ops::Index;

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Null,
    Bool(bool),
    Int(i64),
    Str(String),
    List(Vec<Value>),
    Map(BTreeMap<String, Value>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PathError {
    NotAContainer(String),
    BadIndex(String),
}

impl fmt::Display for PathError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            PathError::NotAContainer(p) => write!(f, "not a container: {p}"),
            PathError::BadIndex(p) => write!(f, "bad index: {p}"),
        }
    }
}

impl std::error::Error for PathError {}

impl From<bool> for Value {
    fn from(b: bool) -> Value {
        Value::Bool(b)
    }
}
impl From<i64> for Value {
    fn from(n: i64) -> Value {
        Value::Int(n)
    }
}
impl From<i32> for Value {
    fn from(n: i32) -> Value {
        Value::Int(n as i64)
    }
}
impl From<&str> for Value {
    fn from(s: &str) -> Value {
        Value::Str(s.to_string())
    }
}
impl From<String> for Value {
    fn from(s: String) -> Value {
        Value::Str(s)
    }
}
impl<T: Into<Value>> From<Vec<T>> for Value {
    fn from(v: Vec<T>) -> Value {
        Value::List(v.into_iter().map(Into::into).collect())
    }
}
impl<T: Into<Value>> From<Option<T>> for Value {
    fn from(o: Option<T>) -> Value {
        o.map_or(Value::Null, Into::into)
    }
}

fn parts(path: &str) -> Vec<&str> {
    if path.is_empty() { vec![] } else { path.split('.').collect() }
}

impl Value {
    pub fn get(&self, path: &str) -> Option<&Value> {
        let mut v = self;
        for p in parts(path) {
            v = match v {
                Value::Map(m) => m.get(p)?,
                Value::List(l) => l.get(p.parse::<usize>().ok()?)?,
                _ => return None,
            };
        }
        Some(v)
    }

    pub fn get_mut(&mut self, path: &str) -> Option<&mut Value> {
        let mut v = self;
        for p in parts(path) {
            v = match v {
                Value::Map(m) => m.get_mut(p)?,
                Value::List(l) => l.get_mut(p.parse::<usize>().ok()?)?,
                _ => return None,
            };
        }
        Some(v)
    }

    pub fn set(&mut self, path: &str, value: impl Into<Value>) -> Result<(), PathError> {
        let ps = parts(path);
        let mut v = self;
        for (i, p) in ps.iter().enumerate() {
            let prefix = ps[..=i].join(".");
            let last = i + 1 == ps.len();
            v = match v {
                Value::Map(m) => m.entry(p.to_string()).or_insert_with(|| Value::Map(BTreeMap::new())),
                Value::List(l) => {
                    let k = p.parse::<usize>().map_err(|_| PathError::BadIndex(prefix.clone()))?;
                    if k == l.len() {
                        l.push(Value::Map(BTreeMap::new()));
                    }
                    l.get_mut(k).ok_or(PathError::BadIndex(prefix))?
                }
                _ => return Err(PathError::NotAContainer(ps[..i].join("."))),
            };
            if last {
                break;
            }
        }
        *v = value.into();
        Ok(())
    }

    pub fn merge(&mut self, other: Value) {
        match (self, other) {
            (Value::Map(a), Value::Map(b)) => {
                for (k, v) in b {
                    match a.get_mut(&k) {
                        Some(x) => x.merge(v),
                        None => {
                            a.insert(k, v);
                        }
                    }
                }
            }
            (s, o) => *s = o,
        }
    }
}

static NULL: Value = Value::Null;

impl Index<&str> for Value {
    type Output = Value;
    fn index(&self, k: &str) -> &Value {
        match self {
            Value::Map(m) => m.get(k).unwrap_or(&NULL),
            _ => &NULL,
        }
    }
}

impl Index<usize> for Value {
    type Output = Value;
    fn index(&self, i: usize) -> &Value {
        match self {
            Value::List(l) => l.get(i).unwrap_or(&NULL),
            _ => &NULL,
        }
    }
}

fn quote(s: &str, f: &mut fmt::Formatter) -> fmt::Result {
    f.write_str("\"")?;
    for c in s.chars() {
        match c {
            '"' => f.write_str("\\\"")?,
            '\\' => f.write_str("\\\\")?,
            '\n' => f.write_str("\\n")?,
            c => write!(f, "{c}")?,
        }
    }
    f.write_str("\"")
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Value::Null => f.write_str("null"),
            Value::Bool(b) => write!(f, "{b}"),
            Value::Int(n) => write!(f, "{n}"),
            Value::Str(s) => quote(s, f),
            Value::List(l) => {
                f.write_str("[")?;
                for (i, x) in l.iter().enumerate() {
                    if i > 0 {
                        f.write_str(",")?;
                    }
                    write!(f, "{x}")?;
                }
                f.write_str("]")
            }
            Value::Map(m) => {
                f.write_str("{")?;
                for (i, (k, x)) in m.iter().enumerate() {
                    if i > 0 {
                        f.write_str(",")?;
                    }
                    quote(k, f)?;
                    write!(f, ":{x}")?;
                }
                f.write_str("}")
            }
        }
    }
}
