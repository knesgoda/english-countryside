//! A tiny, dependency-free, deterministic text codec used for saves, traces and
//! state hashing. Tokens are separated by single spaces; `nl` inserts a newline
//! purely for human readability. Strings are percent-escaped so that a token
//! never contains whitespace.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodeError(pub String);

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "decode error: {}", self.0)
    }
}
impl std::error::Error for DecodeError {}

pub trait Persist: Sized {
    fn save(&self, e: &mut Enc);
    fn load(d: &mut Dec) -> Result<Self, DecodeError>;
}

#[derive(Default)]
pub struct Enc {
    out: String,
    line_start: bool,
}

impl Enc {
    pub fn new() -> Self {
        Self {
            out: String::new(),
            line_start: true,
        }
    }
    fn tok(&mut self, s: &str) {
        if !self.line_start {
            self.out.push(' ');
        }
        self.out.push_str(s);
        self.line_start = false;
    }
    pub fn nl(&mut self) {
        self.out.push('\n');
        self.line_start = true;
    }
    pub fn tag(&mut self, t: &str) {
        debug_assert!(!t.contains(char::is_whitespace));
        self.tok(t);
    }
    pub fn u64(&mut self, v: u64) {
        self.tok(&v.to_string());
    }
    pub fn u32(&mut self, v: u32) {
        self.tok(&v.to_string());
    }
    pub fn i64(&mut self, v: i64) {
        self.tok(&v.to_string());
    }
    pub fn bool(&mut self, v: bool) {
        self.tok(if v { "1" } else { "0" });
    }
    pub fn str(&mut self, s: &str) {
        let mut t = String::with_capacity(s.len() + 1);
        t.push('"');
        for c in s.chars() {
            match c {
                '%' => t.push_str("%25"),
                ' ' => t.push_str("%20"),
                '\n' => t.push_str("%0A"),
                '\t' => t.push_str("%09"),
                '\r' => t.push_str("%0D"),
                c => t.push(c),
            }
        }
        self.tok(&t);
    }
    pub fn opt<T: Persist>(&mut self, v: &Option<T>) {
        match v {
            None => self.tok("-"),
            Some(x) => {
                self.tok("+");
                x.save(self);
            }
        }
    }
    pub fn vec<T: Persist>(&mut self, v: &[T]) {
        self.u64(v.len() as u64);
        for x in v {
            x.save(self);
        }
    }
    pub fn put<T: Persist>(&mut self, v: &T) {
        v.save(self);
    }
    pub fn finish(self) -> String {
        self.out
    }
    pub fn as_str(&self) -> &str {
        &self.out
    }
}

pub struct Dec<'a> {
    toks: std::iter::Peekable<std::str::SplitAsciiWhitespace<'a>>,
}

impl<'a> Dec<'a> {
    pub fn new(s: &'a str) -> Self {
        Self {
            toks: s.split_ascii_whitespace().peekable(),
        }
    }
    fn next(&mut self) -> Result<&'a str, DecodeError> {
        self.toks
            .next()
            .ok_or_else(|| DecodeError("unexpected end of input".into()))
    }
    pub fn expect(&mut self, t: &str) -> Result<(), DecodeError> {
        let got = self.next()?;
        if got == t {
            Ok(())
        } else {
            Err(DecodeError(format!("expected `{t}`, found `{got}`")))
        }
    }
    pub fn tag(&mut self) -> Result<&'a str, DecodeError> {
        self.next()
    }
    pub fn u64(&mut self) -> Result<u64, DecodeError> {
        let t = self.next()?;
        t.parse().map_err(|_| DecodeError(format!("bad u64 `{t}`")))
    }
    pub fn u32(&mut self) -> Result<u32, DecodeError> {
        let t = self.next()?;
        t.parse().map_err(|_| DecodeError(format!("bad u32 `{t}`")))
    }
    pub fn i64(&mut self) -> Result<i64, DecodeError> {
        let t = self.next()?;
        t.parse().map_err(|_| DecodeError(format!("bad i64 `{t}`")))
    }
    pub fn bool(&mut self) -> Result<bool, DecodeError> {
        match self.next()? {
            "1" => Ok(true),
            "0" => Ok(false),
            t => Err(DecodeError(format!("bad bool `{t}`"))),
        }
    }
    pub fn str(&mut self) -> Result<String, DecodeError> {
        let t = self.next()?;
        let body = t
            .strip_prefix('"')
            .ok_or_else(|| DecodeError(format!("bad string `{t}`")))?;
        let mut out = String::with_capacity(body.len());
        let b = body.as_bytes();
        let mut i = 0;
        while i < b.len() {
            if b[i] == b'%' && i + 2 < b.len() {
                let hex = &body[i + 1..i + 3];
                let v = u8::from_str_radix(hex, 16)
                    .map_err(|_| DecodeError(format!("bad escape in `{t}`")))?;
                out.push(v as char);
                i += 3;
            } else {
                let c = body[i..].chars().next().unwrap();
                out.push(c);
                i += c.len_utf8();
            }
        }
        Ok(out)
    }
    pub fn opt<T: Persist>(&mut self) -> Result<Option<T>, DecodeError> {
        match self.next()? {
            "-" => Ok(None),
            "+" => Ok(Some(T::load(self)?)),
            t => Err(DecodeError(format!("bad option marker `{t}`"))),
        }
    }
    pub fn vec<T: Persist>(&mut self) -> Result<Vec<T>, DecodeError> {
        let n = self.u64()? as usize;
        let mut v = Vec::with_capacity(n.min(1 << 20));
        for _ in 0..n {
            v.push(T::load(self)?);
        }
        Ok(v)
    }
    pub fn get<T: Persist>(&mut self) -> Result<T, DecodeError> {
        T::load(self)
    }
    pub fn at_end(&mut self) -> bool {
        self.toks.peek().is_none()
    }
}

