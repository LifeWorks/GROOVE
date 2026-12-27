//! A single field map for the two serial representations. Input direction
//! consumes lines from the positional writer. Output direction validates
//! named fields before passing records to the established model readers.
use super::json::J;
use crate::Result;
use std::{fmt::Write, iter::Peekable, str::Lines};

pub(super) struct Wire<'a> {
    input: Option<Peekable<Lines<'a>>>,
    pub text: String,
    pub line: usize,
    pub internal: bool,
}

pub(super) fn word(s: &str) -> Result<&str> {
    if s.is_empty() || s.contains(['#', '\0']) || s.chars().any(char::is_whitespace) {
        Err(format!("invalid archive token {s:?}"))
    } else {
        Ok(s)
    }
}

fn typed(kind: char, token: &str) -> Result<J> {
    match kind {
        's' => word(token).map(|s| J::Str(s.into())),
        'c' if token.len() == 1 && token.is_ascii() => Ok(J::Int(token.as_bytes()[0].into())),
        'b' if matches!(token, "1" | "true" | "0" | "false") => {
            Ok(J::Bool(matches!(token, "1" | "true")))
        }
        'i' => token
            .parse()
            .map(J::Int)
            .map_err(|_| format!("expected integer, got {token}")),
        'a' if token.eq_ignore_ascii_case("nan") || token.eq_ignore_ascii_case("-nan") => {
            Ok(J::Null)
        }
        'a' | 'f' => crate::input::finite(token).map(J::Real),
        _ => Err(format!("invalid type {kind} or token {token:?}")),
    }
}
fn formatted(kind: char, value: &J) -> Result<String> {
    Ok(match kind {
        's' => word(value.string()?)?.to_owned(),
        'c' => {
            let b = u8::try_from(value.int()?).map_err(|_| "invalid state code")?;
            if b != 0 && (!b.is_ascii_graphic() || b == b'#') {
                return Err("invalid state identifier".into());
            }
            char::from(b).to_string()
        }
        'i' => value.int()?.to_string(),
        'b' => u8::from(value.flag()?).to_string(),
        'a' if *value == J::Null => "nan".into(),
        'a' | 'f' => format!("{:?}", value.real()?),
        _ => return Err(format!("unknown archive type {kind}")),
    })
}

