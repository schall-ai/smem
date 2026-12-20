//! Portable snapshot carrier 1. No extraction, compression, native backend or apply.
use crate::{Bundle, Limits, codecs, directory, sha256};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::File,
    io::{Read, Write},
    path::Path,
    time::{Duration, Instant},
};
pub const MAGIC: &[u8; 8] = b"SMEMP01\n";
pub const END: &[u8; 8] = b"SMEMEND\n";
pub const HEADER: usize = 32;
pub const FOOTER: usize = 72;
pub const MAX_INDEX: usize = 1024 * 1024;
pub const MAX_MEMBERS: usize = 4096;
pub const MAX_BYTES: usize = 64 * 1024 * 1024;
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub path: String,
    pub offset: u64,
    pub bytes: u64,
    pub sha256: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Index {
    pub format: String,
    pub version: u32,
    pub profile: String,
    pub required: Vec<String>,
    pub model_sha256: String,
    pub entries: Vec<Entry>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Report {
    pub format: String,
    pub container_profile: String,
    pub source_sha256: String,
    pub index_sha256: String,
    pub model_sha256: String,
    pub file_bytes: usize,
    pub members: usize,
    pub fully_verified: bool,
    pub database_backend: bool,
    pub native_import: bool,
    pub native_mapping: bool,
    pub authentication: bool,
    pub source_authority: bool,
    pub lifecycle_applied: bool,
    pub privacy_closure_verified: bool,
    pub secret_safety_verified: bool,
    pub writes_applied_to_host: bool,
    pub optional_extension_semantics_checked: bool,
    pub conformance_awarded: Option<String>,
}
pub struct Snapshot {
    pub bundle: Bundle,
    pub report: Report,
}
fn capped(l: &Limits) -> Limits {
    let mut r = l.clone();
    let d = Limits::default();
    r.input_bytes = r.input_bytes.min(MAX_BYTES);
    r.decoded_bytes = r.decoded_bytes.min(MAX_BYTES);
    r.objects = r.objects.min(d.objects);
    r.relations = r.relations.min(d.relations);
    r.nodes = r.nodes.min(d.nodes);
    r.depth = r.depth.min(d.depth);
    r.string_bytes = r.string_bytes.min(d.string_bytes);
    r.duration = r.duration.min(Duration::from_secs(30));
    r
}
fn remaining(l: &Limits, start: Instant) -> Result<Limits> {
    l.check(start)?;
    let mut r = l.clone();
    r.duration = l
        .duration
        .checked_sub(start.elapsed())
        .context("PORTABLE_DEADLINE")?;
    Ok(r)
}
fn core_only(b: &Bundle) -> Result<()> {
    ensure!(
        b.required
            .iter()
            .all(|c| crate::exchange::CAPABILITIES.contains(&c.as_str())),
        "PORTABLE_REQUIRED_PROFILE_UNSUPPORTED"
    );
    Ok(())
}
fn header(bytes: &[u8], l: &Limits) -> Result<(usize, usize, usize)> {
    ensure!(
        bytes.len() >= HEADER && &bytes[..8] == MAGIC,
        "PORTABLE_MAGIC"
    );
    ensure!(
        bytes[8..16] == [1, 0, 0, 0, 32, 0, 0, 0],
        "PORTABLE_HEADER_VERSION_FLAGS"
    );
    let n = usize::try_from(u64::from_le_bytes(bytes[16..24].try_into()?))
        .context("PORTABLE_LENGTH")?;
    let body = usize::try_from(u64::from_le_bytes(bytes[24..32].try_into()?))
        .context("PORTABLE_LENGTH")?;
    ensure!(n > 0 && n <= MAX_INDEX, "PORTABLE_INDEX_LIMIT");
    let total = HEADER
        .checked_add(n)
        .and_then(|v| v.checked_add(body))
        .and_then(|v| v.checked_add(FOOTER))
        .context("PORTABLE_LENGTH")?;
    ensure!(
        total <= l.input_bytes && total <= MAX_BYTES,
        "PORTABLE_FILE_LIMIT"
    );
    Ok((n, body, total))
}
fn index(raw: &[u8], body: usize, l: &Limits) -> Result<Index> {
    let start = Instant::now();
    let mut wire = l.clone();
    wire.depth = wire.depth.min(12);
    crate::lexical::parse(raw, &wire).map_err(|_| anyhow::anyhow!("PORTABLE_INDEX_SYNTAX"))?;
    let m: Index =
        serde_json::from_slice(raw).map_err(|_| anyhow::anyhow!("PORTABLE_INDEX_SHAPE"))?;
    ensure!(
        m.format == "smem.portable-index/1"
            && m.version == 1
            && m.profile == "smem.directory/1"
            && m.required == ["smem.directory/1", "smem.exchange/1"],
        "PORTABLE_REQUIRED_PROFILE_UNSUPPORTED"
    );
    ensure!(
        crate::exchange::validate::digest(&m.model_sha256)
            && !m.entries.is_empty()
            && m.entries.len() <= MAX_MEMBERS,
        "PORTABLE_INDEX_LIMIT"
    );
    let mut end = 0u64;
    let mut previous = "";
    let mut names = BTreeSet::new();
    for e in &m.entries {
        l.check(start)?;
        directory::portable(&e.path).map_err(|_| anyhow::anyhow!("PORTABLE_MEMBER_PATH"))?;
        ensure!(
            e.path.as_str() > previous
                && names.insert(e.path.to_ascii_lowercase())
                && crate::exchange::validate::digest(&e.sha256),
            "PORTABLE_MEMBER_IDENTITY"
        );
        previous = &e.path;
        ensure!(e.offset == end, "PORTABLE_MEMBER_RANGE");
        end = end.checked_add(e.bytes).context("PORTABLE_MEMBER_RANGE")?;
        ensure!(end <= body as u64, "PORTABLE_MEMBER_RANGE");
    }
    for name in &names {
        for (i, _) in name.match_indices('/') {
            ensure!(!names.contains(&name[..i]), "PORTABLE_MEMBER_PREFIX");
        }
    }
    ensure!(
        end == body as u64 && names.contains("data.json") && names.contains("smem.directory.json"),
        "PORTABLE_CLOSED_INVENTORY"
    );
    Ok(m)
}
/// Deterministic complete snapshot; the inventory and member bytes are closed.
pub fn encode(b: &Bundle, limits: &Limits) -> Result<Vec<u8>> {
    let l = capped(limits);
    let start = Instant::now();
    l.check(start)?;
    core_only(b)?;
    let package = directory::encode(b, &remaining(&l, start)?)?;
    ensure!(package.files.len() <= MAX_MEMBERS, "PORTABLE_INDEX_LIMIT");
    let mut entries = Vec::new();
    let mut body = Vec::new();
    for (path, data) in package.files {
        l.check(start)?;
        let next = body
            .len()
            .checked_add(data.len())
            .context("PORTABLE_LENGTH")?;
        ensure!(next <= l.input_bytes, "PORTABLE_FILE_LIMIT");
        entries.push(Entry {
            path,
            offset: body.len() as u64,
            bytes: data.len() as u64,
            sha256: sha256(&data),
        });
        body.extend(data);
    }
    let m = Index {
        format: "smem.portable-index/1".into(),
        version: 1,
        profile: "smem.directory/1".into(),
        required: vec!["smem.directory/1".into(), "smem.exchange/1".into()],
        model_sha256: codecs::model_hash(b, &remaining(&l, start)?)?,
        entries,
    };
    let raw = serde_json::to_vec(&m)?;
    ensure!(raw.len() <= MAX_INDEX, "PORTABLE_INDEX_LIMIT");
    let mut out = MAGIC.to_vec();
    out.extend_from_slice(&[1, 0, 0, 0, 32, 0, 0, 0]);
    out.extend_from_slice(&(raw.len() as u64).to_le_bytes());
    out.extend_from_slice(&(body.len() as u64).to_le_bytes());
    header(&out, &l)?;
    out.extend(raw);
    out.extend(body);
    l.check(start)?;
    out.extend(sha256(&out).as_bytes());
    out.extend(END);
    l.check(start)?;
    Ok(out)
}
/// Full frame/member/model verification. No partial result is certified; no extraction.
pub fn decode(raw: &[u8], limits: &Limits) -> Result<Snapshot> {
    let l = capped(limits);
    let start = Instant::now();
    l.check(start)?;
    let (n, body, total) = header(raw, &l)?;
    ensure!(raw.len() == total, "PORTABLE_FILE_LENGTH");
    let commit = total - FOOTER;
    ensure!(
        &raw[total - 8..] == END && sha256(&raw[..commit]).as_bytes() == &raw[commit..total - 8],
        "PORTABLE_COMMIT"
    );
    let m = index(&raw[HEADER..HEADER + n], body, &remaining(&l, start)?)?;
    let content = &raw[HEADER + n..commit];
    let mut files = BTreeMap::new();
    for e in &m.entries {
        l.check(start)?;
        let a = usize::try_from(e.offset)?;
        let z = a
            .checked_add(usize::try_from(e.bytes)?)
            .context("PORTABLE_MEMBER_RANGE")?;
        let bytes = content.get(a..z).context("PORTABLE_MEMBER_RANGE")?;
        ensure!(sha256(bytes) == e.sha256, "PORTABLE_MEMBER_HASH");
        files.insert(e.path.clone(), bytes);
    }
    let b = codecs::read_json(
        *files.get("data.json").context("PORTABLE_DATA")?,
        &remaining(&l, start)?,
    )?;
    core_only(&b)?;
    let expected = directory::encode(&b, &remaining(&l, start)?)?;
    ensure!(
        expected.files.len() == files.len(),
        "PORTABLE_CLOSED_INVENTORY"
    );
    for (name, bytes) in &expected.files {
        l.check(start)?;
        ensure!(
            files.get(name).is_some_and(|got| *got == bytes.as_slice()),
            "PORTABLE_DIRECTORY_BINDING"
        );
    }
    let model = codecs::model_hash(&b, &remaining(&l, start)?)?;
    ensure!(model == m.model_sha256, "PORTABLE_MODEL_HASH");
    l.check(start)?;
    Ok(Snapshot {
        bundle: b,
        report: Report {
            format: "smem.portable-inspection/1".into(),
            container_profile: "smem.portable/1".into(),
            source_sha256: sha256(raw),
            index_sha256: sha256(&raw[HEADER..HEADER + n]),
            model_sha256: model,
            file_bytes: total,
            members: m.entries.len(),
            fully_verified: true,
            database_backend: false,
            native_import: false,
            native_mapping: false,
            authentication: false,
            source_authority: false,
            lifecycle_applied: false,
            privacy_closure_verified: false,
            secret_safety_verified: false,
            writes_applied_to_host: false,
            optional_extension_semantics_checked: false,
            conformance_awarded: None,
        },
    })
}
/// Early header-length checks and bounded chunks; complete snapshot remains buffered.
pub fn read(mut source: impl Read, limits: &Limits) -> Result<Snapshot> {
    let l = capped(limits);
    let start = Instant::now();
    l.check(start)?;
    let mut raw = vec![0; HEADER];
    read_exact(&mut source, &mut raw, &l, start)?;
    let (_, _, total) = header(&raw, &l)?;
    raw.resize(total, 0);
    read_exact(&mut source, &mut raw[HEADER..], &l, start)?;
    let mut extra = [0];
    l.check(start)?;
    ensure!(source.read(&mut extra)? == 0, "PORTABLE_TRAILING");
    decode(&raw, &remaining(&l, start)?)
}
fn read_exact(r: &mut impl Read, target: &mut [u8], l: &Limits, start: Instant) -> Result<()> {
    let mut position = 0;
    while position < target.len() {
        l.check(start)?;
        let end = (position + 65536).min(target.len());
        let n = match r.read(&mut target[position..end]) {
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            other => other?,
        };
        ensure!(n > 0, "PORTABLE_TRUNCATED");
        position += n;
    }
    Ok(())
}
pub fn read_file(path: &Path, limits: &Limits) -> Result<Snapshot> {
    use std::os::unix::fs::MetadataExt;
    let l = capped(limits);
    let start = Instant::now();
    l.check(start)?;
    let mut f = crate::files::input(path)?;
    let before = f.metadata()?;
    ensure!(before.len() <= l.input_bytes as u64, "PORTABLE_FILE_LIMIT");
    let snapshot = read(&mut f, &remaining(&l, start)?)?;
    let after = f.metadata()?;
    ensure!(
        before.dev() == after.dev()
            && before.ino() == after.ino()
            && before.len() == after.len()
            && before.len() == snapshot.report.file_bytes as u64
            && before.mtime() == after.mtime()
            && before.mtime_nsec() == after.mtime_nsec()
            && before.ctime() == after.ctime()
            && before.ctime_nsec() == after.ctime_nsec()
            && after.nlink() == 1,
        "PORTABLE_SOURCE_CHANGED"
    );
    l.check(start)?;
    Ok(snapshot)
}
/// Atomic no-replace move in an opened parent. Post-move sync errors mean uncertainty.
pub fn write_new(b: &Bundle, path: &Path, limits: &Limits) -> Result<Report> {
    let l = capped(limits);
    let start = Instant::now();
    let bytes = encode(b, &remaining(&l, start)?)?;
    let report = decode(&bytes, &remaining(&l, start)?)?.report;
    publish(path, &bytes, &remaining(&l, start)?)?;
    Ok(report)
}
/// Lossless explicit stream export from a verified model to one new output file.
pub fn export_new(format: &str, b: &Bundle, path: &Path, limits: &Limits) -> Result<()> {
    let l = capped(limits);
    let start = Instant::now();
    l.check(start)?;
    core_only(b)?;
    ensure!(
        ["json", "markdown", "jsonl"].contains(&format),
        "PORTABLE_EXPORT_FORMAT"
    );
    let bytes = crate::io::write(format, b, &remaining(&l, start)?)?;
    publish(path, &bytes, &remaining(&l, start)?)
}
fn publish(path: &Path, bytes: &[u8], l: &Limits) -> Result<()> {
    use std::os::{
        fd::{AsRawFd, FromRawFd},
        unix::ffi::OsStrExt,
    };
    let start = Instant::now();
    l.check(start)?;
    ensure!(
        cfg!(target_os = "macos") && path.is_absolute(),
        "PORTABLE_PUBLICATION_PLATFORM"
    );
    let parent = path.parent().context("PORTABLE_TARGET")?.canonicalize()?;
    let parent_name = std::ffi::CString::new(parent.as_os_str().as_bytes())?;
    let name = std::ffi::CString::new(path.file_name().context("PORTABLE_TARGET")?.as_bytes())?;
    ensure!(
        name.as_bytes() != b"." && name.as_bytes() != b"..",
        "PORTABLE_TARGET"
    );
    let fd = unsafe {
        libc::open(
            parent_name.as_ptr(),
            libc::O_RDONLY | libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC,
        )
    };
    ensure!(fd >= 0, "PORTABLE_TARGET_DIRECTORY");
    let parent = unsafe { File::from_raw_fd(fd) };
    let stage = std::ffi::CString::new(format!(".smem-portable-{}", uuid::Uuid::new_v4()))?;
    let mut renamed = false;
    let mut created = false;
    let result = (|| -> Result<()> {
        let fd = unsafe {
            libc::openat(
                parent.as_raw_fd(),
                stage.as_ptr(),
                libc::O_WRONLY | libc::O_CREAT | libc::O_EXCL | libc::O_NOFOLLOW | libc::O_CLOEXEC,
                0o600,
            )
        };
        ensure!(fd >= 0, "PORTABLE_STAGE_CREATE");
        created = true;
        let mut output = unsafe { File::from_raw_fd(fd) };
        for chunk in bytes.chunks(65536) {
            l.check(start)?;
            output.write_all(chunk).context("PORTABLE_STAGE_WRITE")?;
            #[cfg(test)]
            checkpoint("during-write");
        }
        output.sync_all().context("PORTABLE_STAGE_SYNC")?;
        l.check(start)?;
        #[cfg(test)]
        checkpoint("before-rename");
        #[cfg(target_os = "macos")]
        {
            ensure!(
                unsafe {
                    libc::renameatx_np(
                        parent.as_raw_fd(),
                        stage.as_ptr(),
                        parent.as_raw_fd(),
                        name.as_ptr(),
                        libc::RENAME_EXCL,
                    )
                } == 0,
                "PORTABLE_TARGET_EXISTS_OR_RENAME_FAILED"
            );
            renamed = true;
        }
        #[cfg(test)]
        checkpoint("after-rename");
        parent
            .sync_all()
            .context("PORTABLE_PUBLICATION_UNCERTAIN")?;
        Ok(())
    })();
    if created && !renamed {
        unsafe { libc::unlinkat(parent.as_raw_fd(), stage.as_ptr(), 0) };
    }
    result
}
#[cfg(test)]
fn checkpoint(point: &str) {
    if std::env::var("SMEM_U04_CRASH_POINT").ok().as_deref() == Some(point) {
        std::process::exit(86);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    fn crash(name: &str, point: &str, expect_target: bool, expect_complete: bool) {
        if std::env::var("SMEM_U04_CRASH_POINT").is_ok() {
            let mut b = Bundle::default();
            b.extensions.push(crate::exchange::Extension {
                namespace: "test.crash/1".into(),
                required: false,
                raw: crate::Raw::new("application/octet-stream", &vec![7; 128 * 1024]),
            });
            write_new(
                &b,
                Path::new(&std::env::var_os("SMEM_U04_CRASH_TARGET").unwrap()),
                &Limits::default(),
            )
            .unwrap();
            panic!("crash hook not reached");
        }
        let d = tempfile::tempdir().unwrap();
        let path = d.path().join("target");
        let result = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", name, "--nocapture"])
            .env("SMEM_U04_CRASH_POINT", point)
            .env("SMEM_U04_CRASH_TARGET", &path)
            .output()
            .unwrap();
        assert_eq!(
            result.status.code(),
            Some(86),
            "{}",
            String::from_utf8_lossy(&result.stdout)
        );
        assert_eq!(path.exists(), expect_target);
        let files: Vec<_> = std::fs::read_dir(d.path())
            .unwrap()
            .map(|x| x.unwrap().path())
            .collect();
        assert_eq!(files.len(), 1);
        assert_eq!(
            std::fs::metadata(&files[0]).unwrap().permissions().mode() & 0o777,
            0o600
        );
        assert_eq!(std::fs::metadata(&files[0]).unwrap().nlink(), 1);
        assert_eq!(
            read_file(&files[0], &Limits::default()).is_ok(),
            expect_complete
        );
    }
    #[test]
    fn abrupt_exit_during_write_leaves_no_public_target() {
        crash(
            "single_file::tests::abrupt_exit_during_write_leaves_no_public_target",
            "during-write",
            false,
            false,
        );
    }
    #[test]
    fn abrupt_exit_before_rename_keeps_complete_stage_private() {
        crash(
            "single_file::tests::abrupt_exit_before_rename_keeps_complete_stage_private",
            "before-rename",
            false,
            true,
        );
    }
    #[test]
    fn abrupt_exit_after_rename_leaves_complete_single_link_target() {
        crash(
            "single_file::tests::abrupt_exit_after_rename_leaves_complete_single_link_target",
            "after-rename",
            true,
            true,
        );
    }
}
