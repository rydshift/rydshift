// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsEventPointingDeviceType {
    /// `AppKit.NSEvent.PointingDeviceType.unknown`.
    pub const UNKNOWN: NsEventPointingDeviceType = NsEventPointingDeviceType(0);

    /// `AppKit.NSEvent.PointingDeviceType.pen`.
    pub const PEN: NsEventPointingDeviceType = NsEventPointingDeviceType(1);

    /// `AppKit.NSEvent.PointingDeviceType.cursor`.
    pub const CURSOR: NsEventPointingDeviceType = NsEventPointingDeviceType(2);

    /// `AppKit.NSEvent.PointingDeviceType.eraser`.
    pub const ERASER: NsEventPointingDeviceType = NsEventPointingDeviceType(3);
}

/// `AppKit.NSEvent.PressureBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSEvent.PressureBehavior")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsEventPressureBehavior(pub isize);

impl NsEventPressureBehavior {
    /// `AppKit.NSEvent.PressureBehavior.unknown`.
    pub const UNKNOWN: NsEventPressureBehavior = NsEventPressureBehavior(-1);

    /// `AppKit.NSEvent.PressureBehavior.primaryDefault`.
    pub const PRIMARY_DEFAULT: NsEventPressureBehavior = NsEventPressureBehavior(0);

    /// `AppKit.NSEvent.PressureBehavior.primaryClick`.
    pub const PRIMARY_CLICK: NsEventPressureBehavior = NsEventPressureBehavior(1);

    /// `AppKit.NSEvent.PressureBehavior.primaryGeneric`.
    pub const PRIMARY_GENERIC: NsEventPressureBehavior = NsEventPressureBehavior(2);

    /// `AppKit.NSEvent.PressureBehavior.primaryAccelerator`.
    pub const PRIMARY_ACCELERATOR: NsEventPressureBehavior = NsEventPressureBehavior(3);

    /// `AppKit.NSEvent.PressureBehavior.primaryDeepClick`.
    pub const PRIMARY_DEEP_CLICK: NsEventPressureBehavior = NsEventPressureBehavior(5);

    /// `AppKit.NSEvent.PressureBehavior.primaryDeepDrag`.
    pub const PRIMARY_DEEP_DRAG: NsEventPressureBehavior = NsEventPressureBehavior(6);
}

/// `AppKit.NSEvent.SpecialKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSEvent.SpecialKey")
)]
pub struct NsEventSpecialKey {
    pub(crate) absent: Absent,
}

impl Clone for NsEventSpecialKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsEventSpecialKey {
    /// `AppKit.NSEvent.SpecialKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: isize) -> NsEventSpecialKey {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSEvent.SpecialKey.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue"))]
    pub fn raw_value(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSEvent.SpecialKey.upArrow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "upArrow"))]
    pub fn up_arrow(platform: Platform) -> NsEventSpecialKey {
        platform.never()
    }

    /// `AppKit.NSEvent.SpecialKey.downArrow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "downArrow"))]
    pub fn down_arrow(platform: Platform) -> NsEventSpecialKey {
        platform.never()
    }

    /// `AppKit.NSEvent.SpecialKey.leftArrow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "leftArrow"))]
    pub fn left_arrow(platform: Platform) -> NsEventSpecialKey {
        platform.never()
    }

    /// `AppKit.NSEvent.SpecialKey.rightArrow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "rightArrow"))]
    pub fn right_arrow(platform: Platform) -> NsEventSpecialKey {
        platform.never()
    }

    /// `AppKit.NSEvent.SpecialKey.f1`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f1"))]
    pub fn f1(platform: Platform) -> NsEventSpecialKey {
        platform.never()
    }

    /// `AppKit.NSEvent.SpecialKey.f2`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f2"))]
    pub fn f2(platform: Platform) -> NsEventSpecialKey {
        platform.never()
    }

    /// `AppKit.NSEvent.SpecialKey.f3`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f3"))]
    pub fn f3(platform: Platform) -> NsEventSpecialKey {
        platform.never()
    }

    /// `AppKit.NSEvent.SpecialKey.f4`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f4"))]
    pub fn f4(platform: Platform) -> NsEventSpecialKey {
        platform.never()
    }
}

impl NsEventSpecialKey {
    /// `AppKit.NSEvent.SpecialKey.f5`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f5"))]
    pub fn f5(platform: Platform) -> NsEventSpecialKey {
        platform.never()
    }

    /// `AppKit.NSEvent.SpecialKey.f6`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f6"))]
    pub fn f6(platform: Platform) -> NsEventSpecialKey {
        platform.never()
    }

    /// `AppKit.NSEvent.SpecialKey.f7`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f7"))]
    pub fn f7(platform: Platform) -> NsEventSpecialKey {
        platform.never()
    }

    /// `AppKit.NSEvent.SpecialKey.f8`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f8"))]
    pub fn f8(platform: Platform) -> NsEventSpecialKey {
        platform.never()
    }

    /// `AppKit.NSEvent.SpecialKey.f9`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f9"))]
    pub fn f9(platform: Platform) -> NsEventSpecialKey {
        platform.never()
    }

    /// `AppKit.NSEvent.SpecialKey.f10`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f10"))]
    pub fn f10(platform: Platform) -> NsEventSpecialKey {
        platform.never()
    }

    /// `AppKit.NSEvent.SpecialKey.f11`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f11"))]
    pub fn f11(platform: Platform) -> NsEventSpecialKey {
        platform.never()
    }

    /// `AppKit.NSEvent.SpecialKey.f12`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f12"))]
    pub fn f12(platform: Platform) -> NsEventSpecialKey {
        platform.never()
    }

    /// `AppKit.NSEvent.SpecialKey.f13`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f13"))]
    pub fn f13(platform: Platform) -> NsEventSpecialKey {
        platform.never()
    }

    /// `AppKit.NSEvent.SpecialKey.f14`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f14"))]
    pub fn f14(platform: Platform) -> NsEventSpecialKey {
        platform.never()
    }
}
