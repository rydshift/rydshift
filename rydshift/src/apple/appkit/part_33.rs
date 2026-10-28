// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsAnimationContext {
    /// `AppKit.NSAnimationContext.runAnimationGroup(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "runAnimationGroup(_:)", callback = "during")
    )]
    pub fn run_animation_group(platform: Platform, changes: Box<dyn FnMut(NsAnimationContext)>) {
        let _ = changes;
        platform.never()
    }

    /// `AppKit.NSAnimationContext.beginGrouping()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "beginGrouping()"))]
    pub fn begin_grouping(platform: Platform) {
        platform.never()
    }

    /// `AppKit.NSAnimationContext.endGrouping()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "endGrouping()"))]
    pub fn end_grouping(platform: Platform) {
        platform.never()
    }

    /// `AppKit.NSAnimationContext.current`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "current"))]
    pub fn current(platform: Platform) -> NsAnimationContext {
        platform.never()
    }

    /// `AppKit.NSAnimationContext.duration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "duration"))]
    pub fn duration(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSAnimationContext.duration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "duration", set))]
    pub fn set_duration(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSAnimationContext.allowsImplicitAnimation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsImplicitAnimation"))]
    pub fn allows_implicit_animation(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSAnimationContext.allowsImplicitAnimation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsImplicitAnimation", set)
    )]
    pub fn set_allows_implicit_animation(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSAnimationContext.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsAnimationContext {
        platform.never()
    }
}

/// `AppKit.NSAnimation.Curve`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSAnimation.Curve"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsAnimationCurve {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "easeInOut"))]
    EaseInOut,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "easeIn"))]
    EaseIn,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "easeOut"))]
    EaseOut,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "linear"))]
    Linear,
}

/// `AppKit.NSAppKitVersion`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "AppKit.NSAppKitVersion"))]
pub struct NsAppKitVersion {
    pub(crate) absent: Absent,
}

impl Clone for NsAppKitVersion {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsAppKitVersion {
    /// `AppKit.NSAppKitVersion.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: f64) -> NsAppKitVersion {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSAppKitVersion.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: f64) -> NsAppKitVersion {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSAppKitVersion.current`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "current"))]
    pub fn current(platform: Platform) -> NsAppKitVersion {
        platform.never()
    }

    /// `AppKit.NSAppKitVersion.macOS10_0`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "macOS10_0"))]
    pub fn mac_os10_0(platform: Platform) -> NsAppKitVersion {
        platform.never()
    }

    /// `AppKit.NSAppKitVersion.macOS10_1`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "macOS10_1"))]
    pub fn mac_os10_1(platform: Platform) -> NsAppKitVersion {
        platform.never()
    }

    /// `AppKit.NSAppKitVersion.macOS10_2`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "macOS10_2"))]
    pub fn mac_os10_2(platform: Platform) -> NsAppKitVersion {
        platform.never()
    }

    /// `AppKit.NSAppKitVersion.macOS10_2_3`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "macOS10_2_3"))]
    pub fn mac_os10_2_3(platform: Platform) -> NsAppKitVersion {
        platform.never()
    }

    /// `AppKit.NSAppKitVersion.macOS10_3`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "macOS10_3"))]
    pub fn mac_os10_3(platform: Platform) -> NsAppKitVersion {
        platform.never()
    }

    /// `AppKit.NSAppKitVersion.macOS10_3_2`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "macOS10_3_2"))]
    pub fn mac_os10_3_2(platform: Platform) -> NsAppKitVersion {
        platform.never()
    }

    /// `AppKit.NSAppKitVersion.macOS10_3_3`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "macOS10_3_3"))]
    pub fn mac_os10_3_3(platform: Platform) -> NsAppKitVersion {
        platform.never()
    }
}
