//! Owned JSON documents for structured readers and schema validation.
use super::{lexer::Cursor, number::parse_number, string::parse_string};
use std::{
    collections::BTreeMap,
    fmt, io,
    ops::{Index, IndexMut},
};

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Null,
    Bool(bool),
    Number(String),
    String(String),
    Array(Vec<Value>),
    Object(BTreeMap<String, Value>),
}
pub type Error = io::Error;
fn invalid(s: impl ToString) -> Error {
    Error::new(io::ErrorKind::InvalidData, s.to_string())
}
impl Value {
    pub fn as_str(&self) -> Option<&str> {
        if let Self::String(x) = self {
            Some(x)
        } else {
            None
        }
    }
    pub fn as_f64(&self) -> Option<f64> {
        if let Self::Number(x) = self {
            x.parse().ok()
        } else {
            None
        }
    }
    pub fn as_u64(&self) -> Option<u64> {
        if let Self::Number(x) = self {
            x.parse().ok()
        } else {
            None
        }
    }
    pub fn as_i64(&self) -> Option<i64> {
        if let Self::Number(x) = self {
            x.parse().ok()
        } else {
            None
        }
    }
    pub fn as_array(&self) -> Option<&Vec<Self>> {
        if let Self::Array(x) = self {
            Some(x)
        } else {
            None
        }
    }
    pub fn as_array_mut(&mut self) -> Option<&mut Vec<Self>> {
        if let Self::Array(x) = self {
            Some(x)
        } else {
            None
        }
    }
    pub fn as_object(&self) -> Option<&BTreeMap<String, Self>> {
        if let Self::Object(x) = self {
            Some(x)
        } else {
            None
        }
    }
    pub fn is_string(&self) -> bool {
        self.as_str().is_some()
    }
    pub fn is_array(&self) -> bool {
        self.as_array().is_some()
    }
    pub fn get(&self, k: &str) -> Option<&Self> {
        self.as_object()?.get(k)
    }
    pub fn pointer(&self, path: &str) -> Option<&Self> {
        if path.is_empty() {
            return Some(self);
        }
        let mut v = self;
        for k in path.strip_prefix('/')?.split('/') {
            v = match v {
                Self::Array(a) => a.get(k.parse::<usize>().ok()?)?,
                _ => v.get(&k.replace("~1", "/").replace("~0", "~"))?,
            };
        }
        Some(v)
    }
}
impl Index<&str> for Value {
    type Output = Self;
    fn index(&self, k: &str) -> &Self {
        self.get(k).unwrap_or(&Self::Null)
    }
}
impl IndexMut<&str> for Value {
    fn index_mut(&mut self, k: &str) -> &mut Self {
        if let Self::Object(m) = self {
            m.entry(k.to_string()).or_insert(Self::Null)
        } else {
            panic!("expected object")
        }
    }
}
impl Index<usize> for Value {
    type Output = Self;
    fn index(&self, k: usize) -> &Self {
        self.as_array()
            .and_then(|a| a.get(k))
            .unwrap_or(&Self::Null)
    }
}
impl PartialEq<&str> for Value {
    fn eq(&self, x: &&str) -> bool {
        self.as_str() == Some(*x)
    }
}
impl PartialEq<String> for Value {
    fn eq(&self, x: &String) -> bool {
        self.as_str() == Some(x)
    }
}
pub trait Encode {
    fn encode(&self) -> Value;
}
pub trait Decode: Sized {
    fn decode(value: Value) -> Result<Self, Error>;
}
impl Encode for Value {
    fn encode(&self) -> Value {
        self.clone()
    }
}
impl Decode for Value {
    fn decode(v: Value) -> Result<Self, Error> {
        Ok(v)
    }
}
impl Encode for str {
    fn encode(&self) -> Value {
        Value::String(self.into())
    }
}
impl Encode for String {
    fn encode(&self) -> Value {
        self.as_str().encode()
    }
}
impl<T: Encode + ?Sized> Encode for &T {
    fn encode(&self) -> Value {
        (**self).encode()
    }
}
impl<T: Encode> Encode for [T] {
    fn encode(&self) -> Value {
        Value::Array(self.iter().map(Encode::encode).collect())
    }
}
impl<T: Encode> Encode for Vec<T> {
    fn encode(&self) -> Value {
        self.as_slice().encode()
    }
}
impl<T: Encode, const N: usize> Encode for [T; N] {
    fn encode(&self) -> Value {
        self.as_slice().encode()
    }
}
impl<T: Encode> Encode for Option<T> {
    fn encode(&self) -> Value {
        self.as_ref().map_or(Value::Null, Encode::encode)
    }
}
impl<T: Encode> Encode for BTreeMap<String, T> {
    fn encode(&self) -> Value {
        Value::Object(self.iter().map(|(k, v)| (k.clone(), v.encode())).collect())
    }
}
impl<T: Decode> Decode for BTreeMap<String, T> {
    fn decode(v: Value) -> Result<Self, Error> {
        let Value::Object(o) = v else {
            return Err(invalid("expected object"));
        };
        o.into_iter().map(|(k, v)| Ok((k, T::decode(v)?))).collect()
    }
}
impl<T: Decode> Decode for Vec<T> {
    fn decode(v: Value) -> Result<Self, Error> {
        let Value::Array(a) = v else {
            return Err(invalid("expected array"));
        };
        a.into_iter().map(T::decode).collect()
    }
}
impl<T: Decode, const N: usize> Decode for [T; N] {
    fn decode(v: Value) -> Result<Self, Error> {
        Vec::decode(v)?
            .try_into()
            .map_err(|_| invalid("invalid array length"))
    }
}
impl Decode for String {
    fn decode(v: Value) -> Result<Self, Error> {
        if let Value::String(s) = v {
            Ok(s)
        } else {
            Err(invalid("expected string"))
        }
    }
}
impl Decode for f64 {
    fn decode(v: Value) -> Result<Self, Error> {
        v.as_f64().ok_or_else(|| invalid("expected number"))
    }
}
impl Encode for bool {
    fn encode(&self) -> Value {
        Value::Bool(*self)
    }
}
macro_rules! integers {($($t:ty),*)=>{$(impl Encode for $t{fn encode(&self)->Value{Value::Number(self.to_string())}} impl PartialEq<$t> for Value{fn eq(&self,x:&$t)->bool{if let Value::Number(s)=self{s.parse::<$t>().ok()==Some(*x)}else{false}}})*}}
integers!(usize, u64, i64, u32, i32, u16, i16, u8, i8);
impl Encode for f64 {
    fn encode(&self) -> Value {
        if self.is_finite() {
            Value::Number(format!("{self:?}"))
        } else {
            Value::Null
        }
    }
}
impl PartialEq<f64> for Value {
    fn eq(&self, x: &f64) -> bool {
        self.as_f64() == Some(*x)
    }
}
fn string(c: &mut Cursor) -> Result<String, Error> {
    let raw = parse_string(c).map_err(|e| invalid(format!("{e:?}")))?.raw;
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars();
    while let Some(ch) = chars.next() {
        if ch != '\\' {
            out.push(ch);
            continue;
        }
        let esc = chars.next().ok_or_else(|| invalid("escape"))?;
        out.push(match esc {
            'b' => '\x08',
            'f' => '\x0c',
            'n' => '\n',
            'r' => '\r',
            't' => '\t',
            'u' => {
                let mut n = u32::from_str_radix(&chars.by_ref().take(4).collect::<String>(), 16)
                    .map_err(invalid)?;
                if (0xd800..=0xdbff).contains(&n) {
                    chars.next();
                    chars.next();
                    let lo = u32::from_str_radix(&chars.by_ref().take(4).collect::<String>(), 16)
                        .map_err(invalid)?;
                    n = 0x10000 + ((n - 0xd800) << 10) + (lo - 0xdc00);
                }
                char::from_u32(n).ok_or_else(|| invalid("unicode"))?
            }
            other => other,
        });
    }
    Ok(out)
}
fn read_value(c: &mut Cursor, depth: usize) -> Result<Value, Error> {
    if depth > 128 {
        return Err(invalid("JSON nesting limit"));
    }
    c.skip_ws();
    match c.peek() {
        Some(b'{') => {
            c.advance(1);
            let mut m = BTreeMap::new();
            c.skip_ws();
            if !c.try_consume(b'}') {
                loop {
                    c.skip_ws();
                    let k = string(c)?;
                    c.skip_ws();
                    if !c.try_consume(b':') {
                        return Err(invalid("expected colon"));
                    }
                    let v = read_value(c, depth + 1)?;
                    if m.insert(k, v).is_some() {
                        return Err(invalid("duplicate JSON key"));
                    }
                    c.skip_ws();
                    if c.try_consume(b'}') {
                        break;
                    }
                    if !c.try_consume(b',') {
                        return Err(invalid("expected object separator"));
                    }
                }
            }
            Ok(Value::Object(m))
        }
        Some(b'[') => {
            c.advance(1);
            let mut a = Vec::new();
            c.skip_ws();
            if !c.try_consume(b']') {
                loop {
                    a.push(read_value(c, depth + 1)?);
                    c.skip_ws();
                    if c.try_consume(b']') {
                        break;
                    }
                    if !c.try_consume(b',') {
                        return Err(invalid("expected array separator"));
                    }
                }
            }
            Ok(Value::Array(a))
        }
        Some(b'"') => Ok(Value::String(string(c)?)),
        Some(b'-' | b'0'..=b'9') => {
            let i = c.position();
            parse_number(c).map_err(|e| invalid(format!("{e:?}")))?;
            Ok(Value::Number(
                std::str::from_utf8(&c.bytes()[i..c.position()])
                    .map_err(invalid)?
                    .into(),
            ))
        }
        _ => {
            for (word, value) in [
                ("null", Value::Null),
                ("true", Value::Bool(true)),
                ("false", Value::Bool(false)),
            ] {
                if c.bytes()[c.position()..].starts_with(word.as_bytes()) {
                    c.advance(word.len());
                    return Ok(value);
                }
            }
            Err(invalid("unexpected JSON value"))
        }
    }
}
pub fn from_slice<T: Decode>(input: &[u8]) -> Result<T, Error> {
    let mut c = Cursor::new(input);
    let v = read_value(&mut c, 0)?;
    c.skip_ws();
    if c.position() != input.len() {
        return Err(invalid("trailing JSON"));
    }
    T::decode(v)
}
pub fn from_str<T: Decode>(s: &str) -> Result<T, Error> {
    from_slice(s.as_bytes())
}
pub fn from_reader<R: io::Read, T: Decode>(mut r: R) -> Result<T, Error> {
    let mut bytes = Vec::new();
    r.read_to_end(&mut bytes)?;
    from_slice(&bytes)
}
fn quote(out: &mut String, s: &str) {
    out.push('"');
    super::writer::push_json_escaped(out, s);
    out.push('"');
}
fn line(out: &mut String, pretty: bool, depth: usize) {
    if pretty {
        out.push('\n');
        for _ in 0..depth {
            out.push_str("  ");
        }
    }
}
fn render(out: &mut String, v: &Value, pretty: bool, d: usize) {
    match v {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Number(n) => out.push_str(n),
        Value::String(s) => quote(out, s),
        Value::Array(a) => {
            out.push('[');
            for (i, x) in a.iter().enumerate() {
                if i > 0 {
                    out.push(',')
                }
                line(out, pretty, d + 1);
                render(out, x, pretty, d + 1)
            }
            if !a.is_empty() {
                line(out, pretty, d)
            }
            out.push(']')
        }
        Value::Object(m) => {
            out.push('{');
            for (i, (k, x)) in m.iter().enumerate() {
                if i > 0 {
                    out.push(',')
                }
                line(out, pretty, d + 1);
                quote(out, k);
                out.push(':');
                if pretty {
                    out.push(' ')
                }
                render(out, x, pretty, d + 1)
            }
            if !m.is_empty() {
                line(out, pretty, d)
            }
            out.push('}')
        }
    }
}
impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let mut out = String::new();
        render(&mut out, self, false, 0);
        f.write_str(&out)
    }
}
pub fn to_vec(v: &impl Encode) -> Result<Vec<u8>, Error> {
    Ok(v.encode().to_string().into_bytes())
}
pub fn to_vec_pretty(v: &impl Encode) -> Result<Vec<u8>, Error> {
    let mut out = String::new();
    render(&mut out, &v.encode(), true, 0);
    Ok(out.into_bytes())
}

