//! Quoting for the small records emitted by workflow tools.
use std::fmt::Write;

pub(crate) fn json(value: &str) -> String {
    let mut encoded = String::with_capacity(value.len() + 2);
    encoded.push('"');
    for c in value.chars() {
        match c {
            '\\' => encoded.push_str("\\\\"),
            '"' => encoded.push_str("\\\""),
            '\n' => encoded.push_str("\\n"),
            '\r' => encoded.push_str("\\r"),
            '\t' => encoded.push_str("\\t"),
            '\0'..='\x1f' => write!(&mut encoded, "\\u{:04x}", c as u32).unwrap(),
            _ => encoded.push(c),
        }
    }
    encoded.push('"');
    encoded
}

pub(crate) fn csv(value: &str) -> String {
    if value.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_owned()
    }
}
