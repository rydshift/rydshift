// The availability tokens: each proves the platform the program runs on has what came in a version past the runtime's baseline, which a binding of it takes.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// The proof that the platform the program runs on has what came in macOS 26.0, iOS 26.0, macCatalyst 26.0.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(token, available = "macOS 26.0, iOS 26.0, macCatalyst 26.0")
)]
#[derive(Clone, Copy, Debug)]
pub struct Since26_0 {
    absent: Absent,
}

impl Since26_0 {
    /// The proof, where the platform has it: `#available`.
    #[cfg_attr(rydshift, rydshift_tool::apple(detect_available))]
    pub fn detect(platform: Platform) -> Option<Since26_0> {
        let _ = platform;
        None
    }

    /// What a binding that takes the proof gives natively: nothing, since no proof exists.
    pub fn never<T>(self) -> T {
        match self.absent {}
    }
}

/// The proof that the platform the program runs on has what came in macOS 26.1, iOS 26.1, macCatalyst 26.1.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(token, available = "macOS 26.1, iOS 26.1, macCatalyst 26.1")
)]
#[derive(Clone, Copy, Debug)]
pub struct Since26_1 {
    absent: Absent,
}

impl Since26_1 {
    /// The proof, where the platform has it: `#available`.
    #[cfg_attr(rydshift, rydshift_tool::apple(detect_available))]
    pub fn detect(platform: Platform) -> Option<Since26_1> {
        let _ = platform;
        None
    }

    /// What a binding that takes the proof gives natively: nothing, since no proof exists.
    pub fn never<T>(self) -> T {
        match self.absent {}
    }
}

/// The proof that the platform the program runs on has what came in iOS 18.1, macCatalyst 18.1.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(token, available = "iOS 18.1, macCatalyst 18.1")
)]
#[derive(Clone, Copy, Debug)]
pub struct SinceIos18_1Catalyst18_1 {
    absent: Absent,
}

impl SinceIos18_1Catalyst18_1 {
    /// The proof, where the platform has it: `#available`.
    #[cfg_attr(rydshift, rydshift_tool::apple(detect_available))]
    pub fn detect(platform: Platform) -> Option<SinceIos18_1Catalyst18_1> {
        let _ = platform;
        None
    }

    /// What a binding that takes the proof gives natively: nothing, since no proof exists.
    pub fn never<T>(self) -> T {
        match self.absent {}
    }
}

/// The proof that the platform the program runs on has what came in iOS 18.2, macCatalyst 18.2.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(token, available = "iOS 18.2, macCatalyst 18.2")
)]
#[derive(Clone, Copy, Debug)]
pub struct SinceIos18_2Catalyst18_2 {
    absent: Absent,
}

impl SinceIos18_2Catalyst18_2 {
    /// The proof, where the platform has it: `#available`.
    #[cfg_attr(rydshift, rydshift_tool::apple(detect_available))]
    pub fn detect(platform: Platform) -> Option<SinceIos18_2Catalyst18_2> {
        let _ = platform;
        None
    }

    /// What a binding that takes the proof gives natively: nothing, since no proof exists.
    pub fn never<T>(self) -> T {
        match self.absent {}
    }
}

/// The proof that the platform the program runs on has what came in iOS 18.3, macCatalyst 18.3.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(token, available = "iOS 18.3, macCatalyst 18.3")
)]
#[derive(Clone, Copy, Debug)]
pub struct SinceIos18_3Catalyst18_3 {
    absent: Absent,
}

impl SinceIos18_3Catalyst18_3 {
    /// The proof, where the platform has it: `#available`.
    #[cfg_attr(rydshift, rydshift_tool::apple(detect_available))]
    pub fn detect(platform: Platform) -> Option<SinceIos18_3Catalyst18_3> {
        let _ = platform;
        None
    }

    /// What a binding that takes the proof gives natively: nothing, since no proof exists.
    pub fn never<T>(self) -> T {
        match self.absent {}
    }
}

/// The proof that the platform the program runs on has what came in iOS 18.4, macCatalyst 18.4.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(token, available = "iOS 18.4, macCatalyst 18.4")
)]
#[derive(Clone, Copy, Debug)]
pub struct SinceIos18_4Catalyst18_4 {
    absent: Absent,
}

impl SinceIos18_4Catalyst18_4 {
    /// The proof, where the platform has it: `#available`.
    #[cfg_attr(rydshift, rydshift_tool::apple(detect_available))]
    pub fn detect(platform: Platform) -> Option<SinceIos18_4Catalyst18_4> {
        let _ = platform;
        None
    }

    /// What a binding that takes the proof gives natively: nothing, since no proof exists.
    pub fn never<T>(self) -> T {
        match self.absent {}
    }
}

/// The proof that the platform the program runs on has what came in iOS 26.0, macCatalyst 26.0.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(token, available = "iOS 26.0, macCatalyst 26.0")
)]
#[derive(Clone, Copy, Debug)]
pub struct SinceIos26_0Catalyst26_0 {
    absent: Absent,
}

impl SinceIos26_0Catalyst26_0 {
    /// The proof, where the platform has it: `#available`.
    #[cfg_attr(rydshift, rydshift_tool::apple(detect_available))]
    pub fn detect(platform: Platform) -> Option<SinceIos26_0Catalyst26_0> {
        let _ = platform;
        None
    }

    /// What a binding that takes the proof gives natively: nothing, since no proof exists.
    pub fn never<T>(self) -> T {
        match self.absent {}
    }
}

/// The proof that the platform the program runs on has what came in iOS 26.1.
#[cfg_attr(rydshift, rydshift_tool::apple(token, available = "iOS 26.1"))]
#[derive(Clone, Copy, Debug)]
pub struct SinceIos26_1 {
    absent: Absent,
}

impl SinceIos26_1 {
    /// The proof, where the platform has it: `#available`.
    #[cfg_attr(rydshift, rydshift_tool::apple(detect_available))]
    pub fn detect(platform: Platform) -> Option<SinceIos26_1> {
        let _ = platform;
        None
    }

    /// What a binding that takes the proof gives natively: nothing, since no proof exists.
    pub fn never<T>(self) -> T {
        match self.absent {}
    }
}

/// The proof that the platform the program runs on has what came in iOS 26.1, macCatalyst 26.1.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(token, available = "iOS 26.1, macCatalyst 26.1")
)]
#[derive(Clone, Copy, Debug)]
pub struct SinceIos26_1Catalyst26_1 {
    absent: Absent,
}

impl SinceIos26_1Catalyst26_1 {
    /// The proof, where the platform has it: `#available`.
    #[cfg_attr(rydshift, rydshift_tool::apple(detect_available))]
    pub fn detect(platform: Platform) -> Option<SinceIos26_1Catalyst26_1> {
        let _ = platform;
        None
    }

    /// What a binding that takes the proof gives natively: nothing, since no proof exists.
    pub fn never<T>(self) -> T {
        match self.absent {}
    }
}