impl<'a> Wire<'a> {
    pub fn input(text: &'a str) -> Self {
        Self {
            input: Some(text.lines().peekable()),
            text: String::new(),
            line: 0,
            internal: false,
        }
    }
    pub fn output() -> Self {
        Self {
            input: None,
            text: String::new(),
            line: 0,
            internal: false,
        }
    }
    pub fn reading(&self) -> bool {
        self.input.is_some()
    }
    pub fn peek(&mut self) -> Option<&'a str> {
        self.input.as_mut()?.peek().map(|line| line.trim())
    }
    pub fn next(&mut self) -> Result<&'a str> {
        self.line += 1;
        self.input
            .as_mut()
            .and_then(Iterator::next)
            .map(str::trim)
            .ok_or_else(|| format!("missing positional restart line {}", self.line))
    }
    pub fn write(&mut self, line: &str) {
        self.line += 1;
        self.text.push_str(line);
        self.text.push('\n');
    }
    pub fn literal(&mut self, line: &str) -> Result<()> {
        if self.reading() {
            let actual = self.next()?;
            if actual != line {
                return Err(format!("expected {line:?}, found {actual:?}"));
            }
        } else {
            self.write(line);
        }
        Ok(())
    }
    pub fn field<'b>(&self, value: &'b mut J, key: &str) -> Result<&'b mut J> {
        let mut item = value;
        if key.is_empty() {
            return Ok(item);
        }
        for name in key.split('/') {
            if self.reading() {
                if *item == J::Null {
                    *item = J::object();
                }
                item = item.fields_mut()?.entry(name.into()).or_default();
            } else {
                item = item
                    .fields_mut()?
                    .get_mut(name)
                    .ok_or_else(|| format!("missing JSON field {key}"))?;
            }
        }
        Ok(item)
    }
    pub fn data(&mut self, label: &str) -> Result<&'a str> {
        let line = self.next()?;
        if label.is_empty() {
            return Ok(line);
        }
        match line.split_once('=') {
            Some((k, v)) if k.trim() == label => Ok(v.trim()),
            _ => Err(format!("expected field {label}, found {line:?}")),
        }
    }
    pub fn put(&mut self, label: &str, line: &str) {
        if !label.is_empty() {
            write!(self.text, "{label} = ").unwrap();
        }
        self.write(line);
    }

    // Each field starts with its scalar kind. 'c' uses an ASCII state
    // identifier, 'a' accepts null for an unspecified angle or rate.
    pub fn fields(&mut self, label: &str, obj: &mut J, spec: &str) -> Result<()> {
        if self.reading() {
            let raw = self.data(label)?;
            let mut tokens = raw.split_ascii_whitespace();
            for key in spec.split_whitespace() {
                let (kind, name) = key.split_at(1);
                let value = typed(
                    kind.as_bytes()[0] as char,
                    tokens
                        .next()
                        .ok_or_else(|| format!("missing {name} in {raw:?}"))?,
                )
                .map_err(|e| format!("{name}: {e}"))?;
                let dest = self.field(obj, name)?;
                if *dest != J::Null && *dest != value {
                    return Err(format!("inconsistent repeated field {name}"));
                }
                *dest = value;
            }
            if tokens.next().is_some() {
                return Err(format!("extra fields for {spec}: {raw:?}"));
            }
        } else {
            let mut line = String::new();
            for key in spec.split_whitespace() {
                let (kind, name) = key.split_at(1);
                if !line.is_empty() {
                    line.push(' ');
                }
                let val = formatted(kind.as_bytes()[0] as char, self.field(obj, name)?)
                    .map_err(|e| format!("{name}: {e}"))?;
                line.push_str(&val);
            }
            self.put(label, &line);
        }
        Ok(())
    }
    pub fn row(&mut self, obj: &mut J, spec: &str) -> Result<()> {
        self.fields("", obj, spec)
    }

    // None denotes a count prefix on this line. A fixed length is
    // supplied by an earlier declaration or by the geometry itself.
    pub fn vector(
        &mut self,
        label: &str,
        obj: &mut J,
        key: &str,
        kind: char,
        len: Option<usize>,
    ) -> Result<()> {
        let item = self.field(obj, key)?;
        if self.reading() {
            let mut tokens = self.data(label)?.split_ascii_whitespace();
            let n = match len {
                Some(n) => n,
                None => tokens
                    .next()
                    .ok_or("missing vector size")?
                    .parse()
                    .map_err(|_| format!("invalid length of {key}"))?,
            };
            let values = tokens.map(|s| typed(kind, s)).collect::<Result<Vec<_>>>()?;
            if n != values.len() {
                return Err(format!(
                    "expected {n} entries for {key}, found {}",
                    values.len()
                ));
            }
            *item = J::Array(values);
        } else {
            let values = item.array().map_err(|e| format!("{key}: {e}"))?;
            if len.is_some_and(|n| n != values.len()) {
                return Err(format!("wrong JSON vector length for {key}"));
            }
            let mut line = if len.is_some() {
                String::new()
            } else {
                values.len().to_string()
            };
            for v in values {
                if !line.is_empty() {
                    line.push(' ');
                }
                line.push_str(&formatted(kind, v)?);
            }
            self.put(label, &line);
        }
        Ok(())
    }
    pub fn vec3(&mut self, obj: &mut J, key: &str) -> Result<()> {
        self.vector("", obj, key, 'f', Some(3))
    }
    pub fn ints(&mut self, obj: &mut J, key: &str) -> Result<()> {
        self.vector("", obj, key, 'i', None)
    }

    pub fn size(&mut self, label: &str, value: &J) -> Result<usize> {
        if self.reading() {
            self.data(label)?
                .parse()
                .map_err(|_| format!("invalid list count for {label}"))
        } else {
            let n = value.array()?.len();
            self.put(label, &n.to_string());
            Ok(n)
        }
    }
    pub fn list(
        &mut self,
        obj: &mut J,
        key: &str,
        len: Option<usize>,
        mut visit: impl FnMut(&mut Self, &mut J) -> Result<()>,
    ) -> Result<()> {
        let array = self.field(obj, key)?;
        let n = match len {
            Some(n) => n,
            None => self.size("", array)?,
        };
        if self.reading() {
            let mut items = Vec::new();
            for i in 0..n {
                let mut value = J::Null;
                visit(self, &mut value).map_err(|e| format!("{key}[{i}] {e}"))?;
                items.push(value);
            }
            *array = J::Array(items);
        } else if let J::Array(items) = array {
            if items.len() != n {
                return Err(format!("inconsistent JSON count for {key}"));
            }
            for (i, item) in items.iter_mut().enumerate() {
                visit(self, item).map_err(|e| format!("{key}[{i}] {e}"))?;
            }
        } else {
            return Err(format!("expected JSON list for {key}"));
        }
        Ok(())
    }
}
