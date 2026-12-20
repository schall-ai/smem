//! Portable developer-preview frontend; explicit formats and new files only.
use schall_smem_portable as sdk;
use std::{ffi::OsString, path::{Path, PathBuf}, time::Duration};

const HELP: &str = "SMEM Portable Tools 0.1.0 — developer preview\n\n\
  smem-tools --help | --version | capabilities\n\
  smem-tools pack json|markdown|jsonl INPUT OUTPUT --new\n\
  smem-tools check INPUT.smemp\n\
  smem-tools unpack INPUT.smemp json|markdown|jsonl OUTPUT --new\n\
  smem-tools validate json|markdown|jsonl INPUT\n\
  smem-tools convert json|markdown|jsonl INPUT json|markdown|jsonl OUTPUT --new\n\n\
Markdown is a bound SMEM carrier, not an arbitrary text document.\n\
Every write requires a new target in an existing directory. Originals are never replaced.\n\
Relative paths are supported. Portable .smemp files are plaintext.\n\
Native encrypted .smem files keep their separate unchanged format and import contract.\n";

fn limits() -> sdk::Limits {
    sdk::Limits {
        objects: 1000, relations: 8000, nodes: 200_000,
        duration: Duration::from_secs(30), ..sdk::Limits::default()
    }
}
fn format(value: &OsString) -> sdk::Result<&str> {
    match value.to_str() {
        Some(v @ ("json" | "markdown" | "jsonl")) => Ok(v),
        _ => Err(sdk::Error::msg("SMEM_TOOLS_EXPLICIT_FORMAT")),
    }
}
fn require(condition: bool) -> sdk::Result<()> {
    if condition { Ok(()) } else { Err(sdk::Error::msg("SMEM_TOOLS_ARGUMENTS")) }
}
fn target(value: &OsString) -> sdk::Result<PathBuf> {
    let p = PathBuf::from(value);
    require(p.file_name().is_some())?;
    Ok(if p.is_absolute() { p } else { std::env::current_dir()?.join(p) })
}
fn read(format: &str, path: &Path, l: &sdk::Limits) -> sdk::Result<(sdk::Bundle, String)> {
    let (b, hash) = sdk::io::read_file(format, path, l)?;
    if !b.required.iter().all(|v| sdk::exchange::CAPABILITIES.contains(&v.as_str())) {
        return Err(sdk::Error::msg("SMEM_TOOLS_REQUIRED_PROFILE_UNSUPPORTED"));
    }
    Ok((b, hash))
}
fn result(operation: &str, input: &str, output: Option<&str>, b: &sdk::Bundle) -> serde_json::Value {
    serde_json::json!({"format":"smem.tools-result/1","operation":operation,"status":"ok",
        "input_sha256":input,"output_sha256":output,"objects":b.objects.len(),"relations":b.relations.len(),
        "inert_extensions":b.extensions.len(),"validation_scope":"portable-carrier-and-semantic-core",
        "optional_extension_semantics_checked":false,"native_import":false,"native_mapping":false,
        "database_backend":false,"application_required":false,"model_calls":false,
        "source_authority_verified":false,"privacy_verified":false,"secret_safety_verified":false,
        "conformance_awarded":null})
}
fn verified_export(format: &str, b: &sdk::Bundle, out: &Path, l: &sdk::Limits) -> sdk::Result<String> {
    sdk::single_file::export_new(format, b, out, l)?;
    let readback = read(format, out, l).and_then(|(found, hash)| {
        if found == *b { Ok(hash) } else { Err(sdk::Error::msg("READBACK_MODEL")) }
    });
    readback.map_err(|_| sdk::Error::msg("SMEM_TOOLS_PUBLICATION_UNCERTAIN"))
}
fn run(args: &[OsString]) -> sdk::Result<()> {
    require(!args.is_empty())?;
    let command = args[0].to_str().unwrap_or("");
    if matches!(command, "--help" | "-h" | "help") || (args.len() == 2 && args[1] == "--help") {
        require(args.len() == 1 || matches!(command, "pack" | "check" | "unpack" | "validate" | "convert"))?;
        print!("{HELP}"); return Ok(());
    }
    if command == "--version" {
        require(args.len() == 1)?;
        println!("SMEM Portable Tools {} (developer preview)", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if command == "capabilities" {
        require(args.len() == 1)?;
        println!("{}", serde_json::json!({"format":"smem.tools-capabilities/1","version":env!("CARGO_PKG_VERSION"),
            "beta":"B01","release_channel":"preview","formats":["json","markdown","jsonl"],"container":"portable-file/1",
            "max_input_bytes":64*1024*1024,"max_objects":1000,"max_relations":8000,"max_values":200000,
            "cooperative_seconds":30,"native_import":false,"app_connection":false,"database_backend":false,
            "model_calls":false,"account_required":false,"independent_validator":"optional Python3.9+ zipapp",
            "public_release":false,"conformance_awarded":null}));
        return Ok(());
    }
    let l = limits();
    let report = match command {
        "pack" => {
            require(args.len() == 5 && args[4] == "--new")?;
            let f = format(&args[1])?;
            let out = target(&args[3])?;
            let (b, input) = read(f, Path::new(&args[2]), &l)?;
            sdk::single_file::write_new(&b, &out, &l)?;
            let check = sdk::single_file::read_file(&out, &l)
                .map_err(|_| sdk::Error::msg("SMEM_TOOLS_PUBLICATION_UNCERTAIN"))?;
            if check.bundle != b { return Err(sdk::Error::msg("SMEM_TOOLS_PUBLICATION_UNCERTAIN")); }
            result(command, &input, Some(&check.report.source_sha256), &b)
        }
        "check" => {
            require(args.len() == 2)?;
            let snapshot = sdk::single_file::read_file(Path::new(&args[1]), &l)?;
            result(command, &snapshot.report.source_sha256, None, &snapshot.bundle)
        }
        "unpack" => {
            require(args.len() == 5 && args[4] == "--new")?;
            let f = format(&args[2])?;
            let out = target(&args[3])?;
            let snapshot = sdk::single_file::read_file(Path::new(&args[1]), &l)?;
            let hash = verified_export(f, &snapshot.bundle, &out, &l)?;
            result(command, &snapshot.report.source_sha256, Some(&hash), &snapshot.bundle)
        }
        "validate" => {
            require(args.len() == 3)?;
            let f = format(&args[1])?;
            let (b, input) = read(f, Path::new(&args[2]), &l)?;
            result(command, &input, None, &b)
        }
        "convert" => {
            require(args.len() == 6 && args[5] == "--new")?;
            let from = format(&args[1])?;
            let to = format(&args[3])?;
            let out = target(&args[4])?;
            let (b, input) = read(from, Path::new(&args[2]), &l)?;
            let hash = verified_export(to, &b, &out, &l)?;
            result(command, &input, Some(&hash), &b)
        }
        _ => return Err(sdk::Error::msg("SMEM_TOOLS_ARGUMENTS")),
    };
    println!("{report}");
    Ok(())
}
fn main() {
    if let Err(error) = run(&std::env::args_os().skip(1).collect::<Vec<_>>()) {
        let has = |code: &str| error.chain().any(|e| e.to_string() == code);
        let uncertain = has("PORTABLE_PUBLICATION_UNCERTAIN") || has("SMEM_TOOLS_PUBLICATION_UNCERTAIN");
        let code = if uncertain { "SMEM_TOOLS_PUBLICATION_UNCERTAIN" }
            else if has("SMEM_TOOLS_EXPLICIT_FORMAT") { "SMEM_TOOLS_EXPLICIT_FORMAT" }
            else if has("SMEM_TOOLS_ARGUMENTS") { "SMEM_TOOLS_ARGUMENTS" }
            else if has("SMEM_TOOLS_REQUIRED_PROFILE_UNSUPPORTED") { "SMEM_TOOLS_REQUIRED_PROFILE_UNSUPPORTED" }
            else if has("PORTABLE_TARGET_EXISTS_OR_RENAME_FAILED") { "SMEM_TOOLS_TARGET_NOT_NEW_OR_UNAVAILABLE" }
            else { "SMEM_TOOLS_REJECTED" };
        eprintln!("{}", serde_json::json!({"format":"smem.tools-error/1","status":"rejected","code":code,
            "publication_uncertain":uncertain,"automatic_retry":false,"native_import":false,"content_included":false}));
        std::process::exit(if uncertain { 3 } else { 2 });
    }
}