impl Persist for u64 {
    fn save(&self, e: &mut Enc) {
        e.u64(*self)
    }
    fn load(d: &mut Dec) -> Result<Self, DecodeError> {
        d.u64()
    }
}
impl Persist for u32 {
    fn save(&self, e: &mut Enc) {
        e.u32(*self)
    }
    fn load(d: &mut Dec) -> Result<Self, DecodeError> {
        d.u32()
    }
}
impl Persist for u8 {
    fn save(&self, e: &mut Enc) {
        e.u32(u32::from(*self))
    }
    fn load(d: &mut Dec) -> Result<Self, DecodeError> {
        let v = d.u32()?;
        u8::try_from(v).map_err(|_| DecodeError(format!("{v} is not a byte")))
    }
}
impl Persist for i64 {
    fn save(&self, e: &mut Enc) {
        e.i64(*self)
    }
    fn load(d: &mut Dec) -> Result<Self, DecodeError> {
        d.i64()
    }
}
impl Persist for bool {
    fn save(&self, e: &mut Enc) {
        e.bool(*self)
    }
    fn load(d: &mut Dec) -> Result<Self, DecodeError> {
        d.bool()
    }
}
impl Persist for String {
    fn save(&self, e: &mut Enc) {
        e.str(self)
    }
    fn load(d: &mut Dec) -> Result<Self, DecodeError> {
        d.str()
    }
}
impl<A: Persist, B: Persist> Persist for (A, B) {
    fn save(&self, e: &mut Enc) {
        self.0.save(e);
        self.1.save(e);
    }
    fn load(d: &mut Dec) -> Result<Self, DecodeError> {
        Ok((A::load(d)?, B::load(d)?))
    }
}

impl<T: Persist> Persist for Vec<T> {
    fn save(&self, e: &mut Enc) {
        e.vec(self)
    }
    fn load(d: &mut Dec) -> Result<Self, DecodeError> {
        d.vec()
    }
}
impl<T: Persist> Persist for Option<T> {
    fn save(&self, e: &mut Enc) {
        e.opt(self)
    }
    fn load(d: &mut Dec) -> Result<Self, DecodeError> {
        d.opt()
    }
}

/// Implements `Persist` for a plain struct by saving each listed field in order.
#[macro_export]
macro_rules! persist_struct {
    ($name:ident { $($field:ident),* $(,)? }) => {
        impl $crate::codec::Persist for $name {
            fn save(&self, e: &mut $crate::codec::Enc) {
                e.tag(stringify!($name));
                $( $crate::codec::Persist::save(&self.$field, e); )*
                e.nl();
            }
            fn load(d: &mut $crate::codec::Dec) -> Result<Self, $crate::codec::DecodeError> {
                d.expect(stringify!($name))?;
                Ok($name { $( $field: $crate::codec::Persist::load(d)?, )* })
            }
        }
    };
    // As above, for a struct with more fields than are saved on its line:
    // the rest take their defaults (and are saved elsewhere, or not).
    ($name:ident { $($field:ident),* $(,)? } rest_default) => {
        impl $crate::codec::Persist for $name {
            fn save(&self, e: &mut $crate::codec::Enc) {
                e.tag(stringify!($name));
                $( $crate::codec::Persist::save(&self.$field, e); )*
                e.nl();
            }
            fn load(d: &mut $crate::codec::Dec) -> Result<Self, $crate::codec::DecodeError> {
                d.expect(stringify!($name))?;
                Ok($name {
                    $( $field: $crate::codec::Persist::load(d)?, )*
                    ..Default::default()
                })
            }
        }
    };
}

/// Implements `Persist` for a field-less enum via explicit codes.
#[macro_export]
macro_rules! persist_unit_enum {
    ($name:ident { $($variant:ident = $code:literal),* $(,)? }) => {
        impl $crate::codec::Persist for $name {
            fn save(&self, e: &mut $crate::codec::Enc) {
                let c: u32 = match self { $( $name::$variant => $code, )* };
                e.u32(c);
            }
            fn load(d: &mut $crate::codec::Dec) -> Result<Self, $crate::codec::DecodeError> {
                match d.u32()? {
                    $( $code => Ok($name::$variant), )*
                    c => Err($crate::codec::DecodeError(format!("bad {} code {}", stringify!($name), c))),
                }
            }
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn string_roundtrip() {
        for s in [
            "",
            "plain",
            "two words",
            "100% sure\nnext\tline",
            "Wren & Pickle",
            "café",
        ] {
            let mut e = Enc::new();
            e.str(s);
            e.u64(7);
            let txt = e.finish();
            let mut d = Dec::new(&txt);
            assert_eq!(d.str().unwrap(), s);
            assert_eq!(d.u64().unwrap(), 7);
        }
    }
}
