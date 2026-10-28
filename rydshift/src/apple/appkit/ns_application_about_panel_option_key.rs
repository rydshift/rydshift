// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSApplication.AboutPanelOptionKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSApplication.AboutPanelOptionKey")
)]
pub struct NsApplicationAboutPanelOptionKey {
    pub(crate) absent: Absent,
}

impl Clone for NsApplicationAboutPanelOptionKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsApplicationAboutPanelOptionKey {
    /// `AppKit.NSApplication.AboutPanelOptionKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)", main_actor))]
    pub fn with_raw_value(main: MainThread, raw_value: &str) -> NsApplicationAboutPanelOptionKey {
        let _ = raw_value;
        main.never()
    }

    /// `AppKit.NSApplication.AboutPanelOptionKey.credits`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "credits", main_actor)
    )]
    pub fn credits(main: MainThread) -> NsApplicationAboutPanelOptionKey {
        main.never()
    }

    /// `AppKit.NSApplication.AboutPanelOptionKey.applicationName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "applicationName", main_actor)
    )]
    pub fn application_name(main: MainThread) -> NsApplicationAboutPanelOptionKey {
        main.never()
    }

    /// `AppKit.NSApplication.AboutPanelOptionKey.applicationIcon`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "applicationIcon", main_actor)
    )]
    pub fn application_icon(main: MainThread) -> NsApplicationAboutPanelOptionKey {
        main.never()
    }

    /// `AppKit.NSApplication.AboutPanelOptionKey.version`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "version", main_actor)
    )]
    pub fn version(main: MainThread) -> NsApplicationAboutPanelOptionKey {
        main.never()
    }

    /// `AppKit.NSApplication.AboutPanelOptionKey.applicationVersion`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "applicationVersion", main_actor)
    )]
    pub fn application_version(main: MainThread) -> NsApplicationAboutPanelOptionKey {
        main.never()
    }
}

/// `AppKit.NSApplication.ActivationOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSApplication.ActivationOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsApplicationActivationOptions(pub usize);

impl std::ops::BitOr for NsApplicationActivationOptions {
    type Output = NsApplicationActivationOptions;

    fn bitor(self, other: NsApplicationActivationOptions) -> NsApplicationActivationOptions {
        NsApplicationActivationOptions(self.0 | other.0)
    }
}

impl NsApplicationActivationOptions {
    /// `AppKit.NSApplication.ActivationOptions.activateAllWindows`.
    pub const ACTIVATE_ALL_WINDOWS: NsApplicationActivationOptions =
        NsApplicationActivationOptions(1);
}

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
