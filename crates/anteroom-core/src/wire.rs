//! The tracer uses the repository's existing Node codec and validators offline.
//! The private decoder consumes only trusted output from wire.cjs.
use std::{
    collections::BTreeMap,
    fmt,
    io::{self, BufRead, BufReader, Read, Write},
    ops::Index,
    process::{Child, ChildStdout, Command, Stdio},
    sync::Mutex,
};

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct Error(pub &'static str);
pub type Result<T> = std::result::Result<T, Error>;
impl From<io::Error> for Error {
    fn from(_: io::Error) -> Self {
        Self("I/O failure")
    }
}
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}
impl std::error::Error for Error {}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub enum V {
    #[default]
    Null,
    Bool(bool),
    Int(i64),
    Text(String),
    Array(Vec<V>),
    Object(BTreeMap<String, V>),
}
impl From<&str> for V {
    fn from(s: &str) -> Self {
        Self::Text(s.into())
    }
}
impl From<String> for V {
    fn from(s: String) -> Self {
        Self::Text(s)
    }
}
impl From<&V> for V {
    fn from(v: &V) -> Self {
        v.clone()
    }
}
impl From<i64> for V {
    fn from(n: i64) -> Self {
        Self::Int(n)
    }
}
impl From<bool> for V {
    fn from(b: bool) -> Self {
        Self::Bool(b)
    }
}
impl From<Vec<V>> for V {
    fn from(a: Vec<V>) -> Self {
        Self::Array(a)
    }
}
impl Index<&str> for V {
    type Output = V;
    fn index(&self, k: &str) -> &V {
        if let Self::Object(m) = self {
            m.get(k).unwrap_or(&V::Null)
        } else {
            &V::Null
        }
    }
}

#[macro_export]
macro_rules! obj {
    ($($k:expr => $v:expr),* $(,)?) => { $crate::V::object()$(.with($k,$v))* };
}

