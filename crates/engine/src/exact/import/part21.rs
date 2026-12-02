//! ISO 10303-21 exchange structure. Keep reference identity and complex components.
use std::collections::{BTreeMap, BTreeSet};
pub type Id = u64;
pub type R<T> = Result<T, String>;
#[derive(Debug, Clone)]
pub enum Value {
    Ref(Id),
    Integer(i64),
    Number(f64),
    Text(String),
    Enum(String),
    List(Vec<Value>),
    Typed(String, Vec<Value>),
    Omitted,
}
impl Value {
    pub fn id(&self) -> R<Id> {
        if let Self::Ref(v) = self {
            Ok(*v)
        } else {
            Err("expected an entity reference".into())
        }
    }
    pub fn num(&self) -> R<f64> {
        match self {
            Self::Number(v) => Ok(*v),
            Self::Integer(v) => Ok(*v as f64),
            _ => Err("expected a number".into()),
        }
    }
    pub fn text(&self) -> R<&str> {
        if let Self::Text(v) = self {
            Ok(v)
        } else {
            Err("expected a name".into())
        }
    }
    pub fn list(&self) -> R<&[Value]> {
        if let Self::List(v) = self {
            Ok(v)
        } else {
            Err("expected a list".into())
        }
    }
    pub fn ids(&self) -> R<Vec<Id>> {
        self.list()?.iter().map(Value::id).collect()
    }
    pub fn nums(&self) -> R<Vec<f64>> {
        self.list()?.iter().map(Value::num).collect()
    }
    pub fn flag(&self) -> R<bool> {
        match self {
            Self::Enum(s) if s == "T" => Ok(true),
            Self::Enum(s) if s == "F" => Ok(false),
            _ => Err("expected .T. or .F.".into()),
        }
    }
}
pub type Record = Vec<(String, Vec<Value>)>;
pub struct File {
    pub rows: BTreeMap<Id, Record>,
    pub normalized_uv: BTreeSet<Id>,
}
impl File {
    pub fn row(&self, id: Id) -> R<&Record> {
        self.rows
            .get(&id)
            .ok_or_else(|| format!("missing entity #{id}"))
    }
    pub fn fields(&self, id: Id, kind: &str) -> R<&[Value]> {
        self.row(id)?
            .iter()
            .find(|(k, _)| k == kind)
            .map(|(_, v)| v.as_slice())
            .ok_or_else(|| format!("expected {kind} at #{id}"))
    }
    pub fn has(&self, id: Id, kind: &str) -> bool {
        self.fields(id, kind).is_ok()
    }
    pub fn kind(&self, id: Id) -> R<&str> {
        Ok(&self.row(id)?[0].0)
    }
}
pub trait Fields {
    fn at(&self, i: usize) -> R<&Value>;
}
impl Fields for [Value] {
    fn at(&self, i: usize) -> R<&Value> {
        self.get(i)
            .ok_or_else(|| format!("missing parameter {}", i + 1))
    }
}

