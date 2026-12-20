//! Explicit manifest-selected directory profiles. No discovery, link traversal or plugins.
use anyhow::{Context, Result, ensure};
use base64::{Engine, engine::general_purpose::STANDARD};
use schall_smem_exchange::{codecs, *};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    ffi::CString,
    fs::{File, OpenOptions},
    io::Write,
    os::{
        fd::{AsRawFd, FromRawFd},
        unix::{
            ffi::OsStrExt,
            fs::{DirBuilderExt, MetadataExt, OpenOptionsExt},
        },
    },
    path::{Path, PathBuf},
    time::Instant,
};
const MANIFEST: &str = "smem.directory.json";
const MARKDOWN_MANIFEST: &str = "smem-markdown-manifest.json";
const MAX_FILES: usize = 4096;
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub path: String,
    pub bytes: u64,
    pub sha256: String,
    pub role: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub format: String,
    pub version: u32,
    pub model_sha256: String,
    pub files: Vec<Entry>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Selected {
    pub path: String,
    pub sha256: String,
    pub id: Identity,
    pub kind: String,
    pub media_type: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MarkdownManifest {
    pub format: String,
    pub version: u32,
    pub files: Vec<Selected>,
}
pub struct Package {
    pub files: BTreeMap<String, Vec<u8>>,
}
/// A deliberately narrow portable spelling, including case-fold collision protection.
pub fn portable(path: &str) -> Result<()> {
    ensure!(
        !path.is_empty() && path.len() <= 1024 && path.split('/').count() <= 16,
        "DIRECTORY_PATH"
    );
    for c in path.split('/') {
        ensure!(
            !c.is_empty()
                && c.len() <= 255
                && c != "."
                && c != ".."
                && !c.ends_with('.')
                && c.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b)),
            "DIRECTORY_PATH"
        );
        let stem = c.split('.').next().unwrap_or("").to_ascii_uppercase();
        ensure!(
            ![
                "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7",
                "COM8", "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8",
                "LPT9"
            ]
            .contains(&stem.as_str()),
            "DIRECTORY_RESERVED_PATH"
        );
    }
    Ok(())
}
fn paths<'a>(items: impl Iterator<Item = &'a str>) -> Result<()> {
    let mut seen = BTreeSet::new();
    for p in items {
        portable(p)?;
        ensure!(
            seen.insert(p.to_ascii_lowercase()),
            "DIRECTORY_PATH_COLLISION"
        );
    }
    for p in &seen {
        for (i, _) in p.match_indices('/') {
            ensure!(!seen.contains(&p[..i]), "DIRECTORY_PATH_COLLISION");
        }
    }
    Ok(())
}
fn budget(files: &BTreeMap<String, Vec<u8>>, l: &Limits) -> Result<()> {
    ensure!(
        files.len() <= MAX_FILES
            && files
                .values()
                .try_fold(0usize, |n, v| n.checked_add(v.len()))
                .is_some_and(|n| n <= l.input_bytes),
        "DIRECTORY_LIMIT"
    );
    paths(files.keys().map(String::as_str))
}
fn parsed<T: serde::de::DeserializeOwned>(raw: &[u8], l: &Limits) -> Result<T> {
    let mut wire = l.clone();
    wire.depth = 96;
    schall_smem_exchange::lexical::parse(raw, &wire)?;
    Ok(serde_json::from_slice(raw)?)
}
fn view(o: &Object) -> Result<Vec<u8>> {
    let current = o
        .revisions
        .iter()
        .find(|r| r.id == o.current)
        .context("DIRECTORY_CURRENT")?;
    let text = current.text.as_deref().unwrap_or("");
    let max = o.title.split('`').chain(text.split('`')).count() + 3;
    let fence = "`".repeat(max);
    Ok(format!("# S-Mem bound view\n\nRead-only view; full semantic data in data.json.\n\nIdentity: {}\n\n{fence}text\n{}\n\n{text}\n{fence}\n",serde_json::to_string(&o.id)?,o.title).into_bytes())
}
pub fn encode(b: &Bundle, l: &Limits) -> Result<Package> {
    let start = Instant::now();
    let mut files = BTreeMap::new();
    files.insert("data.json".into(), codecs::write_json(b, l)?);
    for o in &b.objects {
        l.check(start)?;
        let id = sha256(&serde_json::to_vec(&o.id)?);
        ensure!(
            files.insert(format!("views/{id}.md"), view(o)?).is_none(),
            "DIRECTORY_ID_HASH_COLLISION"
        );
    }
    for a in &b.attachments {
        l.check(start)?;
        if let Some(raw) = &a.data {
            files.insert(format!("assets/{}.bin", a.sha256), STANDARD.decode(raw)?);
        }
    }
    let entries = files
        .iter()
        .map(|(p, v)| Entry {
            path: p.clone(),
            bytes: v.len() as u64,
            sha256: sha256(v),
            role: if p == "data.json" {
                "data"
            } else if p.starts_with("views/") {
                "view"
            } else {
                "attachment"
            }
            .into(),
        })
        .collect();
    let manifest = Manifest {
        format: "smem.directory/1".into(),
        version: 1,
        model_sha256: codecs::model_hash(b, l)?,
        files: entries,
    };
    files.insert(MANIFEST.into(), serde_json::to_vec_pretty(&manifest)?);
    budget(&files, l)?;
    l.check(start)?;
    Ok(Package { files })
}
fn cpath(path: &std::ffi::OsStr) -> Result<CString> {
    Ok(CString::new(path.as_bytes())?)
}
fn root(path: &Path) -> Result<File> {
    let name = cpath(path.as_os_str())?;
    let fd = unsafe {
        libc::open(
            name.as_ptr(),
            libc::O_RDONLY | libc::O_CLOEXEC | libc::O_DIRECTORY | libc::O_NOFOLLOW,
        )
    };
    ensure!(
        fd >= 0,
        "DIRECTORY_ROOT: {}",
        std::io::Error::last_os_error()
    );
    Ok(unsafe { File::from_raw_fd(fd) })
}
fn input_at(root: &File, path: &str) -> Result<File> {
    portable(path)?;
    let mut dir = root.try_clone()?;
    let parts: Vec<_> = path.split('/').collect();
    for (i, p) in parts.iter().enumerate() {
        let name = CString::new(*p)?;
        let last = i + 1 == parts.len();
        let flags = libc::O_RDONLY
            | libc::O_CLOEXEC
            | libc::O_NOFOLLOW
            | libc::O_NONBLOCK
            | if last { 0 } else { libc::O_DIRECTORY };
        let fd = unsafe { libc::openat(dir.as_raw_fd(), name.as_ptr(), flags) };
        ensure!(
            fd >= 0,
            "DIRECTORY_OPEN: {}",
            std::io::Error::last_os_error()
        );
        let file = unsafe { File::from_raw_fd(fd) };
        if last {
            let m = file.metadata()?;
            ensure!(
                m.is_file() && m.nlink() == 1,
                "DIRECTORY_REGULAR_SINGLE_LINK"
            );
            return Ok(file);
        }
        dir = file;
    }
    anyhow::bail!("DIRECTORY_PATH")
}
fn fetch(
    root: &File,
    path: &str,
    files: &mut BTreeMap<String, Vec<u8>>,
    l: &Limits,
) -> Result<Vec<u8>> {
    let bytes = codecs::read_bounded(input_at(root, path)?, l)?;
    ensure!(!files.contains_key(path), "DIRECTORY_DUPLICATE");
    files.insert(path.into(), bytes.clone());
    budget(files, l)?;
    Ok(bytes)
}
fn source_hash(files: &BTreeMap<String, Vec<u8>>) -> Result<String> {
    let map: BTreeMap<_, _> = files.iter().map(|(k, v)| (k, sha256(v))).collect();
    Ok(sha256(&serde_json::to_vec(&map)?))
}
pub fn read(profile: &str, path: &Path, l: &Limits) -> Result<(Bundle, Report)> {
    let start = Instant::now();
    l.check(start)?;
    let root = root(path)?;
    let mut files = BTreeMap::new();
    let (b, mut report) = match profile {
        "directory" => {
            let raw = fetch(&root, MANIFEST, &mut files, l)?;
            let m: Manifest = parsed(&raw, l)?;
            ensure!(
                m.format == "smem.directory/1" && m.version == 1 && m.files.len() < MAX_FILES,
                "DIRECTORY_MANIFEST"
            );
            paths(m.files.iter().map(|e| e.path.as_str()))?;
            ensure!(
                m.files.iter().all(|e| e.path != MANIFEST),
                "DIRECTORY_MANIFEST"
            );
            let selected = m
                .files
                .iter()
                .find(|e| e.path == "data.json" && e.role == "data")
                .context("DIRECTORY_DATA")?;
            let data = fetch(&root, &selected.path, &mut files, l)?;
            ensure!(
                sha256(&data) == selected.sha256 && data.len() as u64 == selected.bytes,
                "DIRECTORY_HASH"
            );
            let b = codecs::read_json(data.as_slice(), l)?;
            let expected = encode(&b, l)?;
            let expected_m: Manifest = parsed(&expected.files[MANIFEST], l)?;
            ensure!(m == expected_m, "DIRECTORY_BINDING");
            for e in &m.files {
                l.check(start)?;
                if e.path == "data.json" {
                    continue;
                }
                let raw = fetch(&root, &e.path, &mut files, l)?;
                ensure!(
                    sha256(&raw) == e.sha256 && raw.len() as u64 == e.bytes,
                    "DIRECTORY_HASH"
                );
            }
            let r = codecs::report("smem.directory/1", &[], &b, l)?;
            (b, r)
        }
        "markdown-directory" => {
            let raw = fetch(&root, MARKDOWN_MANIFEST, &mut files, l)?;
            let m: MarkdownManifest = parsed(&raw, l)?;
            ensure!(
                m.format == "smem.markdown-directory/1"
                    && m.version == 1
                    && m.files.len() < MAX_FILES,
                "DIRECTORY_MANIFEST"
            );
            paths(m.files.iter().map(|e| e.path.as_str()))?;
            let mut b = Bundle::default();
            for e in &m.files {
                l.check(start)?;
                ensure!(
                    ["markdown", "attachment"].contains(&e.kind.as_str())
                        && e.path != MARKDOWN_MANIFEST,
                    "DIRECTORY_KIND"
                );
                let raw = fetch(&root, &e.path, &mut files, l)?;
                ensure!(sha256(&raw) == e.sha256, "DIRECTORY_HASH");
                if !b
                    .scopes
                    .iter()
                    .any(|s| s.namespace == e.id.namespace && s.scope == e.id.scope)
                {
                    b.scopes.push(Scope {
                        namespace: e.id.namespace.clone(),
                        scope: e.id.scope.clone(),
                        complete: false,
                        deletion_semantics: false,
                    });
                }
                let attachment = e.kind == "attachment";
                ensure!(
                    !e.media_type.is_empty() && e.media_type.len() <= 256,
                    "DIRECTORY_MEDIA_TYPE"
                );
                let text = if attachment {
                    None
                } else {
                    Some(std::str::from_utf8(&raw)?.to_owned())
                };
                let digest = sha256(&raw);
                if attachment {
                    let asset = Attachment {
                        sha256: digest.clone(),
                        media_type: e.media_type.clone(),
                        bytes: raw.len() as u64,
                        data: Some(STANDARD.encode(&raw)),
                        external: None,
                        omitted: false,
                    };
                    if let Some(old) = b.attachments.iter().find(|a| a.sha256 == digest) {
                        ensure!(old == &asset, "DIRECTORY_ATTACHMENT_COLLISION");
                    } else {
                        b.attachments.push(asset);
                    }
                }
                b.objects.push(Object {
                    id: e.id.clone(),
                    kind: if attachment {
                        Kind::Attachment
                    } else {
                        Kind::Document
                    },
                    title: e.path.clone(),
                    current: digest.clone(),
                    revisions: vec![Revision {
                        id: digest.clone(),
                        original: Some(Raw::new(&e.media_type, &raw)),
                        text,
                        data: None,
                        times: BTreeMap::new(),
                        provenance: vec![],
                    }],
                    fields: BTreeMap::from([(
                        "directory.path".into(),
                        Value::Text(e.path.clone()),
                    )]),
                    attachments: if attachment { vec![digest] } else { vec![] },
                });
            }
            validate(&b, l)?;
            let mut r = codecs::report("smem.markdown-directory/1", &[], &b, l)?;
            r.lossless = false;
            r.notices = vec![
                Notice {
                    object: None,
                    component: "directory semantics".into(),
                    outcome: Outcome::Unsupported,
                    code: "YAML_LINKS_PLUGINS_DOMAIN_SEMANTICS_NOT_INTERPRETED".into(),
                },
                Notice {
                    object: None,
                    component: "directory selection".into(),
                    outcome: Outcome::Omitted,
                    code: "ONLY_MANIFEST_FILES_READ_NO_FULL_VAULT_CLAIM".into(),
                },
            ];
            (b, r)
        }
        _ => anyhow::bail!("DIRECTORY_PROFILE"),
    };
    report.source_sha256 = source_hash(&files)?;
    l.check(start)?;
    Ok((b, report))
}
/// macOS atomic no-replace publication; all children are written privately before rename.
pub fn publish(path: &Path, p: &Package, l: &Limits) -> Result<()> {
    let start = Instant::now();
    l.check(start)?;
    budget(&p.files, l)?;
    ensure!(
        cfg!(target_os = "macos") && path.is_absolute(),
        "DIRECTORY_PUBLICATION_PLATFORM"
    );
    let parent = path.parent().context("DIRECTORY_TARGET")?.canonicalize()?;
    let parent_fd = root(&parent)?;
    let name = path.file_name().context("DIRECTORY_TARGET")?;
    ensure!(name != "." && name != "..", "DIRECTORY_TARGET");
    let stage = parent.join(format!(".smem-directory-{}", uuid::Uuid::new_v4()));
    std::fs::DirBuilder::new().mode(0o700).create(&stage)?;
    let result = (|| -> Result<()> {
        let mut dirs = BTreeSet::<PathBuf>::new();
        for (relative, bytes) in &p.files {
            l.check(start)?;
            let output = stage.join(relative);
            if let Some(sub) = output.parent() {
                let mut d = std::fs::DirBuilder::new();
                d.recursive(true).mode(0o700);
                d.create(sub)?;
                let mut current = Some(sub);
                while let Some(v) = current {
                    if !v.starts_with(&stage) {
                        break;
                    }
                    dirs.insert(v.to_path_buf());
                    current = v.parent();
                }
            }
            let mut f = OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(output)?;
            for chunk in bytes.chunks(65536) {
                l.check(start)?;
                f.write_all(chunk)?;
            }
            f.sync_all()?;
        }
        for d in dirs.iter().rev() {
            File::open(d)?.sync_all()?;
        }
        l.check(start)?;
        #[cfg(target_os = "macos")]
        {
            let from = cpath(stage.file_name().context("DIRECTORY_TARGET")?)?;
            let to = cpath(name)?;
            let code = unsafe {
                libc::renameatx_np(
                    parent_fd.as_raw_fd(),
                    from.as_ptr(),
                    parent_fd.as_raw_fd(),
                    to.as_ptr(),
                    libc::RENAME_EXCL,
                )
            };
            ensure!(
                code == 0,
                "DIRECTORY_PUBLISH: {}",
                std::io::Error::last_os_error()
            );
        }
        #[cfg(not(target_os = "macos"))]
        anyhow::bail!("DIRECTORY_PUBLICATION_PLATFORM");
        parent_fd.sync_all()?;
        Ok(())
    })();
    let _ = std::fs::remove_dir_all(stage);
    result
}
