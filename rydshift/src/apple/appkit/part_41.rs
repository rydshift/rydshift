// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsAppKitVersion {
    /// `AppKit.NSAppKitVersion.macOS11_2`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "macOS11_2"))]
    pub fn mac_os11_2(platform: Platform) -> NsAppKitVersion {
        platform.never()
    }

    /// `AppKit.NSAppKitVersion.macOS11_3`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "macOS11_3"))]
    pub fn mac_os11_3(platform: Platform) -> NsAppKitVersion {
        platform.never()
    }

    /// `AppKit.NSAppKitVersion.macOS11_4`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "macOS11_4"))]
    pub fn mac_os11_4(platform: Platform) -> NsAppKitVersion {
        platform.never()
    }

    /// `AppKit.NSAppKitVersion.macOS11_5`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "macOS11_5"))]
    pub fn mac_os11_5(platform: Platform) -> NsAppKitVersion {
        platform.never()
    }

    /// `AppKit.NSAppKitVersion.macOS12_0`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "macOS12_0"))]
    pub fn mac_os12_0(platform: Platform) -> NsAppKitVersion {
        platform.never()
    }

    /// `AppKit.NSAppKitVersion.macOS12_1`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "macOS12_1"))]
    pub fn mac_os12_1(platform: Platform) -> NsAppKitVersion {
        platform.never()
    }

    /// `AppKit.NSAppKitVersion.macOS12_2`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "macOS12_2"))]
    pub fn mac_os12_2(platform: Platform) -> NsAppKitVersion {
        platform.never()
    }

    /// `AppKit.NSAppKitVersion.macOS12_3`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "macOS12_3"))]
    pub fn mac_os12_3(platform: Platform) -> NsAppKitVersion {
        platform.never()
    }

    /// `AppKit.NSAppKitVersion.macOS12_4`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "macOS12_4"))]
    pub fn mac_os12_4(platform: Platform) -> NsAppKitVersion {
        platform.never()
    }

    /// `AppKit.NSAppKitVersion.macOS12_5`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "macOS12_5"))]
    pub fn mac_os12_5(platform: Platform) -> NsAppKitVersion {
        platform.never()
    }
}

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
