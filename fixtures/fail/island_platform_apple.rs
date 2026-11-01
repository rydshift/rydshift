//@ backend: swift
//@ flags: --islands
// An island is Rust compiled by rustc, which no platform's bindings reach: a binding there would
// run what it runs in a native build, where there is no platform either. Island code that calls
// one is an error where it does; translated code calls the platform as it is.

pub enum Absent {}

#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSString"))]
pub struct Text {
    absent: Absent,
}

impl Text {
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "length"))]
    pub fn length(&self) -> usize {
        match self.absent {}
    }
}

/// No text, as a native build has none.
fn held() -> Option<Text> {
    None
}

/// Set aside for its raw pointer, and calls the platform.
pub fn checksum(bytes: &[u8]) -> u32 {
    let start = bytes.as_ptr();
    let mut sum = 0_u32;
    for offset in 0..bytes.len() {
        // SAFETY: `offset` is less than the length of the slice `start` points to.
        sum = sum.wrapping_add(u32::from(unsafe { *start.add(offset) }));
    }
    if let Some(text) = held() {
        sum = sum.wrapping_add(text.length() as u32);
        //~^ ERROR rydshift: `checksum` is compiled into the island, which no platform's bindings reach, and it calls `Text::length`
    }
    sum
}

/// Translated, and calls the platform as it is.
pub fn measured() -> usize {
    held().map_or(0, |text| text.length())
}
