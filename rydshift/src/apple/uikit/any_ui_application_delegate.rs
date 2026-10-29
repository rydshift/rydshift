// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any UIKit.UIApplicationDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIApplicationDelegate", main_actor)
)]
pub struct AnyUiApplicationDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiApplicationDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiApplicationDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiApplicationDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiApplicationDelegate {
    /// An object that conforms to `UIKit.UIApplicationDelegate` by `value`'s impl of `UiApplicationDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiApplicationDelegate>(main: MainThread, value: T) -> AnyUiApplicationDelegate {
        let _ = value;
        main.never()
    }
}
