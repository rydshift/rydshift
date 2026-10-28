// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsEventModifierFlags {
    /// `AppKit.NSEvent.ModifierFlags.capsLock`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "capsLock"))]
    pub fn caps_lock(platform: Platform) -> NsEventModifierFlags {
        platform.never()
    }

    /// `AppKit.NSEvent.ModifierFlags.shift`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "shift"))]
    pub fn shift(platform: Platform) -> NsEventModifierFlags {
        platform.never()
    }

    /// `AppKit.NSEvent.ModifierFlags.control`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "control"))]
    pub fn control(platform: Platform) -> NsEventModifierFlags {
        platform.never()
    }

    /// `AppKit.NSEvent.ModifierFlags.option`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "option"))]
    pub fn option(platform: Platform) -> NsEventModifierFlags {
        platform.never()
    }

    /// `AppKit.NSEvent.ModifierFlags.command`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "command"))]
    pub fn command(platform: Platform) -> NsEventModifierFlags {
        platform.never()
    }

    /// `AppKit.NSEvent.ModifierFlags.numericPad`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "numericPad"))]
    pub fn numeric_pad(platform: Platform) -> NsEventModifierFlags {
        platform.never()
    }

    /// `AppKit.NSEvent.ModifierFlags.help`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "help"))]
    pub fn help(platform: Platform) -> NsEventModifierFlags {
        platform.never()
    }

    /// `AppKit.NSEvent.ModifierFlags.function`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "function"))]
    pub fn function(platform: Platform) -> NsEventModifierFlags {
        platform.never()
    }

    /// `AppKit.NSEvent.ModifierFlags.deviceIndependentFlagsMask`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "deviceIndependentFlagsMask")
    )]
    pub fn device_independent_flags_mask(platform: Platform) -> NsEventModifierFlags {
        platform.never()
    }
}

/// `AppKit.NSEvent.Phase`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "AppKit.NSEvent.Phase"))]
pub struct NsEventPhase {
    pub(crate) absent: Absent,
}

impl Clone for NsEventPhase {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsEventPhase {
    /// `AppKit.NSEvent.Phase.began`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "began"))]
    pub fn began(platform: Platform) -> NsEventPhase {
        platform.never()
    }

    /// `AppKit.NSEvent.Phase.stationary`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "stationary"))]
    pub fn stationary(platform: Platform) -> NsEventPhase {
        platform.never()
    }

    /// `AppKit.NSEvent.Phase.changed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "changed"))]
    pub fn changed(platform: Platform) -> NsEventPhase {
        platform.never()
    }

    /// `AppKit.NSEvent.Phase.ended`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "ended"))]
    pub fn ended(platform: Platform) -> NsEventPhase {
        platform.never()
    }

    /// `AppKit.NSEvent.Phase.cancelled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "cancelled"))]
    pub fn cancelled(platform: Platform) -> NsEventPhase {
        platform.never()
    }

    /// `AppKit.NSEvent.Phase.mayBegin`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "mayBegin"))]
    pub fn may_begin(platform: Platform) -> NsEventPhase {
        platform.never()
    }
}

/// `AppKit.NSEvent.PointingDeviceType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSEvent.PointingDeviceType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsEventPointingDeviceType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "unknown"))]
    Unknown,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "pen"))]
    Pen,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "cursor"))]
    Cursor,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "eraser"))]
    Eraser,
}

/// `AppKit.NSEvent.PressureBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSEvent.PressureBehavior")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsEventPressureBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "unknown"))]
    Unknown,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "primaryDefault"))]
    PrimaryDefault,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "primaryClick"))]
    PrimaryClick,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "primaryGeneric"))]
    PrimaryGeneric,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "primaryAccelerator"))]
    PrimaryAccelerator,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "primaryDeepClick"))]
    PrimaryDeepClick,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "primaryDeepDrag"))]
    PrimaryDeepDrag,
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
