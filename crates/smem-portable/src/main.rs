//! DB-free CLI. Explicit portable formats only; no native backend or application.
use anyhow::{Context, Result, ensure};
use schall_smem_portable::{Bundle, Limits, codecs, files};
use std::path::Path;
fn load(format: &str, path: &Path, l: &Limits) -> Result<(Bundle, Vec<u8>)> {
    let registry = schall_smem_exchange::registry::Registry::default();
    let adapter = registry
        .get(format)
        .context("PORTABLE_EXPLICIT_FORMAT_REQUIRED")?;
    let raw = schall_smem_portable::io::read_bytes(path, l)?;
    let b = adapter.read(&mut raw.as_slice(), l)?;
    Ok((b, raw))
}
fn control<T: serde::de::DeserializeOwned>(path: &Path, l: &Limits) -> Result<T> {
    let raw = schall_smem_portable::io::read_bytes(path, l)?;
    let mut wire = l.clone();
    wire.depth = 96;
    schall_smem_exchange::lexical::parse(&raw, &wire)?;
    Ok(serde_json::from_slice(&raw)?)
}
fn encode(format: &str, b: &Bundle, l: &Limits) -> Result<Vec<u8>> {
    match format {
        "json" => codecs::write_json(b, l),
        "markdown" => codecs::write_markdown(b, l),
        "jsonl" => schall_smem_exchange::jsonl::write(b, l),
        _ => anyhow::bail!("CONVERT_FORMAT"),
    }
}
fn main() -> Result<()> {
    let a: Vec<_> = std::env::args_os().collect();
    ensure!(
        a.len() >= 2,
        "usage: smem-portable capabilities | validate FORMAT INPUT | convert FORMAT INPUT json|markdown|jsonl OUTPUT --new | directory-plan PROFILE ROOT | from-directory PROFILE ROOT FORMAT OUTPUT --new|--ack-loss | to-directory FORMAT INPUT ROOT --new | probe-file INPUT [--media-type TYPE] | probe-directory ROOT | inspect-portable-memory ROOT | view-portable-memory ROOT | plan-platform source-json|exchange-json INPUT REQUEST | plan-platform portable-memory ROOT MAPPING REQUEST | check-platform-plan source-json|exchange-json INPUT REQUEST PLAN | check-platform-plan portable-memory ROOT MAPPING REQUEST PLAN | edit-plan FORMAT INPUT REQUEST PLAN --new | edit-apply FORMAT INPUT REQUEST PLAN PLAN_ID FORMAT OUTPUT --new | merge-plan BASE LOCAL INCOMING REQUEST PLAN --new | merge-apply BASE LOCAL INCOMING REQUEST PLAN PLAN_ID FORMAT OUTPUT --new | portable-pack FORMAT INPUT OUTPUT --new | portable-check INPUT | portable-unpack INPUT json|markdown|jsonl OUTPUT --new"
    );
    let c = a[1].to_str().context("PORTABLE_ARGS")?;
    let l = Limits::default();
    match c {
        "capabilities" => {
            ensure!(a.len() == 2, "PORTABLE_ARGS");
            println!(
                "{}",
                serde_json::json!({"format":"smem.portable-sdk/1","version":1,"database_backend":false,"native_backend":false,"native_import":false,"application_required":false,"model_calls":false,"formats":["json","markdown","jsonl","json-document","jsonl-document","directory","markdown-directory"],"platform_planning":true,"portable_memory":"passive_explicit_mapping_only","filesystem_qualification":"macos_arm_and_intel_rosetta_only","conformance_awarded":null})
            );
        }
        "portable-pack" => {
            ensure!(a.len() == 6 && a[5] == "--new", "PORTABLE_ARGS");
            let (b, _) = load(
                a[2].to_str().context("PORTABLE_ARGS")?,
                Path::new(&a[3]),
                &l,
            )?;
            let report = schall_smem_portable::single_file::write_new(&b, Path::new(&a[4]), &l)?;
            println!("{}", serde_json::to_string(&report)?);
        }
        "portable-check" | "portable-unpack" => {
            let unpack = c == "portable-unpack";
            ensure!(
                (!unpack && a.len() == 3) || (unpack && a.len() == 6 && a[5] == "--new"),
                "PORTABLE_ARGS"
            );
            let snapshot = schall_smem_portable::single_file::read_file(Path::new(&a[2]), &l)?;
            if unpack {
                schall_smem_portable::single_file::export_new(
                    a[3].to_str().context("PORTABLE_ARGS")?,
                    &snapshot.bundle,
                    Path::new(&a[4]),
                    &l,
                )?;
            }
            println!("{}", serde_json::to_string(&snapshot.report)?);
        }

        "plan-platform" | "check-platform-plan" => {
            use schall_smem_exchange::platform;
            let start = std::time::Instant::now();
            let mut limits = l.clone();
            limits.duration = std::time::Duration::from_secs(30);
            let verify = c == "check-platform-plan";
            let format = a.get(2).and_then(|v| v.to_str()).context("CONVERT_ARGS")?;
            let portable = format == "portable-memory";
            let expected = if portable { 6 } else { 5 };
            ensure!(a.len() == expected + usize::from(verify), "CONVERT_ARGS");
            let snapshot = if portable {
                let mapping = schall_smem_portable::platform::read_file(Path::new(&a[4]), &limits)?;
                schall_smem_portable::platform::read_portable(Path::new(&a[3]), &mapping, &limits)?
            } else {
                schall_smem_portable::platform::read_source(format, Path::new(&a[3]), &limits)?
            };
            limits.duration = std::time::Duration::from_secs(30)
                .checked_sub(start.elapsed())
                .context("PLATFORM_DEADLINE")?;
            let request = platform::read_request(
                &schall_smem_portable::platform::read_file(Path::new(&a[expected - 1]), &limits)?,
                &limits,
            )?;
            limits.duration = std::time::Duration::from_secs(30)
                .checked_sub(start.elapsed())
                .context("PLATFORM_DEADLINE")?;
            if verify {
                let plan = platform::read_plan(
                    &schall_smem_portable::platform::read_file(Path::new(&a[expected]), &limits)?,
                    &limits,
                )?;
                limits.duration = std::time::Duration::from_secs(30)
                    .checked_sub(start.elapsed())
                    .context("PLATFORM_DEADLINE")?;
                platform::verify_plan(&snapshot, &request, &plan, &limits)?;
                println!(
                    "{}",
                    serde_json::json!({"format":"smem.platform-plan-check/0","plan_id":plan.plan_id,"binding_verified":true,"native_import":false,"authentication":false,"source_authority":false})
                );
            } else {
                println!(
                    "{}",
                    serde_json::to_string(&platform::plan(&snapshot, &request, &limits)?)?
                );
            }
        }

        "view-portable-memory" => {
            ensure!(a.len() == 3, "CONVERT_ARGS");
            let view = schall_smem_portable::portable_memory_view::read(Path::new(&a[2]), &l)?;
            println!("{}", serde_json::to_string(&view.report())?);
        }
        "inspect-portable-memory" => {
            ensure!(a.len() == 3, "CONVERT_ARGS");
            println!(
                "{}",
                serde_json::to_string(&schall_smem_portable::portable_memory::inspect(
                    Path::new(&a[2]),
                    &l
                )?)?
            );
        }
        "probe-file" => {
            ensure!(
                a.len() == 3 || (a.len() == 5 && a[3] == "--media-type"),
                "CONVERT_ARGS"
            );
            let mime = if a.len() == 5 {
                Some(a[4].to_str().context("CONVERT_ARGS")?)
            } else {
                None
            };
            let report = schall_smem_portable::probe::file(Path::new(&a[2]), mime, &l)?;
            println!("{}", serde_json::to_string(&report)?);
        }
        "probe-directory" => {
            ensure!(a.len() == 3, "CONVERT_ARGS");
            println!(
                "{}",
                serde_json::to_string(&schall_smem_portable::probe::directory(
                    Path::new(&a[2]),
                    &l
                )?)?
            );
        }
        "directory-plan" | "from-directory" => {
            let apply = c == "from-directory";
            ensure!(
                (!apply && a.len() == 4) || (apply && a.len() == 7),
                "CONVERT_ARGS"
            );
            let (b, report) = schall_smem_portable::directory::read(
                a[2].to_str().context("CONVERT_ARGS")?,
                Path::new(&a[3]),
                &l,
            )?;
            if apply {
                ensure!(
                    (report.lossless && a[6] == "--new") || a[6] == "--ack-loss",
                    "DIRECTORY_LOSS_ACK_REQUIRED"
                );
                let data = encode(a[4].to_str().context("CONVERT_ARGS")?, &b, &l)?;
                files::publish(Path::new(&a[5]), &data, &l)?;
            }
            println!("{}", serde_json::to_string(&report)?);
        }
        "to-directory" => {
            ensure!(a.len() == 6 && a[5] == "--new", "CONVERT_ARGS");
            let (b, raw) = load(a[2].to_str().context("CONVERT_ARGS")?, Path::new(&a[3]), &l)?;
            let package = schall_smem_portable::directory::encode(&b, &l)?;
            schall_smem_portable::directory::publish(Path::new(&a[4]), &package, &l)?;
            println!(
                "{}",
                serde_json::to_string(&codecs::report("smem.directory/1", &raw, &b, &l)?)?
            );
        }
        "edit-plan" | "edit-apply" => {
            use schall_smem_exchange::{edit, sha256};
            let apply = c == "edit-apply";
            ensure!(
                (!apply && a.len() == 7 && a[6] == "--new")
                    || (apply && a.len() == 10 && a[9] == "--new"),
                "CONVERT_ARGS"
            );
            let (b, raw) = load(a[2].to_str().context("CONVERT_ARGS")?, Path::new(&a[3]), &l)?;
            let request: edit::Request = control(Path::new(&a[4]), &l)?;
            if apply {
                let plan: edit::Plan = control(Path::new(&a[5]), &l)?;
                let result = edit::apply(
                    &b,
                    &request,
                    &sha256(&raw),
                    &plan,
                    a[6].to_str().context("CONVERT_ARGS")?,
                    &l,
                )?;
                let data = encode(a[7].to_str().context("CONVERT_ARGS")?, &result, &l)?;
                files::publish(Path::new(&a[8]), &data, &l)?;
                println!("{}", serde_json::to_string(&plan)?);
            } else {
                let plan = edit::plan(&b, &request, &sha256(&raw), &l)?;
                files::publish(Path::new(&a[5]), &serde_json::to_vec_pretty(&plan)?, &l)?;
                println!("{}", serde_json::to_string(&plan)?);
            }
        }
        "merge-plan" | "merge-apply" => {
            use schall_smem_exchange::{merge, sha256};
            let apply = c == "merge-apply";
            ensure!(
                (!apply && a.len() == 8 && a[7] == "--new")
                    || (apply && a.len() == 11 && a[10] == "--new"),
                "CONVERT_ARGS"
            );
            let (base, br) = load("json", Path::new(&a[2]), &l)?;
            let (local, lr) = load("json", Path::new(&a[3]), &l)?;
            let (incoming, ir) = load("json", Path::new(&a[4]), &l)?;
            let request: merge::Request = control(Path::new(&a[5]), &l)?;
            let sources = vec![sha256(&br), sha256(&lr), sha256(&ir)];
            if apply {
                let plan: merge::Plan = control(Path::new(&a[6]), &l)?;
                let result = merge::apply(
                    &base,
                    &local,
                    &incoming,
                    &request,
                    &sources,
                    &plan,
                    a[7].to_str().context("CONVERT_ARGS")?,
                    &l,
                )?;
                let data = encode(a[8].to_str().context("CONVERT_ARGS")?, &result, &l)?;
                files::publish(Path::new(&a[9]), &data, &l)?;
                println!("{}", serde_json::to_string(&plan)?);
            } else {
                let plan = merge::plan(&base, &local, &incoming, &request, &sources, &l)?;
                files::publish(Path::new(&a[6]), &serde_json::to_vec_pretty(&plan)?, &l)?;
                println!("{}", serde_json::to_string(&plan)?);
            }
        }
        "validate" => {
            ensure!(a.len() == 4, "CONVERT_ARGS");
            let (b, source) = load(a[2].to_str().context("CONVERT_ARGS")?, Path::new(&a[3]), &l)?;
            println!(
                "{}",
                serde_json::to_string(&codecs::report("validate/1", &source, &b, &l)?)?
            );
        }
        "convert" => {
            ensure!(a.len() == 7, "CONVERT_ARGS");
            let (b, source) = load(a[2].to_str().context("CONVERT_ARGS")?, Path::new(&a[3]), &l)?;
            let format = a[4].to_str().context("CONVERT_ARGS")?;
            let data = encode(format, &b, &l)?;
            ensure!(a[6] == "--new", "CONVERT_ARGS");
            files::publish(Path::new(&a[5]), &data, &l)?;
            println!(
                "{}",
                serde_json::to_string(&codecs::report(format, &source, &b, &l)?)?
            );
        }
        _ => anyhow::bail!("PORTABLE_COMMAND_UNSUPPORTED"),
    }
    Ok(())
}
