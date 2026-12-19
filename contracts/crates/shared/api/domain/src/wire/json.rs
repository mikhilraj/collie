//! A small, strict JSON codec (RFC 8259) for the stdio MCP wire and the tool payloads.
//!
//! Objects keep their insertion order so rendered results stay stable and diffable.
//! Parsing is bounded by [`crate::limits::JSON_MAX_DEPTH`] to reject hostile nesting.

use std::fmt::{self, Write as _};

use crate::constants::limits::JSON_MAX_DEPTH;

/*
Purpose: A JSON value. It belongs to the shared-api-domain module, which holds the shared wire
contracts every crate agrees on - identity, limits, the MCP tool catalog, JSON encoding and the
engine error codes.
*/
#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<Json>),
    Object(Vec<(String, Json)>),
}

/*
Purpose: A parse failure with the byte offset where it was detected. It belongs to the
shared-api-domain module, which holds the shared wire contracts every crate agrees on - identity,
limits, the MCP tool catalog, JSON encoding and the engine error codes.
*/
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JsonError {
    pub offset: usize,
    pub message: String,
}

impl fmt::Display for JsonError {
    /*
    Purpose: The method `JsonError::fmt` computes the fmt result from its arguments. It belongs to
    the shared-api-domain module, which holds the shared wire contracts every crate agrees on -
    identity, limits, the MCP tool catalog, JSON encoding and the engine error codes.

    Parameters:
    - `f` - the f of type `&mut fmt::Formatter<'_>`, borrowed for the duration of the call

    Returns: `fmt::Result`, owned by the caller.
    */
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid JSON at byte {}: {}", self.offset, self.message)
    }
}

impl std::error::Error for JsonError {}

impl Json {
    /*
    Purpose: Parses one JSON document; trailing non-whitespace is an error. It belongs to the
    shared-api-domain module, which holds the shared wire contracts every crate agrees on - identity,
    limits, the MCP tool catalog, JSON encoding and the engine error codes.

    Parameters:
    - `text` - the text of type `&str`, borrowed for the duration of the call

    Returns: `Result<Json, JsonError>`, carrying `Json` on success or `JsonError` when the operation
    is refused.

    Errors:
    - `JsonError` propagated from a fallible call inside the body with the `?` operator
    */
    pub fn parse(text: &str) -> Result<Json, JsonError> {
        let mut parser = Parser {
            bytes: text.as_bytes(),
            pos: 0,
        };
        parser.skip_ws();
        let value = parser.value(0)?;
        parser.skip_ws();
        if parser.pos != parser.bytes.len() {
            return Err(parser.error("trailing characters after the document"));
        }
        Ok(value)
    }

    /*
    Purpose: Builds an object from `(key, value)` pairs, keeping their order. It belongs to the
    shared-api-domain module, which holds the shared wire contracts every crate agrees on - identity,
    limits, the MCP tool catalog, JSON encoding and the engine error codes.

    Parameters:
    - `pairs` - the pairs of type `impl IntoIterator<Item = (K, Json)>`, accepted generically
      through `impl Trait`

    Returns: `Json`, owned by the caller.
    */
    pub fn obj<K: Into<String>>(pairs: impl IntoIterator<Item = (K, Json)>) -> Json {
        Json::Object(pairs.into_iter().map(|(k, v)| (k.into(), v)).collect())
    }

    /*
    Purpose: Builds an array from anything convertible to JSON. It belongs to the shared-api-domain
    module, which holds the shared wire contracts every crate agrees on - identity, limits, the MCP
    tool catalog, JSON encoding and the engine error codes.

    Parameters:
    - `items` - the items of type `impl IntoIterator<Item = T>`, accepted generically through `impl
      Trait`

    Returns: `Json`, owned by the caller.
    */
    pub fn arr<T: Into<Json>>(items: impl IntoIterator<Item = T>) -> Json {
        Json::Array(items.into_iter().map(Into::into).collect())
    }

