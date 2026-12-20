//! DB-free portable model, explicit readers/writers and inert projection plans.
//! No native backend, app service, model, credentials or import/apply authority.
pub use exchange::platform as profile;
pub use exchange::{
    Bundle, Limits, Raw, Value, codecs, jsonl, lexical, registry, sha256, validate,
};
pub use schall_smem_exchange as exchange;
pub mod directory;
pub mod files;
pub mod io;
pub mod platform;
pub mod portable_memory;
pub mod portable_memory_view;
pub mod probe;
pub mod single_file;

pub use anyhow::{Error, Result};
