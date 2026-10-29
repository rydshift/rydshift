// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSApplication.ActivationPolicy`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSApplication.ActivationPolicy")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsApplicationActivationPolicy(pub isize);

impl NsApplicationActivationPolicy {
    /// `AppKit.NSApplication.ActivationPolicy.regular`.
    pub const REGULAR: NsApplicationActivationPolicy = NsApplicationActivationPolicy(0);

    /// `AppKit.NSApplication.ActivationPolicy.accessory`.
    pub const ACCESSORY: NsApplicationActivationPolicy = NsApplicationActivationPolicy(1);

    /// `AppKit.NSApplication.ActivationPolicy.prohibited`.
    pub const PROHIBITED: NsApplicationActivationPolicy = NsApplicationActivationPolicy(2);
}

/// `any AppKit.NSApplicationDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSApplicationDelegate")
)]
pub struct AnyNsApplicationDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsApplicationDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsApplicationDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsApplicationDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsApplicationDelegate {
    /// An object that conforms to `AppKit.NSApplicationDelegate` by `value`'s impl of `NsApplicationDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsApplicationDelegate>(main: MainThread, value: T) -> AnyNsApplicationDelegate {
        let _ = value;
        main.never()
    }
}
