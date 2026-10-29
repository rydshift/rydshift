// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsEventButtonMask {
    /// `AppKit.NSEvent.ButtonMask.penTip`.
    pub const PEN_TIP: NsEventButtonMask = NsEventButtonMask(1);

    /// `AppKit.NSEvent.ButtonMask.penLowerSide`.
    pub const PEN_LOWER_SIDE: NsEventButtonMask = NsEventButtonMask(2);

    /// `AppKit.NSEvent.ButtonMask.penUpperSide`.
    pub const PEN_UPPER_SIDE: NsEventButtonMask = NsEventButtonMask(4);
}

/// `AppKit.NSEvent.EventSubtype`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSEvent.EventSubtype"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsEventEventSubtype(pub i16);

impl NsEventEventSubtype {
    /// `AppKit.NSEvent.EventSubtype.windowExposed`.
    pub const WINDOW_EXPOSED: NsEventEventSubtype = NsEventEventSubtype(0);

    /// `AppKit.NSEvent.EventSubtype.applicationActivated`.
    pub const APPLICATION_ACTIVATED: NsEventEventSubtype = NsEventEventSubtype(1);

    /// `AppKit.NSEvent.EventSubtype.applicationDeactivated`.
    pub const APPLICATION_DEACTIVATED: NsEventEventSubtype = NsEventEventSubtype(2);

    /// `AppKit.NSEvent.EventSubtype.windowMoved`.
    pub const WINDOW_MOVED: NsEventEventSubtype = NsEventEventSubtype(4);

    /// `AppKit.NSEvent.EventSubtype.screenChanged`.
    pub const SCREEN_CHANGED: NsEventEventSubtype = NsEventEventSubtype(8);

    /// `AppKit.NSEvent.EventSubtype.touch`.
    pub const TOUCH: NsEventEventSubtype = NsEventEventSubtype(3);
}

/// `AppKit.NSEvent.EventType`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSEvent.EventType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsEventEventType(pub usize);

impl NsEventEventType {
    /// `AppKit.NSEvent.EventType.leftMouseDown`.
    pub const LEFT_MOUSE_DOWN: NsEventEventType = NsEventEventType(1);

    /// `AppKit.NSEvent.EventType.leftMouseUp`.
    pub const LEFT_MOUSE_UP: NsEventEventType = NsEventEventType(2);

    /// `AppKit.NSEvent.EventType.rightMouseDown`.
    pub const RIGHT_MOUSE_DOWN: NsEventEventType = NsEventEventType(3);

    /// `AppKit.NSEvent.EventType.rightMouseUp`.
    pub const RIGHT_MOUSE_UP: NsEventEventType = NsEventEventType(4);

    /// `AppKit.NSEvent.EventType.mouseMoved`.
    pub const MOUSE_MOVED: NsEventEventType = NsEventEventType(5);

    /// `AppKit.NSEvent.EventType.leftMouseDragged`.
    pub const LEFT_MOUSE_DRAGGED: NsEventEventType = NsEventEventType(6);

    /// `AppKit.NSEvent.EventType.rightMouseDragged`.
    pub const RIGHT_MOUSE_DRAGGED: NsEventEventType = NsEventEventType(7);

    /// `AppKit.NSEvent.EventType.mouseEntered`.
    pub const MOUSE_ENTERED: NsEventEventType = NsEventEventType(8);

    /// `AppKit.NSEvent.EventType.mouseExited`.
    pub const MOUSE_EXITED: NsEventEventType = NsEventEventType(9);

    /// `AppKit.NSEvent.EventType.keyDown`.
    pub const KEY_DOWN: NsEventEventType = NsEventEventType(10);

    /// `AppKit.NSEvent.EventType.keyUp`.
    pub const KEY_UP: NsEventEventType = NsEventEventType(11);

    /// `AppKit.NSEvent.EventType.flagsChanged`.
    pub const FLAGS_CHANGED: NsEventEventType = NsEventEventType(12);

