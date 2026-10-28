// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsEventSpecialKey {
    /// `AppKit.NSEvent.SpecialKey.f15`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f15"))]
    pub fn f15(platform: Platform) -> NsEventSpecialKey {
        platform.never()
    }

    /// `AppKit.NSEvent.SpecialKey.f16`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f16"))]
    pub fn f16(platform: Platform) -> NsEventSpecialKey {
        platform.never()
    }

    /// `AppKit.NSEvent.SpecialKey.f17`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f17"))]
    pub fn f17(platform: Platform) -> NsEventSpecialKey {
        platform.never()
    }

    /// `AppKit.NSEvent.SpecialKey.f18`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f18"))]
    pub fn f18(platform: Platform) -> NsEventSpecialKey {
        platform.never()
    }

    /// `AppKit.NSEvent.SpecialKey.f19`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f19"))]
    pub fn f19(platform: Platform) -> NsEventSpecialKey {
        platform.never()
    }

    /// `AppKit.NSEvent.SpecialKey.f20`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f20"))]
    pub fn f20(platform: Platform) -> NsEventSpecialKey {
        platform.never()
    }

    /// `AppKit.NSEvent.SpecialKey.f21`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f21"))]
    pub fn f21(platform: Platform) -> NsEventSpecialKey {
        platform.never()
    }

    /// `AppKit.NSEvent.SpecialKey.f22`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f22"))]
    pub fn f22(platform: Platform) -> NsEventSpecialKey {
        platform.never()
    }

    /// `AppKit.NSEvent.SpecialKey.f23`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f23"))]
    pub fn f23(platform: Platform) -> NsEventSpecialKey {
        platform.never()
    }

    /// `AppKit.NSEvent.SpecialKey.f24`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "f24"))]
    pub fn f24(platform: Platform) -> NsEventSpecialKey {
        platform.never()
    }
}
