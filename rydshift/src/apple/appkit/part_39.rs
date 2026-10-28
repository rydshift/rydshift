// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsAppKitVersion {
    /// `AppKit.NSAppKitVersion.macOS10_3_5`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "macOS10_3_5"))]
    pub fn mac_os10_3_5(platform: Platform) -> NsAppKitVersion {
        platform.never()
    }

    /// `AppKit.NSAppKitVersion.macOS10_3_7`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "macOS10_3_7"))]
    pub fn mac_os10_3_7(platform: Platform) -> NsAppKitVersion {
        platform.never()
    }

    /// `AppKit.NSAppKitVersion.macOS10_3_9`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "macOS10_3_9"))]
    pub fn mac_os10_3_9(platform: Platform) -> NsAppKitVersion {
        platform.never()
    }

    /// `AppKit.NSAppKitVersion.macOS10_4`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "macOS10_4"))]
    pub fn mac_os10_4(platform: Platform) -> NsAppKitVersion {
        platform.never()
    }

    /// `AppKit.NSAppKitVersion.macOS10_4_1`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "macOS10_4_1"))]
    pub fn mac_os10_4_1(platform: Platform) -> NsAppKitVersion {
        platform.never()
    }

    /// `AppKit.NSAppKitVersion.macOS10_4_3`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "macOS10_4_3"))]
    pub fn mac_os10_4_3(platform: Platform) -> NsAppKitVersion {
        platform.never()
    }

    /// `AppKit.NSAppKitVersion.macOS10_4_4`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "macOS10_4_4"))]
    pub fn mac_os10_4_4(platform: Platform) -> NsAppKitVersion {
        platform.never()
    }

    /// `AppKit.NSAppKitVersion.macOS10_4_7`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "macOS10_4_7"))]
    pub fn mac_os10_4_7(platform: Platform) -> NsAppKitVersion {
        platform.never()
    }

    /// `AppKit.NSAppKitVersion.macOS10_5`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "macOS10_5"))]
    pub fn mac_os10_5(platform: Platform) -> NsAppKitVersion {
        platform.never()
    }

    /// `AppKit.NSAppKitVersion.macOS10_5_2`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "macOS10_5_2"))]
    pub fn mac_os10_5_2(platform: Platform) -> NsAppKitVersion {
        platform.never()
    }
}

impl NsAppKitVersion {
    /// `AppKit.NSAppKitVersion.macOS10_5_3`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "macOS10_5_3"))]
    pub fn mac_os10_5_3(platform: Platform) -> NsAppKitVersion {
        platform.never()
    }

    /// `AppKit.NSAppKitVersion.macOS10_6`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "macOS10_6"))]
    pub fn mac_os10_6(platform: Platform) -> NsAppKitVersion {
        platform.never()
    }

    /// `AppKit.NSAppKitVersion.macOS10_7`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "macOS10_7"))]
    pub fn mac_os10_7(platform: Platform) -> NsAppKitVersion {
        platform.never()
    }

    /// `AppKit.NSAppKitVersion.macOS10_7_2`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "macOS10_7_2"))]
    pub fn mac_os10_7_2(platform: Platform) -> NsAppKitVersion {
        platform.never()
    }

    /// `AppKit.NSAppKitVersion.macOS10_7_3`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "macOS10_7_3"))]
    pub fn mac_os10_7_3(platform: Platform) -> NsAppKitVersion {
        platform.never()
    }

    /// `AppKit.NSAppKitVersion.macOS10_7_4`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "macOS10_7_4"))]
    pub fn mac_os10_7_4(platform: Platform) -> NsAppKitVersion {
        platform.never()
    }

    /// `AppKit.NSAppKitVersion.macOS10_8`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "macOS10_8"))]
    pub fn mac_os10_8(platform: Platform) -> NsAppKitVersion {
        platform.never()
    }

    /// `AppKit.NSAppKitVersion.macOS10_9`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "macOS10_9"))]
    pub fn mac_os10_9(platform: Platform) -> NsAppKitVersion {
        platform.never()
    }

    /// `AppKit.NSAppKitVersion.macOS10_10`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "macOS10_10"))]
    pub fn mac_os10_10(platform: Platform) -> NsAppKitVersion {
        platform.never()
    }

    /// `AppKit.NSAppKitVersion.macOS10_10_2`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "macOS10_10_2"))]
    pub fn mac_os10_10_2(platform: Platform) -> NsAppKitVersion {
        platform.never()
    }
}