impl V {
    pub fn object() -> Self {
        Self::Object(BTreeMap::new())
    }
    pub fn with(mut self, k: &str, v: impl Into<V>) -> Self {
        if let Self::Object(m) = &mut self {
            m.insert(k.into(), v.into());
        }
        self
    }
    pub fn without(mut self, k: &str) -> Self {
        if let Self::Object(m) = &mut self {
            m.remove(k);
        }
        self
    }
    pub fn s(&self) -> &str {
        if let Self::Text(s) = self { s } else { "" }
    }
    pub fn n(&self) -> i64 {
        if let Self::Int(n) = self { *n } else { -1 }
    }
    pub fn list(&self) -> &[V] {
        if let Self::Array(a) = self { a } else { &[] }
    }
    pub fn yes(&self) -> bool {
        self == &Self::Bool(true)
    }
    pub fn has(&self, k: &str) -> bool {
        matches!(self, Self::Object(m) if m.contains_key(k))
    }
    pub fn hash(&self) -> Result<String> {
        Ok(request("hash", &self.to_string(), None)?.s().into())
    }
}
fn quote(s: &str, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "\"")?;
    for c in s.chars() {
        match c {
            '"' | '\\' => write!(f, "\\{c}")?,
            '\n' => write!(f, "\\n")?,
            '\r' => write!(f, "\\r")?,
            '\t' => write!(f, "\\t")?,
            '\x08' => write!(f, "\\b")?,
            '\x0c' => write!(f, "\\f")?,
            '\0'..='\x1f' => write!(f, "\\u{:04x}", c as u32)?,
            _ => write!(f, "{c}")?,
        }
    }
    write!(f, "\"")
}
impl fmt::Display for V {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Null => f.write_str("null"),
            Self::Bool(b) => write!(f, "{b}"),
            Self::Int(i) => write!(f, "{i}"),
            Self::Text(s) => quote(s, f),
            Self::Array(a) => {
                f.write_str("[")?;
                for (i, v) in a.iter().enumerate() {
                    if i > 0 {
                        f.write_str(",")?;
                    }
                    write!(f, "{v}")?;
                }
                f.write_str("]")
            }
            Self::Object(m) => {
                f.write_str("{")?;
                for (i, (k, v)) in m.iter().enumerate() {
                    if i > 0 {
                        f.write_str(",")?;
                    }
                    quote(k, f)?;
                    write!(f, ":{v}")?;
                }
                f.write_str("}")
            }
        }
    }
}
struct Codec {
    child: Child,
    out: BufReader<ChildStdout>,
}
impl Codec {
    fn new() -> Result<Self> {
        let mut child = Command::new("node")
            .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/wire.cjs"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        Ok(Self {
            out: BufReader::new(child.stdout.take().unwrap()),
            child,
        })
    }
    fn number(&mut self) -> Result<i64> {
        let mut buf = Vec::new();
        self.out.read_until(b':', &mut buf)?;
        buf.pop();
        std::str::from_utf8(&buf)
            .ok()
            .and_then(|s| s.parse().ok())
            .ok_or(Error("codec failure"))
    }
    fn read(&mut self) -> Result<V> {
        let mut tag = [0];
        self.out.read_exact(&mut tag)?;
        Ok(match tag[0] {
            b'n' => V::Null,
            b't' => true.into(),
            b'f' => false.into(),
            b'i' => self.number()?.into(),
            b's' => {
                let mut buf = vec![0; self.number()? as usize];
                self.out.read_exact(&mut buf)?;
                String::from_utf8(buf)
                    .map_err(|_| Error("invalid text"))?
                    .into()
            }
            b'a' => V::Array(
                (0..self.number()?)
                    .map(|_| self.read())
                    .collect::<Result<_>>()?,
            ),
            b'o' => {
                let mut m = BTreeMap::new();
                for _ in 0..self.number()? {
                    m.insert(self.read()?.s().into(), self.read()?);
                }
                V::Object(m)
            }
            _ => return Err(Error("refused")),
        })
    }
}
fn request(op: &str, raw: &str, cursor: Option<i64>) -> Result<V> {
    static CODEC: Mutex<Option<Codec>> = Mutex::new(None);
    let mut guard = CODEC.lock().map_err(|_| Error("codec failure"))?;
    if guard.is_none() {
        *guard = Some(Codec::new()?);
    }
    let c = guard.as_mut().unwrap();
    let line = V::Array(vec![
        op.into(),
        cursor.map(V::Int).unwrap_or_default(),
        raw.into(),
    ]);
    writeln!(c.child.stdin.as_mut().unwrap(), "{line}")?;
    c.read()
}
pub fn parse(raw: &str) -> Result<V> {
    request("parse", raw, None)
}
pub fn check(name: &str, v: &V) -> Result<()> {
    validate(name, v, None)
}
pub fn validate(name: &str, v: &V, previous: Option<i64>) -> Result<()> {
    if request(name, &v.to_string(), previous)?.yes() {
        Ok(())
    } else {
        Err(Error("refused"))
    }
}

pub(crate) fn timestamp_ms(v: &V) -> Result<i64> {
    Ok(request("timestamp", &v.to_string(), None)?.n())
}
pub fn current(expires: &V, now: &str) -> Result<bool> {
    Ok(timestamp_ms(expires)? > timestamp_ms(&now.into())?)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn decision_hash_vector() {
        let v = parse(r#"{ "scope": "one-shot", "choice": "allow" }"#).unwrap();
        assert_eq!(v.to_string(), r#"{"choice":"allow","scope":"one-shot"}"#);
        assert_eq!(
            v.hash().unwrap(),
            "45bf8cc366f331d11f351300d5ad5fcea4c3aa571879ab210352f1d659f919c7"
        );
    }
    #[test]
    fn refuse_unsafe_numbers_and_unknown_schemas() {
        assert!(parse("9007199254740992").is_err());
        assert!(parse("0.01").is_err());
        assert!(check("unknown", &V::object()).is_err());
    }
}
