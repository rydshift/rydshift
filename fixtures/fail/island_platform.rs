//@ backend: typescript
//@ flags: --islands
// An island is Rust compiled by rustc, which no platform's bindings reach: a host binding there
// would run what it runs in a native build, where there is no platform either. Island code that calls one is an
// error where it does; translated code calls the platform as it is.

pub enum Absent {}

#[cfg_attr(rydshift, rydshift_tool::web(interface = "Console"))]
pub struct Console {
    absent: Absent,
}

impl Console {
    #[cfg_attr(rydshift, rydshift_tool::web(method = "log"))]
    pub fn log(&self, message: &str) {
        let _ = message;
        match self.absent {}
    }
}

#[cfg_attr(rydshift, rydshift_tool::web(global = "console"))]
pub fn console() -> Option<Console> {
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
    if let Some(console) = console() {
        //~^ ERROR rydshift: `checksum` is compiled into the island, which no platform's bindings reach, and it calls `console`
        console.log("summed");
    }
    sum
}

/// Translated, and calls the platform as it is.
pub fn announce(message: &str) {
    if let Some(console) = console() {
        console.log(message);
    }
}
