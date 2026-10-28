// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsUnderlineStyle {
    /// `AppKit.NSUnderlineStyle.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: isize) -> NsUnderlineStyle {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSUnderlineStyle.single`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "single"))]
    pub fn single(platform: Platform) -> NsUnderlineStyle {
        platform.never()
    }

    /// `AppKit.NSUnderlineStyle.thick`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "thick"))]
    pub fn thick(platform: Platform) -> NsUnderlineStyle {
        platform.never()
    }

    /// `AppKit.NSUnderlineStyle.double`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "double"))]
    pub fn double(platform: Platform) -> NsUnderlineStyle {
        platform.never()
    }

    /// `AppKit.NSUnderlineStyle.patternDot`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "patternDot"))]
    pub fn pattern_dot(platform: Platform) -> NsUnderlineStyle {
        platform.never()
    }

    /// `AppKit.NSUnderlineStyle.patternDash`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "patternDash"))]
    pub fn pattern_dash(platform: Platform) -> NsUnderlineStyle {
        platform.never()
    }

    /// `AppKit.NSUnderlineStyle.patternDashDot`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "patternDashDot"))]
    pub fn pattern_dash_dot(platform: Platform) -> NsUnderlineStyle {
        platform.never()
    }

    /// `AppKit.NSUnderlineStyle.patternDashDotDot`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "patternDashDotDot"))]
    pub fn pattern_dash_dot_dot(platform: Platform) -> NsUnderlineStyle {
        platform.never()
    }

    /// `AppKit.NSUnderlineStyle.byWord`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "byWord"))]
    pub fn by_word(platform: Platform) -> NsUnderlineStyle {
        platform.never()
    }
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

/// `AppKit.NSUserInterfaceCompressionOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSUserInterfaceCompressionOptions")
)]
pub struct NsUserInterfaceCompressionOptions {
    pub(crate) absent: Absent,
}

impl Clone for NsUserInterfaceCompressionOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsUserInterfaceCompressionOptions {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSUserInterfaceCompressionOptions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsUserInterfaceCompressionOptions> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsUserInterfaceCompressionOptions) -> bool {
        let _ = other;
        match self.absent {}
    }
}