    /*
    Purpose: Looks up a key of an object; `None` for other variants or a missing key.

    Parameters:
    - `key` - the key of type `&str`, borrowed for the duration of the call

    Returns: `Option<&Json>`, which is `None` when there is nothing to return.
    */
    pub fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Object(pairs) => pairs.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    /*
    Purpose: Sets a key of an object, replacing an existing value; no-op for non-objects. It belongs
    to the shared-api-domain module, which holds the shared wire contracts every crate agrees on -
    identity, limits, the MCP tool catalog, JSON encoding and the engine error codes.

    Parameters:
    - `key` - the key of type `impl Into<String>`, accepted generically through `impl Trait`
    - `value` - the value of type `Json`, taken by value
    */
    pub fn insert(&mut self, key: impl Into<String>, value: Json) {
        if let Json::Object(pairs) = self {
            let key = key.into();
            if let Some(slot) = pairs.iter_mut().find(|(k, _)| *k == key) {
                slot.1 = value;
            } else {
                pairs.push((key, value));
            }
        }
    }

    /*
    Purpose: The method `Json::as_str` converts the value str. It belongs to the shared-api-domain
    module, which holds the shared wire contracts every crate agrees on - identity, limits, the MCP
    tool catalog, JSON encoding and the engine error codes.

    Returns: `Option<&str>`, which is `None` when there is nothing to return.
    */
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Json::String(s) => Some(s),
            _ => None,
        }
    }

    /*
    Purpose: The method `Json::as_bool` converts the value bool. It belongs to the shared-api-domain
    module, which holds the shared wire contracts every crate agrees on - identity, limits, the MCP
    tool catalog, JSON encoding and the engine error codes.

    Returns: `Option<bool>`, which is `None` when there is nothing to return.
    */
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Json::Bool(b) => Some(*b),
            _ => None,
        }
    }

    /*
    Purpose: The method `Json::as_f64` converts the value f64. It belongs to the shared-api-domain
    module, which holds the shared wire contracts every crate agrees on - identity, limits, the MCP
    tool catalog, JSON encoding and the engine error codes.

    Returns: `Option<f64>`, which is `None` when there is nothing to return.
    */
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Json::Number(n) => Some(*n),
            _ => None,
        }
    }

    /*
    Purpose: A non-negative integral number that fits in `u64` exactly. It belongs to the
    shared-api-domain module, which holds the shared wire contracts every crate agrees on - identity,
    limits, the MCP tool catalog, JSON encoding and the engine error codes.

    Returns: `Option<u64>`, which is `None` when there is nothing to return.
    */
    pub fn as_u64(&self) -> Option<u64> {
        match self {
            Json::Number(n) if *n >= 0.0 && n.fract() == 0.0 && *n <= 9_007_199_254_740_992.0 => {
                Some(*n as u64)
            }
            _ => None,
        }
    }

    /*
    Purpose: The method `Json::as_array` converts the value array. It belongs to the
    shared-api-domain module, which holds the shared wire contracts every crate agrees on - identity,
    limits, the MCP tool catalog, JSON encoding and the engine error codes.

    Returns: `Option<&[Json]>`, which is `None` when there is nothing to return.
    */
    pub fn as_array(&self) -> Option<&[Json]> {
        match self {
            Json::Array(items) => Some(items),
            _ => None,
        }
    }

    /*
    Purpose: The method `Json::as_object` converts the value object. It belongs to the
    shared-api-domain module, which holds the shared wire contracts every crate agrees on - identity,
    limits, the MCP tool catalog, JSON encoding and the engine error codes.

    Returns: `Option<&[(String, Json)]>`, which is `None` when there is nothing to return.
    */
    pub fn as_object(&self) -> Option<&[(String, Json)]> {
        match self {
            Json::Object(pairs) => Some(pairs),
            _ => None,
        }
    }

    /*
    Purpose: The method `Json::is_null` reports whether the value is null. It belongs to the
    shared-api-domain module, which holds the shared wire contracts every crate agrees on - identity,
    limits, the MCP tool catalog, JSON encoding and the engine error codes.

    Returns: `bool`, true when the condition holds and false otherwise.
    */
    pub fn is_null(&self) -> bool {
        matches!(self, Json::Null)
    }

    /*
    Purpose: Renders with two-space indentation for humans. It belongs to the shared-api-domain
    module, which holds the shared wire contracts every crate agrees on - identity, limits, the MCP
    tool catalog, JSON encoding and the engine error codes.

    Returns: `String`, owned by the caller.
    */
    pub fn to_pretty(&self) -> String {
        let mut out = String::new();
        self.write_pretty(&mut out, 0);
        out
    }

    /*
    Purpose: The method `Json::write_pretty` renders pretty. It belongs to the shared-api-domain
    module, which holds the shared wire contracts every crate agrees on - identity, limits, the MCP
    tool catalog, JSON encoding and the engine error codes.

    Parameters:
    - `out` - the out of type `&mut String`, borrowed for the duration of the call
    - `indent` - the indent of type `usize`, taken by value
    */
    fn write_pretty(&self, out: &mut String, indent: usize) {
        match self {
            Json::Array(items) if !items.is_empty() => {
                out.push_str("[\n");
                for (i, item) in items.iter().enumerate() {
                    push_indent(out, indent + 1);
                    item.write_pretty(out, indent + 1);
                    if i + 1 < items.len() {
                        out.push(',');
                    }
                    out.push('\n');
                }
                push_indent(out, indent);
                out.push(']');
            }
            Json::Object(pairs) if !pairs.is_empty() => {
                out.push_str("{\n");
                for (i, (key, value)) in pairs.iter().enumerate() {
                    push_indent(out, indent + 1);
                    write_string(out, key);
                    out.push_str(": ");
                    value.write_pretty(out, indent + 1);
                    if i + 1 < pairs.len() {
                        out.push(',');
                    }
                    out.push('\n');
                }
                push_indent(out, indent);
                out.push('}');
            }
            other => {
                let _ = write!(out, "{other}");
            }
        }
    }
}

