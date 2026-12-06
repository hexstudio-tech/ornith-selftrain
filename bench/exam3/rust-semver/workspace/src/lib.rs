#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Version {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
    pub pre: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Req {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    Version(String),
    Req(String),
}

impl Req {
    pub fn matches(&self, version: &Version) -> bool {
        todo!()
    }

    pub fn best<'a>(&self, versions: &'a [Version]) -> Option<&'a Version> {
        todo!()
    }
}
