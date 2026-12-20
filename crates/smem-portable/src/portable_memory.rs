//! Passive, explicitly selected Portable Memory directory integrity inspection.
//! No archive extraction, semantic import, signature trust, URI fetch or host writes.
use anyhow::{Context, Result, ensure};
use schall_smem_exchange::{Limits, Value, lexical, sha256};
use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    ffi::{CStr, CString},
    fs::{File, Metadata},
    io::Read,
    os::{
        fd::{AsRawFd, FromRawFd},
        unix::{ffi::OsStrExt, fs::MetadataExt},
    },
    path::Path,
    time::{Duration, Instant},
};
pub const MAX_FILES: usize = 4096;
pub const MAX_BYTES: usize = 64 * 1024 * 1024;
pub const MAX_FILE_BYTES: usize = 16 * 1024 * 1024;
pub const MAX_RECORDS: usize = 100_000;
pub const MAX_LINE_BYTES: usize = 1024 * 1024;
const KINDS: &[&str] = &[
    "episode",
    "entity",
    "edge",
    "fact",
    "factLink",
    "episodeLink",
    "resource",
    "chunk",
    "core",
    "procedure",
    "context",
    "community",
    "category",
    "preference",
    "secretRef",
    "tombstone",
    "log",
];
#[derive(Debug, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub path: String,
    pub bytes: usize,
    pub sha256: String,
    pub role: String,
    pub records: Option<usize>,
}
#[derive(Debug, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Report {
    pub format: String,
    pub status: String,
    pub source_format: String,
    pub source_claimed_conformance: String,
    pub manifest_sha256: String,
    pub checksums_sha256: String,
    /// SHA-256 of compact JSON of the sorted path -> exact-file-SHA256 map.
    pub inventory_sha256: String,
    pub total_bytes: usize,
    pub entries: Vec<Entry>,
    pub record_counts: BTreeMap<String, usize>,
    pub opaque_kinds: Vec<String>,
    pub bundle_digest_present: bool,
    pub signature_present: bool,
    pub signature_status: String,
    pub authentication_performed: bool,
    pub canonical_validation_performed: bool,
    pub record_schema_validation_performed: bool,
    pub semantic_validation_performed: bool,
    pub full_validation_performed: bool,
    pub conformance_awarded: Option<String>,
    pub auto_import: bool,
    pub native_mapping_performed: bool,
    pub tombstones_applied: bool,
    pub source_writes_performed: bool,
    pub notices: Vec<String>,
}
fn same(a: &Metadata, b: &Metadata) -> bool {
    a.dev() == b.dev()
        && a.ino() == b.ino()
        && a.mode() == b.mode()
        && a.nlink() == b.nlink()
        && a.len() == b.len()
        && a.mtime() == b.mtime()
        && a.mtime_nsec() == b.mtime_nsec()
        && a.ctime() == b.ctime()
        && a.ctime_nsec() == b.ctime_nsec()
}
fn open_at(dir: &File, name: &CStr) -> Result<File> {
    let fd = unsafe {
        libc::openat(
            dir.as_raw_fd(),
            name.as_ptr(),
            libc::O_RDONLY | libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_CLOEXEC,
        )
    };
    ensure!(fd >= 0, "PM_OPEN: {}", std::io::Error::last_os_error());
    Ok(unsafe { File::from_raw_fd(fd) })
}
struct Dir(*mut libc::DIR);
impl Drop for Dir {
    fn drop(&mut self) {
        unsafe {
            libc::closedir(self.0);
        }
    }
}
// fdopendir owns a separately opened description; it never consumes the traversal fd.
fn names(dir: &File, l: &Limits, start: Instant) -> Result<Vec<String>> {
    let f = open_at(dir, c".")?;
    use std::os::fd::IntoRawFd;
    let fd = f.into_raw_fd();
    let ptr = unsafe { libc::fdopendir(fd) };
    if ptr.is_null() {
        unsafe {
            libc::close(fd);
        }
        anyhow::bail!("PM_DIRECTORY");
    }
    let stream = Dir(ptr);
    let mut out = BTreeSet::new();
    loop {
        l.check(start)?;
        // POSIX requires errno=0 to distinguish end-of-directory from failure.
        #[cfg(target_os = "macos")]
        unsafe {
            *libc::__error() = 0;
        }
        #[cfg(target_os = "linux")]
        unsafe {
            *libc::__errno_location() = 0;
        }
        let entry = unsafe { libc::readdir(stream.0) };
        if entry.is_null() {
            ensure!(
                std::io::Error::last_os_error().raw_os_error() == Some(0),
                "PM_READDIR"
            );
            break;
        }
        let raw = unsafe { CStr::from_ptr((*entry).d_name.as_ptr()) };
        if raw.to_bytes() == b"." || raw.to_bytes() == b".." {
            continue;
        }
        let s = raw.to_str().context("PM_PATH_ENCODING")?;
        crate::directory::portable(s)?;
        ensure!(
            out.insert(s.to_owned()) && out.len() <= MAX_FILES * 2,
            "PM_ENTRY_LIMIT"
        );
    }
    Ok(out.into_iter().collect())
}
struct Inventory {
    files: BTreeMap<String, Vec<u8>>,
    dirs: BTreeSet<String>,
    total: usize,
    entries: usize,
}
fn walk(dir: &File, prefix: &str, inv: &mut Inventory, l: &Limits, start: Instant) -> Result<()> {
    l.check(start)?;
    let before = dir.metadata()?;
    ensure!(before.is_dir(), "PM_DIRECTORY");
    let entries = names(dir, l, start)?;
    for name in &entries {
        l.check(start)?;
        inv.entries += 1;
        ensure!(inv.entries <= MAX_FILES * 2, "PM_ENTRY_LIMIT");
        let path = if prefix.is_empty() {
            name.clone()
        } else {
            format!("{prefix}/{name}")
        };
        crate::directory::portable(&path)?;
        let c = CString::new(name.as_str())?;
        let mut st = std::mem::MaybeUninit::<libc::stat>::uninit();
        ensure!(
            unsafe {
                libc::fstatat(
                    dir.as_raw_fd(),
                    c.as_ptr(),
                    st.as_mut_ptr(),
                    libc::AT_SYMLINK_NOFOLLOW,
                )
            } == 0,
            "PM_STAT"
        );
        let st = unsafe { st.assume_init() };
        let ty = st.st_mode & libc::S_IFMT;
        ensure!(
            ty == libc::S_IFDIR || (ty == libc::S_IFREG && st.st_nlink == 1),
            "PM_REGULAR_SINGLE_LINK"
        );
        let mut f = open_at(dir, &c)?;
        let m = f.metadata()?;
        ensure!(
            m.dev() == st.st_dev as u64 && m.ino() == st.st_ino && m.mode() == st.st_mode as u32,
            "PM_SOURCE_CHANGED"
        );
        if m.is_dir() {
            inv.dirs.insert(path.clone());
            walk(&f, &path, inv, l, start)?;
        } else {
            ensure!(m.is_file() && m.nlink() == 1, "PM_REGULAR_SINGLE_LINK");
            ensure!(
                inv.files.len() < MAX_FILES && m.len() <= MAX_FILE_BYTES as u64,
                "PM_FILE_LIMIT"
            );
            let cap = l
                .input_bytes
                .min(MAX_BYTES)
                .saturating_sub(inv.total)
                .min(MAX_FILE_BYTES);
            ensure!(m.len() <= cap as u64, "PM_TOTAL_LIMIT");
            let mut raw = Vec::new();
            let mut buf = [0; 8192];
            let mut reader = (&mut f).take(cap as u64 + 1);
            loop {
                l.check(start)?;
                let n = reader.read(&mut buf)?;
                if n == 0 {
                    break;
                }
                ensure!(raw.len() + n <= cap, "PM_TOTAL_LIMIT");
                raw.extend_from_slice(&buf[..n]);
            }
            ensure!(
                raw.len() as u64 == m.len() && same(&m, &f.metadata()?),
                "PM_SOURCE_CHANGED"
            );
            inv.total += raw.len();
            ensure!(inv.files.insert(path, raw).is_none(), "PM_PATH_COLLISION");
        }
        // Verify the name still binds the object just read/traversed; no link following.
        let again = open_at(dir, &c)?;
        ensure!(same(&m, &again.metadata()?), "PM_SOURCE_CHANGED");
    }
    ensure!(
        same(&before, &dir.metadata()?) && entries == names(dir, l, start)?,
        "PM_SOURCE_CHANGED"
    );
    Ok(())
}
fn obj(v: &Value) -> Result<&BTreeMap<String, Value>> {
    match v {
        Value::Object(o) => Ok(o),
        _ => anyhow::bail!("PM_JSON_OBJECT"),
    }
}
fn text(v: &Value) -> Result<&str> {
    match v {
        Value::Text(s) => Ok(s),
        _ => anyhow::bail!("PM_STRING"),
    }
}
fn field<'a>(o: &'a BTreeMap<String, Value>, k: &str) -> Result<&'a Value> {
    o.get(k).context("PM_REQUIRED_FIELD")
}
fn uint(v: &Value) -> Result<usize> {
    match v {
        Value::Integer(s) if s.bytes().all(|b| b.is_ascii_digit()) => Ok(s.parse()?),
        _ => anyhow::bail!("PM_INTEGER"),
    }
}
fn hash(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
fn kind(path: &str) -> Option<&str> {
    if path == "audit/tombstones.jsonl" {
        Some("tombstone")
    } else if path == "audit/log.jsonl" {
        Some("log")
    } else {
        path.strip_prefix("items/")?
            .strip_suffix(".jsonl")
            .filter(|s| !s.is_empty() && !s.contains('/'))
    }
}
fn parse(raw: &[u8], l: &Limits) -> Result<Value> {
    ensure!(!raw.starts_with(b"\xef\xbb\xbf"), "PM_BOM");
    lexical::parse(raw, l)
}
/// Read an already unpacked, explicitly selected directory. This is integrity and
/// JSON-object framing inspection only; even a successful report grants no trust.
/// No atomic filesystem snapshot is claimed; observable mutations are rejected.
pub fn inspect(source: &Path, limits: &Limits) -> Result<Report> {
    Ok(read_snapshot(source, limits)?.0)
}
pub(crate) fn read_snapshot(
    source: &Path,
    limits: &Limits,
) -> Result<(Report, BTreeMap<String, Vec<u8>>)> {
    let mut l = limits.clone();
    l.input_bytes = l.input_bytes.min(MAX_BYTES);
    l.depth = l.depth.min(32);
    l.nodes = l.nodes.min(1_000_000);
    l.duration = l.duration.min(Duration::from_secs(30));
    let start = Instant::now();
    l.check(start)?;
    let name = CString::new(source.as_os_str().as_bytes())?;
    let fd = unsafe {
        libc::open(
            name.as_ptr(),
            libc::O_RDONLY
                | libc::O_DIRECTORY
                | libc::O_NOFOLLOW
                | libc::O_NONBLOCK
                | libc::O_CLOEXEC,
        )
    };
    ensure!(fd >= 0, "PM_ROOT: {}", std::io::Error::last_os_error());
    let root = unsafe { File::from_raw_fd(fd) };
    let mut inv = Inventory {
        files: BTreeMap::new(),
        dirs: BTreeSet::new(),
        total: 0,
        entries: 0,
    };
    walk(&root, "", &mut inv, &l, start)?;
    // Reject case aliases for files AND directory components, even on case-sensitive FS.
    let mut folded = BTreeSet::new();
    for p in inv.files.keys().chain(inv.dirs.iter()) {
        ensure!(folded.insert(p.to_ascii_lowercase()), "PM_PATH_COLLISION");
    }
    let raw = inv.files.get("manifest.json").context("PM_MANIFEST")?;
    ensure!(raw.len() <= MAX_LINE_BYTES, "PM_MANIFEST_LIMIT");
    let value = parse(raw, &l)?;
    let m = obj(&value)?;
    let version = text(field(m, "format")?)?;
    ensure!(
        ["1.0.0", "1.1.0"].contains(&version),
        "PM_UNSUPPORTED_VERSION"
    );
    let level = text(field(m, "conformanceLevel")?)?;
    ensure!(
        ["L0", "L1", "L2", "L3"].contains(&level),
        "PM_CONFORMANCE_CLAIM"
    );
    let declared = match field(m, "files")? {
        Value::Array(a) => a,
        _ => anyhow::bail!("PM_FILES"),
    };
    ensure!(declared.len() <= MAX_FILES - 2, "PM_FILE_LIMIT");
    let mut listed = BTreeMap::new();
    let mut expected_dirs = BTreeSet::new();
    let mut checksums = String::new();
    for e in declared {
        l.check(start)?;
        let e = obj(e)?;
        let p = text(field(e, "path")?)?;
        crate::directory::portable(p)?;
        ensure!(
            kind(p).is_some() || p.starts_with("embeddings/"),
            "PM_UNSUPPORTED_DATA_PATH"
        );
        let h = text(field(e, "sha256")?)?;
        ensure!(hash(h), "PM_HASH_ENCODING");
        let n = uint(field(e, "bytes")?)?;
        ensure!(n <= MAX_FILE_BYTES, "PM_FILE_LIMIT");
        ensure!(
            listed.insert(p.to_owned(), (n, h.to_owned())).is_none(),
            "PM_PATH_COLLISION"
        );
        for (i, _) in p.match_indices('/') {
            expected_dirs.insert(p[..i].to_owned());
        }
    }
    ensure!(inv.dirs == expected_dirs, "PM_UNLISTED_DIRECTORY");
    let allowed: BTreeSet<_> = listed
        .keys()
        .map(String::as_str)
        .chain(["manifest.json", "CHECKSUMS"])
        .chain(
            inv.files
                .contains_key("manifest.sig")
                .then_some("manifest.sig"),
        )
        .collect();
    ensure!(
        inv.files
            .keys()
            .map(String::as_str)
            .collect::<BTreeSet<_>>()
            == allowed,
        "PM_CLOSED_INVENTORY"
    );
    for (p, (n, h)) in &listed {
        let bytes = inv.files.get(p).context("PM_MISSING_FILE")?;
        ensure!(
            bytes.len() == *n && sha256(bytes) == *h,
            "PM_FILE_INTEGRITY"
        );
        checksums.push_str(&format!("{h}  {p}\n"));
    }
    let checks = inv.files.get("CHECKSUMS").context("PM_CHECKSUMS")?;
    ensure!(checks.as_slice() == checksums.as_bytes(), "PM_CHECKSUMS");
    let checks_hash = sha256(checks);
    if let Some(v) = m.get("bundleDigest") {
        ensure!(text(v)? == checks_hash, "PM_BUNDLE_DIGEST");
    }
    let mut counts = BTreeMap::<String, usize>::new();
    let mut entries = Vec::new();
    let mut records = 0;
    for (p, bytes) in &inv.files {
        l.check(start)?;
        let mut count = None;
        let role = if let Some(k) = kind(p) {
            ensure!(
                !bytes.is_empty() && bytes.ends_with(b"\n") && !bytes.contains(&b'\r'),
                "PM_JSONL_FRAMING"
            );
            let mut n = 0;
            for line in bytes[..bytes.len() - 1].split(|b| *b == b'\n') {
                l.check(start)?;
                records += 1;
                ensure!(
                    records <= MAX_RECORDS.min(l.objects) && line.len() <= MAX_LINE_BYTES,
                    "PM_RECORD_LIMIT"
                );
                obj(&parse(line, &l)?)?;
                n += 1;
            }
            ensure!(
                counts.insert(k.to_owned(), n).is_none(),
                "PM_DUPLICATE_KIND"
            );
            count = Some(n);
            if KINDS.contains(&k) {
                "record_object_framing_only"
            } else {
                "opaque_vendor_object_framing_only"
            }
        } else if p.starts_with("embeddings/") {
            "opaque_embedding_bytes"
        } else if p == "manifest.sig" {
            "unverified_signature_bytes"
        } else {
            "integrity_metadata"
        };
        entries.push(Entry {
            path: p.clone(),
            bytes: bytes.len(),
            sha256: sha256(bytes),
            role: role.into(),
            records: count,
        });
    }
    let declared_counts = obj(field(m, "counts")?)?;
    for (k, v) in declared_counts {
        ensure!(uint(v)? == counts.get(k).copied().unwrap_or(0), "PM_COUNTS");
    }
    ensure!(
        counts.keys().all(|k| declared_counts.contains_key(k)),
        "PM_COUNTS"
    );
    let signature = inv.files.contains_key("manifest.sig");
    let file_hashes: BTreeMap<_, _> = entries.iter().map(|e| (&e.path, &e.sha256)).collect();
    l.check(start)?;
    let report = Report {
        format: "smem.portable-memory-inspection/1".into(),
        status: "integrity_checked".into(),
        source_format: version.into(),
        source_claimed_conformance: level.into(),
        manifest_sha256: sha256(raw),
        checksums_sha256: checks_hash,
        inventory_sha256: sha256(&serde_json::to_vec(&file_hashes)?),
        total_bytes: inv.total,
        entries,
        opaque_kinds: counts
            .keys()
            .filter(|k| !KINDS.contains(&k.as_str()))
            .cloned()
            .collect(),
        record_counts: counts,
        bundle_digest_present: m.contains_key("bundleDigest"),
        signature_present: signature,
        signature_status: if signature {
            "present_unverified_no_trusted_keys"
        } else {
            "absent_no_trusted_keys"
        }
        .into(),
        authentication_performed: false,
        canonical_validation_performed: false,
        record_schema_validation_performed: false,
        semantic_validation_performed: false,
        full_validation_performed: false,
        conformance_awarded: None,
        auto_import: false,
        native_mapping_performed: false,
        tombstones_applied: false,
        source_writes_performed: false,
        notices: vec![
            "INTEGRITY_AND_JSON_OBJECT_FRAMING_ONLY",
            "PUBLIC_HASHES_DO_NOT_AUTHENTICATE",
            "SIGNATURES_IGNORED_NO_TRUST_CONFIGURATION",
            "SOURCE_CONFORMANCE_IS_UNVERIFIED_CLAIM",
            "NO_SEMANTIC_OR_NATIVE_IMPORT",
            "NO_TOMBSTONE_OR_REDACTION_LIFECYCLE",
            "ALL_CONTENT_AND_URIS_INERT",
            "NO_CANONICAL_JSON_OR_FULL_SCHEMA_VALIDATION",
            "BOUNDED_ASCII_PATH_PROFILE",
            "OBSERVED_READ_STATE_NOT_ATOMIC_SNAPSHOT",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect(),
    };
    Ok((report, inv.files))
}