/*
Purpose: The function `push_indent` performs the push indent operation. It belongs to the
shared-api-domain module, which holds the shared wire contracts every crate agrees on - identity,
limits, the MCP tool catalog, JSON encoding and the engine error codes.

Parameters:
- `out` - the out of type `&mut String`, borrowed for the duration of the call
- `indent` - the indent of type `usize`, taken by value
*/
fn push_indent(out: &mut String, indent: usize) {
    for _ in 0..indent {
        out.push_str("  ");
    }
}

/*
Purpose: The function `write_string` renders string. It belongs to the shared-api-domain module,
which holds the shared wire contracts every crate agrees on - identity, limits, the MCP tool
catalog, JSON encoding and the engine error codes.

Parameters:
- `out` - the out of type `&mut String`, borrowed for the duration of the call
- `s` - the s of type `&str`, borrowed for the duration of the call
*/
fn write_string(out: &mut String, s: &str) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

/*
Purpose: The function `write_number` renders number. It belongs to the shared-api-domain module,
which holds the shared wire contracts every crate agrees on - identity, limits, the MCP tool
catalog, JSON encoding and the engine error codes.

Parameters:
- `out` - the out of type `&mut String`, borrowed for the duration of the call
- `n` - the n of type `f64`, taken by value
*/
fn write_number(out: &mut String, n: f64) {
    if !n.is_finite() {
        out.push_str("null");
    } else if n.fract() == 0.0 && n.abs() < 1e15 {
        let _ = write!(out, "{}", n as i64);
    } else {
        let _ = write!(out, "{n}");
    }
}

