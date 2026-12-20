use schall_smem_portable::{self as sdk, Limits, single_file as f};
use std::{
    fs,
    io::{Cursor, Read},
    os::unix::fs::{PermissionsExt, symlink},
};
fn bundle() -> sdk::Bundle {
    let l = Limits::default();
    sdk::profile::read_source(
        include_bytes!("../../../integrations/open-smem/fixtures/platform-memory-v0/source.json"),
        sdk::profile::InputFormat::SourceJson,
        &l,
    )
    .unwrap()
    .carrier(&l)
    .unwrap()
}
fn frame(index: serde_json::Value, body: &[u8]) -> Vec<u8> {
    let index = serde_json::to_vec(&index).unwrap();
    frame_raw(&index, body)
}
fn frame_raw(index: &[u8], body: &[u8]) -> Vec<u8> {
    let mut v = f::MAGIC.to_vec();
    v.extend([1, 0, 0, 0, 32, 0, 0, 0]);
    v.extend((index.len() as u64).to_le_bytes());
    v.extend((body.len() as u64).to_le_bytes());
    v.extend(index);
    v.extend(body);
    v.extend(sdk::sha256(&v).as_bytes());
    v.extend(f::END);
    v
}
fn parts(raw: &[u8]) -> (serde_json::Value, Vec<u8>) {
    let n = u64::from_le_bytes(raw[16..24].try_into().unwrap()) as usize;
    (
        serde_json::from_slice(&raw[32..32 + n]).unwrap(),
        raw[32 + n..raw.len() - 72].to_vec(),
    )
}
#[test]
fn complete_snapshot_is_deterministic_and_preserves_every_model_component() {
    let b = bundle();
    let l = Limits::default();
    let raw = f::encode(&b, &l).unwrap();
    assert_eq!(raw, f::encode(&b, &l).unwrap());
    let s = f::decode(&raw, &l).unwrap();
    assert_eq!(s.bundle, b);
    assert_eq!(s.report.source_sha256, sdk::sha256(&raw));
    assert_eq!(
        s.report.model_sha256,
        sdk::codecs::model_hash(&b, &l).unwrap()
    );
    assert_eq!(
        s.bundle.objects[0].fields["exact_number"],
        sdk::Value::Integer("9007199254740993".into())
    );
    assert!(!s.bundle.objects[0].fields.contains_key("absent"));
    assert_eq!(s.bundle.objects[0].fields["present_null"], sdk::Value::Null);
    let report = serde_json::to_value(s.report).unwrap();
    for key in [
        "native_import",
        "native_mapping",
        "authentication",
        "source_authority",
        "lifecycle_applied",
        "privacy_closure_verified",
        "secret_safety_verified",
        "writes_applied_to_host",
        "optional_extension_semantics_checked",
        "database_backend",
    ] {
        assert_eq!(report[key], false);
    }
    assert!(report["conformance_awarded"].is_null());
}
#[test]
fn index_ranges_paths_aliases_and_closed_inventory_are_enforced() {
    let raw = f::encode(&bundle(), &Limits::default()).unwrap();
    let (index, body) = parts(&raw);
    for mode in 0..12 {
        let mut m = index.clone();
        match mode {
            0 => m["entries"][0]["offset"] = 1.into(),
            1 => m["entries"][1]["offset"] = 0.into(),
            2 => m["entries"][0]["bytes"] = u64::MAX.into(),
            3 => m["entries"][0]["path"] = "../escape".into(),
            4 => m["entries"][0]["path"] = "/escape".into(),
            5 => m["entries"][0]["path"] = "CON.txt".into(),
            6 => m["entries"][0]["path"] = m["entries"][1]["path"].clone(),
            7 => m["entries"][0]["path"] = "A".into(),
            8 => m["entries"].as_array_mut().unwrap().reverse(),
            9 => m["entries"].as_array_mut().unwrap().clear(),
            10 => {
                let e = m["entries"][0].clone();
                m["entries"].as_array_mut().unwrap().push(e);
            }
            _ => m["entries"][0]["path"] = "a\\b".into(),
        }
        assert!(
            f::decode(&frame(m, &body), &Limits::default()).is_err(),
            "mode {mode}"
        );
    }
}
#[test]
fn full_member_hash_and_model_bindings_survive_outer_recommit_attacks() {
    let raw = f::encode(&bundle(), &Limits::default()).unwrap();
    let (index, body) = parts(&raw);
    let mut m = index.clone();
    m["entries"][0]["sha256"] = "0".repeat(64).into();
    assert!(f::decode(&frame(m, &body), &Limits::default()).is_err());
    let mut m = index.clone();
    m["model_sha256"] = "0".repeat(64).into();
    assert!(f::decode(&frame(m, &body), &Limits::default()).is_err());
    let mut changed = body.clone();
    changed[0] ^= 1;
    let mut m = index;
    let size = m["entries"][0]["bytes"].as_u64().unwrap() as usize;
    m["entries"][0]["sha256"] = sdk::sha256(&changed[..size]).into();
    assert!(f::decode(&frame(m, &changed), &Limits::default()).is_err());
}
#[test]
fn unknown_profiles_duplicate_keys_and_invalid_index_types_fail_closed() {
    let raw = f::encode(&bundle(), &Limits::default()).unwrap();
    let (index, body) = parts(&raw);
    for mode in 0..8 {
        let mut m = index.clone();
        match mode {
            0 => m["format"] = "smem.portable-index/99".into(),
            1 => m["version"] = 2.into(),
            2 => m["profile"] = "native".into(),
            3 => m["required"] = serde_json::json!(["future/1"]),
            4 => m["compression"] = "deflate".into(),
            5 => m["entries"][0]["offset"] = false.into(),
            6 => m["entries"][0]["offset"] = 0.0.into(),
            _ => m["entries"][0]["unexpected"] = true.into(),
        };
        assert!(f::decode(&frame(m, &body), &Limits::default()).is_err());
    }
    let mut duplicate = serde_json::to_vec(&index).unwrap();
    duplicate.splice(1..1, b"\"version\":1,".iter().copied());
    assert!(f::decode(&frame_raw(&duplicate, &body), &Limits::default()).is_err());
}
#[test]
fn truncated_trailing_and_false_commit_frames_never_validate() {
    let raw = f::encode(&bundle(), &Limits::default()).unwrap();
    for n in [0, 7, 31, 32, raw.len() / 2, raw.len() - 72, raw.len() - 1] {
        assert!(f::decode(&raw[..n], &Limits::default()).is_err());
    }
    let mut extra = raw.clone();
    extra.push(0);
    assert!(f::decode(&extra, &Limits::default()).is_err());
    let mut bad = raw.clone();
    bad[raw.len() - 10] ^= 1;
    assert!(f::decode(&bad, &Limits::default()).is_err());
    for at in [0, 8, 10, 12, 16, 24] {
        let mut bad = raw.clone();
        bad[at] ^= 128;
        assert!(f::decode(&bad, &Limits::default()).is_err());
    }
}
#[test]
fn oversized_or_overflowing_headers_are_refused_before_body_io() {
    struct OnlyHeader {
        bytes: Cursor<Vec<u8>>,
    }
    impl Read for OnlyHeader {
        fn read(&mut self, out: &mut [u8]) -> std::io::Result<usize> {
            assert!(self.bytes.position() < 32, "body must not be read");
            self.bytes.read(out)
        }
    }
    let raw = f::encode(&sdk::Bundle::default(), &Limits::default()).unwrap();
    for (n, b) in [
        (0, 0),
        (f::MAX_INDEX as u64 + 1, 0),
        (1, u64::MAX),
        (1, f::MAX_BYTES as u64),
    ] {
        let mut h = raw[..32].to_vec();
        h[16..24].copy_from_slice(&n.to_le_bytes());
        h[24..32].copy_from_slice(&b.to_le_bytes());
        assert!(
            f::read(
                OnlyHeader {
                    bytes: Cursor::new(h)
                },
                &Limits::default()
            )
            .is_err()
        );
    }
}
#[test]
fn optional_extensions_are_inert_but_required_native_profiles_are_unavailable() {
    let mut b = bundle();
    b.extensions.push(sdk::exchange::Extension {
        namespace: "vendor.inert/8".into(),
        required: false,
        raw: sdk::Raw::new(
            "application/octet-stream",
            b"\0https://never.fetch/secretRef:inert",
        ),
    });
    let raw = f::encode(&b, &Limits::default()).unwrap();
    assert_eq!(f::decode(&raw, &Limits::default()).unwrap().bundle, b);
    b.required
        .push(sdk::exchange::NATIVE_ROUNDTRIP_CAPABILITY.into());
    assert!(f::encode(&b, &Limits::default()).is_err());
    assert!(
        f::read(
            b"SMEMV1 native is never portable".as_slice(),
            &Limits::default()
        )
        .is_err()
    );
    assert!(
        f::read(
            b"PK\x03\x04 ZIP is never inferred".as_slice(),
            &Limits::default()
        )
        .is_err()
    );
}
#[test]
fn private_new_files_never_replace_targets_or_follow_unsafe_sources() {
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("snapshot.smem-p");
    let l = Limits::default();
    let b = bundle();
    f::write_new(&b, &path, &l).unwrap();
    let raw = fs::read(&path).unwrap();
    assert_eq!(
        fs::metadata(&path).unwrap().permissions().mode() & 0o777,
        0o600
    );
    assert_eq!(f::read_file(&path, &l).unwrap().bundle, b);
    assert!(f::write_new(&b, &path, &l).is_err());
    assert_eq!(fs::read(&path).unwrap(), raw);
    let link = d.path().join("link");
    symlink(&path, &link).unwrap();
    assert!(f::read_file(&link, &l).is_err());
    assert!(f::write_new(&b, &link, &l).is_err());
    assert_eq!(fs::read_link(&link).unwrap(), path);
    let hard = d.path().join("hard");
    fs::hard_link(&path, &hard).unwrap();
    assert!(f::read_file(&hard, &l).is_err());
    fs::remove_file(hard).unwrap();
    let fifo = d.path().join("fifo");
    let name = std::ffi::CString::new(fifo.as_os_str().as_encoded_bytes()).unwrap();
    assert_eq!(unsafe { libc::mkfifo(name.as_ptr(), 0o600) }, 0);
    assert!(f::read_file(&fifo, &l).is_err());
    assert!(f::write_new(&b, &fifo, &l).is_err());
    assert!(f::read_file(d.path(), &l).is_err());
    assert_eq!(fs::read_dir(d.path()).unwrap().count(), 3);
}
#[test]
fn cancellation_limits_and_invalid_models_never_create_a_target() {
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("no-output");
    let l = Limits {
        input_bytes: 128,
        ..Limits::default()
    };
    assert!(f::write_new(&bundle(), &path, &l).is_err());
    assert!(!path.exists());
    let l = Limits::default();
    l.cancel();
    struct Never;
    impl Read for Never {
        fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
            panic!("no read after cancel")
        }
    }
    assert!(f::read(Never, &l).is_err());
    assert!(f::write_new(&bundle(), &path, &l).is_err());
    let mut b = bundle();
    b.objects[0].current = "missing".into();
    assert!(f::write_new(&b, &path, &Limits::default()).is_err());
    assert_eq!(fs::read_dir(d.path()).unwrap().count(), 0);
}
#[test]
fn short_interrupted_streams_work_and_midstream_cancellation_stops() {
    struct Tiny {
        r: Cursor<Vec<u8>>,
        interrupted: bool,
    }
    impl Read for Tiny {
        fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> {
            if !self.interrupted {
                self.interrupted = true;
                return Err(std::io::ErrorKind::Interrupted.into());
            }
            let n = b.len().min(7);
            self.r.read(&mut b[..n])
        }
    }
    let b = bundle();
    let raw = f::encode(&b, &Limits::default()).unwrap();
    assert_eq!(
        f::read(
            Tiny {
                r: Cursor::new(raw.clone()),
                interrupted: false
            },
            &Limits::default()
        )
        .unwrap()
        .bundle,
        b
    );
    struct Cancel {
        r: Cursor<Vec<u8>>,
        l: Limits,
    }
    impl Read for Cancel {
        fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> {
            let n = self.r.read(b)?;
            self.l.cancel();
            Ok(n)
        }
    }
    let l = Limits::default();
    assert!(
        f::read(
            Cancel {
                r: Cursor::new(raw),
                l: l.clone()
            },
            &l
        )
        .is_err()
    );
}
