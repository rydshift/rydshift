// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsEventEventTypeMask {
    /// `AppKit.NSEvent.EventTypeMask.leftMouseDown`.
    pub const LEFT_MOUSE_DOWN: NsEventEventTypeMask = NsEventEventTypeMask(2);

    /// `AppKit.NSEvent.EventTypeMask.leftMouseUp`.
    pub const LEFT_MOUSE_UP: NsEventEventTypeMask = NsEventEventTypeMask(4);

    /// `AppKit.NSEvent.EventTypeMask.rightMouseDown`.
    pub const RIGHT_MOUSE_DOWN: NsEventEventTypeMask = NsEventEventTypeMask(8);

    /// `AppKit.NSEvent.EventTypeMask.rightMouseUp`.
    pub const RIGHT_MOUSE_UP: NsEventEventTypeMask = NsEventEventTypeMask(16);

    /// `AppKit.NSEvent.EventTypeMask.mouseMoved`.
    pub const MOUSE_MOVED: NsEventEventTypeMask = NsEventEventTypeMask(32);

    /// `AppKit.NSEvent.EventTypeMask.leftMouseDragged`.
    pub const LEFT_MOUSE_DRAGGED: NsEventEventTypeMask = NsEventEventTypeMask(64);

    /// `AppKit.NSEvent.EventTypeMask.rightMouseDragged`.
    pub const RIGHT_MOUSE_DRAGGED: NsEventEventTypeMask = NsEventEventTypeMask(128);

    /// `AppKit.NSEvent.EventTypeMask.mouseEntered`.
    pub const MOUSE_ENTERED: NsEventEventTypeMask = NsEventEventTypeMask(256);

    /// `AppKit.NSEvent.EventTypeMask.mouseExited`.
    pub const MOUSE_EXITED: NsEventEventTypeMask = NsEventEventTypeMask(512);

    /// `AppKit.NSEvent.EventTypeMask.keyDown`.
    pub const KEY_DOWN: NsEventEventTypeMask = NsEventEventTypeMask(1024);

    /// `AppKit.NSEvent.EventTypeMask.keyUp`.
    pub const KEY_UP: NsEventEventTypeMask = NsEventEventTypeMask(2048);

    /// `AppKit.NSEvent.EventTypeMask.flagsChanged`.
    pub const FLAGS_CHANGED: NsEventEventTypeMask = NsEventEventTypeMask(4096);

    /// `AppKit.NSEvent.EventTypeMask.appKitDefined`.
    pub const APP_KIT_DEFINED: NsEventEventTypeMask = NsEventEventTypeMask(8192);

    /// `AppKit.NSEvent.EventTypeMask.systemDefined`.
    pub const SYSTEM_DEFINED: NsEventEventTypeMask = NsEventEventTypeMask(16384);

    /// `AppKit.NSEvent.EventTypeMask.applicationDefined`.
    pub const APPLICATION_DEFINED: NsEventEventTypeMask = NsEventEventTypeMask(32768);

    /// `AppKit.NSEvent.EventTypeMask.periodic`.
    pub const PERIODIC: NsEventEventTypeMask = NsEventEventTypeMask(65536);

    /// `AppKit.NSEvent.EventTypeMask.cursorUpdate`.
    pub const CURSOR_UPDATE: NsEventEventTypeMask = NsEventEventTypeMask(131072);

    /// `AppKit.NSEvent.EventTypeMask.scrollWheel`.
    pub const SCROLL_WHEEL: NsEventEventTypeMask = NsEventEventTypeMask(4194304);

    /// `AppKit.NSEvent.EventTypeMask.tabletPoint`.
    pub const TABLET_POINT: NsEventEventTypeMask = NsEventEventTypeMask(8388608);

    /// `AppKit.NSEvent.EventTypeMask.tabletProximity`.
    pub const TABLET_PROXIMITY: NsEventEventTypeMask = NsEventEventTypeMask(16777216);

    /// `AppKit.NSEvent.EventTypeMask.otherMouseDown`.
    pub const OTHER_MOUSE_DOWN: NsEventEventTypeMask = NsEventEventTypeMask(33554432);

    /// `AppKit.NSEvent.EventTypeMask.otherMouseUp`.
    pub const OTHER_MOUSE_UP: NsEventEventTypeMask = NsEventEventTypeMask(67108864);

    /// `AppKit.NSEvent.EventTypeMask.otherMouseDragged`.
    pub const OTHER_MOUSE_DRAGGED: NsEventEventTypeMask = NsEventEventTypeMask(134217728);

    /// `AppKit.NSEvent.EventTypeMask.gesture`.
    pub const GESTURE: NsEventEventTypeMask = NsEventEventTypeMask(536870912);

    /// `AppKit.NSEvent.EventTypeMask.magnify`.
    pub const MAGNIFY: NsEventEventTypeMask = NsEventEventTypeMask(1073741824);

    /// `AppKit.NSEvent.EventTypeMask.swipe`.
    pub const SWIPE: NsEventEventTypeMask = NsEventEventTypeMask(2147483648);

    /// `AppKit.NSEvent.EventTypeMask.rotate`.
    pub const ROTATE: NsEventEventTypeMask = NsEventEventTypeMask(262144);

    /// `AppKit.NSEvent.EventTypeMask.beginGesture`.
    pub const BEGIN_GESTURE: NsEventEventTypeMask = NsEventEventTypeMask(524288);

    /// `AppKit.NSEvent.EventTypeMask.endGesture`.
    pub const END_GESTURE: NsEventEventTypeMask = NsEventEventTypeMask(1048576);

    /// `AppKit.NSEvent.EventTypeMask.smartMagnify`.
    pub const SMART_MAGNIFY: NsEventEventTypeMask = NsEventEventTypeMask(4294967296);

    /// `AppKit.NSEvent.EventTypeMask.pressure`.
    pub const PRESSURE: NsEventEventTypeMask = NsEventEventTypeMask(17179869184);

    /// `AppKit.NSEvent.EventTypeMask.directTouch`.
    pub const DIRECT_TOUCH: NsEventEventTypeMask = NsEventEventTypeMask(137438953472);

    /// `AppKit.NSEvent.EventTypeMask.changeMode`.
    pub const CHANGE_MODE: NsEventEventTypeMask = NsEventEventTypeMask(274877906944);

    /// `AppKit.NSEvent.EventTypeMask.mouseCancelled`.
    pub const MOUSE_CANCELLED: NsEventEventTypeMask = NsEventEventTypeMask(1099511627776);

    /// `AppKit.NSEvent.EventTypeMask.any`.
    pub const ANY: NsEventEventTypeMask = NsEventEventTypeMask(18446744073709551615);
}