impl fmt::Display for Json {
    /*
    Purpose: Compact rendering (no insignificant whitespace). It belongs to the shared-api-domain
    module, which holds the shared wire contracts every crate agrees on - identity, limits, the MCP
    tool catalog, JSON encoding and the engine error codes.

    Parameters:
    - `f` - the f of type `&mut fmt::Formatter<'_>`, borrowed for the duration of the call

    Returns: `fmt::Result`, owned by the caller.
    */
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut out = String::new();
        match self {
            Json::Null => out.push_str("null"),
            Json::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
            Json::Number(n) => write_number(&mut out, *n),
            Json::String(s) => write_string(&mut out, s),
            Json::Array(items) => {
                out.push('[');
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    let _ = write!(out, "{item}");
                }
                out.push(']');
            }
            Json::Object(pairs) => {
                out.push('{');
                for (i, (key, value)) in pairs.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    write_string(&mut out, key);
                    out.push(':');
                    let _ = write!(out, "{value}");
                }
                out.push('}');
            }
        }
        f.write_str(&out)
    }
}

/*
Purpose: `Parser` is the parser type of the shared-api-domain contracts layer. It belongs to the
shared-api-domain module, which holds the shared wire contracts every crate agrees on - identity,
limits, the MCP tool catalog, JSON encoding and the engine error codes.
*/
struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl Parser<'_> {
    /*
    Purpose: The method `Parser::error` computes the error result from its arguments. It belongs to
    the shared-api-domain module, which holds the shared wire contracts every crate agrees on -
    identity, limits, the MCP tool catalog, JSON encoding and the engine error codes.

    Parameters:
    - `message` - the message of type `&str`, borrowed for the duration of the call

    Returns: `JsonError`, owned by the caller.
    */
    fn error(&self, message: &str) -> JsonError {
        JsonError {
            offset: self.pos,
            message: message.to_string(),
        }
    }

    /*
    Purpose: The method `Parser::skip_ws` performs the skip ws operation. It belongs to the
    shared-api-domain module, which holds the shared wire contracts every crate agrees on - identity,
    limits, the MCP tool catalog, JSON encoding and the engine error codes.
    */
    fn skip_ws(&mut self) {
        while let Some(b' ' | b'\t' | b'\n' | b'\r') = self.bytes.get(self.pos) {
            self.pos += 1;
        }
    }

    /*
    Purpose: The method `Parser::expect_literal` computes the expect literal result from its
    arguments. It belongs to the shared-api-domain module, which holds the shared wire contracts
    every crate agrees on - identity, limits, the MCP tool catalog, JSON encoding and the engine
    error codes.

    Parameters:
    - `literal` - the literal of type `&str`, borrowed for the duration of the call
    - `value` - the value of type `Json`, taken by value

    Returns: `Result<Json, JsonError>`, carrying `Json` on success or `JsonError` when the operation
    is refused.

    Errors:
    - `JsonError` when the input or the underlying resource cannot satisfy the request
    */
    fn expect_literal(&mut self, literal: &str, value: Json) -> Result<Json, JsonError> {
        if self.bytes[self.pos..].starts_with(literal.as_bytes()) {
            self.pos += literal.len();
            Ok(value)
        } else {
            Err(self.error("unknown literal"))
        }
    }

    /*
    Purpose: The method `Parser::value` computes the value result from its arguments. It belongs to
    the shared-api-domain module, which holds the shared wire contracts every crate agrees on -
    identity, limits, the MCP tool catalog, JSON encoding and the engine error codes.

    Parameters:
    - `depth` - the depth of type `usize`, taken by value

    Returns: `Result<Json, JsonError>`, carrying `Json` on success or `JsonError` when the operation
    is refused.

    Errors:
    - `JsonError` propagated from a fallible call inside the body with the `?` operator
    */
    fn value(&mut self, depth: usize) -> Result<Json, JsonError> {
        if depth > JSON_MAX_DEPTH {
            return Err(self.error("nesting is too deep"));
        }
        match self.bytes.get(self.pos) {
            None => Err(self.error("unexpected end of input")),
            Some(b'n') => self.expect_literal("null", Json::Null),
            Some(b't') => self.expect_literal("true", Json::Bool(true)),
            Some(b'f') => self.expect_literal("false", Json::Bool(false)),
            Some(b'"') => self.string().map(Json::String),
            Some(b'[') => self.array(depth),
            Some(b'{') => self.object(depth),
            Some(b'-' | b'0'..=b'9') => self.number(),
            Some(_) => Err(self.error("unexpected character")),
        }
    }

    /*
    Purpose: The method `Parser::array` computes the array result from its arguments. It belongs to
    the shared-api-domain module, which holds the shared wire contracts every crate agrees on -
    identity, limits, the MCP tool catalog, JSON encoding and the engine error codes.

    Parameters:
    - `depth` - the depth of type `usize`, taken by value

    Returns: `Result<Json, JsonError>`, carrying `Json` on success or `JsonError` when the operation
    is refused.

    Errors:
    - `JsonError` propagated from a fallible call inside the body with the `?` operator
    */
    fn array(&mut self, depth: usize) -> Result<Json, JsonError> {
        self.pos += 1;
        let mut items = Vec::new();
        self.skip_ws();
        if self.bytes.get(self.pos) == Some(&b']') {
            self.pos += 1;
            return Ok(Json::Array(items));
        }
        loop {
            self.skip_ws();
            items.push(self.value(depth + 1)?);
            self.skip_ws();
            match self.bytes.get(self.pos) {
                Some(b',') => self.pos += 1,
                Some(b']') => {
                    self.pos += 1;
                    return Ok(Json::Array(items));
                }
                _ => return Err(self.error("expected ',' or ']'")),
            }
        }
    }

    /*
    Purpose: The method `Parser::object` computes the object result from its arguments. It belongs
    to the shared-api-domain module, which holds the shared wire contracts every crate agrees on -
    identity, limits, the MCP tool catalog, JSON encoding and the engine error codes.

    Parameters:
    - `depth` - the depth of type `usize`, taken by value

    Returns: `Result<Json, JsonError>`, carrying `Json` on success or `JsonError` when the operation
    is refused.

    Errors:
    - `JsonError` when the input or the underlying resource cannot satisfy the request
    */
    fn object(&mut self, depth: usize) -> Result<Json, JsonError> {
        self.pos += 1;
        let mut pairs: Vec<(String, Json)> = Vec::new();
        self.skip_ws();
        if self.bytes.get(self.pos) == Some(&b'}') {
            self.pos += 1;
            return Ok(Json::Object(pairs));
        }
        loop {
            self.skip_ws();
            if self.bytes.get(self.pos) != Some(&b'"') {
                return Err(self.error("expected a string key"));
            }
            let key = self.string()?;
            self.skip_ws();
            if self.bytes.get(self.pos) != Some(&b':') {
                return Err(self.error("expected ':'"));
            }
            self.pos += 1;
            self.skip_ws();
            let value = self.value(depth + 1)?;
            // Duplicate keys: the last one wins, as most decoders do.
            if let Some(slot) = pairs.iter_mut().find(|(k, _)| *k == key) {
                slot.1 = value;
            } else {
                pairs.push((key, value));
            }
            self.skip_ws();
            match self.bytes.get(self.pos) {
                Some(b',') => self.pos += 1,
                Some(b'}') => {
                    self.pos += 1;
                    return Ok(Json::Object(pairs));
                }
                _ => return Err(self.error("expected ',' or '}'")),
            }
        }
    }

    /*
    Purpose: The method `Parser::number` returns the number. It belongs to the shared-api-domain
    module, which holds the shared wire contracts every crate agrees on - identity, limits, the MCP
    tool catalog, JSON encoding and the engine error codes.

    Returns: `Result<Json, JsonError>`, carrying `Json` on success or `JsonError` when the operation
    is refused.

    Errors:
    - `JsonError` propagated from a fallible call inside the body with the `?` operator
    */
    fn number(&mut self) -> Result<Json, JsonError> {
        let start = self.pos;
        if self.bytes.get(self.pos) == Some(&b'-') {
            self.pos += 1;
        }
        match self.bytes.get(self.pos) {
            Some(b'0') => self.pos += 1,
            Some(b'1'..=b'9') => {
                while let Some(b'0'..=b'9') = self.bytes.get(self.pos) {
                    self.pos += 1;
                }
            }
            _ => return Err(self.error("invalid number")),
        }
        if self.bytes.get(self.pos) == Some(&b'.') {
            self.pos += 1;
            let digits = self.pos;
            while let Some(b'0'..=b'9') = self.bytes.get(self.pos) {
                self.pos += 1;
            }
            if self.pos == digits {
                return Err(self.error("invalid fraction"));
            }
        }
        if let Some(b'e' | b'E') = self.bytes.get(self.pos) {
            self.pos += 1;
            if let Some(b'+' | b'-') = self.bytes.get(self.pos) {
                self.pos += 1;
            }
            let digits = self.pos;
            while let Some(b'0'..=b'9') = self.bytes.get(self.pos) {
                self.pos += 1;
            }
            if self.pos == digits {
                return Err(self.error("invalid exponent"));
            }
        }
        let text = std::str::from_utf8(&self.bytes[start..self.pos])
            .map_err(|_| self.error("invalid number"))?;
        let parsed = text
            .parse::<f64>()
            .map_err(|_| self.error("invalid number"))?;
        if !parsed.is_finite() {
            return Err(self.error("number out of finite f64 range"));
        }
        Ok(Json::Number(parsed))
    }

    /*
    Purpose: The method `Parser::hex4` returns the hex4. It belongs to the shared-api-domain module,
    which holds the shared wire contracts every crate agrees on - identity, limits, the MCP tool
    catalog, JSON encoding and the engine error codes.

    Returns: `Result<u32, JsonError>`, carrying `u32` on success or `JsonError` when the operation
    is refused.

    Errors:
    - `JsonError` propagated from a fallible call inside the body with the `?` operator
    */
    fn hex4(&mut self) -> Result<u32, JsonError> {
        let end = self.pos + 4;
        let digits = self
            .bytes
            .get(self.pos..end)
            .ok_or_else(|| self.error("truncated \\u escape"))?;
        let text = std::str::from_utf8(digits).map_err(|_| self.error("invalid \\u escape"))?;
        let value = u32::from_str_radix(text, 16).map_err(|_| self.error("invalid \\u escape"))?;
        self.pos = end;
        Ok(value)
    }

    /*
    Purpose: The method `Parser::string` returns the string. It belongs to the shared-api-domain
    module, which holds the shared wire contracts every crate agrees on - identity, limits, the MCP
    tool catalog, JSON encoding and the engine error codes.

    Returns: `Result<String, JsonError>`, carrying `String` on success or `JsonError` when the
    operation is refused.

    Errors:
    - `JsonError` propagated from a fallible call inside the body with the `?` operator
    */
    fn string(&mut self) -> Result<String, JsonError> {
        self.pos += 1;
        let mut out = String::new();
        loop {
            let run_start = self.pos;
            while let Some(&b) = self.bytes.get(self.pos) {
                if b == b'"' || b == b'\\' || b < 0x20 {
                    break;
                }
                self.pos += 1;
            }
            let run = std::str::from_utf8(&self.bytes[run_start..self.pos])
                .map_err(|_| self.error("invalid UTF-8 in string"))?;
            out.push_str(run);
            match self.bytes.get(self.pos) {
                None => return Err(self.error("unterminated string")),
                Some(b'"') => {
                    self.pos += 1;
                    return Ok(out);
                }
                Some(b'\\') => {
                    self.pos += 1;
                    let escape = *self
                        .bytes
                        .get(self.pos)
                        .ok_or_else(|| self.error("unterminated escape"))?;
                    self.pos += 1;
                    match escape {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{08}'),
                        b'f' => out.push('\u{0c}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let first = self.hex4()?;
                            let code = if (0xD800..0xDC00).contains(&first) {
                                if !self.bytes[self.pos..].starts_with(b"\\u") {
                                    return Err(self.error("unpaired surrogate"));
                                }
                                self.pos += 2;
                                let second = self.hex4()?;
                                if !(0xDC00..0xE000).contains(&second) {
                                    return Err(self.error("invalid low surrogate"));
                                }
                                0x10000 + ((first - 0xD800) << 10) + (second - 0xDC00)
                            } else if (0xDC00..0xE000).contains(&first) {
                                return Err(self.error("unpaired surrogate"));
                            } else {
                                first
                            };
                            out.push(
                                char::from_u32(code)
                                    .ok_or_else(|| self.error("invalid code point"))?,
                            );
                        }
                        _ => return Err(self.error("unknown escape")),
                    }
                }
                Some(_) => return Err(self.error("control character in string")),
            }
        }
    }
}

