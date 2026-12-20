//! Fresh consumer, one direct SDK dependency; no application or native database.
use schall_smem_portable as sdk;
use std::path::Path;
fn main() -> sdk::Result<()> {
    let args: Vec<_> = std::env::args_os().collect();
    if args.len() != 3 { anyhow_usage(); }
    let limits = sdk::Limits::default();
    let (bundle, _) = sdk::io::read_file("json", Path::new(&args[1]), &limits)?;
    for format in ["json", "markdown", "jsonl"] {
        let bytes = sdk::io::write(format, &bundle, &limits)?;
        let restored = sdk::io::read(format, bytes.as_slice(), &limits)?;
        assert_eq!(bundle, restored);
    }
    let target = std::path::absolute(Path::new(&args[2]))?;
    sdk::io::write_new("json", &bundle, &target, &limits)?;
    let (restored, _) = sdk::io::read_file("json", &target, &limits)?;
    assert_eq!(bundle, restored);
    println!("SMEM consumer: three stream roundtrips and new-file readback passed");
    Ok(())
}
fn anyhow_usage() -> ! { eprintln!("usage: smem-public-minimal-consumer SOURCE_JSON NEW_JSON");std::process::exit(2) }
