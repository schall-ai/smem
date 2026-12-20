use anyhow::{Result, ensure};
use schall_smem_exchange::Limits;
use std::{
    fs::{File, OpenOptions},
    io::Write,
    path::Path,
};
pub fn input(path: &Path) -> Result<File> {
    ensure!(cfg!(unix), "CONVERT_PLATFORM");
    let mut o = OpenOptions::new();
    o.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        o.custom_flags(libc::O_NOFOLLOW | libc::O_CLOEXEC | libc::O_NONBLOCK);
    }
    let f = o.open(path)?;
    let m = f.metadata()?;
    use std::os::unix::fs::MetadataExt;
    ensure!(
        m.is_file() && m.nlink() == 1,
        "PORTABLE_REGULAR_SINGLE_LINK"
    );
    Ok(f)
}
pub fn publish(path: &Path, bytes: &[u8], limits: &Limits) -> Result<()> {
    let start = std::time::Instant::now();
    limits.check(start)?;
    ensure!(cfg!(unix), "CONVERT_PLATFORM");
    ensure!(
        path.is_absolute() && bytes.len() <= limits.input_bytes,
        "CONVERT_TARGET"
    );
    let parent = path
        .parent()
        .ok_or_else(|| anyhow::anyhow!("CONVERT_TARGET"))?
        .canonicalize()?;
    // One atomic no-replace hard link from a private, exclusively-created staging file.
    let stage = parent.join(format!(".smem-convert-{}", uuid::Uuid::new_v4()));
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let result = (|| -> Result<()> {
        let mut f = options.open(&stage)?;
        for chunk in bytes.chunks(65536) {
            limits.check(start)?;
            f.write_all(chunk)?;
        }
        f.sync_all()?;
        limits.check(start)?;
        std::fs::hard_link(&stage, path)?;
        File::open(&parent)?.sync_all()?;
        Ok(())
    })();
    let _ = std::fs::remove_file(stage);
    result
}