impl From<&str> for Json {
    /*
    Purpose: The method `Json::from` converts its input into this type. It belongs to the
    shared-api-domain module, which holds the shared wire contracts every crate agrees on - identity,
    limits, the MCP tool catalog, JSON encoding and the engine error codes.

    Parameters:
    - `value` - the value of type `&str`, borrowed for the duration of the call

    Returns: `Self`, a new owned value.
    */
    fn from(value: &str) -> Self {
        Json::String(value.to_string())
    }
}

impl From<String> for Json {
    /*
    Purpose: The method `Json::from` converts its input into this type. It belongs to the
    shared-api-domain module, which holds the shared wire contracts every crate agrees on - identity,
    limits, the MCP tool catalog, JSON encoding and the engine error codes.

    Parameters:
    - `value` - the value of type `String`, taken by value

    Returns: `Self`, a new owned value.
    */
    fn from(value: String) -> Self {
        Json::String(value)
    }
}

impl From<&String> for Json {
    /*
    Purpose: The method `Json::from` converts its input into this type. It belongs to the
    shared-api-domain module, which holds the shared wire contracts every crate agrees on - identity,
    limits, the MCP tool catalog, JSON encoding and the engine error codes.

    Parameters:
    - `value` - the value of type `&String`, borrowed for the duration of the call

    Returns: `Self`, a new owned value.
    */
    fn from(value: &String) -> Self {
        Json::String(value.clone())
    }
}