    /// `AppKit.NSEvent.EventType.appKitDefined`.
    pub const APP_KIT_DEFINED: NsEventEventType = NsEventEventType(13);

    /// `AppKit.NSEvent.EventType.systemDefined`.
    pub const SYSTEM_DEFINED: NsEventEventType = NsEventEventType(14);

    /// `AppKit.NSEvent.EventType.applicationDefined`.
    pub const APPLICATION_DEFINED: NsEventEventType = NsEventEventType(15);

    /// `AppKit.NSEvent.EventType.periodic`.
    pub const PERIODIC: NsEventEventType = NsEventEventType(16);

    /// `AppKit.NSEvent.EventType.cursorUpdate`.
    pub const CURSOR_UPDATE: NsEventEventType = NsEventEventType(17);

    /// `AppKit.NSEvent.EventType.scrollWheel`.
    pub const SCROLL_WHEEL: NsEventEventType = NsEventEventType(22);

    /// `AppKit.NSEvent.EventType.tabletPoint`.
    pub const TABLET_POINT: NsEventEventType = NsEventEventType(23);

    /// `AppKit.NSEvent.EventType.tabletProximity`.
    pub const TABLET_PROXIMITY: NsEventEventType = NsEventEventType(24);

    /// `AppKit.NSEvent.EventType.otherMouseDown`.
    pub const OTHER_MOUSE_DOWN: NsEventEventType = NsEventEventType(25);

    /// `AppKit.NSEvent.EventType.otherMouseUp`.
    pub const OTHER_MOUSE_UP: NsEventEventType = NsEventEventType(26);

    /// `AppKit.NSEvent.EventType.otherMouseDragged`.
    pub const OTHER_MOUSE_DRAGGED: NsEventEventType = NsEventEventType(27);

    /// `AppKit.NSEvent.EventType.gesture`.
    pub const GESTURE: NsEventEventType = NsEventEventType(29);

    /// `AppKit.NSEvent.EventType.magnify`.
    pub const MAGNIFY: NsEventEventType = NsEventEventType(30);

    /// `AppKit.NSEvent.EventType.swipe`.
    pub const SWIPE: NsEventEventType = NsEventEventType(31);

    /// `AppKit.NSEvent.EventType.rotate`.
    pub const ROTATE: NsEventEventType = NsEventEventType(18);

    /// `AppKit.NSEvent.EventType.beginGesture`.
    pub const BEGIN_GESTURE: NsEventEventType = NsEventEventType(19);

    /// `AppKit.NSEvent.EventType.endGesture`.
    pub const END_GESTURE: NsEventEventType = NsEventEventType(20);

    /// `AppKit.NSEvent.EventType.smartMagnify`.
    pub const SMART_MAGNIFY: NsEventEventType = NsEventEventType(32);

    /// `AppKit.NSEvent.EventType.quickLook`.
    pub const QUICK_LOOK: NsEventEventType = NsEventEventType(33);

    /// `AppKit.NSEvent.EventType.pressure`.
    pub const PRESSURE: NsEventEventType = NsEventEventType(34);

    /// `AppKit.NSEvent.EventType.directTouch`.
    pub const DIRECT_TOUCH: NsEventEventType = NsEventEventType(37);

    /// `AppKit.NSEvent.EventType.changeMode`.
    pub const CHANGE_MODE: NsEventEventType = NsEventEventType(38);

    /// `AppKit.NSEvent.EventType.mouseCancelled`.
    pub const MOUSE_CANCELLED: NsEventEventType = NsEventEventType(40);
}

/// `AppKit.NSEvent.EventTypeMask`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSEvent.EventTypeMask", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsEventEventTypeMask(pub u64);

impl std::ops::BitOr for NsEventEventTypeMask {
    type Output = NsEventEventTypeMask;

    fn bitor(self, other: NsEventEventTypeMask) -> NsEventEventTypeMask {
        NsEventEventTypeMask(self.0 | other.0)
    }
}
