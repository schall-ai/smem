//! Explicit-format streams and safe new-file publication. Never auto-selects.
use crate::{Bundle, Limits, codecs, registry::Registry, sha256};
use anyhow::{Context, Result, ensure};
use std::{io::Read, path::Path, time::Instant};
/// Reads exact file bytes with cooperative budgets and observed mutation checks.
/// This is not an atomic filesystem snapshot or OS-I/O preemption.
pub fn read_bytes(path: &Path, l: &Limits) -> Result<Vec<u8>> {
    use std::os::unix::fs::MetadataExt;
    let start = Instant::now();
    l.check(start)?;
    let mut f = crate::files::input(path)?;
    let before = f.metadata()?;
    let bytes = codecs::read_bounded(&mut f, l)?;
    let after = f.metadata()?;
    ensure!(
        before.dev() == after.dev()
            && before.ino() == after.ino()
            && before.len() == after.len()
            && before.len() == bytes.len() as u64
            && before.mtime() == after.mtime()
            && before.mtime_nsec() == after.mtime_nsec()
            && before.ctime() == after.ctime()
            && before.ctime_nsec() == after.ctime_nsec()
            && after.nlink() == 1,
        "PORTABLE_SOURCE_CHANGED"
    );
    l.check(start)?;
    Ok(bytes)
}
pub fn read(format: &str, input: impl Read, l: &Limits) -> Result<Bundle> {
    let registry = Registry::default();
    let adapter = registry
        .get(format)
        .context("PORTABLE_EXPLICIT_FORMAT_REQUIRED")?;
    adapter.read(&mut { input }, l)
}
pub fn write(format: &str, b: &Bundle, l: &Limits) -> Result<Vec<u8>> {
    let registry = Registry::default();
    let adapter = registry
        .get(format)
        .context("PORTABLE_EXPLICIT_FORMAT_REQUIRED")?;
    ensure!(adapter.descriptor().export, "PORTABLE_IMPORT_ONLY");
    adapter.write(b, l)
}
pub fn read_file(format: &str, path: &Path, l: &Limits) -> Result<(Bundle, String)> {
    ensure!(
        Registry::default().get(format).is_some(),
        "PORTABLE_EXPLICIT_FORMAT_REQUIRED"
    );
    let bytes = read_bytes(path, l)?;
    Ok((read(format, bytes.as_slice(), l)?, sha256(&bytes)))
}
pub fn write_new(format: &str, b: &Bundle, path: &Path, l: &Limits) -> Result<()> {
    let bytes = write(format, b, l)?;
    crate::files::publish(path, &bytes, l)
}
