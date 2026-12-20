//! Read-only recognition. Opens only one file prefix or two fixed root manifests.
use anyhow::{Context, Result, ensure};
use schall_smem_exchange::{
    Limits,
    probe::{self, Candidate, Input, Report, Status, Strength, Support},
    sha256,
};
use std::{
    ffi::CString,
    fs::File,
    io::Read,
    os::{
        fd::{AsRawFd, FromRawFd},
        unix::{ffi::OsStrExt, fs::MetadataExt},
    },
    path::Path,
    time::Instant,
};
fn path(s: &std::ffi::OsStr) -> Result<CString> {
    Ok(CString::new(s.as_bytes())?)
}
fn sample(f: &File, cap: usize, l: &Limits) -> Result<(Vec<u8>, u64)> {
    let start = Instant::now();
    let p = probe::limits(l);
    p.check(start)?;
    let before = f.metadata()?;
    ensure!(
        before.is_file() && before.nlink() == 1,
        "PROBE_REGULAR_SINGLE_LINK"
    );
    let mut out = Vec::new();
    let mut reader = f.take(cap as u64);
    let mut buf = [0; 4096];
    loop {
        p.check(start)?;
        let n = reader.read(&mut buf)?;
        if n == 0 {
            break;
        }
        out.extend_from_slice(&buf[..n]);
    }
    let after = f.metadata()?;
    ensure!(
        before.len() == after.len()
            && before.mtime() == after.mtime()
            && before.mtime_nsec() == after.mtime_nsec()
            && after.nlink() == 1,
        "PROBE_SOURCE_CHANGED"
    );
    ensure!(
        out.len() as u64 == before.len().min(cap as u64),
        "PROBE_SOURCE_CHANGED"
    );
    Ok((out, before.len()))
}
/// Explicit raw-prefix snapshot for trusted header refiners. Never print these bytes
/// as a content-free probe report. No registered adapter/plugin is called.
pub fn file_sample(source: &Path, mime: Option<&str>, l: &Limits) -> Result<(Report, Vec<u8>)> {
    let name = path(source.as_os_str())?;
    let fd = unsafe {
        libc::open(
            name.as_ptr(),
            libc::O_RDONLY | libc::O_CLOEXEC | libc::O_NOFOLLOW | libc::O_NONBLOCK,
        )
    };
    ensure!(fd >= 0, "PROBE_OPEN: {}", std::io::Error::last_os_error());
    let f = unsafe { File::from_raw_fd(fd) };
    let (bytes, total) = sample(&f, probe::MAX_SAMPLE, l)?;
    let extension = source.extension().and_then(|s| s.to_str());
    let r = probe::inspect(
        Input {
            prefix: &bytes,
            total_bytes: total,
            extension,
            media_type: mime,
        },
        l,
    )?;
    Ok((r, bytes))
}

/// A native signature is recognized but cannot be validated by this SDK.
pub fn file(source: &Path, mime: Option<&str>, l: &Limits) -> Result<Report> {
    let (mut r, _) = file_sample(source, mime, l)?;
    if let Some(c) = r
        .candidates
        .iter_mut()
        .find(|c| c.format == "native" && c.strength == Strength::Signature)
    {
        r.status = Status::Unsupported;
        c.support = Support::Unconfirmed;
        r.notices.push("PORTABLE_NATIVE_BACKEND_UNAVAILABLE".into());
    }
    Ok(r)
}

