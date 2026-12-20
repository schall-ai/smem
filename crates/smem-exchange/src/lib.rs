//! Versioned semantic data, never host configuration or execution authority.
pub mod codecs;
pub mod lexical;
pub mod model;
pub mod registry;
pub mod validate;
pub use model::*;
pub use validate::validate;
pub fn sha256(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    format!("{:x}", Sha256::digest(bytes))
}
pub mod edit;
pub mod merge;

pub mod jsonl;

pub mod probe;

pub mod portable_memory;

pub mod platform;
