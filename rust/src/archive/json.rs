//! JSON values for checkpoint exchange. Counters and identities stay integral
//! throughout. The simulator itself has no external runtime dependencies.
use crate::Result;
use std::{
    collections::BTreeMap,
    fmt::{self, Write},
};

#[derive(Debug, Clone, PartialEq, Default)]
pub(super) enum J {
    #[default]
    Null,
    Bool(bool),
    Int(i128),
    Real(f64),
    Str(String),
    Array(Vec<J>),
    Object(BTreeMap<String, J>),
}

impl J {
    pub fn parse(text: &str) -> Result<Self> {
        let mut reader = Reader(text);
        let value = reader
            .value(0)
            .map_err(|e| format!("JSON byte {}: {e}", text.len() - reader.0.len()))?;
        reader.whitespace();
        if !reader.0.is_empty() {
            return Err("trailing text after JSON restart".into());
        }
        Ok(value)
    }
    pub fn object() -> Self {
        Self::Object(BTreeMap::new())
    }
    pub fn fields(&self) -> Result<&BTreeMap<String, J>> {
        if let Self::Object(fields) = self {
            Ok(fields)
        } else {
            Err("expected JSON object".into())
        }
    }
    pub fn fields_mut(&mut self) -> Result<&mut BTreeMap<String, J>> {
        if let Self::Object(fields) = self {
            Ok(fields)
        } else {
            Err("expected JSON object".into())
        }
    }
    pub fn get(&self, name: &str) -> Result<&Self> {
        self.fields()?
            .get(name)
            .ok_or_else(|| format!("missing JSON field {name}"))
    }
    pub fn set(&mut self, name: &str, value: Self) -> Result<()> {
        self.fields_mut()?.insert(name.into(), value);
        Ok(())
    }
    pub fn array(&self) -> Result<&[Self]> {
        if let Self::Array(items) = self {
            Ok(items)
        } else {
            Err("expected JSON array".into())
        }
    }
    pub fn string(&self) -> Result<&str> {
        if let Self::Str(text) = self {
            Ok(text)
        } else {
            Err("expected JSON string".into())
        }
    }
    pub fn int(&self) -> Result<i128> {
        if let Self::Int(value) = self {
            Ok(*value)
        } else {
            Err("expected JSON integer".into())
        }
    }
    pub fn count(&self) -> Result<usize> {
        usize::try_from(self.int()?).map_err(|_| "invalid JSON count".into())
    }
    pub fn flag(&self) -> Result<bool> {
        if let Self::Bool(value) = self {
            Ok(*value)
        } else {
            Err("expected JSON boolean".into())
        }
    }
    pub fn real(&self) -> Result<f64> {
        match self {
            Self::Int(v) => Ok(*v as f64),
            Self::Real(v) if v.is_finite() => Ok(*v),
            _ => Err("expected finite JSON number".into()),
        }
    }
}

fn quoted(s: &str, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.write_char('"')?;
    for c in s.chars() {
        match c {
            '"' | '\\' => {
                f.write_char('\\')?;
                f.write_char(c)?;
            }
            '\n' => f.write_str("\\n")?,
            '\r' => f.write_str("\\r")?,
            '\t' => f.write_str("\\t")?,
            '\0'..='\u{1f}' => write!(f, "\\u{:04x}", u32::from(c))?,
            _ => f.write_char(c)?,
        }
    }
    f.write_char('"')
}

impl fmt::Display for J {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Null => f.write_str("null"),
            Self::Bool(b) => write!(f, "{b}"),
            Self::Int(v) => write!(f, "{v}"),
            Self::Real(v) if v.is_finite() => write!(f, "{v:?}"),
            Self::Real(_) => Err(fmt::Error),
            Self::Str(s) => quoted(s, f),
            Self::Array(a) => {
                f.write_char('[')?;
                for (i, v) in a.iter().enumerate() {
                    if i != 0 {
                        f.write_char(',')?;
                    }
                    v.fmt(f)?;
                }
                f.write_char(']')
            }
            Self::Object(o) => {
                f.write_char('{')?;
                for (i, (key, v)) in o.iter().enumerate() {
                    if i != 0 {
                        f.write_char(',')?;
                    }
                    quoted(key, f)?;
                    f.write_char(':')?;
                    v.fmt(f)?;
                }
                f.write_char('}')
            }
        }
    }
}

