use schall_smem_portable as sdk;
use sdk::{Limits, profile as p};
use std::{fs, io::Read};
fn source() -> p::Snapshot {
    p::read_source(
        include_bytes!("../../../integrations/open-smem/fixtures/platform-memory-v0/source.json"),
        p::InputFormat::SourceJson,
        &Limits::default(),
    )
    .unwrap()
}
#[test]
fn three_stream_formats_preserve_profile_originals_and_exact_values() {
    let l = Limits::default();
    let s = source();
    let b = s.carrier(&l).unwrap();
    for format in ["json", "markdown", "jsonl"] {
        let bytes = sdk::io::write(format, &b, &l).unwrap();
        assert_eq!(sdk::io::read(format, bytes.as_slice(), &l).unwrap(), b);
    }
    assert_eq!(
        b.objects[0].fields["exact_number"],
        sdk::Value::Integer("9007199254740993".into())
    );
    assert!(!b.objects[0].fields.contains_key("absent"));
    assert_eq!(b.objects[0].fields["present_null"], sdk::Value::Null);
}
#[test]
fn new_file_roundtrip_is_private_and_never_clobbers() {
    use std::os::unix::fs::PermissionsExt;
    let l = Limits::default();
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("data.json");
    let b = source().carrier(&l).unwrap();
    sdk::io::write_new("json", &b, &path, &l).unwrap();
    let bytes = fs::read(&path).unwrap();
    assert_eq!(
        fs::metadata(&path).unwrap().permissions().mode() & 0o777,
        0o600
    );
    assert_eq!(
        sdk::io::read_file("json", &path, &l).unwrap(),
        (b.clone(), sdk::sha256(&bytes))
    );
    assert!(sdk::io::write_new("json", &b, &path, &l).is_err());
    assert_eq!(fs::read(&path).unwrap(), bytes);
    assert_eq!(fs::read_dir(d.path()).unwrap().count(), 1);
}
#[test]
fn unknown_and_native_selectors_rejected_before_stream_io() {
    struct NoRead;
    impl Read for NoRead {
        fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
            panic!("must not read")
        }
    }
    let l = Limits::default();
    for format in ["auto", "native", "future"] {
        assert!(sdk::io::read(format, NoRead, &l).is_err());
        assert!(
            sdk::io::read_file(format, std::path::Path::new("/must-not-open"), &l)
                .unwrap_err()
                .to_string()
                .contains("PORTABLE_EXPLICIT_FORMAT_REQUIRED")
        );
    }
    let d = tempfile::tempdir().unwrap();
    assert!(
        sdk::io::write_new(
            "json-document",
            &source().carrier(&l).unwrap(),
            &d.path().join("missing"),
            &l
        )
        .is_err()
    );
    assert_eq!(fs::read_dir(d.path()).unwrap().count(), 0);
}
#[test]
fn strict_input_rejects_links_fifo_directory_without_blocking() {
    use std::os::unix::fs::symlink;
    let l = Limits::default();
    let d = tempfile::tempdir().unwrap();
    let real = d.path().join("real");
    fs::write(&real, b"public").unwrap();
    let link = d.path().join("link");
    symlink(&real, &link).unwrap();
    assert!(sdk::io::read_bytes(&link, &l).is_err());
    let hard = d.path().join("hard");
    fs::hard_link(&real, &hard).unwrap();
    assert!(sdk::io::read_bytes(&hard, &l).is_err());
    let fifo = d.path().join("fifo");
    let name = std::ffi::CString::new(fifo.as_os_str().as_encoded_bytes()).unwrap();
    assert_eq!(unsafe { libc::mkfifo(name.as_ptr(), 0o600) }, 0);
    assert!(sdk::io::read_bytes(&fifo, &l).is_err());
    assert!(sdk::io::read_bytes(d.path(), &l).is_err());
}
#[test]
fn file_and_plan_bindings_share_exact_source_bytes() {
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("source.json");
    let raw =
        include_bytes!("../../../integrations/open-smem/fixtures/platform-memory-v0/source.json");
    fs::write(&path, raw).unwrap();
    let l = Limits::default();
    let s = sdk::platform::read_source("source-json", &path, &l).unwrap();
    assert_eq!(s.original_input(), Some(raw.as_slice()));
    let request = p::read_request(
        include_bytes!("../../../integrations/open-smem/fixtures/platform-memory-v0/request.json"),
        &l,
    )
    .unwrap();
    let plan = p::plan(&s, &request, &l).unwrap();
    p::verify_plan(&s, &request, &plan, &l).unwrap();
    let mut changed = raw.to_vec();
    changed.push(b' ');
    fs::write(&path, changed).unwrap();
    let changed = sdk::platform::read_source("source-json", &path, &l).unwrap();
    assert!(p::verify_plan(&changed, &request, &plan, &l).is_err());
}
#[test]
fn native_signature_is_explicitly_unavailable_and_unauthenticated() {
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("public.smem");
    let mut raw = b"SMEMV1".to_vec();
    raw.resize(192, 0);
    fs::write(&path, &raw).unwrap();
    let r = sdk::probe::file(&path, None, &Limits::default()).unwrap();
    assert_eq!(r.status, sdk::exchange::probe::Status::Unsupported);
    assert!(
        r.notices
            .iter()
            .any(|s| s == "PORTABLE_NATIVE_BACKEND_UNAVAILABLE")
    );
    assert!(!r.authentication_performed && !r.full_validation_performed && !r.auto_import);
    assert!(r.selected_format.is_none());
    assert_eq!(fs::read(path).unwrap(), raw);
}
#[test]
fn reduced_budgets_and_cancellation_stop_before_publication() {
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("source");
    fs::write(&path, b"public synthetic").unwrap();
    let l = Limits {
        input_bytes: 1,
        ..Limits::default()
    };
    assert!(sdk::io::read_bytes(&path, &l).is_err());
    let l = Limits::default();
    l.cancel();
    assert!(sdk::io::read_bytes(&path, &l).is_err());
    assert!(
        sdk::io::write_new("json", &sdk::Bundle::default(), &d.path().join("new"), &l).is_err()
    );
    assert_eq!(fs::read_dir(d.path()).unwrap().count(), 1);
}