impl From<bool> for Json {
    /*
    Purpose: The method `Json::from` converts its input into this type. It belongs to the
    shared-api-domain module, which holds the shared wire contracts every crate agrees on - identity,
    limits, the MCP tool catalog, JSON encoding and the engine error codes.

    Parameters:
    - `value` - the value of type `bool`, taken by value

    Returns: `Self`, a new owned value.
    */
    fn from(value: bool) -> Self {
        Json::Bool(value)
    }
}

impl From<f64> for Json {
    /*
    Purpose: The method `Json::from` converts its input into this type. It belongs to the
    shared-api-domain module, which holds the shared wire contracts every crate agrees on - identity,
    limits, the MCP tool catalog, JSON encoding and the engine error codes.

    Parameters:
    - `value` - the value of type `f64`, taken by value

    Returns: `Self`, a new owned value.
    */
    fn from(value: f64) -> Self {
        Json::Number(value)
    }
}

macro_rules! json_from_int {
    ($($t:ty),*) => {$(
        impl From<$t> for Json {
            /*
            Purpose: The method `Json::from` converts its input into this type. It belongs to the
            shared-api-domain module, which holds the shared wire contracts every crate agrees on -
            identity, limits, the MCP tool catalog, JSON encoding and the engine error codes.

            Parameters:
            - `value` - the value of type `$t`, taken by value

            Returns: `Self`, a new owned value.
            */
            fn from(value: $t) -> Self {
                Json::Number(value as f64)
            }
        }
    )*};
}