struct Parser<'a> {
    src: &'a [u8],
    i: usize,
}
impl Parser<'_> {
    fn peek(&self) -> u8 {
        self.src.get(self.i).copied().unwrap_or(0)
    }
    fn err(&self, msg: &str) -> String {
        format!(
            "STEP line {}: {msg}",
            1 + self.src[..self.i].iter().filter(|&&c| c == b'\n').count()
        )
    }
    fn skip(&mut self) -> R<()> {
        loop {
            while self.peek().is_ascii_whitespace() {
                self.i += 1;
            }
            if !self.src[self.i..].starts_with(b"/*") {
                return Ok(());
            }
            let len = self.src[self.i + 2..]
                .windows(2)
                .position(|p| p == b"*/")
                .ok_or_else(|| self.err("unterminated comment"))?;
            self.i += len + 4;
        }
    }
    fn eat(&mut self, c: u8) -> R<bool> {
        self.skip()?;
        if self.peek() == c {
            self.i += 1;
            Ok(true)
        } else {
            Ok(false)
        }
    }
    fn need(&mut self, c: u8) -> R<()> {
        if self.eat(c)? {
            Ok(())
        } else {
            Err(self.err(&format!("expected '{}'", c as char)))
        }
    }
    fn word(&mut self) -> R<String> {
        self.skip()?;
        let start = self.i;
        while self.peek().is_ascii_alphanumeric() || matches!(self.peek(), b'_' | b'-') {
            self.i += 1
        }
        if self.i == start {
            return Err(self.err("expected a keyword"));
        }
        Ok(String::from_utf8_lossy(&self.src[start..self.i]).to_ascii_uppercase())
    }
    fn kw(&mut self, w: &str) -> R<()> {
        if self.word()? == w {
            Ok(())
        } else {
            Err(self.err(&format!("expected {w}")))
        }
    }
    fn id(&mut self) -> R<Id> {
        self.need(b'#')?;
        let start = self.i;
        while self.peek().is_ascii_digit() {
            self.i += 1
        }
        std::str::from_utf8(&self.src[start..self.i])
            .unwrap()
            .parse()
            .map_err(|_| self.err("invalid entity number"))
    }
    fn string(&mut self) -> R<String> {
        self.need(b'\'')?;
        let mut s = String::new();
        loop {
            let b = self.peek();
            if b == 0 {
                return Err(self.err("unterminated string"));
            }
            self.i += 1;
            match b {
                b'\'' if self.peek() == b'\'' => {
                    self.i += 1;
                    s.push('\'')
                }
                b'\'' => return Ok(s),
                b'\\' if self.peek() == b'\\' => {
                    self.i += 1;
                    s.push('\\')
                }
                b'\\'
                    if self.src[self.i..].starts_with(b"X2\\")
                        || self.src[self.i..].starts_with(b"X4\\") =>
                {
                    let width = if self.src[self.i + 1] == b'2' { 4 } else { 8 };
                    self.i += 3;
                    let end = self.src[self.i..]
                        .windows(4)
                        .position(|a| a == b"\\X0\\")
                        .ok_or_else(|| self.err("unterminated Unicode escape"))?;
                    let raw = &self.src[self.i..self.i + end];
                    if raw.len() % width != 0 {
                        return Err(self.err("invalid Unicode escape length"));
                    }
                    let nums = raw
                        .chunks(width)
                        .map(|p| {
                            std::str::from_utf8(p)
                                .ok()
                                .and_then(|p| u32::from_str_radix(p, 16).ok())
                                .ok_or_else(|| self.err("invalid Unicode escape"))
                        })
                        .collect::<R<Vec<_>>>()?;
                    if width == 4 {
                        s.push_str(
                            &String::from_utf16(
                                &nums.iter().map(|n| *n as u16).collect::<Vec<_>>(),
                            )
                            .map_err(|_| self.err("invalid UTF-16"))?,
                        )
                    } else {
                        for n in nums {
                            s.push(char::from_u32(n).ok_or_else(|| self.err("invalid code point"))?)
                        }
                    }
                    self.i += end + 4;
                }
                b'\\' if self.src[self.i..].starts_with(b"X\\") && self.i + 4 <= self.src.len() => {
                    let hex = &self.src[self.i + 2..self.i + 4];
                    s.push(
                        std::str::from_utf8(hex)
                            .ok()
                            .and_then(|x| u8::from_str_radix(x, 16).ok())
                            .ok_or_else(|| self.err("invalid hex escape"))?
                            as char,
                    );
                    self.i += 4
                }
                b'\\' if self.src[self.i..].starts_with(b"PA\\") => {
                    self.i += 3;
                }
                b'\\' if self.src[self.i..].starts_with(b"S\\") => {
                    self.i += 2;
                    let c = self.peek();
                    if !(0x20..=0x7e).contains(&c) {
                        return Err(self.err("invalid STEP character escape"));
                    }
                    self.i += 1;
                    s.push(char::from(c + 128));
                }
                b'\\' => {
                    return Err(self
                        .err("unsupported STEP string escape. Use Unicode escapes for this name."))
                }
                _ if b.is_ascii() => s.push(b as char),
                // Edition 3 Part 21 also permits UTF-8. The entry point takes a valid str.
                _ => {
                    let start = self.i - 1;
                    while self.src.get(self.i).is_some_and(|b| b & 0xc0 == 0x80) {
                        self.i += 1;
                    }
                    let text = std::str::from_utf8(&self.src[start..self.i])
                        .map_err(|_| self.err("invalid UTF-8"))?;
                    s.push_str(text);
                }
            }
        }
    }
    fn args(&mut self, depth: usize) -> R<Vec<Value>> {
        if depth > 64 {
            return Err(self.err("parameter lists are nested too deeply"));
        }
        self.need(b'(')?;
        let mut v = Vec::new();
        if self.eat(b')')? {
            return Ok(v);
        }
        loop {
            self.skip()?;
            let val = match self.peek() {
                b'#' => Value::Ref(self.id()?),
                b'\'' => Value::Text(self.string()?),
                b'(' => Value::List(self.args(depth + 1)?),
                b'$' | b'*' => {
                    self.i += 1;
                    Value::Omitted
                }
                b'.' if !self.src.get(self.i + 1).is_some_and(u8::is_ascii_digit) => {
                    self.i += 1;
                    let v = self.word()?;
                    self.need(b'.')?;
                    Value::Enum(v)
                }
                n if n.is_ascii_alphabetic() => {
                    let name = self.word()?;
                    Value::Typed(name, self.args(depth + 1)?)
                }
                _ => {
                    let st = self.i;
                    while matches!(self.peek(), b'0'..=b'9' | b'.' | b'+' | b'-' | b'E' | b'e') {
                        self.i += 1
                    }
                    let raw = std::str::from_utf8(&self.src[st..self.i]).unwrap();
                    if let Ok(i) = raw.parse::<i64>() {
                        Value::Integer(i)
                    } else {
                        let v = raw
                            .parse::<f64>()
                            .ok()
                            .filter(|n| n.is_finite())
                            .ok_or_else(|| self.err("invalid numeric parameter"))?;
                        Value::Number(v)
                    }
                }
            };
            v.push(val);
            if self.eat(b')')? {
                return Ok(v);
            }
            self.need(b',')?;
        }
    }
    fn record(&mut self) -> R<Record> {
        let complex = self.eat(b'(')?;
        let mut v = Vec::new();
        loop {
            let name = self.word()?;
            if v.iter().any(|(k, _)| k == &name) {
                return Err(self.err("duplicate complex component"));
            }
            v.push((name, self.args(0)?));
            if !complex || self.eat(b')')? {
                break;
            }
        }
        self.need(b';')?;
        Ok(v)
    }
}
pub fn parse(src: &str) -> R<File> {
    let mut p = Parser {
        src: src.trim_start_matches('\u{feff}').as_bytes(),
        i: 0,
    };
    p.kw("ISO-10303-21")?;
    p.need(b';')?;
    p.kw("HEADER")?;
    p.need(b';')?;
    let mut supported = false;
    loop {
        let k = p.word()?;
        if k == "ENDSEC" {
            p.need(b';')?;
            break;
        }
        let a = p.args(0)?;
        p.need(b';')?;
        if k == "FILE_SCHEMA" {
            supported = a
                .at(0)?
                .list()?
                .iter()
                .filter_map(|v| v.text().ok())
                .map(str::to_ascii_uppercase)
                .any(|v| {
                    [
                        "AUTOMOTIVE_DESIGN",
                        "CONFIG_CONTROL_DESIGN",
                        "AP203_CONFIGURATION_CONTROLLED_3D_DESIGN_OF_MECHANICAL_PARTS_AND_ASSEMBLIES",
                        "AP242_MANAGED_MODEL_BASED_3D_ENGINEERING",
                    ]
                    .iter()
                    .any(|s| v.starts_with(s))
                });
        }
    }
    if !supported {
        return Err(
            "This STEP schema is unsupported. Export an AP203, AP214 or AP242 solid model.".into(),
        );
    }
    p.kw("DATA")?;
    p.need(b';')?;
    let mut rows = BTreeMap::new();
    let mut normalized_uv = BTreeSet::new();
    while {
        p.skip()?;
        p.peek() == b'#'
    } {
        let id = p.id()?;
        p.need(b'=')?;
        let mut row = p.record()?;
        super::spline_form::expand(&mut row, id, &mut normalized_uv);
        if rows.insert(id, row).is_some() {
            return Err(p.err(&format!("entity #{id} occurs twice")));
        }
    }
    p.kw("ENDSEC")?;
    p.need(b';')?;
    p.kw("END-ISO-10303-21")?;
    p.need(b';')?;
    p.skip()?;
    if p.i != p.src.len() {
        return Err(p.err("unexpected text after the exchange structure"));
    }
    Ok(File {
        rows,
        normalized_uv,
    })
}
