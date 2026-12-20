//! Explicit format selection; detection never imports or executes content.
use crate::{Bundle, Limits, codecs};
use anyhow::{Result, ensure};
use std::io::Read;

#[derive(Clone, Debug)]
pub struct Descriptor {
    pub id: &'static str,
    pub version: u32,
    pub extensions: &'static [&'static str],
    pub media_types: &'static [&'static str],
    pub export: bool,
    pub encrypted: bool,
    pub incremental: bool,
    pub limitation: &'static str,
}
pub trait Adapter: Send + Sync {
    fn descriptor(&self) -> Descriptor;
    fn read(&self, input: &mut dyn Read, limits: &Limits) -> Result<Bundle>;
    fn write(&self, bundle: &Bundle, limits: &Limits) -> Result<Vec<u8>>;
}
pub struct Registry {
    adapters: Vec<Box<dyn Adapter>>,
}
impl Default for Registry {
    fn default() -> Self {
        Self {
            adapters: vec![
                Box::new(Json),
                Box::new(Markdown),
                Box::new(JsonDocument),
                Box::new(JsonLines),
                Box::new(JsonLinesDocuments),
            ],
        }
    }
}
impl Registry {
    /// Fixed built-in probes only; does not invoke registered adapter methods.
    pub fn probe(
        &self,
        input: crate::probe::Input<'_>,
        limits: &Limits,
    ) -> Result<crate::probe::Report> {
        crate::probe::inspect(input, limits)
    }

    pub fn register(&mut self, adapter: Box<dyn Adapter>) -> Result<()> {
        ensure!(
            self.get(adapter.descriptor().id).is_none(),
            "EXCHANGE_ADAPTER_DUPLICATE"
        );
        self.adapters.push(adapter);
        Ok(())
    }
    pub fn get(&self, id: &str) -> Option<&dyn Adapter> {
        self.adapters
            .iter()
            .find(|a| a.descriptor().id == id)
            .map(|a| a.as_ref())
    }
    pub fn descriptors(&self) -> Vec<Descriptor> {
        self.adapters.iter().map(|a| a.descriptor()).collect()
    }
}
pub struct Json;
impl Adapter for Json {
    fn descriptor(&self) -> Descriptor {
        Descriptor {
            id: "json",
            version: 1,
            extensions: &["json"],
            media_types: &["application/vnd.smem.exchange+json"],
            export: true,
            encrypted: false,
            incremental: false,
            limitation: "Only smem.exchange/1, no inferred foreign mapping",
        }
    }
    fn read(&self, input: &mut dyn Read, l: &Limits) -> Result<Bundle> {
        codecs::read_json(input, l)
    }
    fn write(&self, b: &Bundle, l: &Limits) -> Result<Vec<u8>> {
        codecs::write_json(b, l)
    }
}
pub struct Markdown;
impl Adapter for Markdown {
    fn descriptor(&self) -> Descriptor {
        Descriptor {
            id: "markdown",
            version: 1,
            extensions: &["md", "markdown"],
            media_types: &["text/markdown"],
            export: true,
            encrypted: false,
            incremental: false,
            limitation: "One file: bound view plus JSON carrier; plain UTF-8 becomes one document; no link traversal, YAML interpretation or Obsidian vault",
        }
    }
    fn read(&self, input: &mut dyn Read, l: &Limits) -> Result<Bundle> {
        codecs::read_markdown(input, l)
    }
    fn write(&self, b: &Bundle, l: &Limits) -> Result<Vec<u8>> {
        codecs::write_markdown(b, l)
    }
}
pub struct JsonDocument;
impl Adapter for JsonDocument {
    fn descriptor(&self) -> Descriptor {
        Descriptor {
            id: "json-document",
            version: 1,
            extensions: &["json"],
            media_types: &["application/json"],
            export: false,
            encrypted: false,
            incremental: false,
            limitation: "Explicit generic JSON import as one document, exact numeric tokens and original bytes; no inferred domain semantics",
        }
    }
    fn read(&self, input: &mut dyn Read, l: &Limits) -> Result<Bundle> {
        codecs::read_json_document(input, l)
    }
    fn write(&self, _: &Bundle, _: &Limits) -> Result<Vec<u8>> {
        anyhow::bail!("EXCHANGE_ADAPTER_IMPORT_ONLY")
    }
}

pub struct JsonLines;
impl Adapter for JsonLines {
    fn descriptor(&self) -> Descriptor {
        Descriptor {
            id: "jsonl",
            version: 1,
            extensions: &["jsonl"],
            media_types: &["application/vnd.smem.exchange+jsonl"],
            export: true,
            encrypted: false,
            incremental: false,
            limitation: "Explicit smem.jsonl/1 carrier with ordered records and bound end marker; not append/update semantics",
        }
    }
    fn read(&self, input: &mut dyn Read, l: &Limits) -> Result<Bundle> {
        crate::jsonl::read(input, l)
    }
    fn write(&self, b: &Bundle, l: &Limits) -> Result<Vec<u8>> {
        crate::jsonl::write(b, l)
    }
}
pub struct JsonLinesDocuments;
impl Adapter for JsonLinesDocuments {
    fn descriptor(&self) -> Descriptor {
        Descriptor {
            id: "jsonl-document",
            version: 1,
            extensions: &["jsonl", "ndjson"],
            media_types: &["application/x-ndjson"],
            export: false,
            encrypted: false,
            incremental: false,
            limitation: "One inert document per physical JSON line; exact bytes/numbers; line identity bound to whole source hash, not incremental identity or domain inference",
        }
    }
    fn read(&self, input: &mut dyn Read, l: &Limits) -> Result<Bundle> {
        crate::jsonl::read_documents(input, l)
    }
    fn write(&self, _: &Bundle, _: &Limits) -> Result<Vec<u8>> {
        anyhow::bail!("EXCHANGE_ADAPTER_IMPORT_ONLY")
    }
}
