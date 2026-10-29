// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsUnderlineStyle {
    /// `AppKit.NSUnderlineStyle.single`.
    pub const SINGLE: NsUnderlineStyle = NsUnderlineStyle(1);

    /// `AppKit.NSUnderlineStyle.thick`.
    pub const THICK: NsUnderlineStyle = NsUnderlineStyle(2);

    /// `AppKit.NSUnderlineStyle.double`.
    pub const DOUBLE: NsUnderlineStyle = NsUnderlineStyle(9);

    /// `AppKit.NSUnderlineStyle.patternDot`.
    pub const PATTERN_DOT: NsUnderlineStyle = NsUnderlineStyle(256);

    /// `AppKit.NSUnderlineStyle.patternDash`.
    pub const PATTERN_DASH: NsUnderlineStyle = NsUnderlineStyle(512);

    /// `AppKit.NSUnderlineStyle.patternDashDot`.
    pub const PATTERN_DASH_DOT: NsUnderlineStyle = NsUnderlineStyle(768);

    /// `AppKit.NSUnderlineStyle.patternDashDotDot`.
    pub const PATTERN_DASH_DOT_DOT: NsUnderlineStyle = NsUnderlineStyle(1024);

    /// `AppKit.NSUnderlineStyle.byWord`.
    pub const BY_WORD: NsUnderlineStyle = NsUnderlineStyle(32768);
}

/// `any AppKit.NSUserActivityRestoring`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSUserActivityRestoring")
)]
pub struct AnyNsUserActivityRestoring {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsUserActivityRestoring {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsUserActivityRestoring {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsUserActivityRestoring) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsUserActivityRestoring {
    /// An object that conforms to `AppKit.NSUserActivityRestoring` by `value`'s impl of `NsUserActivityRestoring`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsUserActivityRestoring>(
        main: MainThread,
        value: T,
    ) -> AnyNsUserActivityRestoring {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSUserActivityRestoring`, which a type conforms to through an adapter: `AnyNsUserActivityRestoring::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "AppKit.NSUserActivityRestoring")
)]
pub trait NsUserActivityRestoring: Sized + 'static {
    /// `AppKit.NSUserActivityRestoring.restoreUserActivityState(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "restoreUserActivityState(_:)")
    )]
    fn restore_user_activity_state(&self, main: MainThread, user_activity: NsUserActivity);
}

/// `AppKit.NSUserDefaultsController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSUserDefaultsController")
)]
pub struct NsUserDefaultsController {
    pub(crate) absent: Absent,
}

impl Clone for NsUserDefaultsController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsUserDefaultsController {
    /// The value as a `AppKit.NSController`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_controller(&self) -> NsController {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSUserDefaultsController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsUserDefaultsController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsUserDefaultsController) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsUserDefaultsController {
    /// `AppKit.NSUserDefaultsController.shared`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "shared"))]
    pub fn shared(platform: Platform) -> NsUserDefaultsController {
        platform.never()
    }

    /// `AppKit.NSUserDefaultsController.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsUserDefaultsController> {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSUserDefaultsController.defaults`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "defaults"))]
    pub fn defaults(&self) -> UserDefaults {
        match self.absent {}
    }

    /// `AppKit.NSUserDefaultsController.appliesImmediately`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "appliesImmediately"))]
    pub fn applies_immediately(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSUserDefaultsController.appliesImmediately`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "appliesImmediately", set))]
    pub fn set_applies_immediately(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSUserDefaultsController.hasUnappliedChanges`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasUnappliedChanges"))]
    pub fn has_unapplied_changes(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSUserDefaultsController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsUserDefaultsController {
        platform.never()
    }
}

/// `any AppKit.NSUserInterfaceCompression`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSUserInterfaceCompression")
)]
pub struct AnyNsUserInterfaceCompression {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsUserInterfaceCompression {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsUserInterfaceCompression {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsUserInterfaceCompression) -> bool {
        let _ = other;
        match self.absent {}
    }
}
