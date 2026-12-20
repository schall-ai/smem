//! JSON lexical values retain exact number tokens and refuse duplicate keys.
use crate::{Limits, Value};
use anyhow::{Context, Result, ensure};
use std::{collections::BTreeMap, time::Instant};
pub fn parse(bytes: &[u8], limits: &Limits) -> Result<Value> {
    ensure!(bytes.len() <= limits.input_bytes, "EXCHANGE_INPUT_LIMIT");
    let mut p = Parser {
        bytes,
        pos: 0,
        nodes: 0,
        limits,
        start: Instant::now(),
    };
    let v = p.value(0)?;
    p.ws();
    ensure!(p.pos == bytes.len(), "EXCHANGE_JSON_TRAILING");
    Ok(v)
}
pub fn number(s: &str) -> bool {
    let b = s.as_bytes();
    let mut i = usize::from(b.first() == Some(&b'-'));
    if i >= b.len() {
        return false;
    }
    if b[i] == b'0' {
        i += 1;
    } else {
        if !(b'1'..=b'9').contains(&b[i]) {
            return false;
        }
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
    }
    if i < b.len() && b[i] == b'.' {
        i += 1;
        let a = i;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        if a == i {
            return false;
        }
    }
    if i < b.len() && matches!(b[i], b'e' | b'E') {
        i += 1;
        if i < b.len() && matches!(b[i], b'+' | b'-') {
            i += 1;
        }
        let a = i;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        if a == i {
            return false;
        }
    }
    i == b.len()
}
struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
    nodes: usize,
    limits: &'a Limits,
    start: Instant,
}
impl Parser<'_> {
    fn ws(&mut self) {
        while self.pos < self.bytes.len()
            && matches!(self.bytes[self.pos], b' ' | b'\n' | b'\r' | b'\t')
        {
            self.pos += 1;
        }
    }
    fn take(&mut self, b: u8) -> Result<()> {
        self.ws();
        ensure!(self.bytes.get(self.pos) == Some(&b), "EXCHANGE_JSON_SYNTAX");
        self.pos += 1;
        Ok(())
    }
    fn string(&mut self) -> Result<String> {
        self.ws();
        let a = self.pos;
        self.take(b'"')?;
        let mut escaped = false;
        while let Some(&b) = self.bytes.get(self.pos) {
            self.pos += 1;
            ensure!(
                self.pos - a <= self.limits.input_bytes.saturating_add(2),
                "EXCHANGE_STRING_LIMIT"
            );
            if !escaped && b == b'"' {
                return serde_json::from_slice(&self.bytes[a..self.pos])
                    .map_err(|_| anyhow::anyhow!("EXCHANGE_JSON_STRING"));
            }
            escaped = !escaped && b == b'\\';
        }
        anyhow::bail!("EXCHANGE_JSON_STRING")
    }
    fn value(&mut self, depth: usize) -> Result<Value> {
        self.limits.check(self.start)?;
        ensure!(depth <= self.limits.depth, "EXCHANGE_DEPTH");
        self.nodes += 1;
        ensure!(self.nodes <= self.limits.nodes, "EXCHANGE_NODE_LIMIT");
        self.ws();
        let c = *self.bytes.get(self.pos).context("EXCHANGE_JSON_SYNTAX")?;
        match c {
            b'"' => Ok(Value::Text(self.string()?)),
            b'{' => {
                self.pos += 1;
                let mut m = BTreeMap::new();
                self.ws();
                if self.bytes.get(self.pos) == Some(&b'}') {
                    self.pos += 1;
                    return Ok(Value::Object(m));
                }
                loop {
                    let k = self.string()?;
                    self.take(b':')?;
                    let v = self.value(depth + 1)?;
                    ensure!(m.insert(k, v).is_none(), "EXCHANGE_DUPLICATE_KEY");
                    self.ws();
                    if self.bytes.get(self.pos) == Some(&b'}') {
                        self.pos += 1;
                        break;
                    }
                    self.take(b',')?;
                }
                Ok(Value::Object(m))
            }
            b'[' => {
                self.pos += 1;
                let mut v = Vec::new();
                self.ws();
                if self.bytes.get(self.pos) == Some(&b']') {
                    self.pos += 1;
                    return Ok(Value::Array(v));
                }
                loop {
                    v.push(self.value(depth + 1)?);
                    self.ws();
                    if self.bytes.get(self.pos) == Some(&b']') {
                        self.pos += 1;
                        break;
                    }
                    self.take(b',')?;
                }
                Ok(Value::Array(v))
            }
            b'n' | b't' | b'f' => {
                for (s, v) in [
                    (b"null".as_slice(), Value::Null),
                    (b"true".as_slice(), Value::Bool(true)),
                    (b"false".as_slice(), Value::Bool(false)),
                ] {
                    if self.bytes[self.pos..].starts_with(s) {
                        self.pos += s.len();
                        return Ok(v);
                    }
                }
                anyhow::bail!("EXCHANGE_JSON_SYNTAX")
            }
            _ => {
                let a = self.pos;
                while self.pos < self.bytes.len()
                    && matches!(
                        self.bytes[self.pos],
                        b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9'
                    )
                {
                    self.pos += 1;
                }
                let s = std::str::from_utf8(&self.bytes[a..self.pos])?;
                ensure!(
                    s.len() <= self.limits.string_bytes && number(s),
                    "EXCHANGE_JSON_NUMBER"
                );
                Ok(if s.contains(['.', 'e', 'E']) {
                    Value::Decimal(s.into())
                } else {
                    Value::Integer(s.into())
                })
            }
        }
    }
}