json_from_int!(u8, u16, u32, u64, usize, i32, i64);

impl<T: Into<Json>> From<Option<T>> for Json {
    /*
    Purpose: The method `Json::from` converts its input into this type. It belongs to the
    shared-api-domain module, which holds the shared wire contracts every crate agrees on - identity,
    limits, the MCP tool catalog, JSON encoding and the engine error codes.

    Parameters:
    - `value` - the value of type `Option<T>`, taken by value

    Returns: `Self`, a new owned value.
    */
    fn from(value: Option<T>) -> Self {
        value.map_or(Json::Null, Into::into)
    }
}

impl<T: Into<Json>> From<Vec<T>> for Json {
    /*
    Purpose: The method `Json::from` converts its input into this type. It belongs to the
    shared-api-domain module, which holds the shared wire contracts every crate agrees on - identity,
    limits, the MCP tool catalog, JSON encoding and the engine error codes.

    Parameters:
    - `value` - the value of type `Vec<T>`, taken by value

    Returns: `Self`, a new owned value.
    */
    fn from(value: Vec<T>) -> Self {
        Json::Array(value.into_iter().map(Into::into).collect())
    }
}

/*
Purpose: The `tests` module holds the unit tests of `json.rs`:
`round_trips_nested_documents_in_order`, `decodes_surrogate_pairs_and_escapes_controls`,
`rejects_malformed_input`, `rejects_hostile_nesting`, `insert_replaces_and_appends`. It is compiled
only under `cfg(test)`, so it is not part of the built library, and it reaches the private items of
the file through `use super::*`. The test functions inside it carry
no item comments; their names say what they check. The tests build every value they need in memory,
call the items under test directly and compare the results with assertions, so a failure points at
the exact item and input that broke.
*/
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_nested_documents_in_order() {
        let text = r#"{"b":1,"a":[true,false,null,-2.5e3,"x\ny"],"c":{"d":"é\u00e9"}}"#;
        let value = Json::parse(text).unwrap();
        assert_eq!(value.get("b").and_then(Json::as_u64), Some(1));
        let rendered = value.to_string();
        assert_eq!(Json::parse(&rendered).unwrap(), value);
        assert!(rendered.starts_with("{\"b\":1,\"a\""));
    }

    #[test]
    fn decodes_surrogate_pairs_and_escapes_controls() {
        let value = Json::parse(r#""\ud83d\ude00\t""#).unwrap();
        assert_eq!(value.as_str(), Some("😀\t"));
        assert_eq!(Json::from("a\u{1}b").to_string(), r#""a\u0001b""#);
    }

    #[test]
    fn rejects_malformed_input() {
        for bad in [
            "",
            "{",
            "[1,]",
            "{\"a\" 1}",
            "01",
            "1.",
            "\"\\x\"",
            "\"\\ud800\"",
            "nul",
            "1 2",
            "\"a\nb\"",
        ] {
            assert!(Json::parse(bad).is_err(), "accepted {bad:?}");
        }
    }

    #[test]
    fn rejects_hostile_nesting() {
        let deep = "[".repeat(JSON_MAX_DEPTH + 2) + &"]".repeat(JSON_MAX_DEPTH + 2);
        assert!(Json::parse(&deep).is_err());
    }

    #[test]
    fn insert_replaces_and_appends() {
        let mut value = Json::obj([("a", Json::from(1u64))]);
        value.insert("a", Json::from(2u64));
        value.insert("b", Json::Null);
        assert_eq!(value.to_string(), r#"{"a":2,"b":null}"#);
        assert!(value.to_pretty().contains("\n  \"a\": 2,"));
    }
}
