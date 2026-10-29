// The availability tokens: each proves the platform the program runs on has what came in a version past the runtime's baseline, which a binding of it takes.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// The proof that the platform the program runs on has what came in macOS 26.0.
#[cfg_attr(rydshift, rydshift_tool::apple(token, available = "macOS 26.0"))]
#[derive(Clone, Copy, Debug)]
pub struct SinceMacos26_0 {
    absent: Absent,
}

impl SinceMacos26_0 {
    /// The proof, where the platform has it: `#available`.
    #[cfg_attr(rydshift, rydshift_tool::apple(detect_available))]
    pub fn detect(platform: Platform) -> Option<SinceMacos26_0> {
        let _ = platform;
        None
    }

    /// What a binding that takes the proof gives natively: nothing, since no proof exists.
    pub fn never<T>(self) -> T {
        match self.absent {}
    }
}

/// The proof that the platform the program runs on has what came in macOS 26.0, iOS 18.0, macCatalyst 18.0.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(token, available = "macOS 26.0, iOS 18.0, macCatalyst 18.0")
)]
#[derive(Clone, Copy, Debug)]
pub struct SinceMacos26_0Ios18_0Catalyst18_0 {
    absent: Absent,
}

impl SinceMacos26_0Ios18_0Catalyst18_0 {
    /// The proof, where the platform has it: `#available`.
    #[cfg_attr(rydshift, rydshift_tool::apple(detect_available))]
    pub fn detect(platform: Platform) -> Option<SinceMacos26_0Ios18_0Catalyst18_0> {
        let _ = platform;
        None
    }

    /// What a binding that takes the proof gives natively: nothing, since no proof exists.
    pub fn never<T>(self) -> T {
        match self.absent {}
    }
}
