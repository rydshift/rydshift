// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl AnyNsWindowDelegate {
    /// An object that conforms to `AppKit.NSWindowDelegate` by `value`'s impl of `NsWindowDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsWindowDelegate>(main: MainThread, value: T) -> AnyNsWindowDelegate {
        let _ = value;
        main.never()
    }
}
