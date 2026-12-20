//! Bounded built-in recognition only. Never calls adapter readers or chooses an import.
use crate::{Limits, Value, lexical, sha256};
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeSet,
    time::{Duration, Instant},
};
pub const MAX_SAMPLE: usize = 64 * 1024;
const MAX_LINES: usize = 32;
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Unknown,
    Recognized,
    Ambiguous,
    Incomplete,
    Blocked,
    Unsupported,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Support {
    Supported,
    Unconfirmed,
    UnsupportedVersion,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Strength {
    Hint,
    Syntax,
    Claim,
    Signature,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Candidate {
    pub format: String,
    pub required_input: String,
    pub strength: Strength,
    pub support: Support,
    pub evidence: Vec<String>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Report {
    pub format: String,
    pub version: u32,
    pub input_kind: String,
    pub sampled_bytes: usize,
    pub total_bytes: u64,
    pub truncated: bool,
    pub sample_sha256: String,
    pub status: Status,
    pub candidates: Vec<Candidate>,
    pub hint_conflict: bool,
    pub selected_format: Option<String>,
    pub auto_import: bool,
    pub full_validation_performed: bool,
    pub authentication_performed: bool,
    pub required_action: String,
    pub notices: Vec<String>,
}
pub struct Input<'a> {
    pub prefix: &'a [u8],
    pub total_bytes: u64,
    pub extension: Option<&'a str>,
    pub media_type: Option<&'a str>,
}
pub fn limits(l: &Limits) -> Limits {
    let mut p = l.clone();
    p.input_bytes = MAX_SAMPLE;
    p.decoded_bytes = MAX_SAMPLE;
    p.nodes = p.nodes.min(4096);
    p.depth = p.depth.min(16);
    p.string_bytes = p.string_bytes.min(MAX_SAMPLE);
    p.duration = p.duration.min(Duration::from_secs(2));
    p
}
fn candidate(
    format: &str,
    input: &str,
    strength: Strength,
    support: Support,
    code: &str,
) -> Candidate {
    Candidate {
        format: format.into(),
        required_input: input.into(),
        strength,
        support,
        evidence: vec![code.into()],
    }
}
/// Upper-bound header projection. Full lexical validation always takes precedence for complete inputs.
#[derive(Default)]
struct Claim {
    format: Option<String>,
    version: Option<u32>,
}
fn ws(raw: &[u8], p: &mut usize) {
    while raw
        .get(*p)
        .is_some_and(|c| matches!(c, b' ' | b'\n' | b'\r' | b'\t'))
    {
        *p += 1;
    }
}
fn token<'a>(raw: &'a [u8], p: &mut usize) -> Option<&'a [u8]> {
    ws(raw, p);
    let begin = *p;
    let first = *raw.get(*p)?;
    let mut quoted = false;
    let mut escape = false;
    let mut stack = Vec::new();
    if first == b'"' {
        *p += 1;
        while let Some(c) = raw.get(*p) {
            *p += 1;
            if escape {
                escape = false;
            } else if *c == b'\\' {
                escape = true;
            } else if *c == b'"' {
                return Some(&raw[begin..*p]);
            }
        }
        return None;
    }
    if matches!(first, b'{' | b'[') {
        while let Some(c) = raw.get(*p) {
            *p += 1;
            if quoted {
                if escape {
                    escape = false;
                } else if *c == b'\\' {
                    escape = true;
                } else if *c == b'"' {
                    quoted = false;
                }
            } else {
                match c {
                    b'"' => quoted = true,
                    b'{' | b'[' => {
                        stack.push(*c);
                        if stack.len() > 16 {
                            return None;
                        }
                    }
                    b'}' | b']' => {
                        let old = stack.pop()?;
                        if (old == b'{' && *c != b'}') || (old == b'[' && *c != b']') {
                            return None;
                        }
                        if stack.is_empty() {
                            return Some(&raw[begin..*p]);
                        }
                    }
                    _ => {}
                }
            }
        }
        return None;
    }
    while let Some(c) = raw.get(*p) {
        if matches!(c, b' ' | b'\n' | b'\r' | b'\t' | b',' | b'}' | b']') {
            return (*p > begin).then_some(&raw[begin..*p]);
        }
        *p += 1;
    }
    None
}
fn claim(raw: &[u8], l: &Limits) -> Option<Claim> {
    fn root(raw: &[u8], p: &mut usize, l: &Limits, depth: usize) -> Option<Claim> {
        if depth > 1 {
            return None;
        }
        ws(raw, p);
        if raw.get(*p) != Some(&b'{') {
            return None;
        }
        *p += 1;
        let mut c = Claim::default();
        let mut record = false;
        let mut seen = BTreeSet::new();
        let mut version_seen = false;
        loop {
            ws(raw, p);
            if raw.get(*p) == Some(&b'}') {
                return Some(c);
            }
            let key = token(raw, p)?;
            let Value::Text(key) = lexical::parse(key, l).ok()? else {
                return None;
            };
            if key.len() > 128 || seen.len() >= 32 || !seen.insert(key.clone()) {
                return None;
            }
            ws(raw, p);
            if raw.get(*p) != Some(&b':') {
                return None;
            }
            *p += 1;
            if key == "data" && record {
                return root(raw, p, l, depth + 1);
            }
            let value = token(raw, p)?;
            match key.as_str() {
                "format" => {
                    let Value::Text(v) = lexical::parse(value, l).ok()? else {
                        return None;
                    };
                    if v.len() > 128 {
                        return None;
                    }
                    c.format = Some(v);
                }
                "version" => {
                    version_seen = true;
                    c.version = match lexical::parse(value, l).ok()? {
                        Value::Integer(n) => n.parse().ok(),
                        _ => None,
                    };
                }
                "record" => {
                    record = matches!(lexical::parse(value,l).ok()?,Value::Text(v) if v=="header")
                }
                _ => {}
            }
            if c.format.is_some() && version_seen {
                return Some(c);
            }
            ws(raw, p);
            match raw.get(*p) {
                Some(b',') => *p += 1,
                Some(b'}') => return Some(c),
                _ => return None,
            }
        }
    }
    root(raw, &mut 0, l, 0)
}
fn full_claim(v: &Value) -> Option<Claim> {
    let Value::Object(m) = v else {
        return None;
    };
    if matches!(m.get("record"),Some(Value::Text(s)) if s=="header") {
        return full_claim(m.get("data")?);
    }
    let Value::Text(format) = m.get("format")? else {
        return None;
    };
    if format.len() > 128 {
        return None;
    }
    let version = match m.get("version") {
        Some(Value::Integer(s)) => s.parse().ok(),
        _ => None,
    };
    Some(Claim {
        format: Some(format.clone()),
        version,
    })
}
fn budget_error(e: &anyhow::Error) -> bool {
    let s = e.to_string();
    s.contains("_LIMIT") || s.contains("EXCHANGE_DEPTH")
}
fn markdown_claim(text: &str) -> bool {
    let trimmed = text.trim_start();
    text.starts_with("# S-Mem semantic Markdown\n\nProfile: smem.markdown/")
        || text.contains("\n<!-- smem.markdown/")
        || trimmed.starts_with("<!-- smem.markdown/")
}
fn own(c: &Claim) -> Option<(&'static str, &'static str, bool)> {
    let s = c.format.as_deref()?;
    let (family, id, input) = if s.starts_with("smem.exchange/") {
        ("smem.exchange/", "json", "file")
    } else if s.starts_with("smem.jsonl/") {
        ("smem.jsonl/", "jsonl", "file")
    } else if s.starts_with("smem.directory/") {
        ("smem.directory/", "directory", "directory")
    } else if s.starts_with("smem.markdown-directory/") {
        (
            "smem.markdown-directory/",
            "markdown-directory",
            "directory",
        )
    } else if s.starts_with("smem.") || s.starts_with("smem/") {
        return Some(("unknown-smem", "file", false));
    } else {
        return None;
    };
    Some((id, input, s == format!("{family}1") && c.version == Some(1)))
}
fn hint_formats(extension: Option<&str>, mime: Option<&str>) -> Result<BTreeSet<String>> {
    let mut set = BTreeSet::new();
    if let Some(e) = extension {
        ensure!(
            e.len() <= 32 && e.is_ascii() && !e.chars().any(char::is_control),
            "PROBE_HINT_LIMIT"
        );
        let ids: &[&str] = match e.trim_start_matches('.').to_ascii_lowercase().as_str() {
            "json" => &["json", "json-document"],
            "jsonl" | "ndjson" => &["jsonl", "jsonl-document"],
            "md" | "markdown" => &["markdown"],
            "smem" => &["native"],
            _ => &[],
        };
        set.extend(ids.iter().map(|s| s.to_string()));
    }
    if let Some(m) = mime {
        ensure!(
            m.len() <= 128 && m.is_ascii() && !m.chars().any(char::is_control),
            "PROBE_HINT_LIMIT"
        );
        let ids: &[&str] = match m
            .split(';')
            .next()
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase()
            .as_str()
        {
            "application/vnd.smem.exchange+json" => &["json"],
            "application/json" => &["json", "json-document"],
            "application/vnd.smem.exchange+jsonl" => &["jsonl"],
            "application/x-ndjson" => &["jsonl-document"],
            "text/markdown" => &["markdown"],
            _ => &[],
        };
        set.extend(ids.iter().map(|s| s.to_string()));
    }
    Ok(set)
}
pub fn finish(r: &mut Report) {
    r.candidates.sort_by(|a, b| a.format.cmp(&b.format));
    let strong: Vec<_> = r
        .candidates
        .iter()
        .filter(|c| c.strength != Strength::Hint)
        .collect();
    if !matches!(
        r.status,
        Status::Blocked | Status::Unsupported | Status::Incomplete
    ) {
        r.status = if strong.len() > 1 {
            Status::Ambiguous
        } else if strong.len() == 1 {
            Status::Recognized
        } else if r.truncated {
            Status::Incomplete
        } else {
            Status::Unknown
        };
    }
}
pub fn inspect(input: Input<'_>, l: &Limits) -> Result<Report> {
    let start = Instant::now();
    let p = limits(l);
    p.check(start)?;
    ensure!(
        input.prefix.len() <= MAX_SAMPLE && (input.prefix.len() as u64) <= input.total_bytes,
        "PROBE_SAMPLE_LIMIT"
    );
    let ext_hints = hint_formats(input.extension, None)?;
    let mime_hints = hint_formats(None, input.media_type)?;
    let hints: BTreeSet<_> = ext_hints.union(&mime_hints).cloned().collect();
    let mut r = Report {
        format: "smem.probe/1".into(),
        version: 1,
        input_kind: "file".into(),
        sampled_bytes: input.prefix.len(),
        total_bytes: input.total_bytes,
        truncated: input.total_bytes > input.prefix.len() as u64,
        sample_sha256: sha256(input.prefix),
        status: Status::Unknown,
        candidates: vec![],
        hint_conflict: false,
        selected_format: None,
        auto_import: false,
        full_validation_performed: false,
        authentication_performed: false,
        required_action: "explicit_format_then_full_validation".into(),
        notices: vec!["RECOGNITION_IS_NOT_VALIDATION_OR_AUTHENTICATION".into()],
    };
    if r.truncated {
        r.notices.push("UNSAMPLED_SUFFIX_NOT_VALIDATED".into());
    }
    let raw = input.prefix;
    if raw.starts_with(b"SMEM") {
        let supported = raw.starts_with(b"SMEMV1\0\0");
        r.candidates.push(candidate(
            "native",
            "file",
            Strength::Signature,
            if supported {
                Support::Supported
            } else {
                Support::UnsupportedVersion
            },
            "NATIVE_FAMILY_SIGNATURE",
        ));
        if !supported {
            r.status = Status::Unsupported;
        }
        r.notices
            .push("PASSPHRASE_AND_NATIVE_READER_REQUIRED_NO_DECRYPTION".into());
    } else if raw.starts_with(b"\xef\xbb\xbf") {
        r.status = Status::Blocked;
        r.notices
            .push("BOM_NOT_SUPPORTED_BY_CURRENT_PROFILES".into());
    } else if !raw.contains(&0) {
        let utf = std::str::from_utf8(raw);
        let text = match utf {
            Ok(t) => Some(t),
            Err(e) if r.truncated && e.error_len().is_none() => {
                std::str::from_utf8(&raw[..e.valid_up_to()]).ok()
            }
            Err(_) => None,
        };
        if let Some(text) = text {
            let whole_result = if !r.truncated {
                Some(lexical::parse(raw, &p))
            } else {
                None
            };
            let limited = whole_result
                .as_ref()
                .and_then(|v| v.as_ref().err())
                .is_some_and(budget_error);
            let whole = whole_result.and_then(Result::ok);
            p.check(start)?;
            if limited {
                r.status = Status::Incomplete;
                r.notices.push("PROBE_SYNTAX_BUDGET_EXHAUSTED".into());
            }
            let first = raw.split_inclusive(|c| *c == b'\n').next().unwrap_or(raw);
            let first_complete = first.ends_with(b"\n") || !r.truncated;
            let projected = whole
                .as_ref()
                .and_then(full_claim)
                .or_else(|| claim(raw, &p));
            let owned = projected.as_ref().and_then(own);
            if let Some((id, kind, supported)) = owned {
                r.candidates.push(candidate(
                    id,
                    kind,
                    Strength::Claim,
                    if supported {
                        Support::Supported
                    } else {
                        Support::UnsupportedVersion
                    },
                    "RESERVED_PROFILE_HEADER_CLAIM",
                ));
                if !supported {
                    r.status = Status::Unsupported;
                } else if !r.truncated && !limited && whole.is_none() && id != "jsonl" {
                    r.status = Status::Blocked;
                    r.notices.push("CLAIMED_JSON_SYNTAX_NOT_CONFIRMED".into());
                } else if id == "jsonl"
                    && first_complete
                    && let Err(e) = lexical::parse(first, &p)
                {
                    if budget_error(&e) {
                        r.status = Status::Incomplete;
                        r.notices.push("PROBE_SYNTAX_BUDGET_EXHAUSTED".into());
                    } else {
                        r.status = Status::Blocked;
                        r.notices
                            .push("CLAIMED_JSONL_HEADER_SYNTAX_NOT_CONFIRMED".into());
                    }
                }
                r.notices
                    .push("RESERVED_PROFILE_NO_AUTOMATIC_GENERIC_FALLBACK".into());
            } else if markdown_claim(text) {
                let supported = text
                    .starts_with("# S-Mem semantic Markdown\n\nProfile: smem.markdown/1.")
                    || text.contains("\n<!-- smem.markdown/1\n");
                r.candidates.push(candidate(
                    "markdown",
                    "file",
                    Strength::Claim,
                    if supported {
                        Support::Supported
                    } else {
                        Support::UnsupportedVersion
                    },
                    "RESERVED_MARKDOWN_CARRIER_CLAIM",
                ));
                if !supported {
                    r.status = Status::Unsupported;
                }
                r.notices.push("CARRIER_HASH_AND_MODEL_NOT_CHECKED".into());
            } else {
                if whole.is_some() {
                    r.candidates.push(candidate(
                        "json-document",
                        "file",
                        Strength::Syntax,
                        Support::Supported,
                        "COMPLETE_JSON_VALUE_WITHIN_SAMPLE",
                    ));
                }
                let mut lines = 0usize;
                let mut valid = true;
                let mut all = true;
                for line in raw.split_inclusive(|c| *c == b'\n') {
                    p.check(start)?;
                    if lines == MAX_LINES {
                        all = false;
                        break;
                    }
                    if !line.ends_with(b"\n") && r.truncated {
                        all = false;
                        break;
                    }
                    if let Err(e) = lexical::parse(line, &p) {
                        if budget_error(&e) {
                            r.status = Status::Incomplete;
                            r.notices.push("PROBE_SYNTAX_BUDGET_EXHAUSTED".into());
                        }
                        valid = false;
                        break;
                    }
                    lines += 1;
                }
                if valid && lines > 0 {
                    r.candidates.push(candidate(
                        "jsonl-document",
                        "file",
                        Strength::Syntax,
                        Support::Supported,
                        if all && !r.truncated {
                            "ALL_PHYSICAL_JSON_LINES_WITHIN_SAMPLE"
                        } else {
                            "JSON_LINE_PREFIX_ONLY"
                        },
                    ));
                }
                if lines == MAX_LINES && !all {
                    r.notices.push("JSON_LINE_PROBE_LIMIT_32".into());
                }
                let trim = text.trim_start();
                if trim.starts_with("# ")
                    || trim.starts_with("## ")
                    || trim.starts_with("---\n")
                    || trim.starts_with("---\r\n")
                    || trim.starts_with("```")
                    || trim.starts_with("~~~")
                {
                    r.candidates.push(candidate(
                        "markdown",
                        "file",
                        Strength::Syntax,
                        Support::Supported,
                        "MARKDOWN_TEXT_MARKERS_ONLY",
                    ));
                }
                if r.candidates.is_empty() {
                    r.notices.push(
                        if r.truncated {
                            "PREFIX_INSUFFICIENT_OR_SYNTAX_BUDGET"
                        } else {
                            "NO_CONFIRMED_BUILTIN_SYNTAX"
                        }
                        .into(),
                    );
                }
            }
        } else {
            r.notices.push("NON_UTF8_SAMPLE_NO_TEXT_GUESS".into());
        }
    } else {
        r.notices.push("BINARY_SAMPLE_NO_TEXT_GUESS".into());
    }
    let detected: BTreeSet<_> = r
        .candidates
        .iter()
        .filter(|c| c.strength != Strength::Hint)
        .map(|c| c.format.clone())
        .collect();
    r.hint_conflict =
        (!ext_hints.is_empty() && !mime_hints.is_empty() && ext_hints.is_disjoint(&mime_hints))
            || (!detected.is_empty()
                && [&ext_hints, &mime_hints]
                    .iter()
                    .any(|h| !h.is_empty() && h.is_disjoint(&detected)));
    if r.hint_conflict {
        r.notices.push("HINT_CONTENT_CONFLICT".into());
    }
    for id in hints {
        if !r.candidates.iter().any(|c| c.format == id) {
            let kind = if id == "directory" || id == "markdown-directory" {
                "directory"
            } else {
                "file"
            };
            r.candidates.push(candidate(
                &id,
                kind,
                Strength::Hint,
                Support::Unconfirmed,
                "ADVISORY_EXTENSION_OR_MIME_ONLY",
            ));
        }
    }
    finish(&mut r);
    p.check(start)?;
    Ok(r)
}
