//! One bounded read snapshot, then a passive typed analysis of those exact bytes.
use anyhow::{Result, ensure};
use schall_smem_exchange::{
    Limits,
    portable_memory::{self, AnalysisReport, Archive},
};
use serde::Serialize;
use std::{
    path::Path,
    time::{Duration, Instant},
};
pub struct View {
    pub inspection: crate::portable_memory::Report,
    pub archive: Archive,
}
#[derive(Serialize)]
#[serde(deny_unknown_fields)]
pub struct Report<'a> {
    pub format: &'static str,
    pub inspection: &'a crate::portable_memory::Report,
    pub analysis: &'a AnalysisReport,
}
impl View {
    pub fn report(&self) -> Report<'_> {
        Report {
            format: "smem.portable-memory-view/1",
            inspection: &self.inspection,
            analysis: &self.archive.report,
        }
    }
}
pub fn read(root: &Path, limits: &Limits) -> Result<View> {
    let start = Instant::now();
    let (inspection, files) = crate::portable_memory::read_snapshot(root, limits)?;
    let mut l = limits.clone();
    l.duration = l
        .duration
        .min(Duration::from_secs(30))
        .checked_sub(start.elapsed())
        .ok_or_else(|| anyhow::anyhow!("PM_VIEW_DEADLINE"))?;
    let archive = portable_memory::analyze(files, &l)?;
    ensure!(
        archive.report.inventory_sha256 == inspection.inventory_sha256,
        "PM_VIEW_SNAPSHOT_BINDING"
    );
    Ok(View {
        inspection,
        archive,
    })
}
