// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsImageRep {
    /// `AppKit.NSImageRep.init(pasteboard:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(pasteboard:)"))]
    pub fn with_pasteboard(platform: Platform, pasteboard: &NsPasteboard) -> Option<NsImageRep> {
        let _ = pasteboard;
        platform.never()
    }

    /// `AppKit.NSImageRep.registryDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "registryDidChangeNotification")
    )]
    pub fn registry_did_change_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSImageRep.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

/// `AppKit.NSImageRep.HintKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSImageRep.HintKey")
)]
pub struct NsImageRepHintKey {
    pub(crate) absent: Absent,
}

impl Clone for NsImageRepHintKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsImageRepHintKey {
    /// `AppKit.NSImageRep.HintKey.ctm`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "ctm"))]
    pub fn ctm(platform: Platform) -> NsImageRepHintKey {
        platform.never()
    }

    /// `AppKit.NSImageRep.HintKey.interpolation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "interpolation"))]
    pub fn interpolation(platform: Platform) -> NsImageRepHintKey {
        platform.never()
    }

    /// `AppKit.NSImageRep.HintKey.userInterfaceLayoutDirection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "userInterfaceLayoutDirection")
    )]
    pub fn user_interface_layout_direction(platform: Platform) -> NsImageRepHintKey {
        platform.never()
    }

    /// `AppKit.NSImageRep.HintKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsImageRepHintKey {
        let _ = raw_value;
        platform.never()
    }
}

/// `AppKit.NSImage.ResizingMode`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSImage.ResizingMode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsImageResizingMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "tile"))]
    Tile,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "stretch"))]
    Stretch,
}

/// `AppKit.NSImageScaling`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSImageScaling"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsImageScaling {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "scaleProportionallyDown"))]
    ScaleProportionallyDown,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "scaleAxesIndependently"))]
    ScaleAxesIndependently,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "scaleNone"))]
    ScaleNone,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "scaleProportionallyUpOrDown"))]
    ScaleProportionallyUpOrDown,
}

/// `AppKit.NSImage.SymbolConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSImage.SymbolConfiguration")
)]
pub struct NsImageSymbolConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for NsImageSymbolConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsImageSymbolConfiguration {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSImage.SymbolConfiguration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsImageSymbolConfiguration> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsImageSymbolConfiguration) -> bool {
        let _ = other;
        match self.absent {}
    }
}
