//! Source-distinct crates with identical display coordinates have distinct generated paths.

pub fn main() {
    println!(
        "{} {}",
        base16ct::encoded_len(b"rust"),
        local_base16ct::encoded_len(b"rust")
    );
}