/// `AppKit.NSEvent.GestureAxis`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSEvent.GestureAxis"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsEventGestureAxis(pub isize);

impl NsEventGestureAxis {
    /// `AppKit.NSEvent.GestureAxis.none`.
    pub const NONE: NsEventGestureAxis = NsEventGestureAxis(0);

    /// `AppKit.NSEvent.GestureAxis.horizontal`.
    pub const HORIZONTAL: NsEventGestureAxis = NsEventGestureAxis(1);

    /// `AppKit.NSEvent.GestureAxis.vertical`.
    pub const VERTICAL: NsEventGestureAxis = NsEventGestureAxis(2);
}

/// `AppKit.NSEvent.ModifierFlags`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSEvent.ModifierFlags", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsEventModifierFlags(pub usize);

impl std::ops::BitOr for NsEventModifierFlags {
    type Output = NsEventModifierFlags;

    fn bitor(self, other: NsEventModifierFlags) -> NsEventModifierFlags {
        NsEventModifierFlags(self.0 | other.0)
    }
}

impl NsEventModifierFlags {
    /// `AppKit.NSEvent.ModifierFlags.capsLock`.
    pub const CAPS_LOCK: NsEventModifierFlags = NsEventModifierFlags(65536);

    /// `AppKit.NSEvent.ModifierFlags.shift`.
    pub const SHIFT: NsEventModifierFlags = NsEventModifierFlags(131072);

    /// `AppKit.NSEvent.ModifierFlags.control`.
    pub const CONTROL: NsEventModifierFlags = NsEventModifierFlags(262144);

    /// `AppKit.NSEvent.ModifierFlags.option`.
    pub const OPTION: NsEventModifierFlags = NsEventModifierFlags(524288);

    /// `AppKit.NSEvent.ModifierFlags.command`.
    pub const COMMAND: NsEventModifierFlags = NsEventModifierFlags(1048576);

    /// `AppKit.NSEvent.ModifierFlags.numericPad`.
    pub const NUMERIC_PAD: NsEventModifierFlags = NsEventModifierFlags(2097152);

    /// `AppKit.NSEvent.ModifierFlags.help`.
    pub const HELP: NsEventModifierFlags = NsEventModifierFlags(4194304);

    /// `AppKit.NSEvent.ModifierFlags.function`.
    pub const FUNCTION: NsEventModifierFlags = NsEventModifierFlags(8388608);

    /// `AppKit.NSEvent.ModifierFlags.deviceIndependentFlagsMask`.
    pub const DEVICE_INDEPENDENT_FLAGS_MASK: NsEventModifierFlags =
        NsEventModifierFlags(4294901760);
}

/// `AppKit.NSEvent.Phase`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSEvent.Phase", options))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsEventPhase(pub usize);

impl std::ops::BitOr for NsEventPhase {
    type Output = NsEventPhase;

    fn bitor(self, other: NsEventPhase) -> NsEventPhase {
        NsEventPhase(self.0 | other.0)
    }
}

impl NsEventPhase {
    /// `AppKit.NSEvent.Phase.began`.
    pub const BEGAN: NsEventPhase = NsEventPhase(1);

    /// `AppKit.NSEvent.Phase.stationary`.
    pub const STATIONARY: NsEventPhase = NsEventPhase(2);

    /// `AppKit.NSEvent.Phase.changed`.
    pub const CHANGED: NsEventPhase = NsEventPhase(4);

    /// `AppKit.NSEvent.Phase.ended`.
    pub const ENDED: NsEventPhase = NsEventPhase(8);

    /// `AppKit.NSEvent.Phase.cancelled`.
    pub const CANCELLED: NsEventPhase = NsEventPhase(16);

    /// `AppKit.NSEvent.Phase.mayBegin`.
    pub const MAY_BEGIN: NsEventPhase = NsEventPhase(32);
}

/// `AppKit.NSEvent.PointingDeviceType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSEvent.PointingDeviceType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsEventPointingDeviceType(pub usize);