pub fn directory(source: &Path, l: &Limits) -> Result<Report> {
    let start = Instant::now();
    let p = probe::limits(l);
    p.check(start)?;
    let name = path(source.as_os_str())?;
    let fd = unsafe {
        libc::open(
            name.as_ptr(),
            libc::O_RDONLY | libc::O_CLOEXEC | libc::O_DIRECTORY | libc::O_NOFOLLOW,
        )
    };
    ensure!(fd >= 0, "PROBE_ROOT: {}", std::io::Error::last_os_error());
    let root = unsafe { File::from_raw_fd(fd) };
    let mut result = probe::inspect(
        Input {
            prefix: &[],
            total_bytes: 0,
            extension: None,
            media_type: None,
        },
        l,
    )?;
    result.input_kind = "directory".into();
    result.notices = vec![
        "TWO_FIXED_MANIFESTS_ONLY_NO_ENTRIES_OR_LINKS_OPENED".into(),
        "RECOGNITION_IS_NOT_VALIDATION_OR_AUTHENTICATION".into(),
    ];
    let mut digests = Vec::new();
    for (name, expected) in [
        ("smem.directory.json", "directory"),
        ("smem-markdown-manifest.json", "markdown-directory"),
    ] {
        p.check(start)?;
        let n = CString::new(name)?;
        let fd = unsafe {
            libc::openat(
                root.as_raw_fd(),
                n.as_ptr(),
                libc::O_RDONLY | libc::O_CLOEXEC | libc::O_NOFOLLOW | libc::O_NONBLOCK,
            )
        };
        if fd < 0 {
            let e = std::io::Error::last_os_error();
            if e.raw_os_error() == Some(libc::ENOENT) {
                digests.push((name, 0u64, "absent".to_string()));
                continue;
            }
            result.status = Status::Blocked;
            result.candidates.push(Candidate {
                format: expected.into(),
                required_input: "directory".into(),
                strength: Strength::Hint,
                support: Support::Unconfirmed,
                evidence: vec!["FIXED_MANIFEST_UNSAFE_OR_UNREADABLE".into()],
            });
            digests.push((name, 0u64, "unreadable".to_string()));
            continue;
        }
        let file = unsafe { File::from_raw_fd(fd) };
        let sampled = sample(&file, probe::MAX_SAMPLE / 2, l);
        let (bytes, total) = match sampled {
            Ok(v) => v,
            Err(_) => {
                p.check(start)?;
                result.status = Status::Blocked;
                result.candidates.push(Candidate {
                    format: expected.into(),
                    required_input: "directory".into(),
                    strength: Strength::Hint,
                    support: Support::Unconfirmed,
                    evidence: vec!["FIXED_MANIFEST_NOT_STABLE_REGULAR_SINGLE_LINK".into()],
                });
                digests.push((name, 0u64, "unsafe".to_string()));
                continue;
            }
        };
        result.sampled_bytes += bytes.len();
        result.total_bytes = result
            .total_bytes
            .checked_add(total)
            .context("PROBE_SIZE")?;
        result.truncated |= total > bytes.len() as u64;
        digests.push((name, total, sha256(&bytes)));
        let r = probe::inspect(
            Input {
                prefix: &bytes,
                total_bytes: total,
                extension: None,
                media_type: None,
            },
            l,
        )?;
        if let Some(c) = r
            .candidates
            .into_iter()
            .find(|c| c.format == expected && c.strength != Strength::Hint)
        {
            if c.support == Support::UnsupportedVersion {
                result.status = Status::Unsupported;
            } else if r.status == Status::Blocked {
                result.status = Status::Blocked;
            }
            result.candidates.push(c);
        } else {
            let incomplete = r.truncated || r.status == Status::Incomplete;
            if !matches!(result.status, Status::Blocked | Status::Unsupported) {
                result.status = if incomplete {
                    Status::Incomplete
                } else {
                    Status::Blocked
                };
            }
            result.candidates.push(Candidate {
                format: expected.into(),
                required_input: "directory".into(),
                strength: Strength::Hint,
                support: Support::Unconfirmed,
                evidence: vec![
                    if incomplete {
                        "FIXED_MANIFEST_PREFIX_INSUFFICIENT"
                    } else {
                        "FIXED_MANIFEST_PROFILE_NOT_CONFIRMED"
                    }
                    .into(),
                ],
            });
        }
    }
    result.sample_sha256 = sha256(&serde_json::to_vec(&digests)?);
    if result.truncated {
        result
            .notices
            .push("MANIFEST_PREFIXES_ONLY_UNSAMPLED_SUFFIX_NOT_VALIDATED".into());
    }
    probe::finish(&mut result);
    p.check(start)?;
    Ok(result)
}
