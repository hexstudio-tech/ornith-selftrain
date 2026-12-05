pub struct Version {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
    pub pre: Vec<String>,
}

pub struct Req {}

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
