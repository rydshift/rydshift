// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsAppKitVersion {
    /// `AppKit.NSAppKitVersion.macOS13_0`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "macOS13_0"))]
    pub fn mac_os13_0(platform: Platform) -> NsAppKitVersion {
        platform.never()
    }

    /// `AppKit.NSAppKitVersion.macOS13_1`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "macOS13_1"))]
    pub fn mac_os13_1(platform: Platform) -> NsAppKitVersion {
        platform.never()
    }

    /// `AppKit.NSAppKitVersion.macOS13_2`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "macOS13_2"))]
    pub fn mac_os13_2(platform: Platform) -> NsAppKitVersion {
        platform.never()
    }

    /// `AppKit.NSAppKitVersion.macOS13_3`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "macOS13_3"))]
    pub fn mac_os13_3(platform: Platform) -> NsAppKitVersion {
        platform.never()
    }

    /// `AppKit.NSAppKitVersion.macOS13_4`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "macOS13_4"))]
    pub fn mac_os13_4(platform: Platform) -> NsAppKitVersion {
        platform.never()
    }

    /// `AppKit.NSAppKitVersion.macOS13_5`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "macOS13_5"))]
    pub fn mac_os13_5(platform: Platform) -> NsAppKitVersion {
        platform.never()
    }

    /// `AppKit.NSAppKitVersion.macOS13_6`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "macOS13_6"))]
    pub fn mac_os13_6(platform: Platform) -> NsAppKitVersion {
        platform.never()
    }

    /// `AppKit.NSAppKitVersion.macOS14_0`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "macOS14_0"))]
    pub fn mac_os14_0(platform: Platform) -> NsAppKitVersion {
        platform.never()
    }

    /// `AppKit.NSAppKitVersion.macOS14_1`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "macOS14_1"))]
    pub fn mac_os14_1(platform: Platform) -> NsAppKitVersion {
        platform.never()
    }
}

/// `AppKit.NSAppearance`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSAppearance"))]
pub struct NsAppearance {
    pub(crate) absent: Absent,
}

impl Clone for NsAppearance {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsAppearance {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsAppearance> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsAppearance) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsAppearance {
    /// `AppKit.NSAppearance.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name"))]
    pub fn name(&self) -> NsAppearanceName {
        match self.absent {}
    }

    /// `AppKit.NSAppearance.performAsCurrentDrawingAppearance(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "performAsCurrentDrawingAppearance(_:)",
            callback = "during"
        )
    )]
    pub fn perform_as_current_drawing_appearance(&self, block: Box<dyn FnMut()>) {
        let _ = block;
        match self.absent {}
    }

    /// `AppKit.NSAppearance.init(named:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(named:)"))]
    pub fn with_named(platform: Platform, name: &NsAppearanceName) -> Option<NsAppearance> {
        let _ = name;
        platform.never()
    }

    /// `AppKit.NSAppearance.init(appearanceNamed:bundle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(appearanceNamed:bundle:)"))]
    pub fn with_appearance_named_bundle(
        platform: Platform,
        name: &NsAppearanceName,
        bundle: Option<&Bundle>,
    ) -> Option<NsAppearance> {
        let _ = (name, bundle);
        platform.never()
    }

    /// `AppKit.NSAppearance.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsAppearance> {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSAppearance.allowsVibrancy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsVibrancy"))]
    pub fn allows_vibrancy(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSAppearance.bestMatch(from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "bestMatch(from:)"))]
    pub fn best_match(&self, appearances: &[&NsAppearanceName]) -> Option<NsAppearanceName> {
        let _ = appearances;
        match self.absent {}
    }

    /// `AppKit.NSAppearance.currentDrawing()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "currentDrawing()"))]
    pub fn current_drawing(platform: Platform) -> NsAppearance {
        platform.never()
    }

    /// `AppKit.NSAppearance.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsAppearance {
        platform.never()
    }

    /// `AppKit.NSAppearance.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

impl NsAppearance {
    /// `AppKit.NSAppearance.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `AppKit.NSAppearance.Name`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "AppKit.NSAppearance.Name"))]
pub struct NsAppearanceName {
    pub(crate) absent: Absent,
}

impl Clone for NsAppearanceName {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