struct Reader<'a>(&'a str);
impl Reader<'_> {
    fn whitespace(&mut self) {
        self.0 = self.0.trim_start_matches([' ', '\t', '\n', '\r']);
    }
    fn eat(&mut self, text: &str) -> bool {
        if let Some(tail) = self.0.strip_prefix(text) {
            self.0 = tail;
            true
        } else {
            false
        }
    }
    fn expect(&mut self, s: &str) -> Result<()> {
        if self.eat(s) {
            Ok(())
        } else {
            Err(format!("expected {s:?}"))
        }
    }
    fn value(&mut self, depth: usize) -> Result<J> {
        if depth > 96 {
            return Err("excessive nesting in JSON restart".into());
        }
        self.whitespace();
        if self.eat("{") {
            let mut fields = BTreeMap::new();
            self.whitespace();
            if !self.eat("}") {
                loop {
                    self.whitespace();
                    let key = self.string()?;
                    self.whitespace();
                    self.expect(":")?;
                    let value = self.value(depth + 1)?;
                    if fields.insert(key, value).is_some() {
                        return Err("duplicate JSON field".into());
                    }
                    self.whitespace();
                    if self.eat("}") {
                        break;
                    }
                    self.expect(",")?;
                }
            }
            Ok(J::Object(fields))
        } else if self.eat("[") {
            let mut items = Vec::new();
            self.whitespace();
            if !self.eat("]") {
                loop {
                    items.push(self.value(depth + 1)?);
                    self.whitespace();
                    if self.eat("]") {
                        break;
                    }
                    self.expect(",")?;
                }
            }
            Ok(J::Array(items))
        } else if self.0.starts_with('"') {
            self.string().map(J::Str)
        } else if self.eat("true") {
            Ok(J::Bool(true))
        } else if self.eat("false") {
            Ok(J::Bool(false))
        } else if self.eat("null") {
            Ok(J::Null)
        } else {
            self.number()
        }
    }
    fn digits(&mut self) -> Result<()> {
        let before = self.0.len();
        self.0 = self.0.trim_start_matches(|c: char| c.is_ascii_digit());
        if self.0.len() == before {
            Err("expected decimal digits".into())
        } else {
            Ok(())
        }
    }
    fn number(&mut self) -> Result<J> {
        let start = self.0;
        self.eat("-");
        if !self.eat("0") {
            self.digits()?;
        }
        let fraction = self.eat(".");
        if fraction {
            self.digits()?;
        }
        let exponent = self.eat("e") || self.eat("E");
        if exponent {
            if !self.eat("-") {
                self.eat("+");
            }
            self.digits()?;
        }
        let value = &start[..start.len() - self.0.len()];
        if fraction || exponent {
            crate::input::finite(value).map(J::Real)
        } else {
            value
                .parse()
                .map(J::Int)
                .map_err(|_| "invalid JSON integer".into())
        }
    }
    fn hex(&mut self) -> Result<u32> {
        let digits = self.0.get(..4).ok_or("expected four hex digits")?;
        if !digits.bytes().all(|c| c.is_ascii_hexdigit()) {
            return Err("invalid JSON unicode escape".into());
        }
        self.0 = &self.0[4..];
        u32::from_str_radix(digits, 16).map_err(|_| "invalid JSON unicode escape".into())
    }
    fn escaped(&mut self) -> Result<char> {
        let c = self.0.chars().next().ok_or("missing escape")?;
        self.0 = &self.0[c.len_utf8()..];
        Ok(match c {
            '\\' | '"' | '/' => c,
            'b' => '\x08',
            'f' => '\x0c',
            'n' => '\n',
            'r' => '\r',
            't' => '\t',
            'u' => {
                let mut v = self.hex()?;
                if (0xd800..=0xdbff).contains(&v) {
                    self.expect("\\u")?;
                    let low = self.hex()?;
                    if !(0xdc00..=0xdfff).contains(&low) {
                        return Err("invalid unicode pair".into());
                    }
                    v = 0x10000 + (v - 0xd800) * 1024 + (low - 0xdc00);
                }
                char::from_u32(v).ok_or("invalid unicode code point")?
            }
            _ => return Err("invalid string escape".into()),
        })
    }
    fn string(&mut self) -> Result<String> {
        self.expect("\"")?;
        let mut result = String::new();
        loop {
            let at = self
                .0
                .find(|c: char| c == '"' || c == '\\' || c < ' ')
                .ok_or("unterminated JSON string")?;
            result.push_str(&self.0[..at]);
            self.0 = &self.0[at..];
            if self.eat("\"") {
                return Ok(result);
            }
            self.expect("\\")?;
            result.push(self.escaped()?);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exchange_values_preserve_integer_counters_and_character_codes() {
        let s =
            r#"{"l":[-2.1e-17,true,false,null,"\u0000\uD83D\uDCA1\n\"\\",18446744073709551615]}"#;
        let x = J::parse(s).unwrap();
        let a = x.get("l").unwrap().array().unwrap();
        assert_eq!(a[5].int().unwrap(), i128::from(u64::MAX));
        assert_eq!(a[4].string().unwrap(), "\0💡\n\"\\");
        assert_eq!(J::parse(&x.to_string()).unwrap(), x);
        for invalid in [
            r#"{"a":1,"a":2}"#,
            "00",
            "[0,]",
            "[NaN]",
            "-.5",
            "2.e1",
            "1e999",
            "true x",
            r#""\uD800""#,
        ] {
            assert!(J::parse(invalid).is_err(), "{invalid}");
        }
    }
}
