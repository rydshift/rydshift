//! A local crate with the registry crate's package name and version.

pub fn encoded_len(bytes: &[u8]) -> usize {
    bytes.len().saturating_add(1)
}
