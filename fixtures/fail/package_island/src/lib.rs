// A library packaged to publish that has a function set aside for an island. A program that
// uses the package, and whose own island reaches the function too, would hold its statics twice.

//~? ERROR rydshift: `package_island` has functions set aside for an island, and cannot be packaged

/// The first byte of `bytes`, read through a raw pointer.
pub fn first_byte(bytes: &[u8]) -> u8 {
    match bytes.first() {
        // SAFETY: the pointer is made from a reference to the byte, so it is valid to read.
        Some(first) => unsafe { *std::ptr::from_ref(first) },
        None => 0,
    }
}