#[macro_export]
macro_rules! json {
 (@obj $m:ident;) => {};
 (@obj $m:ident; $k:literal : {$($v:tt)*} , $($tail:tt)*) => {{$m.insert($k.into(),$crate::json!({$($v)*}));$crate::json!(@obj $m; $($tail)*);}};
 (@obj $m:ident; $k:literal : [$($v:tt)*] , $($tail:tt)*) => {{$m.insert($k.into(),$crate::json!([$($v)*]));$crate::json!(@obj $m; $($tail)*);}};
 (@obj $m:ident; $k:literal : $v:expr , $($tail:tt)*) => {{$m.insert($k.into(),$crate::json!($v));$crate::json!(@obj $m; $($tail)*);}};
 (@obj $m:ident; ,) => {};
 ({$($items:tt)*})=>{{#[allow(unused_mut)] let mut m=std::collections::BTreeMap::new();$crate::json!(@obj m; $($items)* ,);$crate::json::document::Value::Object(m)}};
 ([$({$($v:tt)*}),+ $(,)?])=>{$crate::json::document::Value::Array(vec![$($crate::json!({$($v)*})),+])};
 ([$($v:expr),* $(,)?])=>{$crate::json::document::Value::Array(vec![$($crate::json!($v)),*])};
 (null)=>{$crate::json::document::Value::Null};
 ($v:expr)=>{$crate::json::document::Encode::encode(&$v)};
}

/// Return the original byte range of a top-level member for upstream hash verification.
pub fn raw_member<'a>(input: &'a [u8], key: &str) -> Result<&'a [u8], Error> {
    let mut c = Cursor::new(input);
    c.skip_ws();
    if !c.try_consume(b'{') {
        return Err(invalid("expected object"));
    }
    let mut found = None;
    loop {
        c.skip_ws();
        let name = string(&mut c)?;
        c.skip_ws();
        if !c.try_consume(b':') {
            return Err(invalid("missing colon"));
        }
        c.skip_ws();
        let start = c.position();
        read_value(&mut c, 1)?;
        if name == key && found.replace(&input[start..c.position()]).is_some() {
            return Err(invalid("duplicate hash field"));
        }
        c.skip_ws();
        if c.try_consume(b'}') {
            break;
        }
        if !c.try_consume(b',') {
            return Err(invalid("missing comma"));
        }
    }
    c.skip_ws();
    if c.position() != input.len() {
        return Err(invalid("trailing JSON"));
    }
    found.ok_or_else(|| invalid("missing hash field"))
}
pub use crate::json;
impl Index<&String> for Value {
    type Output = Self;
    fn index(&self, k: &String) -> &Self {
        &self[k.as_str()]
    }
}
impl IndexMut<&String> for Value {
    fn index_mut(&mut self, k: &String) -> &mut Self {
        &mut self[k.as_str()]
    }
}
impl PartialEq<Value> for String {
    fn eq(&self, x: &Value) -> bool {
        x == self
    }
}
impl PartialEq<bool> for Value {
    fn eq(&self, x: &bool) -> bool {
        matches!(self,Value::Bool(b) if b==x)
    }
}
impl Value {
    pub fn take(&mut self) -> Self {
        std::mem::replace(self, Self::Null)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preserves_raw_hash_and_decodes_unicode() {
        let input = br#"{"features": [1,  2], "name":"\uD834\uDD1E","id":18446744073709551615}"#;
        assert_eq!(raw_member(input, "features").unwrap(), b"[1,  2]");
        let doc: Value = from_slice(input).unwrap();
        assert_eq!(doc["name"], "𝄞");
        assert_eq!(doc["id"].as_u64(), Some(u64::MAX));
        assert_eq!(from_slice::<Value>(&to_vec(&doc).unwrap()).unwrap(), doc);
        assert!(from_str::<Value>(r#"{"a":1,"a":2}"#).is_err());
    }
}
